//! 维护命令：版本快照、恢复、每周归档、重建索引、清理回收站。

use crate::entry::{self, Entry};
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::state::AppState;
use crate::versions::{self, VersionMeta};
use serde::Serialize;
use tauri::State;
use walkdir::WalkDir;

#[derive(Debug, Serialize)]
pub struct EntryStats {
    pub versions: usize,
    pub chars: usize,
    pub attachment_bytes: u64,
}

fn render_current(state: &AppState, id: &str) -> Result<(String, String)> {
    let root = state.root()?;
    let path = entry::entry_path(&root, id)?;
    if !path.exists() {
        return Err(AppError::NotFound(id.to_string()));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| AppError::io("读取日记失败", e))?;
    Ok((path.to_string_lossy().to_string(), text))
}

/// 会话结束时调用。内容没变则返回 None，不产生垃圾版本。
///
/// 顺带刷新云端周文件：同一周内只保留最后一次内容，所以这里覆盖写是设计好的行为。
/// 周文件写失败不该影响本地快照，因此错误被吞掉（`_history` 只是可读的备份副本）。
#[tauri::command]
pub async fn snapshot_entry(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<VersionMeta>> {
    let (_, text) = render_current(&state, &id)?;
    if let Ok(root) = state.root() {
        let _ = crate::history::write_weekly(&root, &id, &text);
    }
    let blobs = versions::blob_dir(&state.config);
    state.with_index(|index| versions::snapshot(index.conn(), &blobs, &id, &text))
}

#[tauri::command]
pub async fn list_versions(state: State<'_, AppState>, id: String) -> Result<Vec<VersionMeta>> {
    state.with_index(|index| versions::list(index.conn(), &id))
}

#[tauri::command]
pub async fn read_version(state: State<'_, AppState>, version_id: i64) -> Result<String> {
    let blobs = versions::blob_dir(&state.config);
    state.with_index(|index| versions::read(index.conn(), &blobs, version_id).map(|(_, t)| t))
}

/// 恢复前先给当前内容拍一张快照——恢复本身也必须可撤销。
#[tauri::command]
pub async fn restore_version(state: State<'_, AppState>, version_id: i64) -> Result<Entry> {
    let root = state.root()?;
    let blobs = versions::blob_dir(&state.config);
    let (entry_id, text) =
        state.with_index(|index| versions::read(index.conn(), &blobs, version_id))?;
    if let Ok((_, current)) = render_current(&state, &entry_id) {
        state.with_index(|index| versions::snapshot(index.conn(), &blobs, &entry_id, &current))?;
    }

    let mut restored = entry::parse(&text)?;
    restored.updated = entry::now_iso();
    let path = entry::entry_path(&root, &entry_id)?;
    fsutil::atomic_write(&path, entry::render(&restored)?.as_bytes())?;

    let meta = std::fs::metadata(&path).map_err(|e| AppError::io("读取元信息失败", e))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    state.with_index(|index| {
        index.upsert_entry(&restored, &path.to_string_lossy(), mtime, meta.len())
    })?;
    Ok(restored)
}

#[tauri::command]
pub async fn pin_version(
    state: State<'_, AppState>,
    version_id: i64,
    pinned: bool,
) -> Result<()> {
    state.with_index(|index| versions::pin(index.conn(), version_id, pinned))
}

#[tauri::command]
pub async fn entry_stats(state: State<'_, AppState>, id: String) -> Result<EntryStats> {
    let root = state.root()?;
    let (_, text) = render_current(&state, &id)?;
    let parsed = entry::parse(&text)?;
    let assets = entry::assets_dir(&root, &id)?;
    let mut bytes = 0u64;
    if assets.is_dir() {
        for entry in std::fs::read_dir(&assets)
            .map_err(|e| AppError::io("读取附件目录失败", e))?
            .flatten()
        {
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len();
            }
        }
    }
    let versions = state.with_index(|index| versions::count(index.conn(), &id))?;
    Ok(EntryStats {
        versions,
        chars: parsed.body.chars().count(),
        attachment_bytes: bytes,
    })
}

/// 每周归档：一致性快照打进 `_backup/`。同一周只做一次。
#[tauri::command]
pub async fn archive_now(state: State<'_, AppState>) -> Result<Option<String>> {
    let root = state.root()?;
    let out = state.with_index(|index| versions::archive_week(index.conn(), &root))?;
    Ok(out.map(|p| p.to_string_lossy().to_string()))
}

/// 删掉 index.db 后重建：源数据永远在 .md 里，索引坏了不算事故。
#[tauri::command]
pub async fn rebuild_index(state: State<'_, AppState>) -> Result<usize> {
    let root = state.root()?;
    let dir = entry::entries_dir(&root);
    let mut count = 0usize;

    state.with_index(|index| {
        index.clear()?;
        if !dir.is_dir() {
            return Ok(());
        }
        for found in WalkDir::new(&dir)
            .min_depth(1)
            .max_depth(2)
            .into_iter()
            .filter_map(|r| r.ok())
        {
            let path = found.path();
            if !found.file_type().is_file()
                || path.extension().and_then(|e| e.to_str()) != Some("md")
                || fsutil::is_conflict_copy(path)
            {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let Ok(parsed) = entry::parse(&text) else {
                continue;
            };
            let Ok(meta) = std::fs::metadata(path) else {
                continue;
            };
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            index.upsert_entry(&parsed, &path.to_string_lossy(), mtime, meta.len())?;
            count += 1;
        }
        Ok(())
    })?;
    Ok(count)
}

#[tauri::command]
pub async fn purge_trash(state: State<'_, AppState>, days: Option<i64>) -> Result<usize> {
    let root = state.root()?;
    fsutil::purge_trash(&root.join("_trash"), days.unwrap_or(30))
}

/// 打开日记所在目录，交给 Finder 处理（附件拖拽到别处时很常用）。
#[tauri::command]
pub async fn reveal_assets(state: State<'_, AppState>, id: String) -> Result<()> {
    let root = state.root()?;
    let dir = entry::assets_dir(&root, &id)?;
    if !dir.is_dir() {
        fsutil::ensure_dir(&dir)?;
    }
    std::process::Command::new("open")
        .arg(&dir)
        .spawn()
        .map_err(|e| AppError::io("无法打开 Finder", e))?;
    Ok(())
}

/// 轻量心跳：只取 mtime，用于识别 iCloud 拉下来的外部改动。
#[tauri::command]
pub async fn entry_mtime(state: State<'_, AppState>, id: String) -> Result<i64> {
    let root = state.root()?;
    let path = entry::entry_path(&root, &id)?;
    let meta = std::fs::metadata(&path).map_err(|e| AppError::io("读取元信息失败", e))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Ok(mtime)
}
