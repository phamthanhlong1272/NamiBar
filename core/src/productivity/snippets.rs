//! Gõ tắt: vài chữ rồi dấu cách thành cả đoạn văn mẫu.

use crate::i18n::Text;
use serde::{Deserialize, Serialize};

pub const MAX_SNIPPETS: usize = 50;
pub const MAX_KEY: usize = 12;
/// Đoạn mẫu được gõ ra từng chữ, nên có giới hạn.
pub const MAX_TEXT: usize = 1000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippet {
    pub key: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyProblem {
    Short,
    /// Chỉ nhận chữ không dấu, số và ký hiệu.
    Plain,
    /// Bộ gõ Telex hoặc VNI sẽ biến nó thành chữ có dấu.
    Vietnamese,
    Used,
    Full,
    NoText,
}

impl KeyProblem {
    pub fn label(self) -> Text {
        match self {
            KeyProblem::Short => Text::new("Use at least 2 characters", "Chữ tắt cần ít nhất 2 ký tự"),
            KeyProblem::Plain => Text::new(
                "Only plain letters, digits and symbols, no spaces",
                "Chữ tắt không dùng dấu tiếng Việt và dấu cách",
            ),
            KeyProblem::Vietnamese => Text::new(
                "Vietnamese typing would change it. Try ;ck or ;tk",
                "Bộ gõ tiếng Việt sẽ đổi chữ này. Thử ;ck hoặc ;tk",
            ),
            KeyProblem::Used => Text::new("Already in use", "Chữ tắt này đã có"),
            KeyProblem::Full => Text::new("The list is full", "Danh sách đã đầy"),
            KeyProblem::NoText => Text::new("Enter the full text", "Nhập đoạn văn đầy đủ"),
        }
    }
}

fn vowel(c: char) -> bool {
    "aeiouy".contains(c)
}

/// Telex hoặc VNI có đổi `key` khi gõ không. Thà từ chối nhầm còn hơn để lại
/// chữ thừa trên màn hình của người dùng.
fn typed_as_vietnamese(key: &str) -> bool {
    let key: Vec<char> = key.to_lowercase().chars().collect();
    key.iter().enumerate().any(|(i, c)| {
        let before = &key[..i];
        match c {
            'w' | '[' | ']' => true,
            'a' | 'e' | 'o' | 'd' if before.contains(c) => true,
            's' | 'f' | 'r' | 'x' | 'j' | 'z' => before.iter().any(|b| vowel(*b)),
            '0'..='9' => before.iter().any(|b| vowel(*b) || *b == 'd'),
            _ => false,
        }
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippets {
    /// Người dùng tự bật: chỉ khi đó phím gõ mới được theo dõi.
    pub on: bool,
    #[serde(deserialize_with = "crate::todo::lenient_list")]
    pub items: Vec<Snippet>,
}

impl Snippets {
    /// `editing`: mục đang sửa, không tính là trùng với chính nó.
    pub fn check(&self, key: &str, text: &str, editing: Option<usize>) -> Result<(), KeyProblem> {
        let n = key.chars().count();
        if !key.chars().all(|c| c.is_ascii_graphic()) || n > MAX_KEY {
            return Err(KeyProblem::Plain);
        }
        if n < 2 {
            return Err(KeyProblem::Short);
        }
        if typed_as_vietnamese(key) {
            return Err(KeyProblem::Vietnamese);
        }
        if self
            .items
            .iter()
            .enumerate()
            .any(|(i, s)| Some(i) != editing && s.key.eq_ignore_ascii_case(key))
        {
            return Err(KeyProblem::Used);
        }
        if text.trim().is_empty() {
            return Err(KeyProblem::NoText);
        }
        if editing.is_none() && self.items.len() >= MAX_SNIPPETS {
            return Err(KeyProblem::Full);
        }
        Ok(())
    }

    pub fn save(&mut self, key: &str, text: &str, editing: Option<usize>) -> Result<(), KeyProblem> {
        self.check(key, text, editing)?;
        let new = Snippet {
            key: key.into(),
            text: text.chars().take(MAX_TEXT).collect(),
        };
        match editing.and_then(|i| self.items.get_mut(i)) {
            Some(old) => *old = new,
            None => self.items.push(new),
        }
        Ok(())
    }

    pub fn remove(&mut self, at: usize) {
        if at < self.items.len() {
            self.items.remove(at);
        }
    }

    /// Các mục đang dùng được, cho phần theo dõi phím; rỗng nếu đang tắt.
    pub fn active(&self) -> Vec<Snippet> {
        if self.on {
            self.items.clone()
        } else {
            Vec::new()
        }
    }

    /// Bỏ những mục trong `data.json` sửa tay mà không dùng được.
    pub fn sanitize(&mut self) {
        for s in std::mem::take(&mut self.items) {
            let _ = self.save(&s.key, &s.text, None);
        }
    }
}

/// Phím vừa gõ, nhìn từ phần gõ tắt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Back,
    Space,
    /// Mọi thứ khác: Enter, mũi tên, chuột, Ctrl, đổi cửa sổ.
    Other,
}

/// Chữ đang gõ dở. Chỉ nhớ tối đa vài ký tự và quên ngay khi hết chữ.
#[derive(Debug, Default)]
pub struct Watcher {
    word: String,
}

impl Watcher {
    /// Trả về vị trí của mục khớp khi dấu cách vừa kết thúc chữ tắt của nó.
    pub fn press(&mut self, key: Key, all: &[Snippet]) -> Option<usize> {
        match key {
            Key::Char(c) => {
                // Dài hơn mọi chữ tắt thì không cần nhớ thêm, chỉ cần không khớp.
                if self.word.chars().count() <= MAX_KEY {
                    self.word.push(c);
                }
                None
            }
            Key::Back => {
                // Đã quên bớt ký tự thì không biết còn lại gì.
                if self.word.chars().count() > MAX_KEY {
                    self.word = "\0".repeat(MAX_KEY + 1);
                } else {
                    self.word.pop();
                }
                None
            }
            Key::Space => {
                let word = std::mem::take(&mut self.word);
                all.iter().position(|s| s.key == word)
            }
            Key::Other => {
                self.word.clear();
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Snippets {
        let mut s = Snippets {
            on: true,
            ..Default::default()
        };
        s.save(";ck", "Số tài khoản: 0123\nCảm ơn anh chị", None).unwrap();
        s.save("tks", "Cảm ơn anh chị đã phản hồi.", None).unwrap();
        s
    }

    #[test]
    fn keys_vietnamese_typing_would_change_are_refused() {
        let s = Snippets::default();
        let ok = |k: &str| s.check(k, "x", None);
        for k in [";ck", ";tk", "tks", "vv", ";cam", "#1", "kh1"] {
            let want = if k.chars().count() < 2 { Err(KeyProblem::Short) } else { Ok(()) };
            assert_eq!(ok(k), want, "{k}");
        }
        for k in [";as", "aa", "ddc", "cana", "w1", "a1", "d9", "uow", "did", "EE"] {
            assert_eq!(ok(k), Err(KeyProblem::Vietnamese), "{k}");
        }
        assert_eq!(ok("c"), Err(KeyProblem::Short));
        assert_eq!(ok("c k"), Err(KeyProblem::Plain));
        assert_eq!(ok("đc"), Err(KeyProblem::Plain));
        assert_eq!(ok("bbbbbbbbbbbbb"), Err(KeyProblem::Plain));
    }

    #[test]
    fn keys_are_unique_and_editable() {
        let mut s = list();
        assert_eq!(s.save(";CK", "x", None), Err(KeyProblem::Used));
        assert_eq!(s.save(";ck", " ", Some(0)), Err(KeyProblem::NoText));
        s.save(";ck", "mới", Some(0)).unwrap();
        assert_eq!((s.items.len(), s.items[0].text.as_str()), (2, "mới"));
        s.on = false;
        assert!(s.active().is_empty());
        s.items.push(Snippet {
            key: "aa".into(),
            text: "x".into(),
        });
        s.sanitize();
        assert_eq!(s.items.len(), 2);
    }

    #[test]
    fn only_a_whole_word_then_space_counts() {
        let all = list().items;
        let run = |keys: &str| {
            let mut w = Watcher::default();
            keys.chars()
                .filter_map(|c| {
                    let k = match c {
                        ' ' => Key::Space,
                        '<' => Key::Back,
                        '|' => Key::Other,
                        c => Key::Char(c),
                    };
                    w.press(k, &all)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(";ck "), [0]);
        assert_eq!(run("gửi ;ck tks "), [0, 1]);
        assert_eq!(run(";cj<k "), [0]);
        assert_eq!(run("x;ck "), [] as [usize; 0]);
        assert_eq!(run(";c|k "), [] as [usize; 0]);
        assert_eq!(run(";CK "), [] as [usize; 0]);
        // Chữ rất dài rồi xóa lùi: không đoán.
        assert_eq!(run("bbbbbbbbbbbbbbbbbbbb<<<<<<<<<<<<<<<<<;ck "), [] as [usize; 0]);
    }
}
