//! LLM 起标题：只认 OpenAI 兼容的 `/chat/completions`，别的一概不做。
//!
//! 两点克制：
//! - 只发正文（截到 4000 字），标题只要大意；不把标题、附件、路径发出去。
//! - 回来的东西一律当**不可信文本**清洗：只取第一行、去引号书名号井号、截到 32 字。
//!   模型多说一句“好的，标题是…”也不会污染 front-matter。
//!
//! 请求本身的构造放在 `client()` / `chat()` 里，`llm_probe` 的模型列表与连通测试复用同一套，
//! 免得两处各写一遍超时、鉴权和状态码判断。

use crate::error::{AppError, Result};
use crate::settings::Settings;
use std::time::Duration;

/// 送进去的正文上限：够概括一篇长日记，又不会把上下文塞爆
const MAX_INPUT_CHARS: usize = 4000;
/// 标题硬上限（需求：32 字以内）
pub const MAX_TITLE_CHARS: usize = 32;
/// 期望长度（写进提示词，不强制）
pub const PREFERRED_TITLE_CHARS: usize = 16;
const TIMEOUT_SECS: u64 = 30;

#[derive(serde::Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(serde::Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

fn system_prompt() -> String {
    format!(
        "你给中文日记起标题。只输出标题本身：不带引号、不带书名号、不带井号、不加句号、不解释。\
         优先 {PREFERRED_TITLE_CHARS} 字以内，最多 {MAX_TITLE_CHARS} 字。"
    )
}

/// 模型爱加的包裹符号：引号、书名号、井号、句读
fn is_wrap(c: char) -> bool {
    matches!(
        c,
        '"' | '\''
            | '“'
            | '”'
            | '‘'
            | '’'
            | '「'
            | '」'
            | '『'
            | '』'
            | '#'
            | '*'
            | '《'
            | '》'
            | '，'
            | ','
            | '。'
            | '.'
            | '：'
            | ':'
            | ' '
    )
}

/// 清洗模型输出：第一行 → 去包裹符号 → 去“标题：”前缀 → 再去一次包裹 → 截到 32 字。
///
/// 顺序有讲究：`“标题：雨天的下午”` 必须先脱掉引号，`标题` 才成为前缀。
pub fn clean(raw: &str) -> String {
    let line = raw
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let inner = line.trim_matches(is_wrap);
    let inner = strip_prefix(inner, "标题").trim_matches(is_wrap);
    inner.chars().take(MAX_TITLE_CHARS).collect::<String>()
}

/// 去掉 `标题：xxx` / `标题 ` 这类前缀（模型很爱加）
fn strip_prefix<'a>(line: &'a str, prefix: &str) -> &'a str {
    let rest = line.strip_prefix(prefix).unwrap_or(line);
    rest.trim_start_matches(['：', ':', ' ', '-', '—'])
}

/// 统一的 HTTP 客户端：超时、UA 都只在这里定一次
pub(crate) fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(TIMEOUT_SECS))
        .user_agent("viviDiary")
        .build()
        .map_err(|e| AppError::Net(format!("创建请求失败：{e}")))
}

/// 发一次 `/chat/completions`，返回 `choices[0].message.content`。
///
/// `base` 由调用方给（起标题用配置里的地址；探活会依次试「原样」「补 /v1」两个候选）。
#[allow(clippy::too_many_arguments)]
pub(crate) async fn chat(
    base: &str,
    api_key: &str,
    model: &str,
    system: &str,
    user: &str,
    max_tokens: u32,
    temperature: f32,
) -> Result<String> {
    let url = format!("{}/chat/completions", base.trim_end_matches('/'));
    let payload = ChatRequest {
        model,
        messages: vec![
            Message {
                role: "system",
                content: system,
            },
            Message {
                role: "user",
                content: user,
            },
        ],
        temperature,
        max_tokens,
    };

    let resp = client()?
        .post(&url)
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::Net(format!("连不上 {url}：{e}")))?;

    let status = resp.status();
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Net(format!("读取 {url} 的响应失败：{e}")))?;

    if !status.is_success() {
        let brief: String = raw.chars().take(200).collect();
        return Err(AppError::Net(format!("{url} 返回 {status}：{brief}")));
    }

    let json: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| AppError::Net(format!("{url} 返回的不是合法 JSON：{e}")))?;
    json["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| AppError::Net(format!("{url} 没有返回 choices[0].message.content")))
}

pub async fn suggest_title(settings: &Settings, body: &str) -> Result<String> {
    let cfg = settings
        .llm()
        .ok_or_else(|| AppError::Invalid("还没有配置 LLM".into()))?;
    let text: String = body.chars().take(MAX_INPUT_CHARS).collect();
    if text.trim().is_empty() {
        return Err(AppError::Invalid("正文还是空的，没什么可概括".into()));
    }

    let system = system_prompt();
    let content = chat(
        &cfg.base_url,
        &cfg.api_key,
        &cfg.model,
        &system,
        &text,
        64,
        0.3,
    )
    .await?;

    let title = clean(&content);
    if title.is_empty() {
        return Err(AppError::Invalid("LLM 返回了空标题".into()));
    }
    Ok(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_wrapping_quotes_and_marks() {
        assert_eq!(clean("「今天的雨」"), "今天的雨");
        assert_eq!(clean("# 关于早起"), "关于早起");
        assert_eq!(clean("“标题：雨天的下午”。"), "雨天的下午");
        assert_eq!(clean("**周末**"), "周末");
    }

    #[test]
    fn takes_first_non_empty_line_only() {
        assert_eq!(clean("\n\n  \n第一行是新标题\n后面是解释"), "第一行是新标题");
        assert_eq!(clean("好的，标题是：一杯咖啡"), "好的，标题是：一杯咖啡", "不猜语义，只做清洗");
    }

    #[test]
    fn truncates_to_32_chars() {
        let long = "一".repeat(50);
        assert_eq!(clean(&long).chars().count(), MAX_TITLE_CHARS);
    }

    #[test]
    fn needs_all_three_fields_to_be_ready() {
        let mut s = Settings::default();
        assert!(!s.llm_ready());
        s.llm_base_url = "https://api.example.com/v1".into();
        s.llm_api_key = "sk-x".into();
        assert!(!s.llm_ready(), "缺 model 不算配好");
        s.llm_model = "gpt-4o-mini".into();
        assert!(s.llm_ready());
    }
}
