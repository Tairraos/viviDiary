//! 云端历史命令：列出、预览、恢复。真正的读写在 `history.rs`。

use crate::entry::{self};
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::history::{self, CloudVersion};
use crate::state::AppState;
use crate::versions;
use tauri::State;

fn stat_of(path: &std::path::Path) -> Result<(i64, u64)> {
    let meta = std::fs::metadata(path).map_err(|e| AppError::io("读取元信息失败", e))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Ok((mtime, meta.len()))
}

/// 每篇日记在云端的周版本（最新在前）
#[tauri::command]
pub async fn list_cloud_versions(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<CloudVersion>> {
    let root = state.root()?;
    history::list(&root, &id)
}

#[tauri::command]
pub async fn read_cloud_version(
    state: State<'_, AppState>,
    id: String,
    week: String,
) -> Result<String> {
    let root = state.root()?;
    history::read(&root, &id, &week)
}

/// 回退到某个云端周版本。回退前先给当前内容拍本地快照——回退本身也要可撤销。
#[tauri::command]
pub async fn restore_cloud_version(
    state: State<'_, AppState>,
    id: String,
    week: String,
) -> Result<crate::entry::Entry> {
    let root = state.root()?;
    let text = history::read(&root, &id, &week)?;

    if let Ok(current) = std::fs::read_to_string(entry::entry_path(&root, &id)?) {
        let blobs = versions::blob_dir(&state.config);
        state.with_index(|index| versions::snapshot(index.conn(), &blobs, &id, &current))?;
    }

    let mut restored = entry::parse(&text)?;
    restored.updated = entry::now_iso();
    let path = entry::entry_path(&root, &id)?;
    fsutil::atomic_write(&path, entry::render(&restored)?.as_bytes())?;

    let (mtime, size) = stat_of(&path)?;
    state.with_index(|index| index.upsert_entry(&restored, &path.to_string_lossy(), mtime, size))?;
    Ok(restored)
}
