//! 云端历史：每篇日记按 ISO 周在 `<根目录>/_history/<年>/<id>/` 下留一份完整文件。
//!
//! 为什么不放 SQLite：云端那份要让 iCloud 同步，也要能被任何编辑器直接打开。
//! 纯文本文件是最省心的形态，也不会出现「库同步到一半坏掉」的问题。
//!
//! 保留策略：每篇最多 3 个周文件；同一周内只留最后一次（直接覆盖本周文件）。

use crate::error::{AppError, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// 每篇日记在云端最多保留的周版本数（跨度不超过 4 周）
pub const MAX_WEEKLY: usize = 3;

#[derive(Debug, Clone, Serialize)]
pub struct CloudVersion {
    /// `2026-W50`
    pub week: String,
    pub path: String,
    pub size: u64,
}

pub fn history_root(root: &Path) -> PathBuf {
    root.join("_history")
}

pub fn history_dir(root: &Path, id: &str) -> Result<PathBuf> {
    let (date, _) = crate::entry::parse_id(id)?;
    Ok(history_root(root)
        .join(crate::entry::year_of(&date))
        .join(id))
}

pub fn week_label(at: chrono::DateTime<chrono::Local>) -> String {
    let wk = chrono::Datelike::iso_week(&at);
    format!("{}-W{:02}", wk.year(), wk.week())
}

fn parse_week(name: &str) -> Option<(i32, u32)> {
    let stem = name.strip_suffix(".md")?;
    let (year, week) = stem.split_once("-W")?;
    Some((year.parse().ok()?, week.parse().ok()?))
}

/// 写入本周快照。同一周重复调用只是覆盖，不会堆版本。
pub fn write_weekly(root: &Path, id: &str, text: &str) -> Result<CloudVersion> {
    let dir = history_dir(root, id)?;
    crate::fs::ensure_dir(&dir)?;

    let week = week_label(chrono::Local::now());
    let path = dir.join(format!("{week}.md"));
    let bytes = text.as_bytes();

    // 内容没变就别碰文件，避免 weekly 触发无意义的 iCloud 上传
    if path.exists() {
        if let Ok(old) = std::fs::read(&path) {
            if old == bytes {
                return Ok(CloudVersion {
                    week,
                    path: path.to_string_lossy().to_string(),
                    size: bytes.len() as u64,
                });
            }
        }
    }

    crate::fs::atomic_write(&path, bytes)?;
    prune(root, id)?;

    Ok(CloudVersion {
        week,
        path: path.to_string_lossy().to_string(),
        size: bytes.len() as u64,
    })
}

/// 列出云端周版本，最新在前。
pub fn list(root: &Path, id: &str) -> Result<Vec<CloudVersion>> {
    let dir = history_dir(root, id)?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<(i32, u32, CloudVersion)> = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| AppError::io("读取历史目录失败", e))? {
        let entry = entry.map_err(|e| AppError::io("读取历史目录项失败", e))?;
        let name = entry.file_name().to_string_lossy().to_string();
        let Some((year, week)) = parse_week(&name) else {
            continue;
        };
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        out.push((
            year,
            week,
            CloudVersion {
                week: format!("{year}-W{week:02}"),
                path: entry.path().to_string_lossy().to_string(),
                size,
            },
        ));
    }
    out.sort_by_key(|a| std::cmp::Reverse((a.0, a.1)));
    Ok(out.into_iter().map(|(_, _, v)| v).collect())
}

pub fn read(root: &Path, id: &str, week: &str) -> Result<String> {
    if !week.contains("-W") || week.contains('/') || week.contains("..") {
        return Err(AppError::Invalid(format!("周标签不合法：{week}")));
    }
    let path = history_dir(root, id)?.join(format!("{week}.md"));
    if !path.exists() {
        return Err(AppError::NotFound(format!("云端历史 {week}")));
    }
    std::fs::read_to_string(&path).map_err(|e| AppError::io("读取云端历史失败", e))
}

/// 只保留最新 3 个周文件。
pub fn prune(root: &Path, id: &str) -> Result<usize> {
    let all = list(root, id)?;
    let mut removed = 0usize;
    for old in all.into_iter().skip(MAX_WEEKLY) {
        let _ = std::fs::remove_file(&old.path);
        removed += 1;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vividiary-hist-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn weekly_file_is_written_once_per_week_and_overwritten() {
        let root = temp_root("write");
        let id = "2026-12-11-01";
        let first = write_weekly(&root, id, "v1").unwrap();
        assert!(first.week.starts_with("2026-W"));
        let second = write_weekly(&root, id, "v2").unwrap();
        assert_eq!(first.week, second.week, "同一周只应有一个文件");
        assert_eq!(list(&root, id).unwrap().len(), 1);
        assert_eq!(read(&root, id, &second.week).unwrap(), "v2");
    }

    #[test]
    fn keeps_at_most_three_weeks() {
        let root = temp_root("prune");
        let id = "2026-12-11-02";
        let dir = history_dir(&root, id).unwrap();
        crate::fs::ensure_dir(&dir).unwrap();
        for week in ["2026-W40", "2026-W41", "2026-W42", "2026-W43", "2026-W44"] {
            crate::fs::atomic_write(&dir.join(format!("{week}.md")), week.as_bytes()).unwrap();
        }
        let removed = prune(&root, id).unwrap();
        assert_eq!(removed, 2);
        let left = list(&root, id).unwrap();
        assert_eq!(left.len(), MAX_WEEKLY);
        assert_eq!(left[0].week, "2026-W44", "最新在前");
        assert_eq!(left[2].week, "2026-W42");
    }

    #[test]
    fn week_label_and_path_layout() {
        let root = Path::new("/tmp/vd");
        let dir = history_dir(root, "2026-12-11-01").unwrap();
        assert_eq!(dir, Path::new("/tmp/vd/_history/2026/2026-12-11-01"));
        assert!(week_label(chrono::Local::now()).contains("-W"));
    }

    #[test]
    fn bad_week_label_is_rejected() {
        let root = temp_root("bad");
        assert!(read(&root, "2026-12-11-01", "../../etc/passwd").is_err());
    }
}
