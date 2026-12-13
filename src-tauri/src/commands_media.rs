//! 附件命令：本地文件、剪贴板、排序、删除。附件永远不进正文，只改 front-matter。

use crate::attachment;
use crate::entry::{self, Attachment, Entry};
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::state::AppState;
use base64::Engine;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Debug, Serialize)]
pub struct AttachResult {
    pub attachments: Vec<Attachment>,
    pub added: usize,
    pub notes: Vec<String>,
}

fn persist(state: &AppState, root: &Path, entry: &Entry) -> Result<()> {
    let path = entry::entry_path(root, &entry.id)?;
    fsutil::atomic_write(&path, entry::render(entry)?.as_bytes())?;
    let meta = std::fs::metadata(&path).map_err(|e| AppError::io("读取元信息失败", e))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    state.with_index(|index| {
        index.upsert_entry(entry, &path.to_string_lossy(), mtime, meta.len())
    })
}

fn load(root: &Path, id: &str) -> Result<Entry> {
    let path = entry::entry_path(root, id)?;
    if !path.exists() {
        return Err(AppError::NotFound(id.to_string()));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| AppError::io("读取日记失败", e))?;
    entry::parse(&text)
}

/// 把一批本地文件挂到某篇日记上。界面上的「添加附件」与导入共用这一条。
pub(crate) async fn attach_to(
    state: &AppState,
    id: &str,
    paths: Vec<String>,
) -> Result<AttachResult> {
    let root = state.root()?;
    let mut current = load(&root, id)?;
    let dir = entry::assets_dir(&root, id)?;
    let mut notes = Vec::new();
    let mut added = 0usize;

    for raw in paths {
        let src = PathBuf::from(&raw);
        if !src.is_file() {
            notes.push(format!("跳过不存在的文件：{raw}"));
            continue;
        }
        match attachment::ingest_path(&dir, &current.attachments, &src) {
            Ok((att, mut n)) => {
                // 同一内容重复添加时后端会复用原文件，这里别再往 front-matter 里塞一行
                if current.attachments.iter().any(|a| a.file == att.file) {
                    notes.push(format!("{} 已在附件栏里，未重复添加", src.display()));
                    notes.append(&mut n);
                    continue;
                }
                current.attachments.push(att);
                added += 1;
                notes.append(&mut n);
            }
            Err(e) => notes.push(format!("{}：{e}", src.display())),
        }
    }

    current.updated = entry::now_iso();
    persist(state, &root, &current)?;
    Ok(AttachResult {
        attachments: current.attachments,
        added,
        notes,
    })
}

#[tauri::command]
pub async fn attach_paths(
    state: State<'_, AppState>,
    id: String,
    paths: Vec<String>,
) -> Result<AttachResult> {
    attach_to(state.inner(), &id, paths).await
}

/// 剪贴板截图：webview 拿到 Blob 后转 base64 传来，这里解码走同一条压缩管线。
#[tauri::command]
pub async fn attach_clipboard(
    state: State<'_, AppState>,
    id: String,
    data_base64: String,
) -> Result<AttachResult> {
    let root = state.root()?;
    let mut current = load(&root, &id)?;
    let dir = entry::assets_dir(&root, &id)?;

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_base64.as_bytes())
        .map_err(|e| AppError::Invalid(format!("剪贴板数据解码失败：{e}")))?;
    let (att, notes) = attachment::ingest_image(&dir, &current.attachments, &bytes)?;
    current.attachments.push(att);
    current.updated = entry::now_iso();
    persist(&state, &root, &current)?;
    Ok(AttachResult {
        attachments: current.attachments,
        added: 1,
        notes,
    })
}

#[tauri::command]
pub async fn pick_and_attach(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<AttachResult>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle
            .dialog()
            .file()
            .add_filter("图片与视频", &["png", "jpg", "jpeg", "webp", "gif", "mp4", "mov"])
            .blocking_pick_files()
    })
    .await
    .map_err(|e| AppError::Invalid(format!("文件选择器异常：{e}")))?;

    let Some(files) = picked else { return Ok(None) };
    let mut paths = Vec::new();
    for f in files {
        let p = f
            .into_path()
            .map_err(|e| AppError::Invalid(format!("文件路径无效：{e}")))?;
        paths.push(p.to_string_lossy().to_string());
    }
    if paths.is_empty() {
        return Ok(None);
    }
    Ok(Some(attach_paths(state, id, paths).await?))
}

#[tauri::command]
pub async fn delete_attachment(
    state: State<'_, AppState>,
    id: String,
    file: String,
) -> Result<AttachResult> {
    let root = state.root()?;
    let mut current = load(&root, &id)?;
    let dir = entry::assets_dir(&root, &id)?;
    let trash = root.join("_trash");

    attachment::remove_file(&trash, &dir, &file)?;
    current.attachments.retain(|a| a.file != file);
    current.updated = entry::now_iso();
    persist(&state, &root, &current)?;

    Ok(AttachResult {
        attachments: current.attachments,
        added: 0,
        notes: vec!["附件已移入回收站，30 天内可恢复".into()],
    })
}

#[tauri::command]
pub async fn reorder_attachments(
    state: State<'_, AppState>,
    id: String,
    order: Vec<String>,
) -> Result<AttachResult> {
    let root = state.root()?;
    let mut current = load(&root, &id)?;

    let mut next = Vec::with_capacity(current.attachments.len());
    for name in &order {
        if let Some(a) = current.attachments.iter().find(|a| &a.file == name) {
            next.push(a.clone());
        }
    }
    // order 里漏掉的附件追加在末尾，不允许被排序动作意外吞掉
    for a in &current.attachments {
        if !next.iter().any(|n| n.file == a.file) {
            next.push(a.clone());
        }
    }

    current.attachments = next;
    current.updated = entry::now_iso();
    persist(&state, &root, &current)?;
    Ok(AttachResult {
        attachments: current.attachments,
        added: 0,
        notes: Vec::new(),
    })
}
