//! 启动锁的命令层：查状态、解锁、手动上锁。
//!
//! 真正的系统调用在 `lock.rs`；闸门在 `AppState::root()`。这里只做三件事：
//! 告诉界面「锁没锁、这台机器支不支持」，跑一次认证，翻转标志位。

use crate::error::{AppError, Result};
use crate::lock;
use crate::state::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct LockState {
    /// 现在是锁着的吗
    pub locked: bool,
    /// 这台机器能不能做设备所有者认证；为假时界面干脆不显示锁屏
    pub supported: bool,
}

#[tauri::command]
pub fn lock_state(state: State<'_, AppState>) -> LockState {
    LockState {
        locked: state.is_locked(),
        supported: lock::is_supported(),
    }
}

/// 弹系统面板做一次认证。认证成功前 `locked` 一直是真，界面拿不到任何日记。
#[tauri::command]
pub async fn unlock(state: State<'_, AppState>) -> Result<()> {
    if !state.is_locked() {
        return Ok(());
    }
    // 要等用户按手指 / 输密码，必须放到阻塞线程，别把 async 运行时卡住
    tauri::async_runtime::spawn_blocking(lock::authenticate)
        .await
        .map_err(|e| AppError::Locked(format!("解锁线程异常：{e}")))??;
    state.set_locked(false);
    Ok(())
}

/// 手动上锁（菜单「锁定」/ `Cmd+L`）。前端负责先把正在编辑的内容落盘。
#[tauri::command]
pub fn lock_now(state: State<'_, AppState>) -> Result<()> {
    state.set_locked(true);
    Ok(())
}
