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
    /// 外部服务请求失败（LLM 探活、模型列表等）。单独一类：它不是「参数错」，
    /// 提示条里也不该出现「参数不合法：」这种前缀
    Net(String),
    /// 还在锁定状态。单独一类是为了让前端能认出「这不是故障，是没解锁」
    Locked(String),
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
            AppError::Net(_) => "net",
            AppError::Locked(_) => "locked",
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
            AppError::Net(m) => write!(f, "{m}"),
            // 解锁失败的文案（「已取消」「指纹不匹配」）本身就是完整句子，不加前缀
            AppError::Locked(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for AppError {}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("AppError", 2)?;
        st.serialize_field("kind", self.kind())?;
        st.serialize_field("message", &self.to_string())?;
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
