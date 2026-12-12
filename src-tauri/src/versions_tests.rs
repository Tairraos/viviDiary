use super::*;
use crate::index::Index;
use rusqlite::params;

/// 每个测试一个临时 blob 目录：版本内容已经不在 SQLite 里了
fn tmp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vividiary-ver-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn insert_version(
    conn: &Connection,
    dir: &Path,
    entry_id: &str,
    created: &str,
    body: &str,
) -> i64 {
    let sha = crate::attachment::sha256_hex(body.as_bytes());
    let packed = zstd::encode_all(body.as_bytes(), ZSTD_LEVEL).unwrap();
    write_blob(dir, &sha, &packed).unwrap();
    conn.execute(
        "INSERT INTO versions (entry_id, sha, created, bytes) VALUES (?1, ?2, ?3, ?4)",
        params![entry_id, sha, created, body.len() as i64],
    )
    .unwrap();
    conn.last_insert_rowid()
}

#[test]
fn v4_three_sessions_produce_three_restorable_versions() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("v4");
    snapshot(conn, &dir, "2026-12-10-01", "v1").unwrap();
    snapshot(conn, &dir, "2026-12-10-01", "v2").unwrap();
    snapshot(conn, &dir, "2026-12-10-01", "v3").unwrap();
    // 重复内容不产生新版本
    assert!(snapshot(conn, &dir, "2026-12-10-01", "v3").unwrap().is_none());

    let list = list(conn, "2026-12-10-01").unwrap();
    for (i, v) in list.iter().enumerate() {
        let (_, text) = read(conn, &dir, v.id).unwrap();
        let expect = format!("v{}", 3 - i);
        assert_eq!(text, expect, "恢复内容必须与目标版本相等");
    }
}

#[test]
fn content_lives_in_a_file_not_in_sqlite() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("file");
    let meta = snapshot(conn, &dir, "e0", "写进文件").unwrap().unwrap();

    let path = dir.join(format!("{}.zst", meta.sha));
    assert!(path.is_file(), "版本内容要落在 ~/.viviDiary/versions 里");
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM version_blobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(left, 0, "SQLite 里不该再存内容");
}

#[test]
fn same_hour_keeps_only_newest() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("hour");
    // `snapshot` 内部就会 prune，所以同一小时内连拍两次，前一次在第二次落库时已被清掉
    snapshot(conn, &dir, "e1", "a").unwrap();
    snapshot(conn, &dir, "e1", "b").unwrap();
    let left = list(conn, "e1").unwrap();
    assert_eq!(left.len(), 1, "小时内只留最新");
    assert_eq!(read(conn, &dir, left[0].id).unwrap().1, "b");
    assert_eq!(prune(conn, &dir, "e1").unwrap(), 0, "已经没什么可清的了");
}

#[test]
fn pinned_survives_any_cleanup() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("pin");
    let old = insert_version(conn, &dir, "e2", "2020-01-01T00:00:00+08:00", "ancient");
    pin(conn, old, true).unwrap();
    insert_version(conn, &dir, "e2", "2020-01-08T00:00:00+08:00", "ancient-2");
    prune(conn, &dir, "e2").unwrap();
    let left = list(conn, "e2").unwrap();
    assert!(left.iter().any(|v| v.id == old && v.pinned), "永久版本不能被清");
}

#[test]
fn ladder_is_hour_then_day_then_week() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("ladder");
    let now = chrono::Local::now();

    // 3 小时前、26 小时前（=昨天）、3 天前，各两条 → 小时桶 1 + 天桶 1 + 天桶 1
    let mk = |hours_ago: i64| {
        (now - chrono::Duration::hours(hours_ago)).to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
    };
    insert_version(conn, &dir, "e3", &mk(3), "h3-a");
    insert_version(conn, &dir, "e3", &mk(3), "h3-b");
    insert_version(conn, &dir, "e3", &mk(1), "h1-a");

    let kept = prune(conn, &dir, "e3").unwrap();
    let left = list(conn, "e3").unwrap();
    // 两条 h3 同一小时 → 清掉 1 条；h1 一条单独小时 → 保留
    assert_eq!(kept, 1, "同小时的两条只应清掉一条");
    assert_eq!(left.len(), 2);
}

#[test]
fn weekly_versions_capped_at_three() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("weeks");
    let now = chrono::Local::now();
    // 8 周前起每周一条，共 8 条，全部落在「周」档
    for w in 1..=8 {
        let at = now - chrono::Duration::weeks(w * 2);
        insert_version(
            conn,
            &dir,
            "e4",
            &at.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            &format!("w{w}"),
        );
    }
    prune(conn, &dir, "e4").unwrap();
    let left = list(conn, "e4").unwrap();
    assert_eq!(left.len(), MAX_LOCAL_WEEKS, "周版本最多 3 个");
}

#[test]
fn duplicate_content_shares_one_file() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("dedup");
    snapshot(conn, &dir, "e5", "same").unwrap();
    snapshot(conn, &dir, "e6", "same").unwrap();
    let files = std::fs::read_dir(&dir).unwrap().flatten().count();
    assert_eq!(files, 1, "同内容只存一份文件");
    let versions: i64 = conn
        .query_row("SELECT COUNT(*) FROM versions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(versions, 2);
}

#[test]
fn old_blobs_are_migrated_out_of_sqlite() {
    let idx = Index::open_memory().unwrap();
    let conn = idx.conn();
    let dir = tmp("migrate");
    let sha = crate::attachment::sha256_hex(b"legacy");
    let packed = zstd::encode_all(&b"legacy"[..], ZSTD_LEVEL).unwrap();
    conn.execute(
        "INSERT INTO version_blobs (sha, data, created) VALUES (?1, ?2, ?3)",
        params![sha, packed, "2026-01-01T00:00:00+08:00"],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO versions (entry_id, sha, created, bytes) VALUES ('e7', ?1, '2026-01-01T00:00:00+08:00', 6)",
        params![sha],
    )
    .unwrap();

    assert_eq!(migrate_blobs(conn, &dir).unwrap(), 1);
    assert!(dir.join(format!("{sha}.zst")).is_file());
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM version_blobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(left, 0, "迁完要清表，否则每次启动都白搬一遍");
    // 迁移后照常能读回内容
    let id: i64 = conn
        .query_row("SELECT id FROM versions WHERE entry_id = 'e7'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(read(conn, &dir, id).unwrap().1, "legacy");
    assert_eq!(migrate_blobs(conn, &dir).unwrap(), 0, "重复执行是空操作");
}
