//! 文件系统原语。磁盘写只在 `fs` / `index` / `attachment` 三处发生，且终态路径一律走 `atomic_write`。

use crate::error::{AppError, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// 原子写入：同目录临时文件 → fsync → rename → fsync 目录。
///
/// `.tmp` 后缀不会被日记扫描器识别，因此中途崩溃只会留下一个可清理的垃圾文件，
/// 不会出现「iCloud 拉到半个日记」。
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| AppError::Invalid(format!("路径没有父目录：{}", path.display())))?;
    fs::create_dir_all(dir).map_err(|e| AppError::io("创建目录失败", e))?;

    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("dat")
    ));

    {
        let mut f = File::create(&tmp).map_err(|e| AppError::io("创建临时文件失败", e))?;
        f.write_all(bytes)
            .map_err(|e| AppError::io("写临时文件失败", e))?;
        f.sync_all().map_err(|e| AppError::io("fsync 失败", e))?;
    }

    fs::rename(&tmp, path).map_err(|e| AppError::io("rename 失败", e))?;

    // 目录项也要落盘，否则崩溃后 rename 可能丢失
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

pub fn ensure_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| AppError::io("创建目录失败", e))
}

/// iCloud 驱逐后会留下 `.xxx.md.icloud` 占位桩；直接读会得到 0 字节或阻塞。
/// 识别出来单独归类，不当作空日记。
pub fn is_icloud_placeholder(path: &Path) -> bool {
    path.extension().map(|e| e == "icloud").unwrap_or(false)
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with('.'))
            .unwrap_or(false)
}

/// iCloud 冲突副本：`xxx (conflicted copy).md`。不静默导入，交给调用方标记。
pub fn is_conflict_copy(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.contains("conflicted copy"))
        .unwrap_or(false)
}

/// 移入回收站：`_trash/<YYYY-MM-DD>/<原名>`。同名冲突时追加时间戳，绝不覆盖。
pub fn move_to_trash(trash_root: &Path, src: &Path) -> Result<PathBuf> {
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let dir = trash_root.join(day);
    ensure_dir(&dir)?;

    let name = src
        .file_name()
        .ok_or_else(|| AppError::Invalid("待删除路径没有文件名".into()))?;
    let mut dest = dir.join(name);
    if dest.exists() {
        let stamp = chrono::Local::now().format("%H%M%S%.3f");
        dest = dir.join(format!("{}-{}", stamp, name.to_string_lossy()));
    }

    fs::rename(src, &dest).or_else(|_| {
        // 跨卷：退化为复制 + 删除
        copy_recursive(src, &dest)?;
        remove_recursive(src)
    })?;
    Ok(dest)
}

fn copy_recursive(src: &Path, dest: &Path) -> Result<()> {
    if src.is_dir() {
        ensure_dir(dest)?;
        for entry in fs::read_dir(src).map_err(|e| AppError::io("读取目录失败", e))? {
            let entry = entry.map_err(|e| AppError::io("读取目录项失败", e))?;
            copy_recursive(&entry.path(), &dest.join(entry.file_name()))?;
        }
    } else {
        fs::copy(src, dest).map_err(|e| AppError::io("复制失败", e))?;
    }
    Ok(())
}

fn remove_recursive(path: &Path) -> Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| AppError::io("删除目录失败", e))
    } else {
        fs::remove_file(path).map_err(|e| AppError::io("删除文件失败", e))
    }
}

/// 清理回收站里超过 `days` 天的东西。返回清理数量。
pub fn purge_trash(trash_root: &Path, days: i64) -> Result<usize> {
    if !trash_root.is_dir() {
        return Ok(0);
    }
    let cutoff = chrono::Local::now() - chrono::Duration::days(days);
    let mut removed = 0usize;
    for entry in fs::read_dir(trash_root).map_err(|e| AppError::io("读取回收站失败", e))? {
        let entry = entry.map_err(|e| AppError::io("读取回收站项失败", e))?;
        let name = entry.file_name().to_string_lossy().to_string();
        let expired = chrono::NaiveDate::parse_from_str(&name, "%Y-%m-%d")
            .map(|d| d.and_hms_opt(0, 0, 0).map(|t| t < cutoff.naive_local()).unwrap_or(false))
            .unwrap_or(false);
        if expired {
            remove_recursive(&entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vividiary-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn atomic_write_leaves_no_partial_file() {
        let dir = temp_dir("atomic");
        let target = dir.join("a.md");
        atomic_write(&target, b"first").unwrap();
        atomic_write(&target, b"second").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "second");
        let stray: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(stray.is_empty(), "不应残留 .tmp 文件");
    }

    #[test]
    fn trash_moves_and_never_overwrites() {
        let dir = temp_dir("trash");
        let trash = dir.join("_trash");
        let a = dir.join("x.md");
        fs::write(&a, b"1").unwrap();
        let dest = move_to_trash(&trash, &a).unwrap();
        assert!(dest.exists() && !a.exists());

        let b = dir.join("x.md");
        fs::write(&b, b"2").unwrap();
        let dest2 = move_to_trash(&trash, &b).unwrap();
        assert_ne!(dest, dest2, "同名文件必须换名，不能覆盖");
    }

    #[test]
    fn placeholder_and_conflict_detection() {
        assert!(is_icloud_placeholder(Path::new("/x/.a.md.icloud")));
        assert!(!is_icloud_placeholder(Path::new("/x/a.md")));
        assert!(is_conflict_copy(Path::new(
            "/x/a (conflicted copy 2026-12-10).md"
        )));
    }
}
