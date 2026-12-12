//! Markdown → 纯文本：只给检索用的，展示永远用原文件。

/// 索引正文前把 Markdown 标记剥掉，避免 `**` / `[]()` 干扰片段可读性。
pub fn plain_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '#' | '*' | '_' | '`' | '>' | '~' => {}
            '[' => {
                // [text](url) 只留 text
                let mut text = String::new();
                while let Some(&n) = chars.peek() {
                    if n == ']' {
                        let _ = chars.next();
                        break;
                    }
                    text.push(n);
                    let _ = chars.next();
                }
                out.push_str(&text);
                if chars.peek() == Some(&'(') {
                    let _ = chars.next();
                    for n in chars.by_ref() {
                        if n == ')' {
                            break;
                        }
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}
