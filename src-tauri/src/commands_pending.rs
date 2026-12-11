//! 未下载文件命令：扫描、批量下载、菜单项开关、`以后不提醒` 开关。
//!
//! 界面只在启动和心跳时问「还有多少没下载」，真正的判断逻辑全在 `pending.rs`。

use crate::error::{AppError, Result};
use crate::pending::{self, PendingScan};
use crate::settings::Settings;
use crate::state::AppState;
use crate::MenuHandles;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct DownloadReport {
    /// 已发出的下载请求数（不代表已经落地）
    pub requested: usize,
    /// 连请求都发不出去的（路径不存在 / 无权限）
    pub failed: usize,
}

/// 扫一遍同步目录里还没下载的文件。启动时和心跳时都会调。
#[tauri::command]
pub async fn scan_pending(state: State<'_, AppState>) -> Result<PendingScan> {
    let root = state.root()?;
    pending::scan(&root)
}

/// 全量下载：对每个占位桩发一次下载请求。iCloud 自己排队，这里只负责催。
#[tauri::command]
pub async fn download_all_pending(state: State<'_, AppState>) -> Result<DownloadReport> {
    let root = state.root()?;
    let scan = pending::scan(&root)?;
    if scan.files.is_empty() {
        return Ok(DownloadReport {
            requested: 0,
            failed: 0,
        });
    }
    let files = scan.files;
    let (requested, failed) = tauri::async_runtime::spawn_blocking(move || pending::download(&files))
        .await
        .map_err(|e| AppError::Invalid(format!("下载任务异常结束：{e}")))?;
    Ok(DownloadReport { requested, failed })
}

/// 菜单项【日记全量下载】：有未下载文件才亮。灰掉时点不动，也就不该问用户。
#[tauri::command]
pub async fn set_download_menu_enabled(menu: State<'_, MenuHandles>, enabled: bool) -> Result<()> {
    menu.download
        .set_enabled(enabled)
        .map_err(|e| AppError::Invalid(format!("菜单状态更新失败：{e}")))
}

/// 弹窗里的「以后不提醒」。
#[tauri::command]
pub async fn set_never_remind_download(
    state: State<'_, AppState>,
    value: bool,
) -> Result<Settings> {
    let mut next = state.read_settings();
    next.never_remind_download = value;
    state.write_settings(next)
}
