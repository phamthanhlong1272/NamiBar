//! Chỗ trống trên taskbar Windows cho dải thông tin của NamiBar.
//!
//! Dải nằm sát bên trái khay hệ thống và chỉ dùng phần taskbar không có nút
//! nào, nên không bao giờ che biểu tượng của người dùng.

/// Hẹp hơn mức này (dp) thì không đọc được gì: ẩn dải.
pub const MIN_W: f32 = 96.0;
/// Rộng nhất khi hiện thông tin thường và khi có thông báo (dp).
pub const MAX_W: f32 = 250.0;
pub const MAX_ALERT_W: f32 = 340.0;
/// Khoảng hở với các nút hai bên và với mép trên dưới của taskbar (dp).
const GAP: f32 = 8.0;
const GAP_Y: f32 = 4.0;
const MAX_H: f32 = 40.0;
/// Đủ cao để viết hai dòng (dp).
pub const TWO_LINES_H: f32 = 34.0;

/// Phần taskbar đang trống, theo pixel màn hình.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
    pub dpi: u32,
}

/// Một nút trên taskbar: mép trái, mép phải và có thuộc khay hệ thống không.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    pub left: i32,
    pub right: i32,
    pub tray: bool,
}

/// Chỗ trống giữa nút cuối cùng và khay hệ thống. `bar` là (trái, trên, phải,
/// dưới). `buttons` là `None` khi không đọc được các nút: khi đó chỉ dùng phần
/// ngay cạnh khay, rộng bằng một dải thường. Taskbar dọc thì không có chỗ.
pub fn room(bar: (i32, i32, i32, i32), tray_left: Option<i32>, buttons: Option<&[Button]>, dpi: u32) -> Option<Room> {
    let (left, top, right, bottom) = bar;
    let (w, h) = (right - left, bottom - top);
    if h <= 0 || w <= h {
        return None;
    }
    let px = |dp: f32| (dp * dpi as f32 / 96.0).round() as i32;
    let known = buttons.unwrap_or_default().iter().filter(|b| b.right > b.left);
    let end = known.clone().filter(|b| b.tray).map(|b| b.left).chain(tray_left).min()?;
    let end = end.clamp(left, right);
    let start = match buttons {
        Some(_) => known.filter(|b| !b.tray && b.left < end).map(|b| b.right).max().unwrap_or(left),
        None => end - px(MAX_W + 2.0 * GAP),
    };
    let room = Room {
        left: start.max(left) + px(GAP),
        right: end - px(GAP),
        top,
        bottom,
        dpi,
    };
    (room.right - room.left >= px(MIN_W)).then_some(room)
}

impl Room {
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }

    /// Vị trí (x, y, rộng, cao) theo pixel cho nội dung rộng `want` dp.
    pub fn place(&self, want: f32) -> (i32, i32, i32, i32) {
        let s = self.scale();
        let w = ((want.max(MIN_W) * s).round() as i32).min(self.right - self.left);
        let full = self.bottom - self.top;
        let h = (full - (2.0 * GAP_Y * s).round() as i32).clamp(1, (MAX_H * s).round() as i32);
        (self.right - w, self.top + (full - h) / 2, w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: (i32, i32, i32, i32) = (0, 1032, 1920, 1080);

    fn app(left: i32) -> Button {
        Button {
            left,
            right: left + 44,
            tray: false,
        }
    }

    #[test]
    fn it_sits_between_the_last_button_and_the_tray() {
        let tray = Button {
            left: 1640,
            right: 1670,
            tray: true,
        };
        let r = room(BAR, Some(1660), Some(&[app(800), app(1100), tray]), 96).unwrap();
        assert_eq!((r.left, r.right), (1152, 1632));
        assert_eq!(r.place(250.0), (1382, 1036, 250, 40));
        assert_eq!(r.place(2000.0).0, 1152, "never past the buttons");
    }

    #[test]
    fn a_full_taskbar_leaves_no_room() {
        assert_eq!(room(BAR, Some(1660), Some(&[app(1560)]), 96), None);
        assert!(room(BAR, Some(1660), Some(&[app(1500)]), 96).is_some());
    }

    #[test]
    fn without_the_buttons_it_stays_beside_the_tray() {
        let r = room(BAR, Some(1660), None, 96).unwrap();
        assert_eq!(r.right - r.left, MAX_W as i32);
        assert_eq!(room(BAR, None, None, 96), None);
    }

    #[test]
    fn vertical_or_missing_taskbars_have_none() {
        assert_eq!(room((0, 0, 62, 1080), Some(50), Some(&[]), 96), None);
        assert_eq!(room((0, 0, 0, 0), Some(0), None, 96), None);
    }

    #[test]
    fn it_follows_the_scale_and_the_side_of_a_second_screen() {
        let bar = (-2880, 1728, 0, 1800);
        let r = room(bar, Some(-400), Some(&[app(-1500)]), 144).unwrap();
        assert_eq!((r.left, r.right), (-1456 + 12, -412));
        let (x, y, w, h) = r.place(200.0);
        assert_eq!((x, y, w, h), (-712, 1734, 300, 60));
    }
}
