//! Sửa nhanh một đoạn chữ vừa sao chép: đổi hoa thường, bỏ dấu, dọn khoảng trắng.

use crate::cliphist::one_line;
use crate::i18n::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTool {
    Upper,
    Lower,
    Title,
    Sentence,
    NoAccents,
    OneLine,
    Tidy,
    Unique,
}

impl TextTool {
    pub const ALL: [TextTool; 8] = [
        TextTool::Upper,
        TextTool::Lower,
        TextTool::Title,
        TextTool::Sentence,
        TextTool::NoAccents,
        TextTool::OneLine,
        TextTool::Tidy,
        TextTool::Unique,
    ];

    pub fn label(self) -> Text {
        match self {
            TextTool::Upper => Text::new("UPPERCASE", "CHỮ HOA"),
            TextTool::Lower => Text::new("lowercase", "chữ thường"),
            TextTool::Title => Text::new("Each Word", "Hoa Đầu Từ"),
            TextTool::Sentence => Text::new("Sentence", "Hoa đầu câu"),
            TextTool::NoAccents => Text::new("No accents", "Bỏ dấu"),
            TextTool::OneLine => Text::new("One line", "Gộp 1 dòng"),
            TextTool::Tidy => Text::new("Tidy spaces", "Gọn dấu cách"),
            TextTool::Unique => Text::new("Drop repeats", "Bỏ dòng trùng"),
        }
    }

    pub fn apply(self, text: &str) -> String {
        match self {
            TextTool::Upper => text.to_uppercase(),
            TextTool::Lower => text.to_lowercase(),
            TextTool::Title => title(text),
            TextTool::Sentence => sentence(text),
            TextTool::NoAccents => text.chars().filter_map(without_accent).collect(),
            TextTool::OneLine => one_line(text),
            TextTool::Tidy => tidy(text),
            TextTool::Unique => unique(text),
        }
    }
}

/// The first six operations use standard encodings, the rest operate on lines.
pub fn transform(index: usize, input: &str) -> Option<String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    if input.is_empty() || input.len() > 65536 {
        return None;
    }
    Some(match index {
        0 | 1 => {
            let value = serde_json::from_str::<serde_json::Value>(input).ok()?;
            if index == 0 {
                serde_json::to_string_pretty(&value).ok()?
            } else {
                serde_json::to_string(&value).ok()?
            }
        }
        2 => STANDARD.encode(input),
        3 => String::from_utf8(STANDARD.decode(input.trim()).ok()?).ok()?,
        4 => crate::urlenc::encode(input),
        5 => {
            let mut bytes = input.bytes();
            let mut out = Vec::new();
            while let Some(b) = bytes.next() {
                out.push(if b == b'%' {
                    let high = (bytes.next()? as char).to_digit(16)?;
                    let low = (bytes.next()? as char).to_digit(16)?;
                    (high * 16 + low) as u8
                } else {
                    b
                });
            }
            String::from_utf8(out).ok()?
        }
        6 => input.trim().to_owned(),
        7 => {
            let mut lines: Vec<_> = input.lines().collect();
            lines.sort();
            lines.join("\n")
        }
        8 => TextTool::Unique.apply(input),
        9 => TextTool::Upper.apply(input),
        10 => TextTool::Lower.apply(input),
        11 => TextTool::OneLine.apply(input),
        _ => return None,
    })
}

#[test]
fn developer_text_tools_roundtrip_and_reject_bad_input() {
    for op in [2, 4] {
        let s = "Nami + 100% • 日本";
        assert_eq!(transform(op + 1, &transform(op, s).unwrap()).as_deref(), Some(s));
    }
    for (op, bad) in [(0, "{"), (3, "***"), (5, "%"), (5, "%FF"), (5, "%aZ")] {
        assert!(transform(op, bad).is_none());
    }
    assert_eq!(transform(7, "b\na").unwrap(), "a\nb");
    assert_eq!(transform(1, "[1, 2]").unwrap(), "[1,2]");
}

fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36F}').contains(&c)
}

fn title(text: &str) -> String {
    let mut start = true;
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        if start && c.is_alphanumeric() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = !(c.is_alphanumeric() || is_mark(c) || matches!(c, '\'' | '’'));
    }
    out
}

/// Câu mới bắt đầu ở đầu dòng, và sau ". ", "! ", "? " (dấu chấm trong "1.500"
/// hay "a.vn" không kết thúc câu).
fn sentence(text: &str) -> String {
    let mut start = true;
    let mut ended = false;
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        if c == '\n' || (ended && c.is_whitespace()) {
            start = true;
        }
        ended = matches!(c, '.' | '!' | '?' | '…');
        if start && c.is_alphanumeric() {
            out.extend(c.to_uppercase());
            start = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// Chữ cái gốc của một chữ tiếng Việt có dấu; `None` cho dấu tổ hợp rời.
fn without_accent(c: char) -> Option<char> {
    const BASES: [(char, &str); 7] = [
        ('a', "àáảãạăằắẳẵặâầấẩẫậ"),
        ('e', "èéẻẽẹêềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọôồốổỗộơờớởỡợ"),
        ('u', "ùúủũụưừứửữự"),
        ('y', "ỳýỷỹỵ"),
        ('d', "đ"),
    ];
    if c.is_ascii() {
        return Some(c);
    }
    if is_mark(c) {
        return None;
    }
    let low = c.to_lowercase().next().unwrap_or(c);
    let base = BASES.iter().find(|(_, all)| all.contains(low)).map(|b| b.0);
    Some(match base {
        Some(b) if low != c => b.to_ascii_uppercase(),
        Some(b) => b,
        None => c,
    })
}

/// Gộp dấu cách thừa trong từng dòng, bỏ dòng trống liền nhau. Giữ dấu tab để
/// bảng chép từ Excel không mất cột.
fn tidy(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let cells: Vec<String> = line
            .split('\t')
            .map(|cell| cell.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        let line = cells.join("\t");
        let blank = line.trim().is_empty();
        if blank && out.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        out.push(if blank { String::new() } else { line });
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\r\n")
}

/// Giữ lần xuất hiện đầu tiên của mỗi dòng.
fn unique(text: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    text.lines().filter(|l| seen.insert(l.trim_end())).collect::<Vec<_>>().join("\r\n")
}

/// Trang Google Dịch với đoạn chữ điền sẵn, tự nhận ngôn ngữ gốc. Đoạn quá dài
/// để nằm trong địa chỉ thì mở trang trống: người dùng dán vào.
pub fn translate_url(text: &str, to: &str) -> (String, bool) {
    /// `shell::open_url` từ chối địa chỉ dài hơn 2048.
    const MAX: usize = 2000;
    let mut url = format!("https://translate.google.com/?sl=auto&tl={to}&op=translate");
    let base = url.len();
    url.push_str("&text=");
    for b in text.trim().bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
        if url.len() > MAX {
            url.truncate(base);
            return (url, false);
        }
    }
    (url, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_translation_page_gets_the_text_or_stays_empty() {
        let (url, whole) = translate_url(" số & 1\n", "en");
        assert_eq!(
            url,
            "https://translate.google.com/?sl=auto&tl=en&op=translate&text=s%E1%BB%91%20%26%201"
        );
        assert!(whole);
        let (url, whole) = translate_url(&"ế".repeat(400), "vi");
        assert_eq!(
            (url.as_str(), whole),
            ("https://translate.google.com/?sl=auto&tl=vi&op=translate", false)
        );
    }

    #[test]
    fn case_follows_vietnamese_letters() {
        let t = "nguyễn văn ĐỨC";
        assert_eq!(TextTool::Upper.apply(t), "NGUYỄN VĂN ĐỨC");
        assert_eq!(TextTool::Lower.apply(t), "nguyễn văn đức");
        assert_eq!(TextTool::Title.apply(t), "Nguyễn Văn Đức");
        assert_eq!(TextTool::Title.apply("BAN GIÁM ĐỐC\r\n(hà nội)"), "Ban Giám Đốc\r\n(Hà Nội)");
    }

    #[test]
    fn a_sentence_starts_after_a_full_stop_and_a_space() {
        assert_eq!(
            TextTool::Sentence.apply("KÍNH GỬI ANH. GIÁ 1.500 ĐỒNG!\nXEM a.vn NHÉ? được"),
            "Kính gửi anh. Giá 1.500 đồng!\nXem a.vn nhé? Được"
        );
        assert_eq!(TextTool::Sentence.apply("- mục một"), "- Mục một");
    }

    #[test]
    fn accents_go_in_both_unicode_forms() {
        assert_eq!(TextTool::NoAccents.apply("Đặng Thị Ngọc Ưng, ÝÊN ỷ"), "Dang Thi Ngoc Ung, YEN y");
        assert_eq!(TextTool::NoAccents.apply("Vie\u{323}\u{302}t"), "Viet");
        assert_eq!(TextTool::NoAccents.apply("5€ 你好"), "5€ 你好");
    }

    #[test]
    fn tidying_keeps_excel_columns() {
        assert_eq!(
            TextTool::Tidy.apply("  Tên   hàng \tSL\r\n\r\n\r\nBút  bi\t 3 \r\n\r\n"),
            "Tên hàng\tSL\r\n\r\nBút bi\t3"
        );
        assert_eq!(TextTool::Tidy.apply("\t\t5"), "\t\t5", "ô trống đầu dòng vẫn là cột");
    }

    #[test]
    fn repeated_lines_go_and_the_order_stays() {
        assert_eq!(TextTool::Unique.apply("b\r\na\r\nb\r\nc\r\na"), "b\r\na\r\nc");
        assert_eq!(TextTool::OneLine.apply("a\r\n  b"), "a b");
    }
}
