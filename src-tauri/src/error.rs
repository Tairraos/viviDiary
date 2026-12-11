//! 统一错误类型。所有命令返回 `Result<T>`，错误序列化为 `{kind, message}` 供前端分派。

use std::fmt;

#[derive(Debug)]
pub enum AppError {
    /// 文件或目录操作失败
    Io(String),
    /// SQLite / FTS5 失败
    Db(String),
    /// front-matter 解析或序列化失败
    Yaml(String),
    /// 图像解码/编码失败
    Image(String),
    /// 正文出现了图片/视频节点（V7 验收项）
    MediaInBody(String),
    /// 未找到条目、版本、附件
    NotFound(String),
    /// 参数不合法
    Invalid(String),
    /// 误改拦截：删除比例过高，需要前端二次确认后以 allow_shrink 重试
    ShrinkBlocked { removed: usize, total: usize },
}

impl AppError {
    pub fn kind(&self) -> &'static str {
        match self {
            AppError::Io(_) => "io",
            AppError::Db(_) => "db",
            AppError::Yaml(_) => "yaml",
            AppError::Image(_) => "image",
            AppError::MediaInBody(_) => "media_in_body",
            AppError::NotFound(_) => "not_found",
            AppError::Invalid(_) => "invalid",
            AppError::ShrinkBlocked { .. } => "shrink_blocked",
        }
    }

    pub fn io<E: fmt::Display>(ctx: &str, e: E) -> Self {
        AppError::Io(format!("{ctx}: {e}"))
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(m) => write!(f, "{m}"),
            AppError::Db(m) => write!(f, "索引库错误：{m}"),
            AppError::Yaml(m) => write!(f, "front-matter 错误：{m}"),
            AppError::Image(m) => write!(f, "图像处理错误：{m}"),
            AppError::MediaInBody(m) => write!(f, "正文不能包含图片或视频（发现 {m}），请改用附件栏"),
            AppError::NotFound(m) => write!(f, "未找到：{m}"),
            AppError::Invalid(m) => write!(f, "参数不合法：{m}"),
            AppError::ShrinkBlocked { removed, total } => {
                write!(f, "本次保存删除了 {removed} 字符，占原文 {total} 字符的比例过高，已拦截")
            }
        }
    }
}

impl std::error::Error for AppError {}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let (removed, total) = match self {
            AppError::ShrinkBlocked { removed, total } => (Some(*removed), Some(*total)),
            _ => (None, None),
        };
        let mut st = s.serialize_struct("AppError", 4)?;
        st.serialize_field("kind", self.kind())?;
        st.serialize_field("message", &self.to_string())?;
        st.serialize_field("removed", &removed)?;
        st.serialize_field("total", &total)?;
        st.end()
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Db(e.to_string())
    }
}

impl From<serde_yaml::Error> for AppError {
    fn from(e: serde_yaml::Error) -> Self {
        AppError::Yaml(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Invalid(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
