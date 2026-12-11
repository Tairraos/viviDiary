use super::*;
use crate::index::Index;

#[test]
fn v4_three_sessions_produce_three_restorable_versions() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    snapshot(conn, "2026-12-10-01", "v1").unwrap();
    snapshot(conn, "2026-12-10-01", "v2").unwrap();
    snapshot(conn, "2026-12-10-01", "v3").unwrap();
    // 重复内容不产生新版本
    assert!(snapshot(conn, "2026-12-10-01", "v3").unwrap().is_none());
    assert_eq!(count(conn, "2026-12-10-01").unwrap(), 3);

    let list = list(conn, "2026-12-10-01").unwrap();
    for (i, v) in list.iter().enumerate() {
        let (_, text) = read(conn, v.id).unwrap();
        let expect = format!("v{}", 3 - i);
        assert_eq!(text, expect, "恢复内容必须与目标版本相等");
    }
}

#[test]
fn prune_keeps_pinned_and_recent() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    snapshot(conn, "e1", "a").unwrap();
    snapshot(conn, "e1", "b").unwrap();
    let first = list(conn, "e1").unwrap();
    pin(conn, first[0].id, true).unwrap();
    let removed = prune(conn, "e1").unwrap();
    assert_eq!(removed, 0, "24h 内的版本全部保留");
    let after = list(conn, "e1").unwrap();
    assert!(after.iter().any(|v| v.pinned));
}

#[test]
fn duplicate_content_shares_one_blob() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    snapshot(conn, "e2", "same").unwrap();
    snapshot(conn, "e3", "same").unwrap();
    let blobs: i64 = conn
        .query_row("SELECT COUNT(*) FROM version_blobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(blobs, 1, "同内容只存一份 blob");
    let versions: i64 = conn
        .query_row("SELECT COUNT(*) FROM versions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(versions, 2);
}
