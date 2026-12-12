//! 版本快照：完整快照（不做增量链）+ sha256 内容寻址去重 + zstd 压缩 + GFS 保留策略。
//!
//! 增量链一处损坏则整条历史报废，日记不值得冒这个险；体积问题交给去重和压缩解决。
//!
//! **内容存在文件里**：`~/.viviDiary/versions/<sha>.zst`，和 settings.json 放在一起，
//! 用户看得见、能一起备份。SQLite 只留元数据（哪一篇、什么时候、是否永久保留），
//! 所以在索引库重建/删除时历史不会跟着消失。

use crate::error::{AppError, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashSet;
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

/// 本地版本内容目录。用户可见、可备份，且绝不在 iCloud 目录里。
pub fn blob_dir(config: &Path) -> PathBuf {
    config.join("versions")
}

fn blob_path(dir: &Path, sha: &str) -> PathBuf {
    dir.join(format!("{sha}.zst"))
}

/// 内容寻址：同一份内容只会有一个文件，因此在两篇日记之间也是共享的。
fn write_blob(dir: &Path, sha: &str, packed: &[u8]) -> Result<()> {
    let path = blob_path(dir, sha);
    if path.exists() {
        return Ok(());
    }
    crate::fs::ensure_dir(dir)?;
    crate::fs::atomic_write(&path, packed)
}

fn read_blob(dir: &Path, sha: &str) -> Result<Vec<u8>> {
    std::fs::read(blob_path(dir, sha)).map_err(|e| AppError::io("读取版本内容失败", e))
}

/// 生成一次快照。内容与上一版相同则跳过（返回 `None`）。
pub fn snapshot(
    conn: &Connection,
    dir: &Path,
    entry_id: &str,
    text: &str,
) -> Result<Option<VersionMeta>> {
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
    write_blob(dir, &sha, &packed)?;

    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO versions (entry_id, sha, created, bytes) VALUES (?1, ?2, ?3, ?4)",
        params![entry_id, sha, created, text.len() as i64],
    )?;
    let id = tx.last_insert_rowid();
    tx.commit()?;

    prune(conn, dir, entry_id)?;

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
pub fn read(conn: &Connection, dir: &Path, version_id: i64) -> Result<(String, String)> {
    let (entry_id, sha): (String, String) = conn
        .query_row(
            "SELECT entry_id, sha FROM versions WHERE id = ?1",
            params![version_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("版本 {version_id}")))?;
    let data = read_blob(dir, &sha)?;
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
pub fn prune(conn: &Connection, dir: &Path, entry_id: &str) -> Result<usize> {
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
    drop_orphan_blobs(conn, dir)?;
    Ok(removed)
}

/// 版本行删掉之后，没有人再引用的内容文件也一起清掉。
fn drop_orphan_blobs(conn: &Connection, dir: &Path) -> Result<()> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Ok(()); // 还没有任何版本目录，属于正常
    };
    for item in rd.flatten() {
        let path = item.path();
        if path.extension().and_then(|e| e.to_str()) != Some("zst") {
            continue;
        }
        let Some(sha) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let used: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM versions WHERE sha = ?1 LIMIT 1",
                params![sha],
                |r| r.get(0),
            )
            .optional()?;
        if used.is_none() {
            let _ = std::fs::remove_file(&path);
        }
    }
    Ok(())
}

/// 一次性的老数据迁移：0.1.12 及更早把版本内容压在 SQLite 的 `version_blobs` 里，
/// 这里把它们搬成文件再清表。重复执行是安全的（文件已存在就跳过）。
pub fn migrate_blobs(conn: &Connection, dir: &Path) -> Result<usize> {
    let old: Vec<(String, Vec<u8>)> = {
        let mut stmt = conn.prepare("SELECT sha, data FROM version_blobs")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    if old.is_empty() {
        return Ok(0);
    }
    for (sha, data) in &old {
        write_blob(dir, sha, data)?;
    }
    conn.execute("DELETE FROM version_blobs", [])?;
    Ok(old.len())
}

pub use crate::archive::archive_week;

#[cfg(test)]
#[path = "versions_tests.rs"]
mod tests;
