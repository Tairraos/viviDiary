//! 附件落盘：`<两位序号>-<sha256 前 8 位>.<ext>`，同目录同内容只存一份。

use crate::entry::Attachment;
use crate::error::{AppError, Result};
use crate::fs as fsutil;
use crate::image;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_VIDEO_BYTES: u64 = 500 * 1024 * 1024;

const VIDEO_EXT: [&str; 4] = ["mp4", "mov", "m4v", "webm"];

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

pub fn short_hash(bytes: &[u8]) -> String {
    sha256_hex(bytes)[..8].to_string()
}

pub fn kind_of(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if VIDEO_EXT.contains(&ext.as_str()) {
        "video"
    } else {
        "image"
    }
}

/// 从已有附件里推出下一个序号（从 1 开始）。
pub fn next_ordinal(existing: &[Attachment]) -> u32 {
    existing
        .iter()
        .filter_map(|a| a.file.split('-').next()?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1
}

pub fn file_name(ordinal: u32, hash8: &str, ext: &str) -> String {
    format!("{ordinal:02}-{hash8}.{ext}")
}

/// 目录里是否已有同内容文件（同 hash8 即视为同内容）。
pub fn find_duplicate(dir: &Path, hash8: &str) -> Option<String> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let stem = name.split_once('-').map(|(_, r)| r).unwrap_or("");
        if stem.starts_with(hash8) {
            return Some(name);
        }
    }
    None
}

/// 图片：压缩后落盘。返回 front-matter 用的 Attachment 与处理提示。
pub fn ingest_image(
    dir: &Path,
    existing: &[Attachment],
    bytes: &[u8],
) -> Result<(Attachment, Vec<String>)> {
    let mut notes = Vec::new();
    let processed = image::process(bytes)?;
    if let Some(w) = processed.warning.clone() {
        notes.push(w);
    }

    let hash8 = short_hash(&processed.bytes);
    if let Some(name) = find_duplicate(dir, &hash8) {
        notes.push("相同内容已存在，复用原附件".into());
        return Ok((
            Attachment {
                file: name,
                kind: "image".into(),
                width: Some(processed.width),
                height: Some(processed.height),
                size: Some(processed.bytes.len() as u64),
            },
            notes,
        ));
    }

    fsutil::ensure_dir(dir)?;
    let name = file_name(next_ordinal(existing), &hash8, processed.ext);
    fsutil::atomic_write(&dir.join(&name), &processed.bytes)?;

    Ok((
        Attachment {
            file: name,
            kind: "image".into(),
            width: Some(processed.width),
            height: Some(processed.height),
            size: Some(processed.bytes.len() as u64),
        },
        notes,
    ))
}

/// 视频：原样复制不转码。超 500MB 直接拒绝，避免把 iCloud 配额吃穿。
pub fn ingest_video(
    dir: &Path,
    existing: &[Attachment],
    src: &Path,
) -> Result<(Attachment, Vec<String>)> {
    let meta = fs::metadata(src).map_err(|e| AppError::io("读取视频文件失败", e))?;
    if meta.len() > MAX_VIDEO_BYTES {
        return Err(AppError::Invalid(format!(
            "视频 {:.1}MB 超过 500MB 上限：{}",
            meta.len() as f64 / 1_048_576.0,
            src.display()
        )));
    }
    let bytes = fs::read(src).map_err(|e| AppError::io("读取视频失败", e))?;
    let hash8 = short_hash(&bytes);
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("mp4")
        .to_lowercase();

    let mut notes = Vec::new();
    if let Some(name) = find_duplicate(dir, &hash8) {
        notes.push("相同内容已存在，复用原附件".into());
        return Ok((
            Attachment {
                file: name,
                kind: "video".into(),
                width: None,
                height: None,
                size: Some(bytes.len() as u64),
            },
            notes,
        ));
    }

    fsutil::ensure_dir(dir)?;
    let name = file_name(next_ordinal(existing), &hash8, &ext);
    fsutil::atomic_write(&dir.join(&name), &bytes)?;
    Ok((
        Attachment {
            file: name,
            kind: "video".into(),
            width: None,
            height: None,
            size: Some(bytes.len() as u64),
        },
        notes,
    ))
}

/// 按扩展名分派：视频走复制，其余一律当图片处理（非图片会解码失败并报错）。
pub fn ingest_path(dir: &Path, existing: &[Attachment], src: &Path) -> Result<(Attachment, Vec<String>)> {
    if kind_of(src) == "video" {
        ingest_video(dir, existing, src)
    } else {
        let bytes = fs::read(src).map_err(|e| AppError::io("读取文件失败", e))?;
        ingest_image(dir, existing, &bytes)
    }
}

/// 删除附件文件：搬进回收站，30 天内可恢复。
pub fn remove_file(trash_root: &Path, dir: &Path, name: &str) -> Result<()> {
    if name.contains('/') || name.contains("..") {
        return Err(AppError::Invalid(format!("附件名不合法：{name}")));
    }
    let path = dir.join(name);
    if path.exists() {
        fsutil::move_to_trash(trash_root, &path)?;
    }
    Ok(())
}

pub fn path_of(dir: &Path, name: &str) -> Result<PathBuf> {
    if name.contains('/') || name.contains("..") {
        return Err(AppError::Invalid(format!("附件名不合法：{name}")));
    }
    Ok(dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vividiary-att-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn jpeg_bytes() -> Vec<u8> {
        use ::image::codecs::jpeg::JpegEncoder;
        let img = ::image::DynamicImage::new_rgb8(64, 48);
        let mut out = Vec::new();
        let mut enc = JpegEncoder::new_with_quality(&mut out, 90);
        enc.encode_image(&img).unwrap();
        out
    }

    #[test]
    fn naming_uses_ordinal_and_hash() {
        assert_eq!(file_name(1, "a1b2c3d4", "jpg"), "01-a1b2c3d4.jpg");
        assert_eq!(file_name(12, "ffffffff", "mp4"), "12-ffffffff.mp4");
    }

    #[test]
    fn next_ordinal_counts_from_existing() {
        let list = vec![
            Attachment {
                file: "01-aaaaaaaa.jpg".into(),
                kind: "image".into(),
                width: None,
                height: None,
                size: None,
            },
            Attachment {
                file: "03-bbbbbbbb.mp4".into(),
                kind: "video".into(),
                width: None,
                height: None,
                size: None,
            },
        ];
        assert_eq!(next_ordinal(&list), 4);
        assert_eq!(next_ordinal(&[]), 1);
    }

    #[test]
    fn identical_content_is_stored_once() {
        let dir = temp_dir("dedupe");
        let src = jpeg_bytes();
        let (a1, _) = ingest_image(&dir, &[], &src).unwrap();
        let (a2, notes) = ingest_image(&dir, std::slice::from_ref(&a1), &src).unwrap();
        assert_eq!(a1.file, a2.file, "同内容必须复用同一文件");
        assert!(notes.iter().any(|n| n.contains("复用")));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }

    #[test]
    fn removal_goes_to_trash() {
        let dir = temp_dir("remove");
        let trash = dir.join("_trash");
        let src = jpeg_bytes();
        let (att, _) = ingest_image(&dir, &[], &src).unwrap();
        assert!(dir.join(&att.file).exists());
        remove_file(&trash, &dir, &att.file).unwrap();
        assert!(!dir.join(&att.file).exists());
    }

    #[test]
    fn path_traversal_is_rejected() {
        let dir = temp_dir("traversal");
        assert!(remove_file(&dir, &dir, "../../etc/passwd").is_err());
        assert!(path_of(&dir, "../x").is_err());
    }
}
