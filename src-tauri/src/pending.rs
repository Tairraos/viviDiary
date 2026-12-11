//! 未下载文件：iCloud 会把长期未用的文件换成 `.xxx.icloud` 占位桩。
//! 这里负责「找出来」和「触发下载」，界面只管问用户要不要下载。

use crate::error::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct PendingScan {
    pub pending: usize,
    /// 真实文件路径（去掉前导点与 `.icloud` 后缀），供界面展示
    pub files: Vec<String>,
}

impl PendingScan {
    pub fn empty() -> Self {
        PendingScan {
            pending: 0,
            files: Vec::new(),
        }
    }
}

/// 占位桩 → 真实文件路径：`/d/.a.md.icloud` → `/d/a.md`
pub fn real_path_of(placeholder: &Path) -> Option<PathBuf> {
    let name = placeholder.file_name()?.to_str()?.strip_prefix('.')?;
    let name = name.strip_suffix(".icloud")?;
    Some(placeholder.with_file_name(name))
}

/// 扫描三个会参与同步的目录：正文、云端历史、索引归档。
pub fn scan(root: &Path) -> Result<PendingScan> {
    let mut files = Vec::new();
    for top in ["entries", "_history", "_backup"] {
        let dir = root.join(top);
        if !dir.is_dir() {
            continue;
        }
        for found in WalkDir::new(&dir).into_iter().filter_map(|r| r.ok()) {
            if !found.file_type().is_file() {
                continue;
            }
            let path = found.path();
            if !crate::fs::is_icloud_placeholder(path) {
                continue;
            }
            files.push(
                real_path_of(path)
                    .unwrap_or_else(|| path.to_path_buf())
                    .to_string_lossy()
                    .to_string(),
            );
        }
    }
    Ok(PendingScan {
        pending: files.len(),
        files,
    })
}

/// 触发下载：优先 `brctl download`，没有 brctl 就退化成读一次文件（会触发系统物化）。
///
/// 下载是**异步**的：这里只统计「已发起」数量，是否真的落地由下一次 `scan` 判定。
/// 正因如此，`metadata` 立刻检查可能失败，不能拿它当成功判据。
pub fn download(paths: &[String]) -> (usize, usize) {
    let mut requested = 0usize;
    let mut failed = 0usize;
    for path in paths {
        let brctl_ok = std::process::Command::new("brctl")
            .arg("download")
            .arg(path)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if brctl_ok {
            requested += 1;
            continue;
        }
        match std::fs::File::open(path) {
            Ok(_) => requested += 1,
            Err(_) => failed += 1,
        }
    }
    (requested, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_maps_back_to_real_name() {
        let p = Path::new("/x/entries/2026/.2026-12-10-01.md.icloud");
        assert_eq!(
            real_path_of(p).unwrap(),
            Path::new("/x/entries/2026/2026-12-10-01.md")
        );
        assert!(real_path_of(Path::new("/x/a.md")).is_none());
    }

    #[test]
    fn scan_finds_placeholders_in_all_three_dirs() {
        let root = std::env::temp_dir().join(format!("vividiary-pending-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("entries/2026")).unwrap();
        std::fs::create_dir_all(root.join("_history/2026/2026-12-10-01")).unwrap();
        std::fs::create_dir_all(root.join("_backup")).unwrap();

        std::fs::write(root.join("entries/2026/.2026-12-10-01.md.icloud"), b"").unwrap();
        std::fs::write(
            root.join("_history/2026/2026-12-10-01/.2026-W49.md.icloud"),
            b"",
        )
        .unwrap();
        std::fs::write(root.join("_backup/.versions-2026-W48.zip.icloud"), b"").unwrap();
        std::fs::write(root.join("entries/2026/2026-12-10-02.md"), b"ok").unwrap();

        let scan = scan(&root).unwrap();
        assert_eq!(scan.pending, 3, "三个目录都应扫到");
        assert!(scan.files.iter().any(|f| f.ends_with("2026-W49.md")));
    }
}
