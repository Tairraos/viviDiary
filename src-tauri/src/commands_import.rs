//! 空间管理：导入日记、看占用。
//!
//! 导入本身在 `import.rs`，这里只负责「选文件夹」与「统计」，都返回给同一个对话框。
//! 选目录走系统和设置面板同一个原生选择器，不新开前端依赖。

use crate::error::{AppError, Result};
use crate::import_run::{self, ImportReport};
use crate::state::AppState;
use crate::versions;
use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use walkdir::WalkDir;

#[derive(Debug, Default, Serialize)]
pub struct SpaceReport {
    /// 日记篇数
    pub entries: usize,
    /// 附件个数与总体积
    pub attachments: usize,
    pub attachment_bytes: u64,
    /// 本地版本（`~/.viviDiary/versions`）
    pub version_count: usize,
    pub version_bytes: u64,
    /// 回收站
    pub trash_bytes: u64,
    /// 索引库
    pub index_bytes: u64,
}

/// 某个目录下所有文件的总字节数（不存在就当 0）
fn dir_bytes(dir: &Path) -> u64 {
    if !dir.is_dir() {
        return 0;
    }
    WalkDir::new(dir)
        .into_iter()
        .filter_map(|r| r.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn file_bytes(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

#[tauri::command]
pub async fn space_report(state: State<'_, AppState>) -> Result<SpaceReport> {
    let root = state.root()?;
    let entries_dir = crate::entry::entries_dir(&root);

    let mut report = SpaceReport::default();
    if entries_dir.is_dir() {
        for item in WalkDir::new(&entries_dir)
            .max_depth(3)
            .into_iter()
            .filter_map(|r| r.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = item.path();
            if path.extension().and_then(|e| e.to_str()) == Some("md") {
                report.entries += 1;
            } else {
                report.attachments += 1;
                report.attachment_bytes += item.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }

    let blobs = versions::blob_dir(&state.config);
    if blobs.is_dir() {
        for item in WalkDir::new(&blobs)
            .into_iter()
            .filter_map(|r| r.ok())
            .filter(|e| e.file_type().is_file())
        {
            report.version_count += 1;
            report.version_bytes += item.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }

    report.trash_bytes = dir_bytes(&root.join("_trash"));
    report.index_bytes = file_bytes(&state.support.join("index.db"));
    Ok(report)
}

/// 选一个要导入的文件夹（只读，不改动原目录）
#[tauri::command]
pub async fn pick_import_folder(app: AppHandle) -> Result<Option<String>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle.dialog().file().blocking_pick_folder()
    })
    .await
    .map_err(|e| AppError::Invalid(format!("目录选择器异常：{e}")))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Invalid(format!("目录路径无效：{e}")))?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// `auto_title`：弹层里那个勾选框。勾上时，文件名只有日期（没标题）的会被留下来，
/// 逐篇调 LLM 起标题；没勾就照旧跳过并计数。
#[tauri::command]
pub async fn import_folder(
    state: State<'_, AppState>,
    path: String,
    auto_title: bool,
) -> Result<ImportReport> {
    import_run::apply(&state, Path::new(&path), auto_title).await
}
