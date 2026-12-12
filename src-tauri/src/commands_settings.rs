//! 设置相关命令：读写设置、选择日记目录、列可选字体。

use crate::error::{AppError, Result};
use crate::settings::Settings;
use crate::state::{allow_scope, init_root, AppState};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// 下拉框的选项：本机装了哪些中文字体（0.1.13 起不再支持导入字体文件）
#[derive(serde::Serialize)]
pub struct FontCatalog {
    pub system: Vec<String>,
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Settings> {
    Ok(state.read_settings())
}

#[tauri::command]
pub async fn save_settings(state: State<'_, AppState>, next: Settings) -> Result<Settings> {
    let saved = state.write_settings(next)?;
    if let Some(dir) = saved.root_dir.clone() {
        init_root(std::path::Path::new(&dir))?;
    }
    Ok(saved)
}

#[tauri::command]
pub async fn pick_root_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Settings>> {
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

    init_root(&path)?;
    allow_scope(&app, &path);

    let mut s = state.read_settings();
    s.root_dir = Some(path.to_string_lossy().to_string());
    Ok(Some(state.write_settings(s)?))
}

/// 下拉框的选项来源：系统里装了什么就给什么（`fonts::installed_chinese_families`
/// 走 CoreText，含用户自己装的中文字体）。
#[tauri::command]
pub async fn list_fonts(_state: State<'_, AppState>) -> Result<FontCatalog> {
    let installed = crate::fonts::installed_chinese_families();
    let system: Vec<String> = if installed.is_empty() {
        crate::fonts::FALLBACK_FONTS
            .iter()
            .map(|s| s.to_string())
            .collect()
    } else {
        installed.to_vec()
    };
    Ok(FontCatalog { system })
}
