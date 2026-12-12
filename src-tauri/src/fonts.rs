//! 系统已安装中文字体族的枚举。
//!
//! 为什么走 CoreText 而不是翻字体目录：macOS 把中文字体藏在哪里由系统决定
//! （PingFang 在 `/System/Library/AssetsV2/...` 的资产目录里，宋体在黑体在
//! `/System/Library/Fonts/Supplemental` 里，用户字体又在 `~/Library/Fonts`），
//! 目录结构会随系统版本搬来搬去，而 `CTFontManagerCopyAvailableFontFamilyNames`
//! 是唯一权威清单，装了多少个就返回多少个。
//!
//! 是不是「中文字体」不看名字猜，看字形：把「一 个 们 这 说」交给该字体排，
//! 五个字形都有才算。用简体专用的「个 们 这 说」当探针，日文/韩文字体
//! 通常只覆盖传承汉字，会被挡在外面。

use std::ffi::{c_char, c_void, CString};
use std::sync::OnceLock;

type CFTypeRef = *mut c_void;
type CFStringRef = *const c_void;
type CFArrayRef = *const c_void;
type CFIndex = isize;
type CFStringEncoding = u32;
type CGFloat = f64;
type CTFontRef = *mut c_void;

/// `kCFStringEncodingUTF8`
const UTF8: CFStringEncoding = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> *const c_void;
    fn CFStringGetLength(s: CFStringRef) -> CFIndex;
    fn CFStringGetMaximumSizeForEncoding(len: CFIndex, enc: CFStringEncoding) -> CFIndex;
    fn CFStringGetCString(
        s: CFStringRef,
        buf: *mut c_char,
        size: CFIndex,
        enc: CFStringEncoding,
    ) -> bool;
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        s: *const c_char,
        enc: CFStringEncoding,
    ) -> CFStringRef;
    fn CFRelease(cf: CFTypeRef);
}

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    fn CTFontManagerCopyAvailableFontFamilyNames() -> CFArrayRef;
    fn CTFontCreateWithName(name: CFStringRef, size: CGFloat, matrix: *const c_void) -> CTFontRef;
    fn CTFontGetGlyphsForCharacters(
        font: CTFontRef,
        chars: *const u16,
        glyphs: *mut u16,
        count: CFIndex,
    ) -> bool;
}

/// 探针字：一 个 们 这 说。后四个只在简体里有，能把日韩字体筛掉。
const PROBE: [u16; 5] = [0x4E00, 0x4E2A, 0x4EEC, 0x8FD9, 0x8BF4];

/// 枚举失败时的兜底清单（正常情况下走不到这里）
pub const FALLBACK_FONTS: [&str; 8] = [
    "PingFang SC",
    "Songti SC",
    "Heiti SC",
    "Kaiti SC",
    "Hiragino Sans GB",
    "STSong",
    "Yuanti SC",
    "Arial Unicode MS",
];

/// 系统里所有能排中文的字体族，按不区分大小写排好序。只算一次，之后走缓存。
pub fn installed_chinese_families() -> &'static [String] {
    static CACHE: OnceLock<Vec<String>> = OnceLock::new();
    CACHE.get_or_init(enumerate)
}

fn enumerate() -> Vec<String> {
    let mut out = Vec::new();
    // SAFETY：这批 CF/CT 函数都是纯读取；拿到的对象按 create 规则由我们 release。
    unsafe {
        let array = CTFontManagerCopyAvailableFontFamilyNames();
        if array.is_null() {
            return out;
        }
        for i in 0..CFArrayGetCount(array) {
            let raw = CFArrayGetValueAtIndex(array, i) as CFStringRef;
            if raw.is_null() {
                continue;
            }
            let Some(name) = cf_string_to_owned(raw) else {
                continue;
            };
            if is_pickable(&name) && renders_chinese(&name) {
                out.push(name);
            }
        }
        CFRelease(array as CFTypeRef);
    }
    out.sort_by_key(|s| s.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}

/// 点开头的、含 `?` 的（未命名占位）、空名字都不适合出现在下拉框里
fn is_pickable(name: &str) -> bool {
    let t = name.trim();
    !t.is_empty() && !t.starts_with('.') && !t.contains('?') && !t.contains('\u{0}')
}

fn renders_chinese(family: &str) -> bool {
    let Ok(c) = CString::new(family) else {
        return false;
    };
    // SAFETY：CString 保证以 NUL 结尾；CT/CF 返回的对象都由下面 release。
    unsafe {
        let name = CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8);
        if name.is_null() {
            return false;
        }
        let font = CTFontCreateWithName(name, 13.0, std::ptr::null());
        CFRelease(name as CFTypeRef);
        if font.is_null() {
            return false;
        }
        let mut glyphs = [0u16; PROBE.len()];
        let all_covered =
            CTFontGetGlyphsForCharacters(font, PROBE.as_ptr(), glyphs.as_mut_ptr(), 5);
        CFRelease(font as CFTypeRef);
        all_covered && glyphs.iter().all(|g| *g != 0)
    }
}

unsafe fn cf_string_to_owned(s: CFStringRef) -> Option<String> {
    let len = CFStringGetLength(s);
    let max = CFStringGetMaximumSizeForEncoding(len, UTF8) + 1;
    if max <= 1 {
        return None;
    }
    let mut buf = vec![0u8; max as usize];
    if !CFStringGetCString(s, buf.as_mut_ptr() as *mut c_char, max, UTF8) {
        return None;
    }
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    String::from_utf8(buf[..end].to_vec()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_system_chinese_fonts() {
        let list = installed_chinese_families();
        assert!(!list.is_empty(), "系统里至少有苹方，不该枚举出空表");
        for must in ["PingFang SC", "Songti SC", "Hiragino Sans GB"] {
            assert!(
                list.iter().any(|f| f == must),
                "缺少系统中文字体 {must}，实际拿到 {} 个",
                list.len()
            );
        }
    }

    #[test]
    fn skips_hidden_and_unnamed_families() {
        let list = installed_chinese_families();
        assert!(
            list.iter().all(|f| !f.starts_with('.') && !f.contains('?')),
            "点开头的内部字体与未命名占位不该出现"
        );
    }

    #[test]
    fn sorted_and_unique() {
        let list = installed_chinese_families();
        let mut sorted = list.to_vec();
        sorted.sort_by_key(|s| s.to_lowercase());
        assert_eq!(list, sorted.as_slice());
        let unique: Vec<&String> = {
            let mut v: Vec<&String> = list.iter().collect();
            v.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            v
        };
        assert_eq!(unique.len(), list.len(), "不该有重复字体族");
    }

    #[test]
    fn probe_rejects_a_latin_only_font() {
        assert!(!renders_chinese("Helvetica Neue"), "拉丁字体不该通过中文字形探针");
        assert!(!renders_chinese("NoSuchFontFamily-xyz"));
    }
}
