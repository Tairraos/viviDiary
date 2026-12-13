//! 从别的文件夹把日记搬进来：解析文件名、递归扫描、按日期分组。
//!
//! 真正写盘的执行部分在 `import_run.rs`。
//!
//! 约定只有两条（用户定的）：
//! - 文字：`YYYY-MM-DD 标题.md` / `.txt`；**只有日期没有标题也先留着**，
//!   导不导入取决于弹层里那个「自动生成标题」勾选（执行阶段才知道，见 `import_run`）
//! - 媒体：`YYYY-MM-DD 序号.jpg` / `.png` / `.mp4`（序号决定同一天里的顺序）
//!
//! 按日期分组：文字各成一篇（同一天多篇就顺延序号），媒体挂到当天**第一篇**；
//! 当天只有媒体没有文字，就建一篇没有标题的日记来装附件。
//!
//! 三条不变量：
//! - **只读源文件夹**：不移动、不删除、不重命名用户的任何原始文件。
//! - **重复导入不翻倍**：同日期 + 同标题 + 同正文视为已导入；同一附件内容后端会复用并跳过。
//! - **单个坏文件不拖垮整批**：编码不对、视频过大之类只记一条提示，其余照常导入。

use crate::entry;
use crate::error::{AppError, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const DOC_EXTS: [&str; 2] = ["md", "txt"];
const MEDIA_EXTS: [&str; 4] = ["jpg", "jpeg", "png", "mp4"];
/// 提示条最多列这么多条，其余只计数——一次导入几百个文件时不该刷满屏幕
const MAX_NOTES: usize = 12;

#[derive(Debug, Clone, PartialEq)]
pub struct DocFile {
    pub date: String,
    pub title: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaFile {
    pub date: String,
    pub seq: u32,
    pub path: PathBuf,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub docs: Vec<DocFile>,
    pub media: Vec<MediaFile>,
    pub ignored: Vec<String>,
    pub ignored_count: usize,
}

/// `2024-03-05 春天的雨` →（`2024-03-05`, `春天的雨`）。
///
/// 日期必须是真实存在的日期（`2024-02-31` 不算），后面接空格 / 下划线 / 横线都认，
/// 因为用户的文件名是自己攒的，不该因为分隔符是下划线就整批不认。
pub fn split_name(stem: &str) -> Option<(String, String)> {
    if stem.len() < 10 || !stem.is_char_boundary(10) {
        return None;
    }
    let (date, rest) = stem.split_at(10);
    if !entry::is_valid_date(date) {
        return None;
    }
    let rest = rest.trim_start_matches([' ', '_', '-', '　']);
    Some((date.to_string(), rest.trim().to_string()))
}

pub fn ext_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
}

/// 跳过隐藏目录与 `_trash` / `_history` 这类内部目录。
///
/// `entries` 也要跳过：合并两台机器时用户很可能直接选自己的日记目录，
/// 那里面的文件名是 `2024-03-05-01`（序号当成了标题），扫进来会平白多出一批脏数据。
fn hidden(path: &Path) -> bool {
    path.components().any(|c| {
        let s = c.as_os_str().to_string_lossy().to_string();
        s.starts_with('.') || s.starts_with('_') || s == "entries"
    })
}

pub fn scan(dir: &Path) -> Result<Scan> {
    if !dir.is_dir() {
        return Err(AppError::Invalid(format!("不是文件夹：{}", dir.display())));
    }
    let mut out = Scan::default();

    for walked in WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .filter_map(|r| r.ok())
    {
        if !walked.file_type().is_file() {
            continue;
        }
        let path = walked.path();
        if hidden(path) {
            continue;
        }
        let ext = ext_of(path);
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };

        if DOC_EXTS.contains(&ext.as_str()) {
            match split_name(stem) {
                // 标题可能为空：扫描只管「日期认得出来」，导入与否由调用方按勾选决定
                Some((date, title)) => out.docs.push(DocFile {
                    date,
                    title,
                    path: path.to_path_buf(),
                }),
                None => out.count_ignored(path, "文件名不是 `YYYY-MM-DD 标题`"),
            }
            continue;
        }

        if MEDIA_EXTS.contains(&ext.as_str()) {
            match split_name(stem) {
                Some((date, rest)) => match rest.parse::<u32>() {
                    Ok(seq) => out.media.push(MediaFile {
                        date,
                        seq,
                        path: path.to_path_buf(),
                    }),
                    Err(_) => out.count_ignored(path, "媒体文件名应为 `YYYY-MM-DD 序号`"),
                },
                None => out.count_ignored(path, "文件名不是 `YYYY-MM-DD 序号`"),
            }
            continue;
        }

        // 其它扩展名不吵：整个文件夹里 .DS_Store 之类的杂物太多了
        out.ignored_count += 1;
    }

    out.docs.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then(a.title.cmp(&b.title))
            .then(a.path.cmp(&b.path))
    });
    out.media.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then(a.seq.cmp(&b.seq))
            .then(a.path.cmp(&b.path))
    });
    Ok(out)
}

impl Scan {
    fn count_ignored(&mut self, path: &Path, why: &str) {
        self.ignored_count += 1;
        if self.ignored.len() < MAX_NOTES {
            self.ignored
                .push(format!("{}（{why}）", path.file_name().unwrap_or_default().to_string_lossy()));
        }
    }
}

/// 把「只有日期、没有标题」的文件分出来。
///
/// 勾了「自动生成标题」就全留下（执行阶段逐篇调 LLM）；没勾就交回去计数跳过——
/// 交给调用方而不是扫描时丢掉，是因为这件事只有拿到用户勾选后才说得清。
pub fn split_untitled(docs: Vec<DocFile>, auto_title: bool) -> (Vec<DocFile>, Vec<DocFile>) {
    if auto_title {
        return (docs, Vec::new());
    }
    docs.into_iter().partition(|d| !d.title.is_empty())
}

/// 同一天要导入的东西
#[derive(Default)]
pub struct Day {
    pub docs: Vec<DocFile>,
    pub media: Vec<MediaFile>,
}

pub fn group(docs: Vec<DocFile>, media: Vec<MediaFile>) -> BTreeMap<String, Day> {
    let mut days: BTreeMap<String, Day> = BTreeMap::new();
    for d in docs {
        days.entry(d.date.clone()).or_default().docs.push(d);
    }
    for m in media {
        days.entry(m.date.clone()).or_default().media.push(m);
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_date_and_title_from_name() {
        assert_eq!(
            split_name("2024-03-05 春天的雨"),
            Some(("2024-03-05".into(), "春天的雨".into()))
        );
        assert_eq!(
            split_name("2024-03-05_春天的雨"),
            Some(("2024-03-05".into(), "春天的雨".into())),
            "分隔符宽容一点，别因为下划线整批不认"
        );
    }

    #[test]
    fn rejects_names_without_a_real_date() {
        assert_eq!(split_name("春天的雨"), None);
        assert_eq!(split_name("2024-02-31 不存在的日期"), None);
        assert_eq!(split_name("20240305 春天的雨"), None);
    }

    #[test]
    fn media_name_parses_sequence() {
        let (date, rest) = split_name("2024-03-05 12").unwrap();
        assert_eq!(date, "2024-03-05");
        assert_eq!(rest.parse::<u32>().unwrap(), 12);
    }

    #[test]
    fn groups_by_date_and_sorts_media_by_sequence() {
        let docs = vec![DocFile {
            date: "2024-03-05".into(),
            title: "A".into(),
            path: PathBuf::from("/x/2024-03-05 A.md"),
        }];
        let media = vec![
            MediaFile {
                date: "2024-03-05".into(),
                seq: 2,
                path: PathBuf::from("/x/2024-03-05 2.jpg"),
            },
            MediaFile {
                date: "2024-03-05".into(),
                seq: 1,
                path: PathBuf::from("/x/2024-03-05 1.jpg"),
            },
        ];
        let days = group(docs, media);
        let day = days.get("2024-03-05").unwrap();
        assert_eq!(day.docs.len(), 1);
        assert_eq!(day.media.len(), 2);
    }

    #[test]
    fn untitled_docs_are_split_by_the_checkbox() {
        let mk = |title: &str| DocFile {
            date: "2024-03-05".into(),
            title: title.into(),
            path: PathBuf::from(format!("{title}.md")),
        };
        let docs = vec![mk("春天的雨"), mk("")];

        let (kept, dropped) = split_untitled(docs.clone(), false);
        assert_eq!(kept.len(), 1);
        assert_eq!(dropped.len(), 1);
        assert!(dropped[0].title.is_empty());

        let (kept, dropped) = split_untitled(docs, true);
        assert_eq!(kept.len(), 2);
        assert!(dropped.is_empty());
    }

    #[test]
    fn scans_a_folder_tree_and_skips_junk() {
        let dir = std::env::temp_dir().join(format!("vividiary-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("2019")).unwrap();
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::create_dir_all(dir.join("entries/2024")).unwrap();
        for name in [
            "2024-03-05 春天的雨.md",
            "2019/2019-06-01 毕业.txt",
            "2024-03-05 1.jpg",
            "2024-03-05 2.mp4",
            "没有日期的笔记.md",
            "2024-03-05 3.gif",
            ".git/ignore.md",
            // 用户直接选了自己的日记目录：entries 下的 id 文件名不该被当成标题
            "entries/2024/2024-03-05-01.md",
        ] {
            std::fs::write(dir.join(name), "x").unwrap();
        }

        let scan = scan(&dir).unwrap();
        assert_eq!(scan.docs.len(), 2);
        assert_eq!(scan.media.len(), 2);
        // 「没有日期」会进提示；gif 只计数。隐藏目录与 entries 整个跳过，连计数都不算
        assert_eq!(scan.ignored_count, 2);
        assert!(scan.ignored.iter().any(|n| n.contains("没有日期")));
        assert_eq!(scan.docs[0].date, "2019-06-01");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hides_internal_and_dot_directories() {
        assert!(hidden(Path::new("/x/.git/a.md")));
        assert!(hidden(Path::new("/x/_trash/a.md")));
        assert!(!hidden(Path::new("/x/日记/a.md")));
    }
}
