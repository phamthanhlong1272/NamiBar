//! Pin của AirPods đọc từ sóng Bluetooth LE mà tai nghe tự phát khi mở hộp.
//! Bố cục gói tin và cách chọn đúng tai nghe theo QNotch (MIT, `spec/headphones.md`).

use std::collections::BTreeMap;

/// Mã công ty của Apple trong gói quảng bá.
pub const COMPANY: u16 = 0x004C;
/// Byte đầu của gói tin cần đọc.
pub const MESSAGE: u8 = 0x07;
const SIZE: usize = 27;

/// Tín hiệu yếu hơn mức này là tai nghe của người khác (dBm).
const NEAR: i16 = -70;
/// Mỗi nguồn phát được nhớ trong từng này giây.
const WINDOW_S: f64 = 10.0;
/// Hộp im lặng lâu hơn mức này thì lần mở sau là một lần mở mới.
const FORGET_S: f64 = 30.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Part {
    /// 0..=100, bước 10. `None`: chưa rõ.
    pub level: Option<u8>,
    pub charging: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broadcast {
    pub model: u16,
    pub left: Part,
    pub right: Part,
    pub case: Part,
    in_case: bool,
    lid_open: bool,
}

/// Tên dòng máy, hoặc `None` nếu không phải thiết bị phát loại sóng này.
pub fn model_name(model: u16) -> Option<&'static str> {
    Some(match model {
        0x2002 | 0x200F | 0x2013 | 0x2019 | 0x201B | 0x2030 | 0x2036 => "AirPods",
        0x200E | 0x2014 | 0x2024 | 0x2027 => "AirPods Pro",
        0x200A | 0x201F | 0x202D => "AirPods Max",
        0x2003 | 0x2005 | 0x2006 | 0x2012 => "Beats",
        _ => return None,
    })
}

/// Mã dòng máy trong tên khóa thiết bị đã ghép đôi của Windows:
/// `{…}_VID&0001004c_PID&2014`.
pub fn paired_model(key: &str) -> Option<u16> {
    let key = key.to_ascii_lowercase();
    let pid = key.split_once("_vid&0001004c_pid&")?.1;
    let model = u16::from_str_radix(pid.get(..4)?, 16).ok()?;
    model_name(model).map(|_| model)
}

impl Broadcast {
    /// Đọc phần dữ liệu đứng sau mã công ty.
    pub fn parse(p: &[u8]) -> Option<Broadcast> {
        if p.len() != SIZE || p[0] != MESSAGE || p[1] != 0x19 {
            return None;
        }
        let part = |level: u8, charging: u8| Part {
            level: (level <= 10).then_some(level * 10),
            charging: charging != 0,
        };
        let sender = part(p[6] & 0x0F, p[7] & 0x10);
        let other = part(p[6] >> 4, p[7] & 0x20);
        let (left, right) = if p[5] & 0x20 != 0 { (sender, other) } else { (other, sender) };
        Some(Broadcast {
            model: u16::from_le_bytes([p[3], p[4]]),
            left,
            right,
            case: part(p[7] & 0x0F, p[7] & 0x40),
            // Bit nắp chỉ có nghĩa khi có một bên tai nằm trong hộp.
            in_case: p[5] & 0x04 != 0 || left.charging || right.charging,
            lid_open: p[8] & 0x08 == 0,
        })
    }

    /// "Trái 80% · Phải 70% · Hộp 40%"; phần chưa rõ thì bỏ.
    pub fn summary(&self) -> String {
        parts_text(self.left, self.right, self.case)
    }
}

/// Mức pin hai bên tai và hộp trên một dòng; phần chưa rõ thì bỏ.
pub fn parts_text(left: Part, right: Part, case: Part) -> String {
    let show = |p: Part| p.level.map(|l| format!("{}{l}%", if p.charging { "⚡" } else { "" }));
    let parts = [
        show(left).map(|s| crate::tf!("L {s}", "Trái {s}")),
        show(right).map(|s| crate::tf!("R {s}", "Phải {s}")),
        show(case).map(|s| crate::tf!("Case {s}", "Hộp {s}")),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Chỉ nhận sóng của tai nghe đã ghép với máy này, và báo mỗi lần nắp hộp mở ra.
#[derive(Default)]
pub struct CaseWatch {
    paired: Vec<u16>,
    /// Theo địa chỉ phát: tín hiệu mạnh nhất gần đây và lần cuối nghe được.
    heard: BTreeMap<u64, (u16, i16, f64)>,
    /// Trạng thái nắp gần nhất và thời điểm.
    lid: Option<(bool, f64)>,
}

impl CaseWatch {
    pub fn new(paired: Vec<u16>) -> Self {
        Self { paired, ..Self::default() }
    }

    /// `Some` khi nắp hộp vừa mở. `rssi`: cường độ tín hiệu; `now`: giây đơn điệu.
    pub fn heard(&mut self, from: u64, rssi: i16, payload: &[u8], now: f64) -> Option<Broadcast> {
        let b = Broadcast::parse(payload)?;
        if rssi < NEAR || !self.paired.contains(&b.model) {
            return None;
        }
        self.heard.retain(|_, (_, _, at)| now - *at <= WINDOW_S);
        let mine = self.heard.entry(from).or_insert((b.model, rssi, now));
        *mine = (b.model, mine.1.max(rssi), now);
        let strength = mine.1;
        // Có hai cặp cùng dòng ở gần: cặp gần hơn là của mình.
        if self.heard.values().any(|(m, s, _)| *m == b.model && *s > strength) {
            return None;
        }
        let was_open = self.lid.is_some_and(|(open, at)| open && now - at <= FORGET_S);
        let open = b.in_case && b.lid_open;
        self.lid = Some((open, now));
        (open && !was_open).then_some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AirPods Pro 2, bên trái phát, trái 80%, phải 70% đang sạc, hộp 40%.
    fn packet(lid_closed: bool) -> Vec<u8> {
        let mut p = vec![0u8; SIZE];
        p[..9].copy_from_slice(&[0x07, 0x19, 0x01, 0x14, 0x20, 0x20, 0x78, 0x24, if lid_closed { 0x08 } else { 0 }]);
        p
    }

    #[test]
    fn the_layout_is_read() {
        let b = Broadcast::parse(&packet(false)).unwrap();
        assert_eq!((b.model, model_name(b.model)), (0x2014, Some("AirPods Pro")));
        assert_eq!((b.left.level, b.right.level, b.case.level), (Some(80), Some(70), Some(40)));
        assert!(!b.left.charging && b.right.charging && !b.case.charging);
        let _vi = crate::i18n::scoped(crate::i18n::Lang::Vi);
        assert_eq!(b.summary(), "Trái 80% · Phải ⚡70% · Hộp 40%");
        // Bên phải phát: đổi chỗ hai bên. 15 là chưa rõ.
        let mut p = packet(false);
        (p[5], p[6]) = (0, 0xF8);
        let b = Broadcast::parse(&p).unwrap();
        assert_eq!((b.left.level, b.right.level), (None, Some(80)));
        assert!(Broadcast::parse(&p[..20]).is_none());
    }

    #[test]
    fn only_opening_my_own_case_is_news() {
        let mut w = CaseWatch::new(vec![0x2014]);
        assert!(w.heard(1, -50, &packet(true), 0.0).is_none());
        assert!(w.heard(1, -50, &packet(false), 1.0).is_some());
        assert!(w.heard(1, -60, &packet(false), 2.0).is_none(), "still open");
        // Người khác mở hộp ở xa hơn, hoặc quá yếu.
        assert!(w.heard(1, -50, &packet(true), 3.0).is_none());
        assert!(w.heard(2, -65, &packet(false), 4.0).is_none());
        assert!(w.heard(3, -90, &packet(false), 4.0).is_none());
        assert!(w.heard(1, -55, &packet(false), 5.0).is_some());
        // Im lặng lâu rồi mở lại.
        assert!(w.heard(1, -55, &packet(false), 60.0).is_some());
        assert!(CaseWatch::new(vec![0x200E]).heard(1, -50, &packet(false), 0.0).is_none());
    }

    #[test]
    fn paired_models_come_from_windows_names() {
        let key = "{0000111e-0000-1000-8000-00805f9b34fb}_VID&0001004C_PID&2014";
        assert_eq!(paired_model(key), Some(0x2014));
        assert_eq!(paired_model(&key.replace("2014", "7002")), None, "an iPhone");
        assert_eq!(paired_model("Dev_AABBCC"), None);
    }
}
