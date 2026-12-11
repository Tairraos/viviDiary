//! SQLite 索引：FTS5 + trigram（中文可检索）。索引库只放 Application Support，绝不进同步目录。

use crate::entry::{Entry, EntryMeta};
use crate::error::{AppError, Result};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::Path;

/// 片段的命中标记，前端按 `\u{1}` / `\u{2}` 切分，不拼 HTML，天然免注入。
pub const MARK_OPEN: char = '\u{1}';
pub const MARK_CLOSE: char = '\u{2}';

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub date: String,
    pub title: String,
    pub title_hit: bool,
    pub snippet: Option<String>,
}

pub struct Index {
    conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS entries (
  id      TEXT PRIMARY KEY,
  path    TEXT NOT NULL,
  date    TEXT NOT NULL,
  title   TEXT NOT NULL,
  updated TEXT NOT NULL,
  mtime   INTEGER NOT NULL,
  size    INTEGER NOT NULL,
  files   INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date);
CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(
  id UNINDEXED, title, body, tokenize='trigram'
);
CREATE TABLE IF NOT EXISTS version_blobs (
  sha     TEXT PRIMARY KEY,
  data    BLOB NOT NULL,
  created TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS versions (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  entry_id TEXT NOT NULL,
  sha      TEXT NOT NULL,
  created  TEXT NOT NULL,
  bytes    INTEGER NOT NULL,
  pinned   INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_versions_entry ON versions(entry_id, created DESC);
";

impl Index {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| AppError::io("创建索引目录失败", e))?;
        }
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    pub fn open_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(SCHEMA)
            .map_err(|e| AppError::Db(format!("建表失败（FTS5/trigram 不可用？）：{e}")))?;
        Ok(Index { conn })
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// 文件 mtime 或 size 变了才需要重建该条索引。
    pub fn changed(&self, id: &str, mtime: i64, size: u64) -> Result<bool> {
        let mut stmt = self
            .conn
            .prepare("SELECT mtime, size FROM entries WHERE id = ?1")?;
        let mut rows = stmt.query(params![id])?;
        match rows.next()? {
            Some(row) => {
                let m: i64 = row.get(0)?;
                let s: i64 = row.get(1)?;
                Ok(m != mtime || s as u64 != size)
            }
            None => Ok(true),
        }
    }

    pub fn upsert(&mut self, meta: &EntryMeta, body: &str) -> Result<()> {
        let plain = plain_text(body);
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO entries (id, path, date, title, updated, mtime, size, files)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET path=excluded.path, date=excluded.date,
               title=excluded.title, updated=excluded.updated, mtime=excluded.mtime,
               size=excluded.size, files=excluded.files",
            params![
                meta.id,
                meta.path,
                meta.date,
                meta.title,
                meta.updated,
                meta.mtime,
                meta.size as i64,
                meta.attachment_count as i64
            ],
        )?;
        tx.execute("DELETE FROM entries_fts WHERE id = ?1", params![meta.id])?;
        tx.execute(
            "INSERT INTO entries_fts (id, title, body) VALUES (?1, ?2, ?3)",
            params![meta.id, meta.title, plain],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_entry(&mut self, entry: &Entry, path: &str, mtime: i64, size: u64) -> Result<()> {
        let meta = EntryMeta {
            id: entry.id.clone(),
            date: entry.date.clone(),
            title: entry.title.clone(),
            updated: entry.updated.clone(),
            attachment_count: entry.attachments.len(),
            path: path.to_string(),
            mtime,
            size,
        };
        self.upsert(&meta, &entry.body)
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM entries WHERE id = ?1", params![id])?;
        tx.execute("DELETE FROM entries_fts WHERE id = ?1", params![id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        self.conn
            .execute_batch("DELETE FROM entries; DELETE FROM entries_fts;")?;
        Ok(())
    }

    /// 从索引里取回元信息，避免启动时为每个文件都读一遍磁盘。
    pub fn meta(&self, id: &str) -> Result<Option<EntryMeta>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, title, updated, files, path, mtime, size FROM entries WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        match rows.next()? {
            Some(r) => Ok(Some(EntryMeta {
                id: r.get(0)?,
                date: r.get(1)?,
                title: r.get(2)?,
                updated: r.get(3)?,
                attachment_count: r.get::<_, i64>(4)? as usize,
                path: r.get(5)?,
                mtime: r.get(6)?,
                size: r.get::<_, i64>(7)? as u64,
            })),
            None => Ok(None),
        }
    }

    pub fn count(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM entries", [], |r| r.get(0))?;
        Ok(n as usize)
    }

    pub fn all_ids(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT id FROM entries")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// 多词查询按 AND 组合：trigram 只能匹配 ≥3 字符的词，短词退回 LIKE 全扫。
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let terms: Vec<&str> = query.split_whitespace().filter(|t| !t.is_empty()).collect();
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let hits = |title: String, id: String, date: String, snippet: Option<String>| SearchHit {
            id,
            date,
            title_hit: terms
                .iter()
                .any(|t| title.to_lowercase().contains(&t.to_lowercase())),
            title,
            snippet,
        };

        if terms.iter().all(|t| t.chars().count() >= 3) {
            let expr = terms
                .iter()
                .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join(" AND ");
            let mut stmt = self.conn.prepare(
                "SELECT entries_fts.id, e.date, entries_fts.title,
                        snippet(entries_fts, 2, char(1), char(2), '…', 12)
                 FROM entries_fts JOIN entries e ON e.id = entries_fts.id
                 WHERE entries_fts MATCH ?1
                 ORDER BY rank LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![expr, limit as i64], |row| {
                    Ok(hits(row.get(2)?, row.get(0)?, row.get(1)?, row.get(3)?))
                })
                .map_err(|e| AppError::Db(format!("检索失败：{e}")))?;
            return rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into);
        }

        let mut sql = String::from(
            "SELECT entries_fts.id, e.date, entries_fts.title, substr(entries_fts.body, 1, 160)
             FROM entries_fts JOIN entries e ON e.id = entries_fts.id WHERE ",
        );
        let mut vid: Vec<rusqlite::types::Value> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        for (i, t) in terms.iter().enumerate() {
            let n = i + 1;
            clauses.push(format!(
                "(entries_fts.title LIKE ?{n} ESCAPE '\\' OR entries_fts.body LIKE ?{n} ESCAPE '\\')"
            ));
            vid.push(rusqlite::types::Value::Text(format!(
                "%{}%",
                t.replace('%', "\\%").replace('_', "\\_")
            )));
        }
        sql.push_str(&clauses.join(" AND "));
        sql.push_str(&format!(" ORDER BY e.date DESC LIMIT ?{}", terms.len() + 1));
        vid.push(rusqlite::types::Value::Integer(limit as i64));

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(vid), |row| {
                let body: String = row.get(3)?;
                Ok(hits(row.get(2)?, row.get(0)?, row.get(1)?, Some(body)))
            })
            .map_err(|e| AppError::Db(format!("检索失败：{e}")))?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
    }
}

/// 索引正文前把 Markdown 标记剥掉，避免 `**` / `[]()` 干扰片段可读性。
pub fn plain_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '#' | '*' | '_' | '`' | '>' | '~' => {}
            '[' => {
                // [text](url) 只留 text
                let mut text = String::new();
                while let Some(&n) = chars.peek() {
                    if n == ']' {
                        let _ = chars.next();
                        break;
                    }
                    text.push(n);
                    let _ = chars.next();
                }
                out.push_str(&text);
                if chars.peek() == Some(&'(') {
                    let _ = chars.next();
                    for n in chars.by_ref() {
                        if n == ')' {
                            break;
                        }
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}
#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
