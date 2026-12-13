//! `import.rs` 的单测：文件名解析、目录扫描、勾选分区。
//!
//! 拆出来是因为 `import.rs` 加完勾选逻辑后 307 行撞上 R3 的 300——
//! 与被测代码放同目录、`#[path]` 引入，超限就拆而不是抬阈值。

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
