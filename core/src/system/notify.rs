//! Thông báo do chương trình khác gửi bằng `NamiBar.exe notify "tiêu đề" "nội dung"`.
//! Dòng lệnh, dạng gửi đi và mã thoát theo QNotch (MIT) để script dùng được cho cả hai.

use crate::app_notify::clean_text;
use serde::{Deserialize, Serialize};

pub const MAX_ACTIONS: usize = 2;
/// Kích thước lớn nhất của một yêu cầu (byte).
pub const MAX_BYTES: usize = 16 * 1024;
/// Thời gian chờ trả lời mặc định và dài nhất (giây).
pub const DEFAULT_WAIT: u32 = 60;
pub const MAX_WAIT: u32 = 600;

/// Mã thoát của lệnh `notify`.
pub mod exit {
    pub const SENT: i32 = 0;
    pub const DISMISSED: i32 = 1;
    pub const TIMED_OUT: i32 = 2;
    pub const NOT_RUNNING: i32 = 3;
    pub const ERROR: i32 = 4;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl Level {
    fn parse(s: &str) -> Option<Level> {
        Some(match s {
            "info" => Level::Info,
            "success" => Level::Success,
            "warning" => Level::Warning,
            "error" => Level::Error,
            _ => return None,
        })
    }
}

/// Một nút trên thông báo. Nút chỉ trả lời, không bao giờ chạy chương trình.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notice {
    pub app: String,
    pub title: String,
    pub body: String,
    pub level: Level,
    /// Trang web mở ra khi bấm vào thông báo.
    pub url: Option<String>,
    pub actions: Vec<Action>,
    /// Số giây chờ trả lời; 0: không chờ.
    pub wait: u32,
}

impl Notice {
    /// Làm sạch dữ liệu đến từ bên ngoài. `None` nếu không có tiêu đề.
    pub fn cleaned(mut self) -> Option<Notice> {
        self.app = clean_text(&self.app, 40);
        self.title = clean_text(&self.title, 80);
        self.body = clean_text(&self.body, 200);
        self.url = self.url.filter(|u| u.starts_with("https://") || u.starts_with("http://"));
        self.actions.truncate(MAX_ACTIONS);
        for a in &mut self.actions {
            a.label = clean_text(&a.label, 14);
        }
        self.actions.retain(|a| !a.id.is_empty() && !a.label.is_empty());
        self.wait = self.wait.min(MAX_WAIT);
        (!self.title.is_empty()).then_some(self)
    }

    pub fn from_json(bytes: &[u8]) -> Option<Notice> {
        if bytes.len() > MAX_BYTES {
            return None;
        }
        serde_json::from_slice::<Notice>(bytes).ok()?.cleaned()
    }
}

/// Đọc các tham số đứng sau `notify`. Lỗi: tham số không hiểu được.
pub fn parse_args(args: &[String]) -> Result<Notice, String> {
    let mut n = Notice::default();
    let mut words = Vec::new();
    let mut wait = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let Some(name) = arg.strip_prefix("--") else {
            words.push(arg.clone());
            continue;
        };
        let value = it.next().ok_or_else(|| arg.clone())?;
        let bad = || format!("{arg} {value}");
        match name {
            "app" => n.app = value.clone(),
            "level" => n.level = Level::parse(value).ok_or_else(bad)?,
            "url" => n.url = Some(value.clone()),
            "wait" => wait = Some(value.parse::<u32>().map_err(|_| bad())?),
            "action" => {
                let (id, label) = value.split_once('=').unwrap_or((value, value));
                if n.actions.len() == MAX_ACTIONS || id.is_empty() || label.is_empty() {
                    return Err(bad());
                }
                n.actions.push(Action {
                    id: id.into(),
                    label: label.into(),
                });
            }
            _ => return Err(arg.clone()),
        }
    }
    let mut words = words.into_iter();
    n.title = words.next().unwrap_or_default();
    n.body = words.collect::<Vec<_>>().join(" ");
    // Có nút thì có người đang đợi câu trả lời.
    n.wait = wait.unwrap_or(if n.actions.is_empty() { 0 } else { DEFAULT_WAIT });
    n.cleaned().ok_or_else(String::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_command_line_becomes_a_notice() {
        let n = parse_args(&args(&["Xong", "142 bài", "--app", "Build", "--level", "success"])).unwrap();
        assert_eq!((&*n.title, &*n.body, &*n.app), ("Xong", "142 bài", "Build"));
        assert_eq!((n.level, n.wait), (Level::Success, 0));
        let n = parse_args(&args(&["Chạy?", "--action", "yes=Có", "--action", "no"])).unwrap();
        assert_eq!(n.wait, DEFAULT_WAIT);
        assert_eq!((&*n.actions[0].label, &*n.actions[1].label), ("Có", "no"));
        for bad in [
            &["--app"][..],
            &["a", "--level", "loud"],
            &["a", "--run", "calc"],
            &[],
            &["a", "--action", "1", "--action", "2", "--action", "3"],
        ] {
            assert!(parse_args(&args(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn what_comes_from_outside_is_cleaned() {
        let json = r#"{"title":"a\nb","url":"file:///c:/x.exe","wait":99999,"actions":[{"id":"","label":"x"}]}"#;
        let n = Notice::from_json(json.as_bytes()).unwrap();
        assert_eq!((&*n.title, n.url, n.wait, n.actions.len()), ("a b", None, MAX_WAIT, 0));
        assert!(Notice::from_json(b"{}").is_none());
        assert!(Notice::from_json(&vec![b' '; MAX_BYTES + 1]).is_none());
    }

    #[test]
    fn a_notice_survives_the_trip() {
        let n = parse_args(&args(&["t", "b", "--url", "https://a.vn", "--action", "a=B"])).unwrap();
        assert_eq!(Notice::from_json(&serde_json::to_vec(&n).unwrap()), Some(n));
    }
}
