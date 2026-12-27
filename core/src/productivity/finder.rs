//! So khớp chữ cho ô tìm kiếm chung: không phân biệt hoa thường và dấu.

/// Chữ dài hơn mức này chỉ xét phần đầu, để gõ không bị khựng.
const MAX_FOLD: usize = 4_000;

/// Bỏ dấu một ký tự đã viết thường; `None` với dấu rời (dạng tổ hợp).
fn bare(c: char) -> Option<char> {
    Some(match c {
        '\u{300}'..='\u{36f}' => return None,
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => {
            'a'
        }
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' => {
            'o'
        }
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        'đ' => 'd',
        c => c,
    })
}

/// "Báo  giá Đợt-2" thành "bao gia dot 2".
pub fn fold(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().take(MAX_FOLD).flat_map(char::to_lowercase).filter_map(bare) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// Câu tìm đã chuẩn hóa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needle {
    whole: String,
}

impl Needle {
    /// `None` nếu chưa đủ hai chữ cái hoặc chữ số để tìm cho có nghĩa.
    pub fn new(query: &str) -> Option<Self> {
        let whole = fold(query);
        (whole.chars().filter(|c| *c != ' ').count() >= 2).then_some(Self { whole })
    }

    /// Mức khớp với một mục, càng lớn càng đúng; `None` nếu thiếu một từ nào đó.
    /// `title` là chữ người dùng nhìn thấy, `more` là phần chữ còn lại.
    pub fn score(&self, title: &str, more: &str) -> Option<u8> {
        let title = fold(title);
        if title == self.whole {
            return Some(5);
        }
        if title.starts_with(&self.whole) {
            return Some(4);
        }
        let starts = |text: &str, w: &str| text.split(' ').any(|t| t.starts_with(w));
        if self.whole.split(' ').all(|w| starts(&title, w)) {
            return Some(3);
        }
        let more = fold(more);
        if self.whole.split(' ').all(|w| starts(&title, w) || starts(&more, w)) {
            return Some(2);
        }
        // Giữa từ thì chỉ nhận khi cả cụm đứng liền nhau, tránh ra quá nhiều mục lạc.
        (title.contains(&self.whole) || more.contains(&self.whole)).then_some(1)
    }

    /// Cả cụm đứng liền nhau từ đầu một từ. Dùng cho đoạn chữ dài gồm nhiều ý
    /// rời, nơi các từ khớp rải rác không nói lên điều gì.
    pub fn phrase_in(&self, text: &str) -> bool {
        format!(" {}", fold(text)).contains(&format!(" {}", self.whole))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_matches_without_accents_and_the_other_way() {
        assert_eq!(fold("  Báo  giá Đợt-2 "), "bao gia dot 2");
        assert_eq!(fold("Bao gia\u{301}"), "bao gia");
        let n = Needle::new("bao gia").unwrap();
        assert_eq!(n.score("Báo giá", ""), Some(5));
        assert_eq!(n.score("Báo giá quý IV", ""), Some(4));
        assert_eq!(n.score("Gửi báo giá", ""), Some(3));
        assert_eq!(n.score("Gọi khách", "nhắc giá, báo lại"), Some(2));
        assert_eq!(n.score("Báo cáo", ""), None);
        assert_eq!(Needle::new("ĐƠN hàng").unwrap().score("don hang 12", ""), Some(4));
    }

    #[test]
    fn a_piece_inside_a_word_is_the_weakest_match() {
        let n = Needle::new("board").unwrap();
        assert_eq!(n.score("clipboard", ""), Some(1));
        assert_eq!(n.score("clip", ""), None);
    }

    #[test]
    fn a_phrase_must_stand_together() {
        let n = Needle::new("bao gia").unwrap();
        assert!(!n.phrase_in("Thông báo công việc & thời gian báo lại"));
        assert!(n.phrase_in("mẫu báo giá"));
        assert!(!Needle::new("ung").unwrap().phrase_in("dung lượng"));
    }

    #[test]
    fn one_letter_or_only_signs_is_not_a_search() {
        for q in ["", " ", "a", "?!", "- b"] {
            assert_eq!(Needle::new(q), None, "{q:?}");
        }
        assert!(Needle::new("a b").is_some());
    }
}
