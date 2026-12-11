//! viviDiary 后端入口。依赖方向固定：命令层 → 数据层（fs / entry / image / attachment / index / versions）。

pub mod attachment;
pub mod commands_entry;
pub mod commands_maint;
pub mod commands_media;
pub mod commands_settings;
pub mod entry;
pub mod error;
pub mod fs;
pub mod image;
pub mod index;
pub mod settings;
pub mod state;
pub mod versions;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_state = state::AppState::new(app.handle())?;
            app.manage(app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands_settings::get_settings,
            commands_settings::save_settings,
            commands_settings::pick_root_folder,
            commands_settings::list_fonts,
            commands_settings::import_font_file,
            commands_entry::list_entries,
            commands_entry::load_entry,
            commands_entry::create_entry,
            commands_entry::save_entry,
            commands_entry::delete_entry,
            commands_entry::search_entries,
            commands_media::attach_paths,
            commands_media::attach_clipboard,
            commands_media::pick_and_attach,
            commands_media::delete_attachment,
            commands_media::reorder_attachments,
            commands_maint::snapshot_entry,
            commands_maint::list_versions,
            commands_maint::read_version,
            commands_maint::restore_version,
            commands_maint::pin_version,
            commands_maint::entry_stats,
            commands_maint::archive_now,
            commands_maint::rebuild_index,
            commands_maint::purge_trash,
            commands_maint::reveal_assets,
            commands_maint::entry_mtime,
        ])
        .run(tauri::generate_context!())
        .expect("viviDiary 启动失败");
}
