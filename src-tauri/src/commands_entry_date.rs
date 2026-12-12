//! 改日记日期。
//!
//! 日期是 id 的一部分（`2026-12-12-01`），所以改日期等于换 id：文件、附件目录、
//! 云端周历史目录、索引行、版本记录五处都得跟着搬，漏一处就会出现「日记在，
//! 附件丢了」「历史面板空了」这种半残状态。因此这件事只有这一个入口。

use crate::commands_entry::{read_entry, stat_of};
use crate::entry::{self, Entry};
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::index::Index;
use crate::state::AppState;
use std::path::Path;
use tauri::State;

/// 目录搬家：源不存在就什么也不做（没有附件/没有历史是常态）
fn move_dir(src: &Path, dst: &Path) -> Result<()> {
    if !src.is_dir() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        fsutil::ensure_dir(parent)?;
    }
    std::fs::rename(src, dst).map_err(|e| AppError::io("移动目录失败", e))
}

/// 把 `id` 挪到 `date` 下，返回改写后的条目。同时维护索引与版本记录。
pub(crate) fn reassign(root: &Path, index: &mut Index, id: &str, date: &str) -> Result<Entry> {
    let old_path = entry::entry_path(root, id)?;
    if !old_path.exists() {
        return Err(AppError::NotFound(id.to_string()));
    }
    let (old_date, _) = entry::parse_id(id)?;
    let mut entry = read_entry(&old_path)?;
    if old_date == date {
        return Ok(entry);
    }

    let new_id = entry::make_id(date, entry::next_seq(root, date)?)?;
    entry.id = new_id.clone();
    entry.date = date.to_string();
    entry.updated = entry::now_iso();

    let new_path = entry::entry_path(root, &new_id)?;
    if let Some(parent) = new_path.parent() {
        fsutil::ensure_dir(parent)?;
    }
    fsutil::atomic_write(&new_path, entry::render(&entry)?.as_bytes())?;

    // 附件与云端周历史都按 id 建目录，一起搬走；旧文件是同一篇日记搬家，不进回收站
    move_dir(
        &entry::assets_dir(root, id)?,
        &entry::assets_dir(root, &new_id)?,
    )?;
    move_dir(
        &crate::history::history_dir(root, id)?,
        &crate::history::history_dir(root, &new_id)?,
    )?;
    std::fs::remove_file(&old_path).map_err(|e| AppError::io("删除原文件失败", e))?;

    let (mtime, size) = stat_of(&new_path)?;
    index.remove(id)?;
    index.relabel_versions(id, &new_id)?;
    index.upsert_entry(&entry, &new_path.to_string_lossy(), mtime, size)?;
    Ok(entry)
}

#[tauri::command]
pub async fn change_entry_date(
    state: State<'_, AppState>,
    id: String,
    date: String,
) -> Result<Entry> {
    let root = state.root()?;
    state.with_index(|index| reassign(&root, index, &id, &date))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vividiary-move-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(entry::entries_dir(&dir).join("2026")).unwrap();
        dir
    }

    /// 版本内容落在文件里，测试也给一个独立目录
    fn blob_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vividiary-blob-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_entry(root: &Path, id: &str) -> Entry {
        let e = Entry {
            id: id.into(),
            date: entry::parse_id(id).unwrap().0,
            title: "旧标题".into(),
            created: "2026-01-05T10:00:00+08:00".into(),
            updated: "2026-01-05T10:00:00+08:00".into(),
            attachments: vec![],
            body: "正文".into(),
        };
        let path = entry::entry_path(root, id).unwrap();
        fsutil::atomic_write(&path, entry::render(&e).unwrap().as_bytes()).unwrap();
        e
    }

    #[test]
    fn moving_date_carries_file_assets_history_and_versions() {
        let root = temp_root("all");
        let id = "2026-01-05-01";
        let old = write_entry(&root, id);

        // 附件与云端周历史都挂在旧 id 下
        let assets = entry::assets_dir(&root, id).unwrap();
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(assets.join("a.jpg"), b"x").unwrap();
        let hist = crate::history::history_dir(&root, id).unwrap();
        std::fs::create_dir_all(&hist).unwrap();
        std::fs::write(hist.join("2026-W02.md"), b"old").unwrap();

        let mut index = Index::open_memory().unwrap();
        index.upsert_entry(&old, "/x", 1, 10).unwrap();
        crate::versions::snapshot(index.conn(), &blob_dir("all"), id, "正文").unwrap();

        let moved = reassign(&root, &mut index, id, "2025-03-04").unwrap();
        assert_eq!(moved.id, "2025-03-04-01");
        assert_eq!(moved.date, "2025-03-04");
        assert_eq!(moved.body, "正文", "正文要原样带过去");

        assert!(!entry::entry_path(&root, id).unwrap().exists(), "旧文件要删掉");
        assert!(entry::entry_path(&root, &moved.id).unwrap().exists());
        assert!(entry::assets_dir(&root, &moved.id).unwrap().join("a.jpg").is_file());
        assert!(crate::history::history_dir(&root, &moved.id)
            .unwrap()
            .join("2026-W02.md")
            .is_file());

        assert_eq!(index.all_ids().unwrap(), vec![moved.id.clone()]);
        assert_eq!(crate::versions::count(index.conn(), id).unwrap(), 0);
        assert_eq!(crate::versions::count(index.conn(), &moved.id).unwrap(), 1);
    }

    #[test]
    fn same_date_is_a_noop() {
        let root = temp_root("noop");
        let id = "2026-01-05-01";
        write_entry(&root, id);
        let mut index = Index::open_memory().unwrap();
        let same = reassign(&root, &mut index, id, "2026-01-05").unwrap();
        assert_eq!(same.id, id);
        assert!(entry::entry_path(&root, id).unwrap().exists());
    }

    #[test]
    fn second_entry_on_the_same_day_gets_next_seq() {
        let root = temp_root("seq");
        write_entry(&root, "2026-01-05-01");
        write_entry(&root, "2026-01-05-02");
        let mut index = Index::open_memory().unwrap();
        let moved = reassign(&root, &mut index, "2026-01-05-02", "2025-03-04").unwrap();
        assert_eq!(moved.id, "2025-03-04-01");
        let again = reassign(&root, &mut index, "2026-01-05-01", "2025-03-04").unwrap();
        assert_eq!(again.id, "2025-03-04-02", "同一天第二篇要顺延序号");
    }
}
