//! 日记命令：列表、读取、新建、保存、删除、搜索。
//!
//! 列表走「先 stat 再按需解析」：索引里有同 mtime+size 的记录就直接复用，
//! 只有变过的文件才真正读盘，1 万篇时启动不会卡住。

use crate::entry::{self, Entry, EntryMeta};
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::State;
use walkdir::WalkDir;

#[derive(Debug, Serialize)]
pub struct EntryList {
    pub entries: Vec<EntryMeta>,
    pub conflicts: Vec<String>,
    pub skipped: usize,
}

#[derive(Debug, Serialize)]
pub struct LoadedEntry {
    pub entry: Entry,
    pub assets_dir: String,
    pub assets_exist: bool,
}

#[derive(Debug, Deserialize)]
pub struct SaveInput {
    pub id: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub allow_shrink: bool,
}

#[derive(Debug, Serialize)]
pub struct SaveOutcome {
    pub entry: Entry,
    pub versions: usize,
}

fn stat_of(path: &Path) -> Result<(i64, u64)> {
    let meta = std::fs::metadata(path).map_err(|e| AppError::io("读取文件元信息失败", e))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Ok((mtime, meta.len()))
}

fn read_entry(path: &Path) -> Result<Entry> {
    let text = std::fs::read_to_string(path).map_err(|e| AppError::io("读取日记失败", e))?;
    entry::parse(&text)
}

fn meta_from(path: &Path) -> Result<(EntryMeta, String)> {
    let entry = read_entry(path)?;
    let (mtime, size) = stat_of(path)?;
    let meta = EntryMeta {
        id: entry.id,
        date: entry.date,
        title: entry.title,
        updated: entry.updated,
        attachment_count: entry.attachments.len(),
        path: path.to_string_lossy().to_string(),
        mtime,
        size,
    };
    Ok((meta, entry.body))
}

fn scan(root: &Path) -> (Vec<PathBuf>, Vec<String>, usize) {
    let mut files = Vec::new();
    let mut conflicts = Vec::new();
    let mut skipped = 0usize;
    let dir = entry::entries_dir(root);
    if !dir.is_dir() {
        return (files, conflicts, skipped);
    }
    for dir_entry in WalkDir::new(&dir)
        .min_depth(1)
        .max_depth(2)
        .into_iter()
        .filter_map(|r| r.ok())
    {
        if !dir_entry.file_type().is_file() {
            continue;
        }
        let path = dir_entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        if fsutil::is_conflict_copy(path) {
            conflicts.push(path.to_string_lossy().to_string());
            continue;
        }
        if fsutil::is_icloud_placeholder(path) {
            skipped += 1;
            continue;
        }
        files.push(path.to_path_buf());
    }
    (files, conflicts, skipped)
}

fn id_of(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .filter(|s| entry::parse_id(s).is_ok())
}

#[tauri::command]
pub async fn list_entries(state: State<'_, AppState>) -> Result<EntryList> {
    let root = state.root()?;
    let (files, conflicts, skipped) = scan(&root);

    let mut entries = Vec::with_capacity(files.len());
    let mut seen = Vec::with_capacity(files.len());

    state.with_index(|index| {
        for path in &files {
            let Some(id) = id_of(path) else { continue };
            let (mtime, size) = stat_of(path)?;
            seen.push(id.clone());

            if !index.changed(&id, mtime, size)? {
                if let Some(meta) = index.meta(&id)? {
                    entries.push(meta);
                    continue;
                }
            }
            match meta_from(path) {
                Ok((meta, body)) => {
                    index.upsert(&meta, &body)?;
                    entries.push(meta);
                }
                // 单个坏文件不该拖垮整个列表
                Err(_) => continue,
            }
        }

        // 文件被外部删掉时，索引里不能留幽灵条目
        for id in index.all_ids()? {
            if !seen.contains(&id) {
                index.remove(&id)?;
            }
        }
        Ok(())
    })?;

    entries.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
    Ok(EntryList {
        entries,
        conflicts,
        skipped,
    })
}

#[tauri::command]
pub async fn load_entry(state: State<'_, AppState>, id: String) -> Result<LoadedEntry> {
    let root = state.root()?;
    let path = entry::entry_path(&root, &id)?;
    if !path.exists() {
        return Err(AppError::NotFound(id));
    }
    let entry = read_entry(&path)?;
    let assets = entry::assets_dir(&root, &id)?;
    Ok(LoadedEntry {
        entry,
        assets_dir: assets.to_string_lossy().to_string(),
        assets_exist: assets.is_dir(),
    })
}

#[tauri::command]
pub async fn create_entry(state: State<'_, AppState>, date: String) -> Result<Entry> {
    let root = state.root()?;
    let dir = entry::entries_dir(&root).join(entry::year_of(&date));
    fsutil::ensure_dir(&dir)?;

    let mut seq = 1u32;
    if dir.is_dir() {
        for e in std::fs::read_dir(&dir).map_err(|e| AppError::io("读取目录失败", e))? {
            let name = e.map_err(|e| AppError::io("读取目录项失败", e))?.file_name();
            let name = name.to_string_lossy().to_string();
            if let Some(stem) = name.strip_suffix(".md") {
                if let Ok((d, n)) = entry::parse_id(stem) {
                    if d == date {
                        seq = seq.max(n + 1);
                    }
                }
            }
        }
    }

    let id = entry::make_id(&date, seq)?;
    let now = entry::now_iso();
    let entry = Entry {
        id: id.clone(),
        date,
        title: String::new(),
        created: now.clone(),
        updated: now,
        attachments: Vec::new(),
        body: String::new(),
    };
    let path = entry::entry_path(&root, &id)?;
    fsutil::atomic_write(&path, entry::render(&entry)?.as_bytes())?;

    let (mtime, size) = stat_of(&path)?;
    state.with_index(|index| index.upsert_entry(&entry, &path.to_string_lossy(), mtime, size))?;
    Ok(entry)
}

#[tauri::command]
pub async fn save_entry(state: State<'_, AppState>, input: SaveInput) -> Result<SaveOutcome> {
    let root = state.root()?;
    let path = entry::entry_path(&root, &input.id)?;
    let (date, _) = entry::parse_id(&input.id)?;

    if let Some(found) = entry::find_media_in_body(&input.body) {
        return Err(AppError::MediaInBody(found));
    }

    let old = read_entry(&path).ok();
    let old_len = old.as_ref().map(|e| e.body.chars().count()).unwrap_or(0);
    let new_len = input.body.chars().count();
    if !input.allow_shrink && old_len >= 40 && new_len * 10 < old_len * 7 {
        return Err(AppError::ShrinkBlocked {
            removed: old_len.saturating_sub(new_len),
            total: old_len,
        });
    }

    let now = entry::now_iso();
    let entry = Entry {
        id: input.id.clone(),
        date,
        title: input.title,
        created: old.as_ref().map(|e| e.created.clone()).unwrap_or_else(|| now.clone()),
        updated: now,
        attachments: old.map(|e| e.attachments).unwrap_or_default(),
        body: input.body,
    };

    fsutil::atomic_write(&path, entry::render(&entry)?.as_bytes())?;
    let (mtime, size) = stat_of(&path)?;
    state.with_index(|index| index.upsert_entry(&entry, &path.to_string_lossy(), mtime, size))?;
    let versions = state.with_index(|index| crate::versions::count(index.conn(), &entry.id))?;

    Ok(SaveOutcome { entry, versions })
}

#[tauri::command]
pub async fn delete_entry(state: State<'_, AppState>, id: String) -> Result<()> {
    let root = state.root()?;
    let path = entry::entry_path(&root, &id)?;
    let assets = entry::assets_dir(&root, &id)?;
    let trash = root.join("_trash");

    if path.exists() {
        fsutil::move_to_trash(&trash, &path)?;
    }
    if assets.is_dir() {
        fsutil::move_to_trash(&trash, &assets)?;
    }
    state.with_index(|index| index.remove(&id))?;
    Ok(())
}

#[tauri::command]
pub async fn search_entries(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<crate::index::SearchHit>> {
    state.with_index(|index| index.search(&query, limit.unwrap_or(200)))
}
