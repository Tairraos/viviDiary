//! 配置期的两个探针：列模型、测连通。
//!
//! 都在用户点按钮时才发请求，都**不改日记内容**。
//!
//! 一个反复踩到的坑：用户填的地址常常少半截——`https://api.deepseek.com` 而不是
//! `.../v1`。这类地址请求 `/models` 会 404，但服务本身是好的。所以两个探针都先按原样试，
//! 失败再试「补 `/v1`」的候选；谁成功就把**那个地址**回给前端，由前端写回输入框。
//!
//! 另一个坑在测连通：拿「你好」当提示词，不少服务会当成刷量或试探直接 403/429。
//! 所以用一句明确的、能真正生成内容的请求（三行中文小诗），失败才是真失败。

use crate::error::{AppError, Result};
use crate::llm;
use serde::Serialize;

/// 探活提示词：具体、可完成、有输出格式，不会撞上短提示词的风控
const PROBE_PROMPT: &str = "我需要写一首 3 行小诗，中文，以雨天为题材";
const PROBE_SYSTEM: &str = "你是一个用于连通性测试的助手。直接按要求输出，不要解释。";
/// 探活给足 token：有的模型会把预算全花在思考上，太小会误判为失败
const PROBE_MAX_TOKENS: u32 = 300;

#[derive(Debug, Serialize)]
pub struct ModelList {
    /// 真正能用的地址（可能是补了 `/v1` 的那个）
    pub base_url: String,
    pub models: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ProbeReport {
    pub base_url: String,
    pub model: String,
    pub elapsed_ms: u64,
    /// 模型回的第一行，截短；给用户看「它确实通了」
    pub sample: String,
}

/// 地址候选：先原样，再补 `/v1`（只补一次，已经带版本段的不再补）
pub fn url_candidates(base: &str) -> Vec<String> {
    let trimmed = base.trim().trim_end_matches('/');
    let mut out = vec![trimmed.to_string()];
    if !has_version_segment(trimmed) {
        out.push(format!("{trimmed}/v1"));
    }
    out
}

/// 路径里是否已经有 `v1` / `v4` 这样的版本段。
///
/// 只看路径不看整串：`https://v1.example.com/api` 这种主机名里的 `v1` 不算，
/// 否则会误以为用户填的是带版本的地址。
fn has_version_segment(url: &str) -> bool {
    let path = match url.split_once("://") {
        Some((_, rest)) => rest.find('/').map(|i| &rest[i..]).unwrap_or(""),
        None => url,
    };
    path.split('/').any(|seg| {
        matches!(seg.strip_prefix('v'), Some(rest) if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
    })
}

/// 拉模型列表。`GET {base}/models`，兼容 `data[].id`、`models[].name`、顶层数组三种形状。
pub async fn list_models(base: &str, api_key: &str) -> Result<ModelList> {
    if base.trim().is_empty() {
        return Err(AppError::Invalid("接口地址还没填".into()));
    }
    let client = llm::client()?;
    let mut errors = Vec::new();

    for cand in url_candidates(base) {
        let url = format!("{cand}/models");
        match fetch_models(&client, &url, api_key).await {
            Ok(models) if !models.is_empty() => {
                return Ok(ModelList {
                    base_url: cand,
                    models,
                })
            }
            Ok(_) => errors.push(format!("{url}：返回了空列表")),
            Err(e) => errors.push(e),
        }
    }
    Err(AppError::Net(format!(
        "拿不到模型列表。{}",
        errors.join("；")
    )))
}

/// 失败一律转成一句人话（带上是哪个候选地址），由 `list_models` 汇总
async fn fetch_models(
    client: &reqwest::Client,
    url: &str,
    api_key: &str,
) -> std::result::Result<Vec<String>, String> {
    let resp = client
        .get(url)
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(|e| format!("{url}：连不上（{e}）"))?;

    let status = resp.status();
    let raw = resp
        .text()
        .await
        .map_err(|e| format!("{url}：读取响应失败（{e}）"))?;
    if !status.is_success() {
        let brief: String = raw.chars().take(160).collect();
        return Err(format!("{url}：返回 {status} {brief}"));
    }
    let json: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("{url}：不是合法 JSON（{e}）"))?;
    Ok(parse_models(&json))
}

fn parse_models(json: &serde_json::Value) -> Vec<String> {
    let arr = json
        .get("data")
        .and_then(serde_json::Value::as_array)
        .or_else(|| json.get("models").and_then(serde_json::Value::as_array))
        .or_else(|| json.as_array());
    let Some(arr) = arr else { return Vec::new() };

    let mut out: Vec<String> = arr
        .iter()
        .filter_map(|m| {
            m.get("id")
                .and_then(serde_json::Value::as_str)
                .or_else(|| m.get("name").and_then(serde_json::Value::as_str))
                .or_else(|| m.as_str())
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// 真发一次对话请求。成功就说明地址、密钥、模型三样都对，顺带退回正确的地址。
pub async fn test_chat(base: &str, api_key: &str, model: &str) -> Result<ProbeReport> {
    if model.trim().is_empty() {
        return Err(AppError::Invalid("模型名还没填".into()));
    }
    let mut errors = Vec::new();

    for cand in url_candidates(base) {
        let started = std::time::Instant::now();
        match llm::chat(
            &cand,
            api_key,
            model,
            PROBE_SYSTEM,
            PROBE_PROMPT,
            PROBE_MAX_TOKENS,
            0.8,
        )
        .await
        {
            Ok(content) => {
                let sample = content
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .unwrap_or("")
                    .chars()
                    .take(40)
                    .collect();
                return Ok(ProbeReport {
                    base_url: cand,
                    model: model.trim().to_string(),
                    elapsed_ms: started.elapsed().as_millis() as u64,
                    sample,
                });
            }
            Err(e) => errors.push(e.to_string()),
        }
    }
    Err(AppError::Net(format!(
        "连通测试失败。{}",
        errors.join("；")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_v1_when_missing() {
        assert_eq!(
            url_candidates("https://api.deepseek.com"),
            vec!["https://api.deepseek.com", "https://api.deepseek.com/v1"]
        );
        assert_eq!(
            url_candidates("https://api.openai.com/v1/"),
            vec!["https://api.openai.com/v1"],
            "已经带版本段就不再补"
        );
    }

    #[test]
    fn version_must_be_a_path_segment() {
        assert!(has_version_segment("https://x.com/v1"));
        assert!(!has_version_segment("https://v1.example.com"));
        assert!(!has_version_segment("https://x.com/v1beta"));
        assert!(!has_version_segment("https://x.com/api"));
    }

    #[test]
    fn parses_three_shapes_of_model_list() {
        let openai = serde_json::json!({"data":[{"id":"b"},{"id":"a"},{"id":"a"}]});
        assert_eq!(parse_models(&openai), vec!["a", "b"]);

        let ollama = serde_json::json!({"models":[{"name":"qwen2.5"}]});
        assert_eq!(parse_models(&ollama), vec!["qwen2.5"]);

        let bare = serde_json::json!(["m1", "m2"]);
        assert_eq!(parse_models(&bare), vec!["m1", "m2"]);

        assert!(parse_models(&serde_json::json!({"error":"nope"})).is_empty());
    }

    #[test]
    fn probe_prompt_is_not_one_word() {
        // 太短的提示词会被不少服务的风控挡下，测出来的失败是假的
        assert!(PROBE_PROMPT.chars().count() >= 10);
        assert!(PROBE_PROMPT.contains("诗"));
    }
}
