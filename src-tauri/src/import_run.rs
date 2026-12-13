//! 真正执行导入：建日记、挂附件、跳过重复。
//!
//! 解析与扫描在 `import.rs`（那部分纯函数、可单测）；这里只碰状态与磁盘，
//! 所以拆成两个文件——扫得对和写得对是两件可以分开验证的事。

use crate::entry;
use crate::error::{AppError, Result};
use crate::import::{self, Scan};
use serde::Serialize;
use crate::state::AppState;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct ImportReport {
    pub entries: usize,
    pub attachments: usize,
    pub skipped: usize,
    pub ignored: usize,
    /// 没有标题、靠 LLM 起出来的篇数
    pub titled: usize,
    /// 没有标题又没勾「自动生成标题」而被跳过的文件数
    pub untitled: usize,
    pub notes: Vec<String>,
    pub first_date: Option<String>,
}

/// 给一段正文要一个标题。没配 LLM、正文是空的、模型没给出可用标题，都返回 `None`——
/// 这几种情况都不该算失败：调用方照常导入，只是标题空着。
async fn auto_title(state: &AppState, body: &str) -> Option<std::result::Result<String, String>> {
    if body.trim().is_empty() {
        return None;
    }
    let settings = state.read_settings();
    if !settings.llm_ready() {
        return None;
    }
    Some(crate::llm::suggest_title(&settings, body).await.map_err(|e| e.to_string()))
}

/// 读文字正文。`.md` 带 front-matter 就只取正文；换行统一成 LF。
fn read_doc_body(path: &Path) -> Result<String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| AppError::io("读取待导入文件失败（可能是非 UTF-8 编码）", e))?;
    let text = text.replace("\r\n", "\n");
    if import::ext_of(path) == "md" {
        if let Some((_, body)) = entry::split_front_matter(&text) {
            return Ok(body.trim_start_matches('\n').to_string());
        }
    }
    Ok(text)
}

/// 当天已有的日记（id / 标题 / 正文），用于「重复导入不翻倍」与「媒体挂到第一篇」
fn existing_on(root: &Path, date: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let dir = entry::entries_dir(root).join(entry::year_of(date));
    let Ok(read) = std::fs::read_dir(&dir) else {
        return out;
    };
    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_suffix(".md") else {
            continue;
        };
        if !id.starts_with(&format!("{date}-")) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(item.path()) else {
            continue;
        };
        if let Ok(parsed) = entry::parse(&text) {
            out.push((parsed.id, parsed.title, parsed.body));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

pub async fn apply(state: &AppState, dir: &Path, auto_titled: bool) -> Result<ImportReport> {
    let scan: Scan = import::scan(dir)?;
    let root = state.root()?;
    let mut report = ImportReport {
        ignored: scan.ignored_count,
        notes: scan.ignored.clone(),
        ..Default::default()
    };

    // 没标题的文件：勾了「自动生成标题」就进来（起标题在后面逐篇做），没勾就计数跳过。
    // 不静默吞掉——用户看不见「少了 3 篇」会以为导入坏了。
    let (docs, untitled) = import::split_untitled(scan.docs, auto_titled);
    report.untitled = untitled.len();
    if !untitled.is_empty() {
        let names: Vec<String> = untitled
            .iter()
            .take(3)
            .map(|d| d.path.file_name().unwrap_or_default().to_string_lossy().to_string())
            .collect();
        report.notes.push(format!(
            "跳过 {} 个只有日期、没有标题的文件（{}）；勾选「自动生成标题」可导入",
            untitled.len(),
            names.join("、")
        ));
    }

    for (date, day) in import::group(docs, scan.media) {
        let existing = existing_on(&root, &date);
        // 媒体挂到当天的第一篇：优先本次新导入的第一篇，其次已有的第一篇，最后才新建
        let mut target: Option<String> = None;

        for doc in day.docs {
            let body = match read_doc_body(&doc.path) {
                Ok(b) => b,
                Err(e) => {
                    report.notes.push(format!("{}：{e}", doc.path.display()));
                    continue;
                }
            };
            let mut title = doc.title.clone();
            if title.is_empty() {
                match auto_title(state, &body).await {
                    Some(Ok(t)) => {
                        title = t;
                        report.titled += 1;
                    }
                    Some(Err(e)) => {
                        report.notes.push(format!("{}：起标题失败（{e}）", doc.path.display()))
                    }
                    None => {}
                }
            }
            if existing.iter().any(|(_, t, b)| *t == title && *b == body) {
                report.skipped += 1;
                continue;
            }
            match crate::commands_entry::create_entry_at(state, &date, &title, &body) {
                Ok(created) => {
                    report.entries += 1;
                    report.first_date.get_or_insert_with(|| date.clone());
                    target.get_or_insert(created.id);
                }
                Err(e) => report.notes.push(format!("{}：{e}", doc.path.display())),
            }
        }

        if day.media.is_empty() {
            continue;
        }
        if target.is_none() {
            target = existing.first().map(|(id, _, _)| id.clone());
        }
        // 当天只有媒体：建一篇空日记来装，附件栏才有的挂
        if target.is_none() {
            match crate::commands_entry::create_entry_at(state, &date, "", "") {
                Ok(created) => {
                    report.entries += 1;
                    report.first_date.get_or_insert_with(|| date.clone());
                    target = Some(created.id);
                }
                Err(e) => {
                    report.notes.push(format!("{date}：建日记失败（{e}）"));
                    continue;
                }
            }
        }

        let Some(id) = target else { continue };
        let paths: Vec<String> = day
            .media
            .iter()
            .map(|m| m.path.to_string_lossy().to_string())
            .collect();
        match crate::commands_media::attach_to(state, &id, paths).await {
            Ok(res) => {
                report.attachments += res.added;
                report.notes.extend(res.notes);
            }
            Err(e) => report.notes.push(format!("{date} 的附件：{e}")),
        }
    }

    Ok(report)
}
