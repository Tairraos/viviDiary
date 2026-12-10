//! Tauri 应用入口。
//!
//! 分层约定见仓库根 `ARCHITECTURE.md`：本文件只做组装，不放业务逻辑。
//! 后续命令注册按层拆到独立模块（image / attachment / fs / index / commands）。

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 阶段 C 起在这里注册命令，例如 .invoke_handler(tauri::generate_handler![...])
        .run(tauri::generate_context!())
        .expect("viviDiary 启动失败");
}
