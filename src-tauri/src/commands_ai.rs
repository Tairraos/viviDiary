//! AI 相关命令：给这篇起个标题、配置期的列模型与连通测试。
//!
//! 单独一个文件是为了让 `commands_settings` 只关心配置，不关心网络。
//! 三个命令都由用户点按钮触发，不做任何后台请求。

use crate::error::Result;
use crate::llm;
use crate::llm_probe::{self, ModelList, ProbeReport};
use crate::state::AppState;
use tauri::State;

/// 用当前正文换一个标题。正文由前端给（可能还没落盘，用户刚打的字也该算数）。
#[tauri::command]
pub async fn suggest_title(state: State<'_, AppState>, body: String) -> Result<String> {
    let settings = state.read_settings();
    llm::suggest_title(&settings, &body).await
}

/// 拉模型列表填下拉框。参数直接取输入框里的值——用户可能刚打完还没落盘。
#[tauri::command]
pub async fn fetch_models(base_url: String, api_key: String) -> Result<ModelList> {
    llm_probe::list_models(&base_url, &api_key).await
}

/// 真发一次对话，验证地址 + 密钥 + 模型三样都对；成功后前端把回来的地址写回输入框。
#[tauri::command]
pub async fn test_llm(base_url: String, api_key: String, model: String) -> Result<ProbeReport> {
    llm_probe::test_chat(&base_url, &api_key, &model).await
}
