//! 版本快照：完整快照（不做增量链）+ sha256 内容寻址去重 + zstd 压缩 + GFS 保留策略。
//!
//! 增量链一处损坏则整条历史报废，日记不值得冒这个险；体积问题交给去重和压缩解决。

use crate::error::{AppError, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const ZSTD_LEVEL: i32 = 6;
/// 本地最多保留的「周」版本数，与云端 `history::MAX_WEEKLY` 同口径
pub const MAX_LOCAL_WEEKS: usize = 3;

#[derive(Debug, Clone, Serialize)]
pub struct VersionMeta {
    pub id: i64,
    pub entry_id: String,
    pub created: String,
    pub bytes: u64,
    pub sha: String,
    pub pinned: bool,
}

/// 生成一次快照。内容与上一版相同则跳过（返回 `None`）。
pub fn snapshot(conn: &Connection, entry_id: &str, text: &str) -> Result<Option<VersionMeta>> {
    let sha = crate::attachment::sha256_hex(text.as_bytes());

    let last: Option<String> = conn
        .query_row(
            "SELECT sha FROM versions WHERE entry_id = ?1 ORDER BY id DESC LIMIT 1",
            params![entry_id],
            |r| r.get(0),
        )
        .optional()?;
    if last.as_deref() == Some(sha.as_str()) {
        return Ok(None);
    }

    let packed =
        zstd::encode_all(text.as_bytes(), ZSTD_LEVEL).map_err(|e| AppError::Invalid(format!("压缩失败：{e}")))?;
    let created = crate::entry::now_iso();

    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT OR IGNORE INTO version_blobs (sha, data, created) VALUES (?1, ?2, ?3)",
        params![sha, packed, created],
    )?;
    tx.execute(
        "INSERT INTO versions (entry_id, sha, created, bytes) VALUES (?1, ?2, ?3, ?4)",
        params![entry_id, sha, created, text.len() as i64],
    )?;
    let id = tx.last_insert_rowid();
    tx.commit()?;

    prune(conn, entry_id)?;

    Ok(Some(VersionMeta {
        id,
        entry_id: entry_id.to_string(),
        created,
        bytes: text.len() as u64,
        sha,
        pinned: false,
    }))
}

pub fn list(conn: &Connection, entry_id: &str) -> Result<Vec<VersionMeta>> {
    let mut stmt = conn.prepare(
        "SELECT id, entry_id, created, bytes, sha, pinned FROM versions
         WHERE entry_id = ?1 ORDER BY id DESC",
    )?;
    let rows = stmt.query_map(params![entry_id], |r| {
        Ok(VersionMeta {
            id: r.get(0)?,
            entry_id: r.get(1)?,
            created: r.get(2)?,
            bytes: r.get::<_, i64>(3)? as u64,
            sha: r.get(4)?,
            pinned: r.get::<_, i64>(5)? != 0,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn count(conn: &Connection, entry_id: &str) -> Result<usize> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM versions WHERE entry_id = ?1",
        params![entry_id],
        |r| r.get(0),
    )?;
    Ok(n as usize)
}

pub fn pin(conn: &Connection, version_id: i64, pinned: bool) -> Result<()> {
    conn.execute(
        "UPDATE versions SET pinned = ?2 WHERE id = ?1",
        params![version_id, if pinned { 1 } else { 0 }],
    )?;
    Ok(())
}

/// 取回某个版本的完整文本。
pub fn read(conn: &Connection, version_id: i64) -> Result<(String, String)> {
    let (entry_id, sha): (String, String) = conn
        .query_row(
            "SELECT entry_id, sha FROM versions WHERE id = ?1",
            params![version_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("版本 {version_id}")))?;
    let data: Vec<u8> = conn.query_row(
        "SELECT data FROM version_blobs WHERE sha = ?1",
        params![sha],
        |r| r.get(0),
    )?;
    let raw = zstd::decode_all(&data[..])
        .map_err(|e| AppError::Invalid(format!("解压失败：{e}")))?;
    let text = String::from_utf8(raw)
        .map_err(|e| AppError::Invalid(format!("版本内容不是合法 UTF-8：{e}")))?;
    Ok((entry_id, text))
}

/// 保留策略（2026-12-11 按用户口径重定）：
///
/// | 时间 | 粒度 |
/// |---|---|
/// | ≤ 1 小时 | 只留最新（同小时内不堆版本） |
/// | ≤ 1 天 | 每小时 1 个 |
/// | ≤ 7 天 | 每天 1 个 |
/// | 更早 | 每 ISO 周 1 个，最多 3 个周版本（跨度 ≤ 4 周） |
///
/// `pinned`（手动标记永久）的版本不参与清理，优先级高于上面所有规则。
pub fn prune(conn: &Connection, entry_id: &str) -> Result<usize> {
    let all = list(conn, entry_id)?; // 新 → 旧
    let now = chrono::Local::now();
    let mut keep: HashSet<i64> = HashSet::new();
    let mut hours: HashSet<String> = HashSet::new();
    let mut days: HashSet<String> = HashSet::new();
    let mut weeks: Vec<String> = Vec::new();

    for v in &all {
        if v.pinned {
            keep.insert(v.id);
            continue;
        }
        let created = chrono::DateTime::parse_from_rfc3339(&v.created)
            .map(|d| d.with_timezone(&chrono::Local))
            .unwrap_or(now);
        let age = now.signed_duration_since(created);

        if age <= chrono::Duration::days(1) {
            // 小时内只留最新，跨小时每小时一个
            if hours.insert(created.format("%Y-%m-%d %H").to_string()) {
                keep.insert(v.id);
            }
        } else if age <= chrono::Duration::days(7) {
            if days.insert(created.format("%Y-%m-%d").to_string()) {
                keep.insert(v.id);
            }
        } else {
            let wk = chrono::Datelike::iso_week(&created);
            let key = format!("{}-W{:02}", wk.year(), wk.week());
            if weeks.contains(&key) {
                continue;
            }
            if weeks.len() < MAX_LOCAL_WEEKS {
                weeks.push(key);
                keep.insert(v.id);
            }
        }
    }

    let mut removed = 0usize;
    for v in &all {
        if !keep.contains(&v.id) {
            conn.execute("DELETE FROM versions WHERE id = ?1", params![v.id])?;
            removed += 1;
        }
    }
    conn.execute(
        "DELETE FROM version_blobs WHERE sha NOT IN (SELECT sha FROM versions)",
        [],
    )?;
    Ok(removed)
}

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
#[cfg(test)]
#[path = "versions_tests.rs"]
mod tests;
