//! 设置项：只存 Application Support，从不写进同步目录（settings.json 跨机同步会互相覆盖根目录）。

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MIN_SIZE: u16 = 12;
pub const MAX_SIZE: u16 = 24;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 用户选定的日记根目录；为空表示尚未初始化
    pub root_dir: Option<String>,
    /// 正文字体族名
    pub body_font: String,
    /// 代码等宽字体族名
    pub code_font: String,
    /// 基准字号 12–24
    pub base_size: u16,
    /// 侧栏宽度
    pub sidebar_width: u16,
    /// 上次打开的日记
    pub last_entry_id: Option<String>,
    /// tree | calendar | search
    pub view_mode: String,
    /// 启动时若发现未下载文件，弹窗里勾了「以后不提醒」
    pub never_remind_download: bool,
    /// light | dark（用户切换后记住上次的选择）
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            root_dir: None,
            body_font: "PingFang SC".into(),
            code_font: "SF Mono".into(),
            base_size: 16,
            sidebar_width: 300,
            last_entry_id: None,
            view_mode: "tree".into(),
            never_remind_download: false,
            theme: "light".into(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .normalized()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let text = serde_json::to_string_pretty(self)?;
        crate::fs::atomic_write(path, text.as_bytes())
    }

    /// 越界值一律夹回合法区间，避免手改 settings.json 把界面搞崩。
    pub fn normalized(mut self) -> Settings {
        self.base_size = self.base_size.clamp(MIN_SIZE, MAX_SIZE);
        self.sidebar_width = self.sidebar_width.clamp(220, 480);
        if self.body_font.trim().is_empty() {
            self.body_font = "PingFang SC".into();
        }
        if self.code_font.trim().is_empty() {
            self.code_font = "SF Mono".into();
        }
        if !matches!(self.view_mode.as_str(), "tree" | "calendar" | "search") {
            self.view_mode = "tree".into();
        }
        if !matches!(self.theme.as_str(), "light" | "dark") {
            self.theme = "light".into();
        }
        self
    }

    pub fn root(&self) -> Result<PathBuf> {
        let dir = self
            .root_dir
            .as_ref()
            .ok_or_else(|| AppError::Invalid("尚未选择日记根目录".into()))?;
        let p = PathBuf::from(dir);
        if !p.is_dir() {
            return Err(AppError::Invalid(format!("根目录不存在：{dir}")));
        }
        Ok(p)
    }
}

/// 设置放在 `~/.viviDiary/settings.json`：用户可以自己打开看、自己备份、自己改。
/// 索引库与导入字体仍留在 Application Support（那是缓存性质，不该混进家目录配置里）。
pub fn config_dir(home: &Path) -> PathBuf {
    home.join(".viviDiary")
}

/// 导入字体：复制进 App Support/fonts，按扩展名白名单过滤。
pub fn font_dir(support: &Path) -> PathBuf {
    support.join("fonts")
}

pub fn import_font(support: &Path, src: &Path) -> Result<String> {
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "ttf" | "otf" | "woff2") {
        return Err(AppError::Invalid(format!("不支持的字体格式：{ext}")));
    }
    let dir = font_dir(support);
    crate::fs::ensure_dir(&dir)?;
    let name = src
        .file_name()
        .ok_or_else(|| AppError::Invalid("字体文件没有文件名".into()))?;
    let dest = dir.join(name);
    let bytes = std::fs::read(src).map_err(|e| AppError::io("读取字体失败", e))?;
    crate::fs::atomic_write(&dest, &bytes)?;
    Ok(dest.to_string_lossy().to_string())
}

pub fn list_imported_fonts(support: &Path) -> Vec<String> {
    let dir = font_dir(support);
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| matches!(e.to_lowercase().as_str(), "ttf" | "otf" | "woff2"))
                        .unwrap_or(false)
                })
                .map(|p| p.to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let s = Settings::default();
        assert_eq!(s.base_size, 16);
        assert!(s.root().is_err());
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let s = Settings {
            base_size: 99,
            sidebar_width: 10,
            body_font: "  ".into(),
            view_mode: "weird".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(s.base_size, MAX_SIZE);
        assert_eq!(s.sidebar_width, 220);
        assert_eq!(s.body_font, "PingFang SC");
        assert_eq!(s.view_mode, "tree");
    }

    #[test]
    fn roundtrip_through_disk() {
        let dir = std::env::temp_dir().join(format!("vividiary-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let s = Settings {
            body_font: "Songti SC".into(),
            base_size: 20,
            theme: "dark".into(),
            ..Default::default()
        };
        s.save(&path).unwrap();
        let back = Settings::load(&path);
        assert_eq!(back.body_font, "Songti SC");
        assert_eq!(back.base_size, 20);
        assert_eq!(back.theme, "dark", "主题要能持久化");
    }

    #[test]
    fn unknown_theme_falls_back_to_light() {
        let s = Settings {
            theme: "solarized".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(s.theme, "light");
    }

    #[test]
    fn config_dir_is_dot_vividiary_under_home() {
        let dir = config_dir(Path::new("/Users/someone"));
        assert_eq!(dir, Path::new("/Users/someone/.viviDiary"));
    }
}
