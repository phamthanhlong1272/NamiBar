//! Chép nhiều mục rồi dán lần lượt: chép trước thì dán trước. Bảng nhớ tạm của
//! Windows luôn giữ mục đầu hàng, nên Ctrl+V ở đâu cũng dán đúng mục kế tiếp.

use std::collections::VecDeque;

pub const MAX_ITEMS: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PasteQueue {
    on: bool,
    items: VecDeque<String>,
    pasted: usize,
}

impl PasteQueue {
    pub fn on(&self) -> bool {
        self.on
    }

    pub fn start(&mut self) {
        *self = PasteQueue {
            on: true,
            ..Default::default()
        };
    }

    pub fn stop(&mut self) {
        *self = Self::default();
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn pasted(&self) -> usize {
        self.pasted
    }

    pub fn next(&self) -> Option<&str> {
        self.items.front().map(String::as_str)
    }

    /// Thêm một mục vừa chép. Ô Excel luôn kèm dấu xuống dòng ở cuối: bỏ đi.
    pub fn add(&mut self, text: &str) -> bool {
        let text = text.strip_suffix('\n').map_or(text, |t| t.strip_suffix('\r').unwrap_or(t));
        if !self.on || text.is_empty() || self.items.len() >= MAX_ITEMS {
            return false;
        }
        self.items.push_back(text.to_string());
        true
    }

    /// Mục đầu hàng đã được dán. Hết mục thì tự tắt và trả về số mục đã dán.
    pub fn advance(&mut self) -> Option<usize> {
        self.items.pop_front()?;
        self.pasted += 1;
        let done = self.pasted;
        self.items.is_empty().then(|| {
            self.stop();
            done
        })
    }

    /// Bỏ mục đầu hàng mà không dán.
    pub fn skip(&mut self) {
        self.items.pop_front();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_copied_is_first_pasted() {
        let mut q = PasteQueue::default();
        assert!(!q.add("a"), "off");
        q.start();
        for s in ["250000\r\n", "250000", "ba\ndòng\n", ""] {
            q.add(s);
        }
        assert_eq!((q.len(), q.next()), (3, Some("250000")));
        assert_eq!(q.advance(), None);
        assert_eq!(q.next(), Some("250000"));
        assert_eq!(q.advance(), None);
        assert_eq!(q.next(), Some("ba\ndòng"));
        assert_eq!(q.advance(), Some(3));
        assert!(!q.on() && q.advance().is_none());
    }

    #[test]
    fn skipping_does_not_end_it() {
        let mut q = PasteQueue::default();
        q.start();
        q.add("a");
        q.skip();
        assert!(q.on() && q.is_empty() && q.pasted() == 0);
        for i in 0..MAX_ITEMS + 5 {
            q.add(&i.to_string());
        }
        assert_eq!(q.len(), MAX_ITEMS);
    }
}
