//! 图像管线：EXIF 方向校正 → 长边 ≤1920 → JPEG q90，丢弃元数据。
//!
//! 不重编码的快路径很重要：已经合规的 JPEG 原样复制，避免二次损失与无谓 CPU。

use crate::error::{AppError, Result};
use ::image::codecs::jpeg::JpegEncoder;
use ::image::{DynamicImage, ImageFormat};
use std::io::Cursor;

pub const MAX_EDGE: u32 = 1920;
pub const JPEG_QUALITY: u8 = 90;

pub struct ProcessedImage {
    pub bytes: Vec<u8>,
    pub ext: &'static str,
    pub width: u32,
    pub height: u32,
    /// 是否真的重编码过；false 表示原样复制
    pub reencoded: bool,
    /// 无法满足约束时的说明（例如超大 GIF 保留动画不缩放）
    pub warning: Option<String>,
}

fn dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    let reader = ::image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| AppError::Image(format!("无法识别图片格式：{e}")))?;
    reader
        .into_dimensions()
        .map_err(|e| AppError::Image(format!("读取图片尺寸失败：{e}")))
}

/// EXIF Orientation，1 = 正常。读不到就当 1。
fn exif_orientation(bytes: &[u8]) -> u32 {
    let mut cur = Cursor::new(bytes);
    let exif = match exif::Reader::new().read_from_container(&mut cur) {
        Ok(e) => e,
        Err(_) => return 1,
    };
    exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|f| f.value.get_uint(0))
        .unwrap_or(1)
}

fn apply_orientation(img: DynamicImage, orientation: u32) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

fn encode_jpeg(img: &DynamicImage) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(512 * 1024);
    let mut enc = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    enc.encode_image(img)
        .map_err(|e| AppError::Image(format!("JPEG 编码失败：{e}")))?;
    Ok(out)
}

/// 主入口：输入原始字节，输出可直接落盘的附件字节。
pub fn process(bytes: &[u8]) -> Result<ProcessedImage> {
    let format = ::image::guess_format(bytes)
        .map_err(|e| AppError::Image(format!("未知图片格式：{e}")))?;
    let (w, h) = dimensions(bytes)?;

    // GIF：保留动画。image crate 只能逐帧处理，重编码等于毁掉动画，
    // 所以超限时原样保留并给出提示，而不是偷偷变成静态图。
    if format == ImageFormat::Gif {
        let warning = if w.max(h) > MAX_EDGE {
            Some(format!("GIF 为 {w}×{h}，超过 {MAX_EDGE} 长边限制；为保留动画未缩放"))
        } else {
            None
        };
        return Ok(ProcessedImage {
            bytes: bytes.to_vec(),
            ext: "gif",
            width: w,
            height: h,
            reencoded: false,
            warning,
        });
    }

    let orientation = exif_orientation(bytes);
    let within = w.max(h) <= MAX_EDGE;

    // 快路径：合规 JPEG 且无旋转需求 → 原样复制
    if format == ImageFormat::Jpeg && within && orientation == 1 {
        return Ok(ProcessedImage {
            bytes: bytes.to_vec(),
            ext: "jpg",
            width: w,
            height: h,
            reencoded: false,
            warning: None,
        });
    }

    let img = ::image::load_from_memory_with_format(bytes, format)
        .map_err(|e| AppError::Image(format!("解码失败：{e}")))?;
    let img = apply_orientation(img, orientation);

    let (iw, ih) = (img.width(), img.height());
    let long = iw.max(ih);
    let img = if long > MAX_EDGE {
        let ratio = MAX_EDGE as f32 / long as f32;
        let nw = ((iw as f32 * ratio).round() as u32).max(1);
        let nh = ((ih as f32 * ratio).round() as u32).max(1);
        img.resize(nw, nh, ::image::imageops::FilterType::Lanczos3)
    } else {
        img
    };

    let (ow, oh) = (img.width(), img.height());
    Ok(ProcessedImage {
        bytes: encode_jpeg(&img)?,
        ext: "jpg",
        width: ow,
        height: oh,
        reencoded: true,
        warning: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big_jpeg(w: u32, h: u32) -> Vec<u8> {
        let mut img = DynamicImage::new_rgb8(w, h);
        // 加一点噪声，避免纯色被压成几百字节导致「体积下降」断言失去意义
        for (x, y, px) in img.as_mut_rgb8().unwrap().enumerate_pixels_mut() {
            let v = ((x / 7 + y / 5) % 255) as u8;
            *px = ::image::Rgb([v, v.wrapping_add(40), 200u8.wrapping_sub(v / 3)]);
        }
        let mut out = Vec::new();
        let mut enc = JpegEncoder::new_with_quality(&mut out, 95);
        enc.encode_image(&img).unwrap();
        out
    }

    #[test]
    fn v1_large_jpeg_is_downscaled_to_1920() {
        let src = big_jpeg(4000, 3000);
        assert!(src.len() > 100_000, "测试源图应足够大");
        let out = process(&src).unwrap();
        assert_eq!(out.width.max(out.height), MAX_EDGE);
        assert_eq!((out.width, out.height), (1920, 1440));
        assert_eq!(out.ext, "jpg");
        assert!(out.reencoded);
        assert!(out.bytes.len() < src.len(), "体积必须下降");
        // 产物必须真的是 JPEG
        assert_eq!(::image::guess_format(&out.bytes).unwrap(), ImageFormat::Jpeg);
        assert_eq!(dimensions(&out.bytes).unwrap(), (1920, 1440));
    }

    #[test]
    fn compliant_jpeg_is_copied_verbetim() {
        let src = big_jpeg(800, 600);
        let out = process(&src).unwrap();
        assert!(!out.reencoded, "合规 JPEG 不应重编码");
        assert_eq!(out.bytes, src);
        assert_eq!((out.width, out.height), (800, 600));
    }

    #[test]
    fn png_becomes_jpeg() {
        let img = DynamicImage::new_rgba8(640, 480);
        let mut png = Vec::new();
        img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();
        let out = process(&png).unwrap();
        assert_eq!(out.ext, "jpg");
        assert_eq!(::image::guess_format(&out.bytes).unwrap(), ImageFormat::Jpeg);
    }

    #[test]
    fn non_image_input_is_rejected() {
        assert!(process(b"not an image at all").is_err());
    }
}
