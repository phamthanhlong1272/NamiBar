//! Các sổ tính đã lưu (`data.json`, `store.sheets`).

use crate::calc::MAX_INPUT;
use serde::{Deserialize, Serialize};

pub const MAX_SHEETS: usize = 6;
pub const MAX_LINES: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheets {
    items: Vec<String>,
    current: usize,
}

impl Sheets {
    /// Luôn có ít nhất một sổ, dù là sổ trống chưa lưu.
    pub fn count(&self) -> usize {
        self.items.len().max(1)
    }

    pub fn current(&self) -> usize {
        self.current.min(self.count() - 1)
    }

    pub fn text(&self) -> &str {
        self.items.get(self.current()).map_or("", String::as_str)
    }

    pub fn set_text(&mut self, text: String) {
        let at = self.current();
        if self.items.is_empty() {
            self.items.push(String::new());
        }
        self.items[at] = text;
    }

    pub fn select(&mut self, at: usize) {
        self.current = at.min(self.count() - 1);
    }

    /// Mở một sổ trống; dùng lại sổ trống đang có thay vì thêm cái nữa.
    pub fn add(&mut self) {
        if self.items.is_empty() {
            self.items.push(String::new());
        }
        if let Some(empty) = self.items.iter().position(|t| t.trim().is_empty()) {
            self.current = empty;
        } else if self.items.len() < MAX_SHEETS {
            self.items.push(String::new());
            self.current = self.items.len() - 1;
        }
    }

    /// Sửa dữ liệu bị chỉnh tay.
    pub fn sanitize(&mut self) {
        self.items.truncate(MAX_SHEETS);
        for text in &mut self.items {
            let lines = text.lines().take(MAX_LINES);
            *text = lines
                .map(|l| l.chars().take(MAX_INPUT).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
        }
        self.current = self.current();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_sheet_is_only_added_when_none_is_empty() {
        let mut s = Sheets::default();
        assert_eq!((s.count(), s.text()), (1, ""));
        s.add();
        assert_eq!(s.count(), 1);
        for n in 1..=MAX_SHEETS + 2 {
            s.set_text(format!("{n}"));
            s.add();
        }
        assert_eq!((s.count(), s.current()), (MAX_SHEETS, MAX_SHEETS - 1));
        s.select(1);
        s.set_text(String::new());
        s.select(0);
        s.add();
        assert_eq!(s.current(), 1);
    }

    #[test]
    fn hand_edited_sheets_are_repaired() {
        let json = format!(r#"{{"items":["{}","a"],"current":99}}"#, "1\\n".repeat(80));
        let mut s: Sheets = serde_json::from_str(&json).unwrap();
        s.sanitize();
        assert_eq!(s.current(), 1);
        s.select(0);
        assert_eq!(s.text().lines().count(), MAX_LINES);
    }
}
