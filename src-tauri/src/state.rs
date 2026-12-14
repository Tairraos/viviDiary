//! 应用级共享状态：根目录、设置、索引库连接。所有命令从这里取依赖，不自己拼路径。

use crate::error::{AppError, Result};
use crate::index::Index;
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct AppState {
    /// Application Support：索引库、导入字体（缓存性质）
    pub support: PathBuf,
    /// `~/.viviDiary`：settings.json（用户可见、可备份）
    pub config: PathBuf,
    pub settings: Mutex<Settings>,
    pub index: Mutex<Index>,
    /// 启动锁：为真时 `root()` 直接拒绝，所有读盘命令一起被挡住。
    /// 用 AtomicBool 而不是 Mutex<bool>——它只在「启动 / 解锁 / 手动锁」三处翻转，
    /// 读取却发生在每条命令上。
    locked: AtomicBool,
}

impl AppState {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let support = app
            .path()
            .app_data_dir()
            .map_err(|e| AppError::Invalid(format!("无法定位 Application Support：{e}")))?;
        crate::fs::ensure_dir(&support)?;

        let home = app
            .path()
            .home_dir()
            .map_err(|e| AppError::Invalid(format!("无法定位用户主目录：{e}")))?;
        let config = crate::settings::config_dir(&home);
        crate::fs::ensure_dir(&config)?;

        // 老版本把 settings.json 放在 Application Support，这里做一次性搬迁，别让用户重设字体字号
        let legacy = support.join("settings.json");
        let current = config.join("settings.json");
        if !current.exists() && legacy.exists() {
            let _ = std::fs::copy(&legacy, &current);
        }

        let settings = Settings::load(&current);
        let settings_root_is_set = settings.root_dir.is_some();
        let index = Index::open(&support.join("index.db"))?;

        // 0.1.12 及更早把版本内容压在 SQLite 里，这里搬成 `~/.viviDiary/versions` 下的文件。
        // 失败只记日志：正文和历史元数据都在，下次启动会再试一次。
        let blobs = crate::versions::blob_dir(&config);
        if let Err(e) = crate::versions::migrate_blobs(index.conn(), &blobs) {
            eprintln!("[viviDiary] 版本内容迁移失败，下次启动重试：{e}");
        }

        if let Some(dir) = settings.root_dir.clone() {
            let root = PathBuf::from(dir);
            if root.is_dir() {
                init_root(&root)?;
                allow_scope(app, &root);
            }
        }

        // 有日记目录才值得锁；首次启动的欢迎页里没有任何内容可看。
        // 机器根本做不了设备所有者认证（没指纹也没登录密码）时也直接放行，
        // 不然就是把用户锁在自己家门外。
        let locked = settings_root_is_set && crate::lock::is_supported();

        Ok(AppState {
            support,
            config,
            settings: Mutex::new(settings),
            index: Mutex::new(index),
            locked: AtomicBool::new(locked),
        })
    }

    pub fn settings_path(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    /// 读设置。锁中毒也要能继续——一个坏掉的锁不该让日记打不开。
    pub fn read_settings(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn write_settings(&self, next: Settings) -> Result<Settings> {
        let normalized = next.normalized();
        normalized.save(&self.settings_path())?;
        *self.settings.lock().unwrap_or_else(|e| e.into_inner()) = normalized.clone();
        Ok(normalized)
    }

    /// 是否还在锁定状态
    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    pub fn set_locked(&self, locked: bool) {
        self.locked.store(locked, Ordering::SeqCst);
    }

    /// 所有读盘路径的总闸门：锁着就一律拒绝，不靠界面挡。
    pub fn root(&self) -> Result<PathBuf> {
        if self.is_locked() {
            return Err(AppError::Locked("先解锁再读日记".into()));
        }
        self.read_settings().root()
    }

    pub fn with_index<T>(&self, f: impl FnOnce(&mut Index) -> Result<T>) -> Result<T> {
        let mut guard = self.index.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }
}

/// 首次选定根目录时把骨架建好，后续读写不必反复判断。
pub fn init_root(root: &Path) -> Result<()> {
    if !root.is_dir() {
        return Err(AppError::Invalid(format!(
            "根目录不存在：{}",
            root.display()
        )));
    }
    crate::fs::ensure_dir(&root.join("entries"))?;
    crate::fs::ensure_dir(&root.join("_trash"))?;
    crate::fs::ensure_dir(&root.join("_backup"))?;
    crate::fs::ensure_dir(&root.join("_history"))?;
    Ok(())
}

/// 附件要用 asset: 协议在 webview 里显示，目录必须在运行时授权给协议处理器。
pub fn allow_scope(app: &AppHandle, root: &Path) {
    let scope = app.asset_protocol_scope();
    let _ = scope.allow_directory(root, true);
}

pub fn support_of(app: &AppHandle) -> Result<PathBuf> {
    app.path()
        .app_data_dir()
        .map_err(|e| AppError::Invalid(format!("无法定位 Application Support：{e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_root_creates_skeleton_only_for_existing_dir() {
        let dir = std::env::temp_dir().join(format!("vividiary-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(init_root(&dir).is_err(), "不存在的根目录必须报错，不能静默创建");
        std::fs::create_dir_all(&dir).unwrap();
        init_root(&dir).unwrap();
        assert!(dir.join("entries").is_dir());
        assert!(dir.join("_trash").is_dir());
        assert!(dir.join("_backup").is_dir());
        assert!(dir.join("_history").is_dir());
    }
}
