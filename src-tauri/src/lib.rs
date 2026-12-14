//! viviDiary 后端入口。依赖方向固定：命令层 → 数据层（fs / entry / image / attachment / index / versions / history / pending）。

pub mod archive;
pub mod attachment;
pub mod commands_ai;
pub mod commands_entry;
pub mod commands_entry_date;
pub mod commands_history;
pub mod commands_import;
pub mod commands_lock;
pub mod commands_maint;
pub mod commands_media;
pub mod commands_pending;
pub mod commands_settings;
pub mod entry;
pub mod error;
pub mod fonts;
pub mod fs;
pub mod history;
pub mod import;
pub mod import_run;
pub mod image;
pub mod index;
pub mod llm;
pub mod llm_probe;
pub mod lock;
pub mod pending;
pub mod settings;
pub mod state;
pub mod text;
pub mod versions;

use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{Emitter, Manager, Wry};

/// 需要运行时改状态的菜单项。`MenuItem` 内部是 Arc，克隆便宜，可以长期持有。
pub struct MenuHandles {
    pub download: MenuItem<Wry>,
}

fn build_menu(app: &tauri::AppHandle) -> tauri::Result<MenuHandles> {
    let new_entry = MenuItemBuilder::with_id("new_entry", "新建今天")
        .accelerator("CmdOrCtrl+N")
        .build(app)?;
    let save = MenuItemBuilder::with_id("save", "保存")
        .accelerator("CmdOrCtrl+S")
        .build(app)?;
    let search = MenuItemBuilder::with_id("search", "搜索")
        .accelerator("CmdOrCtrl+F")
        .build(app)?;
    let lock_now = MenuItemBuilder::with_id("lock", "锁定")
        .accelerator("CmdOrCtrl+L")
        .build(app)?;
    let prefs = MenuItemBuilder::with_id("settings", "设置…")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;
    // 不用 PredefinedMenuItem::select_all：它发的是 selectAll: 选择器，WKWebView 不实现，
    // Cmd+A 会被菜单拦下然后什么也不做（全选就此失效）。改成自己发事件给前端处理。
    let select_all = MenuItemBuilder::with_id("select_all", "全选")
        .accelerator("CmdOrCtrl+A")
        .build(app)?;
    // 有未下载文件才亮起来；前端每次扫描后用 set_download_menu_enabled 校正
    let download = MenuItemBuilder::with_id("download_all", "日记全量下载").build(app)?;
    download.set_enabled(false)?;

    let app_menu = SubmenuBuilder::new(app, "viviDiary")
        .item(&PredefinedMenuItem::about(app, Some("关于 viviDiary"), None)?)
        .separator()
        .item(&lock_now)
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some("隐藏 viviDiary"))?)
        .item(&PredefinedMenuItem::hide_others(app, Some("隐藏其他"))?)
        .item(&PredefinedMenuItem::show_all(app, Some("全部显示"))?)
        .separator()
        .item(&PredefinedMenuItem::quit(app, Some("退出 viviDiary"))?)
        .build()?;

    let file_menu = SubmenuBuilder::new(app, "文件")
        .item(&new_entry)
        .item(&save)
        .separator()
        .item(&download)
        .build()?;

    let edit_menu = SubmenuBuilder::new(app, "编辑")
        .item(&PredefinedMenuItem::undo(app, Some("撤销"))?)
        .item(&PredefinedMenuItem::redo(app, Some("重做"))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some("剪切"))?)
        .item(&PredefinedMenuItem::copy(app, Some("拷贝"))?)
        .item(&PredefinedMenuItem::paste(app, Some("粘贴"))?)
        .item(&select_all)
        .build()?;

    let view_menu = SubmenuBuilder::new(app, "视图")
        .item(&search)
        .item(&prefs)
        .build()?;

    let menu = MenuBuilder::new(app)
        .items(&[&app_menu, &file_menu, &edit_menu, &view_menu])
        .build()?;
    app.set_menu(menu)?;

    Ok(MenuHandles { download })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 兜底线程要在任何可能卡住的文件操作之前起来。
            // Tauri 是先建配置文件里的窗口、再跑 setup，所以窗口对象此刻已经有了；
            // 而 setup 里要碰用户的根目录（建骨架、授权 asset 协议），首次运行时
            // macOS 可能弹出「访问桌面/文稿」授权框并**阻塞到用户点掉为止**——
            // 那时若不提前铺好兜底，窗口就永远停在 visible:false，看起来像没启动。
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(3));
                if let Some(win) = handle.get_webview_window("main") {
                    let visible = matches!(win.is_visible(), Ok(true));
                    if visible {
                        eprintln!("[viviDiary] 启动 3 秒检查：窗口已显示");
                    } else {
                        eprintln!("[viviDiary] 启动 3 秒检查：窗口仍隐藏，启用兜底 show()");
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
            });

            let handles = build_menu(app.handle())?;
            app.manage(handles);

            let app_state = state::AppState::new(app.handle())?;
            app.manage(app_state);
            Ok(())
        })
        // 菜单点击只负责把 id 丢给前端，具体做什么由 UI 决定
        .on_menu_event(|app, event| {
            let _ = app.emit("vd:menu", event.id().0.clone());
        })
        .invoke_handler(tauri::generate_handler![
            commands_settings::get_settings,
            commands_settings::save_settings,
            commands_settings::pick_root_folder,
            commands_settings::list_fonts,
            commands_lock::lock_state,
            commands_lock::unlock,
            commands_lock::lock_now,
            commands_ai::suggest_title,
            commands_ai::fetch_models,
            commands_ai::test_llm,
            commands_entry::list_entries,
            commands_entry::load_entry,
            commands_entry::create_entry,
            commands_entry_date::change_entry_date,
            commands_entry::save_entry,
            commands_entry::delete_entry,
            commands_entry::search_entries,
            commands_media::attach_paths,
            commands_media::attach_clipboard,
            commands_media::pick_and_attach,
            commands_media::delete_attachment,
            commands_media::reorder_attachments,
            commands_import::space_report,
            commands_import::pick_import_folder,
            commands_import::import_folder,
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
            commands_history::list_cloud_versions,
            commands_history::read_cloud_version,
            commands_history::restore_cloud_version,
            commands_pending::scan_pending,
            commands_pending::download_all_pending,
            commands_pending::set_download_menu_enabled,
            commands_pending::set_never_remind_download,
        ])
        .run(tauri::generate_context!())
        .expect("viviDiary 启动失败");
}
