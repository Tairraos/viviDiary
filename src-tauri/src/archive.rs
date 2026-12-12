//! 每周归档：把索引库（含版本元数据）`VACUUM INTO` 成一致性副本，zip 进 `<日记目录>/_backup/`。
//!
//! 这是「本地版本丢了也能重建」的最后一道：版本内容在 `~/.viviDiary/versions`，
//! 元数据在这里的 db 里，两者一起备份才算完整。

use crate::error::{AppError, Result};
use rusqlite::Connection;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 每周归档：`VACUUM INTO` 一致性副本 → zip → `_backup/`。返回新建归档路径。
pub fn archive_week(conn: &Connection, root: &Path) -> Result<Option<PathBuf>> {
    let now = chrono::Local::now();
    let wk = chrono::Datelike::iso_week(&now);
    let label = format!("versions-{}-W{:02}", wk.year(), wk.week());
    let backup = root.join("_backup");
    crate::fs::ensure_dir(&backup)?;
    let dest = backup.join(format!("{label}.zip"));
    if dest.exists() {
        return Ok(None);
    }

    let tmp = std::env::temp_dir().join(format!("vividiary-{}-{}.db", label, std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let sql = format!("VACUUM INTO '{}'", tmp.to_string_lossy().replace('\'', "''"));
    conn.execute_batch(&sql)
        .map_err(|e| AppError::Db(format!("导出索引快照失败：{e}")))?;
    let bytes = std::fs::read(&tmp).map_err(|e| AppError::io("读取快照失败", e))?;
    let _ = std::fs::remove_file(&tmp);

    let mut zbuf = std::io::Cursor::new(Vec::<u8>::new());
    {
        let mut zw = zip::ZipWriter::new(&mut zbuf);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zw.start_file(format!("{label}.db"), opts)
            .map_err(|e| AppError::Invalid(format!("打包失败：{e}")))?;
        zw.write_all(&bytes)
            .map_err(|e| AppError::Invalid(format!("写入压缩包失败：{e}")))?;
        zw.finish()
            .map_err(|e| AppError::Invalid(format!("封包失败：{e}")))?;
    }

    crate::fs::atomic_write(&dest, zbuf.get_ref())?;
    retain_archives(&backup)?;
    Ok(Some(dest))
}

/// 保留最近 8 周 + 每月 1 份，更早的删掉。
fn retain_archives(backup: &Path) -> Result<()> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(backup)
        .map_err(|e| AppError::io("读取归档目录失败", e))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().map(|e| e == "zip").unwrap_or(false)
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("versions-"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files.reverse();

    let mut seen_month: HashSet<String> = HashSet::new();
    for (i, path) in files.iter().enumerate() {
        // versions-YYYY-Www.zip → 用 ISO 周还原出周一的日期，按年月分组
        let key = month_key_of(path);
        if i < 8 {
            if let Some(k) = key {
                seen_month.insert(k);
            }
            continue;
        }
        match key {
            Some(k) if !seen_month.contains(&k) => {
                seen_month.insert(k);
            }
            _ => {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    Ok(())
}

/// `versions-2026-W50.zip` → `2026-12`（该周周一的年月）。
fn month_key_of(path: &Path) -> Option<String> {
    use chrono::Datelike;
    let name = path.file_name()?.to_str()?;
    let stem = name.strip_prefix("versions-")?.strip_suffix(".zip")?;
    let (year, week) = stem.split_once("-W")?;
    let year: i32 = year.parse().ok()?;
    let week: u32 = week.parse().ok()?;
    let monday = chrono::NaiveDate::from_isoywd_opt(year, week, chrono::Weekday::Mon)?;
    Some(format!("{}-{:02}", monday.year(), monday.month()))
}
