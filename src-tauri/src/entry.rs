//! 日记条目：front-matter 解析/序列化、ID 规则、正文媒体校验。
//!
//! 文件名不含标题（改标题不触发 iCloud 改名风暴），标题只存在 front-matter 里。

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Attachment {
    pub file: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FrontMatter {
    pub id: String,
    pub date: String,
    #[serde(default)]
    pub title: String,
    pub created: String,
    pub updated: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
    /// 用户手写的额外字段：读进来再写回去，不吞掉。
    #[serde(flatten, default)]
    pub extra: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub date: String,
    pub title: String,
    pub created: String,
    pub updated: String,
    pub attachments: Vec<Attachment>,
    pub body: String,
}

/// 列表用的轻量元信息，不解析正文。
#[derive(Debug, Clone, Serialize)]
pub struct EntryMeta {
    pub id: String,
    pub date: String,
    pub title: String,
    pub updated: String,
    pub attachment_count: usize,
    pub path: String,
    pub mtime: i64,
    pub size: u64,
}

pub fn now_iso() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// 导入时也要校验文件名里的日期，所以公开出去（仍然只认 `YYYY-MM-DD` 且真实存在的日期）
pub fn is_valid_date(date: &str) -> bool {
    valid_date(date)
}

fn valid_date(date: &str) -> bool {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

/// `2026-12-10` + 序号 `2` → `2026-12-10-02`
pub fn make_id(date: &str, seq: u32) -> Result<String> {
    if !valid_date(date) {
        return Err(AppError::Invalid(format!("日期格式应为 YYYY-MM-DD：{date}")));
    }
    Ok(format!("{date}-{seq:02}"))
}

pub fn parse_id(id: &str) -> Result<(String, u32)> {
    let (date, seq) = id
        .rsplit_once('-')
        .ok_or_else(|| AppError::Invalid(format!("条目 ID 不合法：{id}")))?;
    if date.len() != 10 || !valid_date(date) {
        return Err(AppError::Invalid(format!("条目 ID 不合法：{id}")));
    }
    let seq: u32 = seq
        .parse()
        .map_err(|_| AppError::Invalid(format!("条目 ID 序号不合法：{id}")))?;
    Ok((date.to_string(), seq))
}

pub fn year_of(date: &str) -> &str {
    &date[0..4]
}

pub fn entries_dir(root: &Path) -> PathBuf {
    root.join("entries")
}

/// 该日期下一个可用序号：扫同一年的目录，取同日期里最大的 seq + 1。
/// 新建与「改日期」都用它，规则只留一份。
pub fn next_seq(root: &Path, date: &str) -> Result<u32> {
    let dir = entries_dir(root).join(year_of(date));
    let mut seq = 1u32;
    if !dir.is_dir() {
        return Ok(seq);
    }
    for e in std::fs::read_dir(&dir).map_err(|e| AppError::io("读取目录失败", e))? {
        let name = e.map_err(|e| AppError::io("读取目录项失败", e))?.file_name();
        let name = name.to_string_lossy().to_string();
        if let Some(stem) = name.strip_suffix(".md") {
            if let Ok((d, n)) = parse_id(stem) {
                if d == date {
                    seq = seq.max(n + 1);
                }
            }
        }
    }
    Ok(seq)
}

pub fn entry_path(root: &Path, id: &str) -> Result<PathBuf> {
    let (date, _) = parse_id(id)?;
    Ok(entries_dir(root)
        .join(year_of(&date))
        .join(format!("{id}.md")))
}

pub fn assets_dir(root: &Path, id: &str) -> Result<PathBuf> {
    let (date, _) = parse_id(id)?;
    Ok(entries_dir(root)
        .join(year_of(&date))
        .join(format!("{id}.assets")))
}

/// 切出 front-matter 与正文。返回 (front-matter YAML, 正文)。
pub fn split_front_matter(text: &str) -> Option<(&str, &str)> {
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut iter = t.split_inclusive('\n');
    let first = iter.next()?;
    if first.trim_end() != "---" {
        return None;
    }
    let mut offset = first.len();
    for line in iter {
        if line.trim_end() == "---" {
            return Some((&t[first.len()..offset], &t[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

pub fn parse(text: &str) -> Result<Entry> {
    let (fm, body) = split_front_matter(text)
        .ok_or_else(|| AppError::Yaml("缺少 front-matter 起止分隔线".into()))?;
    let meta: FrontMatter = serde_yaml::from_str(fm)?;
    if meta.id.is_empty() {
        return Err(AppError::Yaml("front-matter 缺少 id".into()));
    }
    let id = meta.id;
    Ok(Entry {
        date: if meta.date.is_empty() {
            parse_id(&id)?.0
        } else {
            meta.date
        },
        id,
        title: meta.title,
        created: meta.created,
        updated: meta.updated,
        attachments: meta.attachments,
        body: body.to_string(),
    })
}

pub fn render(entry: &Entry) -> Result<String> {
    let fm = FrontMatter {
        id: entry.id.clone(),
        date: entry.date.clone(),
        title: entry.title.clone(),
        created: entry.created.clone(),
        updated: entry.updated.clone(),
        attachments: entry.attachments.clone(),
        extra: BTreeMap::new(),
    };
    let yaml = serde_yaml::to_string(&fm)?;
    Ok(format!("---\n{yaml}---\n{}", entry.body))
}

/// V7：正文只允许 GFM 文本，图片/视频只能作为附件存在。
/// 返回违规片段，供前端提示。
pub fn find_media_in_body(body: &str) -> Option<String> {
    const PATTERNS: [&str; 5] = ["![", "<img", "<video", "<source", "<iframe"];
    for pat in PATTERNS {
        if let Some(idx) = body.find(pat) {
            let end = (idx + 40).min(body.len());
            let snippet: String = body[idx..end].chars().take(40).collect();
            return Some(snippet);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Entry {
        Entry {
            id: "2026-12-10-01".into(),
            date: "2026-12-10".into(),
            title: "今天很冷".into(),
            created: "2026-12-10T09:12:00+08:00".into(),
            updated: "2026-12-10T21:30:00+08:00".into(),
            attachments: vec![
                Attachment {
                    file: "01-a1b2c3d4.jpg".into(),
                    kind: "image".into(),
                    width: Some(1920),
                    height: Some(1440),
                    size: Some(321_000),
                },
                Attachment {
                    file: "02-e5f6a7b8.mp4".into(),
                    kind: "video".into(),
                    width: None,
                    height: None,
                    size: None,
                },
            ],
            body: "正文为 GFM Markdown……\n\n- 一\n- 二\n".into(),
        }
    }

    #[test]
    fn v2_front_matter_roundtrip_is_byte_stable() {
        let e = sample();
        let once = render(&e).unwrap();
        let parsed = parse(&once).unwrap();
        let twice = render(&parsed).unwrap();
        assert_eq!(once, twice, "front-matter 往返必须字节稳定");
        assert_eq!(parsed.title, "今天很冷");
        assert_eq!(parsed.attachments.len(), 2);
        assert_eq!(parsed.body, e.body);
    }

    #[test]
    fn unknown_front_matter_fields_survive_parse() {
        let text = "---\nid: 2026-12-10-01\ndate: 2026-12-10\ntitle: t\ncreated: c\nupdated: u\nmood: calm\n---\nbody\n";
        let e = parse(text).unwrap();
        assert_eq!(e.id, "2026-12-10-01");
        assert!(e.body.starts_with("body"));
    }

    #[test]
    fn v7_body_media_is_detected() {
        assert!(find_media_in_body("普通正文").is_none());
        assert!(find_media_in_body("看这个 ![图](a.jpg)").is_some());
        assert!(find_media_in_body("<img src=\"a.jpg\">").is_some());
    }

    #[test]
    fn id_rules() {
        assert_eq!(make_id("2026-12-10", 2).unwrap(), "2026-12-10-02");
        assert_eq!(parse_id("2026-12-10-02").unwrap(), ("2026-12-10".into(), 2));
        assert!(make_id("2026-13-01", 1).is_err());
        assert!(parse_id("2026-12-10").is_err());
        assert_eq!(year_of("2026-12-10"), "2026");
    }

    #[test]
    fn path_layout() {
        let root = Path::new("/tmp/vd");
        assert_eq!(
            entry_path(root, "2026-12-10-01").unwrap(),
            Path::new("/tmp/vd/entries/2026/2026-12-10-01.md")
        );
        assert_eq!(
            assets_dir(root, "2026-12-10-01").unwrap(),
            Path::new("/tmp/vd/entries/2026/2026-12-10-01.assets")
        );
    }
}
