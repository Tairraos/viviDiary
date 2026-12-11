use super::*;
use crate::entry::Entry;

fn entry(i: usize, title: &str, body: &str) -> Entry {
    Entry {
        id: format!("2026-01-{:02}-01", (i % 28) + 1),
        date: format!("2026-01-{:02}", (i % 28) + 1),
        title: title.to_string(),
        created: "2026-01-01T00:00:00+08:00".into(),
        updated: "2026-01-01T00:00:00+08:00".into(),
        attachments: vec![],
        body: body.to_string(),
    }
}

#[test]
fn chinese_substring_search_works() {
    let mut idx = Index::open_memory().unwrap();
    let e = entry(0, "今天很冷", "窗外下着小雨，屋里开着暖气。");
    idx.upsert_entry(&e, "/x/a.md", 1, 10).unwrap();
    let hits = idx.search("下着小雨", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].snippet.is_some());
    // 两字查询走 LIKE 兜底，也必须能命中
    let short = idx.search("暖气", 10).unwrap();
    assert_eq!(short.len(), 1);
}

#[test]
fn v3_thousand_entries_query_is_fast() {
    let mut idx = Index::open_memory().unwrap();
    for i in 0..1000 {
        let e = entry(
            i,
            &format!("第 {i} 篇日记"),
            &format!("这是第 {i} 篇的内容，提到了春天和散步。编号 {}", i),
        );
        idx.upsert_entry(&e, "/x/a.md", i as i64, 100).unwrap();
    }
    let start = std::time::Instant::now();
    let hits = idx.search("春天 散步", 50).unwrap();
    let elapsed = start.elapsed();
    assert!(!hits.is_empty());
    assert!(elapsed.as_millis() < 100, "查询耗时 {elapsed:?} 应 <100ms");
    // 三字以上走 FTS5 trigram
    assert!(!idx.search("这是第", 10).unwrap().is_empty());
    // 两字走 LIKE 兜底，也必须能命中
    assert!(!idx.search("散步", 10).unwrap().is_empty());
}

#[test]
fn changed_detects_mtime_and_size() {
    let mut idx = Index::open_memory().unwrap();
    let e = entry(1, "t", "b");
    idx.upsert_entry(&e, "/x/a.md", 111, 20).unwrap();
    assert!(!idx.changed(&e.id, 111, 20).unwrap());
    assert!(idx.changed(&e.id, 112, 20).unwrap());
    assert!(idx.changed(&e.id, 111, 21).unwrap());
    assert!(idx.changed("missing", 1, 1).unwrap());
}

#[test]
fn plain_text_strips_markdown() {
    let p = plain_text("## 标题\n**粗** [链接](http://a) `code`");
    assert!(p.contains("标题"));
    assert!(p.contains("链接"));
    assert!(!p.contains("http://a"));
    assert!(!p.contains('*'));
}

#[test]
fn remove_drops_from_both_tables() {
    let mut idx = Index::open_memory().unwrap();
    let e = entry(2, "夏天", "很热");
    idx.upsert_entry(&e, "/x/a.md", 1, 1).unwrap();
    assert_eq!(idx.count().unwrap(), 1);
    idx.remove(&e.id).unwrap();
    assert_eq!(idx.count().unwrap(), 0);
    assert!(idx.search("夏天", 10).unwrap().is_empty());
}
