//! AI 相关命令：目前只有「给这篇起个标题」。
//!
//! 单独一个文件是为了让 `commands_settings` 只关心配置，不关心网络。

use crate::error::Result;
use crate::llm;
use crate::state::AppState;
use tauri::State;

/// 用当前正文换一个标题。正文由前端给（可能还没落盘，用户刚打的字也该算数）。
#[tauri::command]
pub async fn suggest_title(state: State<'_, AppState>, body: String) -> Result<String> {
    let settings = state.read_settings();
    llm::suggest_title(&settings, &body).await
}
