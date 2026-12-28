//! Dải thông tin trên taskbar Windows, cạnh khay hệ thống: thông báo vừa tới,
//! bài đang phát, việc sắp tới. Một cửa sổ nhỏ riêng, không chiếm chỗ của
//! taskbar và không gắn vào Explorer; chỉ vẽ lại khi nội dung đổi.

use crate::activities;
use crate::gfx::{Canvas, Gfx, Image, TextStyle, Weight};
use crate::icons::Icon;
use crate::pages::PageKind;
use crate::state::{AppState, PeekKind};
use notchneik_core::datetime::Date;
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::notify::Level;
use notchneik_core::pomodoro::phase_name;
use notchneik_core::settings::{TaskbarPalette, TaskbarTheme};
use notchneik_core::todo::{fmt_time, EntryState};
use notchneik_core::ui::strip_layout::{Room, MAX_ALERT_W, MAX_W, TWO_LINES_H};
use notchneik_core::{t, tf};
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, PartialEq)]
enum Mark {
    Icon(Icon, Color),
    /// Ảnh bìa, so sánh theo bài hát.
    Art(String),
}

/// Nội dung của dải.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    mark: Mark,
    title: String,
    detail: String,
    /// Phút còn lại của phiên tập trung khi dải đang nói chuyện khác.
    side: String,
    pub page: Option<PageKind>,
    pub alert: bool,
}

impl Line {
    #[cfg(test)]
    pub fn words(&self) -> (&str, &str) {
        (&self.title, &self.detail)
    }

    fn new(icon: Icon, color: Color, title: impl Into<String>, detail: impl Into<String>, page: Option<PageKind>) -> Self {
        Self {
            mark: Mark::Icon(icon, color),
            title: title.into(),
            detail: detail.into(),
            side: String::new(),
            page,
            alert: false,
        }
    }
}

/// Một thông báo viết lại cho dải. `None`: loại chỉ có nghĩa trên thanh.
pub fn alert(kind: &PeekKind, st: &AppState, page: Option<PageKind>) -> Option<Line> {
    let (icon, color) = match kind {
        PeekKind::Capture | PeekKind::AskAutostart => return None,
        PeekKind::Task(_) => (Icon::Clock, palette::ORANGE),
        PeekKind::Water => (Icon::Drop, palette::AURORA_SKY),
        PeekKind::Notice(n) => match n.level {
            Level::Info => (Icon::Bell, palette::AURORA_SKY),
            Level::Success => (Icon::Check, palette::GREEN),
            Level::Warning => (Icon::Bell, palette::ORANGE),
            Level::Error => (Icon::Close, palette::RED),
        },
        PeekKind::LowBattery { .. } => (Icon::Battery, palette::RED),
        PeekKind::Charger { .. } => (Icon::Bolt, palette::GREEN),
        PeekKind::Headphones { .. } | PeekKind::AirPods { .. } => (Icon::Headphones, palette::AURORA_SKY),
        PeekKind::DeviceConnected { kind, .. } => (activities::device_icon(*kind), palette::AURORA_SKY),
        PeekKind::Network { online: true, .. } => (Icon::Wifi, palette::GREEN),
        PeekKind::Network { online: false, .. } => (Icon::WifiOff, palette::RED),
        PeekKind::ToolDone { ok: true, .. } => (Icon::Check, palette::GREEN),
        PeekKind::ToolDone { ok: false, .. } => (Icon::Close, palette::RED),
        PeekKind::Memory { .. } => (Icon::Activity, palette::ORANGE),
        PeekKind::Launched(_) => (Icon::Open, palette::AURORA_VIOLET),
        PeekKind::AppNotice { .. } => (Icon::Bell, palette::AURORA_VIOLET),
        PeekKind::Agent(..) | PeekKind::AgentLimit(..) => activities::agent_mark(kind),
    };
    let (title, detail) = match kind {
        PeekKind::Task(id) => {
            let task = st.store.todo.task(*id)?;
            (task.title.clone(), activities::times_up_label(task))
        }
        PeekKind::Water => (activities::WATER_TITLE.to_string(), String::new()),
        PeekKind::Notice(n) if n.app.is_empty() || n.body.is_empty() => (n.title.clone(), format!("{}{}", n.app, n.body)),
        PeekKind::Notice(n) => (n.title.clone(), format!("{} · {}", n.app, n.body)),
        _ => activities::system_peek_text(kind),
    };
    let mut line = Line::new(icon, color, title, detail, page);
    line.alert = true;
    Some(line)
}

/// Thông tin thường khi không có thông báo: nhạc, tập trung, việc sắp tới.
pub fn idle(st: &AppState) -> Line {
    let left = st.pomodoro.is_running().then(|| {
        let min = (st.pomodoro.remaining(st.wall) / 60.0).ceil().max(1.0) as u32;
        tf!("{min} min", "{min} phút")
    });
    let mut line = if let Some(m) = st.media.as_ref().filter(|m| m.is_playing() && !m.title.trim().is_empty()) {
        let title = m.title.trim();
        let artist = m.artist.trim();
        let (top, under) = match activities::current_closed_lyric(st) {
            Some(lyric) => (lyric, title.to_string()),
            None => (
                title.to_string(),
                if artist.is_empty() {
                    m.app_name.clone()
                } else {
                    artist.to_string()
                },
            ),
        };
        let mut line = Line::new(Icon::Music, palette::AURORA_VIOLET, top, under, Some(PageKind::Music));
        if m.art.is_some() {
            line.mark = Mark::Art(m.track_key.clone());
        }
        line
    } else if let Some(left) = &left {
        let name = phase_name(&st.settings.pomodoro, st.pomodoro.phase);
        let detail = tf!("{left} left", "Còn {left}");
        return Line::new(Icon::Timer, palette::AURORA_VIOLET, name, detail, Some(PageKind::Pomodoro));
    } else {
        next_task(st)
    };
    line.side = left.unwrap_or_default();
    line
}

fn next_task(st: &AppState) -> Line {
    let now = st.local.hour as u16 * 60 + st.local.minute as u16;
    let today = st.store.todo.today_view(Date::of(&st.local));
    let open: Vec<_> = today.iter().filter(|e| e.state != EntryState::Done).collect();
    let coming = open
        .iter()
        .filter(|e| e.state == EntryState::Open && e.time.is_some_and(|t| t >= now))
        .min_by_key(|e| e.time);
    let page = Some(PageKind::Todo);
    let count = open.len();
    if let Some((m, at)) = st.calendar.events.next(&st.local).and_then(|m| Some((m, m.start?))) {
        if coming.is_none_or(|e| e.time.is_some_and(|t| at <= t)) {
            let detail = match m.end {
                Some(end) if end < 24 * 60 => format!("{} – {}", fmt_time(at), fmt_time(end)),
                _ => fmt_time(at),
            };
            return Line::new(Icon::Calendar, palette::AURORA_SKY, m.title.as_str(), detail, page);
        }
    }
    match (coming, open.first()) {
        (Some(e), _) => {
            let at = fmt_time(e.time.unwrap_or_default());
            let detail = match count {
                1 => at,
                n => tf!("{at} · {n} tasks today", "{at} · hôm nay {n} việc"),
            };
            Line::new(Icon::Clock, palette::AURORA_SKY, e.title, detail, page)
        }
        (None, Some(e)) => {
            let detail = tf!("{count} open tasks today", "Hôm nay còn {count} việc");
            Line::new(Icon::ListChecks, palette::AURORA_SKY, e.title, detail, page)
        }
        (None, None) => {
            let detail = t!("Click to add a task", "Bấm để thêm việc");
            Line::new(
                Icon::CheckCircle,
                palette::GREEN,
                t!("Nothing left today", "Hôm nay không còn việc"),
                detail,
                page,
            )
        }
    }
}

const PAD: f32 = 7.0;
const TEXT_GAP: f32 = 8.0;

fn title_style() -> TextStyle {
    TextStyle::new(12.0).weight(Weight::Semibold).color(Color::white(0.96))
}

fn detail_style() -> TextStyle {
    TextStyle::new(11.0).color(Color::white(0.66))
}

fn art_side(h: f32) -> f32 {
    (h - 2.0 * PAD).clamp(12.0, 26.0)
}

/// Bề rộng vừa đủ cho nội dung (dp).
fn wanted_w(c: &mut Canvas<'_>, line: &Line, h: f32) -> f32 {
    let mut text = c.measure(&line.title, &title_style(), 1000.0).0;
    let detail = c.measure(&line.detail, &detail_style(), 1000.0).0;
    if h >= TWO_LINES_H {
        text = text.max(detail);
    } else if !line.detail.is_empty() {
        text += TEXT_GAP + detail;
    }
    let side = if line.side.is_empty() {
        0.0
    } else {
        c.measure(&line.side, &detail_style(), 200.0).0 + TEXT_GAP
    };
    let max = if line.alert { MAX_ALERT_W } else { MAX_W };
    (PAD + art_side(h) + TEXT_GAP + text + side + 14.0).ceil().min(max)
}

fn paint(
    c: &mut Canvas<'_>,
    theme: TaskbarTheme,
    colors: TaskbarPalette,
    line: &Line,
    art: Option<(&Image, Option<Color>)>,
    w: f32,
    h: f32,
) {
    let body = Rect::new(0.5, 0.5, w - 1.0, h - 1.0);
    let r = (h / 2.0).min(14.0);
    let gradient = match colors {
        TaskbarPalette::Nord => Some((0x265362, 0x273346, 0x92DAD8)),
        TaskbarPalette::Mocha => Some((0x593951, 0x29253F, 0xF1B9DB)),
        TaskbarPalette::Tokyo => Some((0x3D3378, 0x112746, 0x90AEFF)),
        TaskbarPalette::Default => match theme {
            TaskbarTheme::Christmas => Some((0x10463F, 0x102938, 0xA5EAD9)),
            TaskbarTheme::Tet => Some((0x932533, 0x50152C, 0xFFDC66)),
            _ => None,
        },
    };
    if let Some((left, right, _)) = gradient {
        c.fill_rrect_gradient(body, r, Color::hex(left), Color::hex(right), true);
    } else {
        c.fill_rrect(body, r, Color::hex(0x15171E));
    }
    let tint = match (&line.mark, art) {
        (Mark::Art(_), Some((_, color))) => color,
        (Mark::Icon(_, color), _) if line.alert => Some(*color),
        _ => None,
    };
    if let Some(tint) = tint {
        c.fill_rrect_gradient(body, r, tint.with_alpha(0.38), tint.with_alpha(0.06), true);
    }
    let border = gradient.map_or(Color::white(0.14), |(_, _, accent)| Color::hex(accent).with_alpha(0.52));
    c.stroke_rrect(body, r, border, 1.0);
    let side = art_side(h);
    let mark = Rect::new(PAD, (h - side) / 2.0, side, side);
    match (&line.mark, art) {
        (Mark::Art(_), Some((img, _))) => c.image(img, mark, 6.0),
        (Mark::Icon(icon, color), _) => {
            c.fill_circle(mark.center(), side / 2.0, color.with_alpha(0.22));
            c.icon(*icon, Rect::from_center(mark.center(), side * 0.56, side * 0.56), *color);
        }
        _ => c.icon(Icon::Music, mark, Color::white(0.9)),
    }
    // Decorate the corner of the artwork without moving any text or hit targets.
    let center = Point::new(mark.right() - 1.0, mark.y + 3.5);
    if theme == TaskbarTheme::Christmas {
        c.fill_circle(center, 5.5, Color::hex(0xBE3043));
        for i in 0..3 {
            let a = i as f32 * std::f32::consts::PI / 3.0;
            let (dy, dx) = a.sin_cos();
            c.line(
                Point::new(center.x - dx * 4.0, center.y - dy * 4.0),
                Point::new(center.x + dx * 4.0, center.y + dy * 4.0),
                Color::white(1.0),
                1.3,
            );
        }
    } else if theme == TaskbarTheme::Tet {
        for i in 0..5 {
            let (dx, dy) = (i as f32 * std::f32::consts::TAU / 5.0).sin_cos();
            c.fill_circle(Point::new(center.x + dx * 3.4, center.y + dy * 3.4), 2.5, Color::hex(0xFFDC66));
        }
        c.fill_circle(center, 2.0, Color::hex(0xEA5833));
    }
    let x = mark.right() + TEXT_GAP;
    let mut right = w - 12.0;
    if !line.side.is_empty() {
        let (sw, sh) = c.measure(&line.side, &detail_style(), 200.0);
        let at = Rect::new(right - sw, (h - sh) / 2.0, sw + 1.0, sh);
        c.text(&line.side, at, &detail_style());
        right -= sw + TEXT_GAP;
    }
    let tw = (right - x).max(1.0);
    if h >= TWO_LINES_H && !line.detail.is_empty() {
        c.text(&line.title, Rect::new(x, h / 2.0 - 16.0, tw, 16.0), &title_style());
        c.text(&line.detail, Rect::new(x, h / 2.0 + 1.0, tw, 14.0), &detail_style());
        return;
    }
    let (title_w, title_h) = c.measure(&line.title, &title_style(), 1000.0);
    c.text(&line.title, Rect::new(x, (h - title_h) / 2.0, tw, title_h), &title_style());
    let left = tw - title_w - TEXT_GAP;
    if left > 24.0 {
        let dh = c.measure(&line.detail, &detail_style(), 1000.0).1;
        let at = Point::new(x + title_w + TEXT_GAP, (h - dh) / 2.0);
        c.text(&line.detail, Rect::new(at.x, at.y, left, dh), &detail_style());
    }
}

fn whole(w: i32, h: i32) -> RECT {
    RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    }
}

/// Vẽ `line` vào `gfx` vừa với `room`; trả về vị trí cửa sổ.
fn draw(gfx: &mut Gfx, room: &Room, line: &Line, st: &AppState) -> Result<(i32, i32)> {
    let s = room.scale();
    gfx.set_dpi(room.dpi as f32);
    let (_, _, _, h) = room.place(MAX_W);
    // Đo chữ cần một khung hình đang mở; bề mặt cũ đủ dùng cho việc đó.
    let want = {
        let mut c = gfx.begin(whole(0, 0))?;
        wanted_w(&mut c, line, h as f32 / s)
    };
    gfx.end()?;
    let (x, y, w, h) = room.place(want);
    gfx.set_surface(w, h)?;
    let art = st
        .media
        .as_ref()
        .and_then(|m| m.art.as_ref().map(|img| (img, m.art_color)))
        .filter(|_| matches!(&line.mark, Mark::Art(_)));
    {
        let mut c = gfx.begin(whole(w, h))?;
        paint(
            &mut c,
            st.settings.notices.taskbar_theme.resolve(Date::of(&st.local)),
            st.settings.notices.taskbar_palette,
            line,
            art,
            w as f32 / s,
            h as f32 / s,
        );
    }
    gfx.end()?;
    Ok((x, y))
}

pub struct Strip {
    hwnd: HWND,
    gfx: Gfx,
    shown: Option<(Line, Room, TaskbarTheme, TaskbarPalette, Date)>,
}

const CLASS: windows::core::PCWSTR = w!("NamiBarStrip");

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // Kích thước do `draw` đặt theo DPI của taskbar.
        WM_DPICHANGED => LRESULT(0),
        WM_LBUTTONUP | WM_RBUTTONUP => {
            crate::app::with_app(|app| app.strip_clicked(msg == WM_RBUTTONUP));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

impl Strip {
    /// `hidden`: để dải ngoài ảnh chụp màn hình, như thanh chính.
    pub fn open(hidden: bool) -> Result<Self> {
        let hwnd = unsafe {
            let hinst = GetModuleHandleW(None)?;
            let class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_HAND)?,
                lpszClassName: CLASS,
                ..Default::default()
            };
            // Bật lại lần hai: lớp đã đăng ký từ trước, vẫn dùng được.
            RegisterClassExW(&class);
            let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            CreateWindowExW(ex, CLASS, w!("NamiBar"), WS_POPUP, 0, 0, 1, 1, None, None, hinst, None)?
        };
        if hidden && !crate::window::leave_out_of_capture(hwnd) {
            crate::pwarn!("taskbar strip: Windows refused to leave it out of captures");
        }
        match Gfx::software(96.0, hwnd) {
            Ok(mut gfx) => {
                gfx.set_surface(1, 1)?;
                Ok(Self { hwnd, gfx, shown: None })
            }
            Err(e) => {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                Err(e)
            }
        }
    }

    /// Hiện `line` tại `room`; `None` ở một trong hai thì ẩn. Không đổi gì thì
    /// không vẽ lại.
    pub fn show(&mut self, line: Option<Line>, room: Option<Room>, st: &AppState) {
        let next = line.zip(room).map(|(line, room)| {
            (
                line,
                room,
                st.settings.notices.taskbar_theme,
                st.settings.notices.taskbar_palette,
                Date::of(&st.local),
            )
        });
        if next == self.shown {
            return;
        }
        let was_hidden = self.shown.is_none();
        let drawn = match &next {
            Some((line, room, ..)) => {
                let gfx = &mut self.gfx;
                draw(gfx, room, line, st).and_then(|(x, y)| crate::window::keep_layered_reset(|| gfx.present(x, y)))
            }
            None => Ok(()),
        };
        if let Err(e) = &drawn {
            crate::pwarn!("taskbar strip: drawing failed ({e})");
        }
        self.shown = next.filter(|_| drawn.is_ok());
        unsafe {
            if self.shown.is_none() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            } else if was_hidden {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.to_top();
            }
        }
    }

    pub fn line(&self) -> Option<&Line> {
        self.shown.as_ref().map(|(line, ..)| line)
    }

    unsafe fn to_top(&self) {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
    }

    /// Taskbar tự nổi lên khi được bấm: đưa dải lên lại nếu đang bị che.
    pub fn raise(&self) {
        if self.shown.is_none() {
            return;
        }
        unsafe {
            let mut r = RECT::default();
            if GetWindowRect(self.hwnd, &mut r).is_err() {
                return;
            }
            let mid = POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            };
            if WindowFromPoint(mid) != self.hwnd {
                self.to_top();
            }
        }
    }
}

impl Drop for Strip {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
pub(crate) fn preview(gfx: &mut Gfx, room: &Room, line: &Line, st: &AppState) {
    draw(gfx, room, line, st).unwrap();
}
