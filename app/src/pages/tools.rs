//! Bảng Công cụ trên Trang chủ: đổi tệp, sổ tính, sửa chữ vừa chép, giữ máy thức.
//! Không có gì chạy nền: tệp chỉ được đọc và Office chỉ được mở khi người dùng bấm đổi.

use super::PAGE_W;
use crate::commands::{Command, ToolCmd};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::convert::{News, Outcome, Picked};
use crate::services::rates::{RatesInfo, CREDIT_URL};
use crate::state::AppState;
use crate::ui::{wid, wid_n, CursorKind, FieldEdit, KeyInput, PillStyle, Ui};
use notchneik_core::calc::{self, Line, Value, MAX_INPUT};
use notchneik_core::cliphist::MAX_CHARS;
use notchneik_core::convert::{offers, Kind, To};
use notchneik_core::datetime::Date;
use notchneik_core::geom::{palette, Color, Rect};
use notchneik_core::memo::Memo;
use notchneik_core::money_words;
use notchneik_core::sheets::{MAX_LINES, MAX_SHEETS};
use notchneik_core::text_tools::TextTool;
use notchneik_core::textedit::TextEdit;
use notchneik_core::{t, tf};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Chiều cao của bảng (dp).
pub const TOOLS_H: f32 = 312.0;
/// Cao hơn ở trang "Thêm" vì trang đó có năm hàng.
pub fn height(t: &ToolsUi) -> f32 {
    let whole = t.rename.open() || t.sort.open || t.focus.open;
    TOOLS_H
        + if t.tab == Tab::More && !whole {
            super::extras::EXTRA_H
        } else {
            0.0
        }
}

pub(super) const PAD: f32 = 16.0;
pub(super) const SIDE: f32 = PAGE_W - 2.0 * PAD;
pub(super) const TABS_Y: f32 = 46.0;
const BODY_Y: f32 = 88.0;
const BODY_H: f32 = TOOLS_H - BODY_Y - 14.0;
const NOTE_S: f64 = 2.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Convert,
    Calc,
    Text,
    /// Mở từ trang Thêm.
    Voice,
    More,
}

/// Một lượt đổi tệp đang chạy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Job {
    pub id: u64,
    pub to: To,
    part: f32,
    stopping: bool,
}

type SheetKey = (String, Date, Option<i64>);

#[derive(Debug, Default)]
pub struct ToolsUi {
    pub open: bool,
    pub tab: Tab,
    pub picked: Option<Picked>,
    /// Đang chờ hộp thoại chọn tệp của Windows.
    pub picking: bool,
    /// Lần chọn vừa rồi không có tệp nào đổi được.
    none_fit: bool,
    pub job: Option<Job>,
    /// Bật lên để dừng lượt đang chạy.
    pub stop: Option<Arc<AtomicBool>>,
    /// Kết quả của lượt này được đặt lên Kệ.
    pub to_shelf: bool,
    /// Đoạn vừa dịch quá dài: phải tự dán vào trang dịch.
    pub paste_there: bool,
    /// Ghi cả tiếng phát trên máy.
    computer_sound: bool,
    last_job: u64,
    done: Option<Outcome>,
    /// Kết quả chưa được nhìn thấy: giữ bảng cho lần mở tới.
    unseen: bool,
    /// Đang giữ máy và màn hình không tự tắt.
    pub awake: bool,
    copied: Option<(bool, f64)>,
    scroll: usize,
    /// Dòng đang gõ trong sổ tính.
    line: usize,
    /// Phím đã gõ nhưng chưa tới lượt, khi nhiều phím đến trong một khung hình.
    waiting: Vec<KeyInput>,
    answers: Memo<SheetKey, Vec<Line>>,
    pub fetching: bool,
    fetch_failed: bool,
    /// Đổi tên các mục trên Kệ; đang mở thì thay cả bảng.
    pub rename: super::rename::RenameUi,
    pub more: super::extras::MoreUi,
    pub sort: super::sorting::SortUi,
    pub focus: super::focus::FocusUi,
}

impl ToolsUi {
    pub fn show(&mut self) {
        self.open = true;
        self.none_fit = false;
    }

    /// Thanh đóng lại: về Trang chủ ở lần mở sau, trừ khi còn việc dang dở.
    pub fn leave(&mut self) {
        if !self.picking && self.job.is_none() && !self.unseen && !self.sort.working && !self.sort.choosing {
            self.open = false;
            self.done = None;
            self.none_fit = false;
        }
        self.rename.leave();
        self.more.leave();
        self.sort.leave();
        self.focus.open = false;
    }

    pub fn close(&mut self) {
        self.unseen = false;
        self.open = false;
        self.rename.leave();
        self.more.leave();
        self.sort.leave();
        self.focus.open = false;
    }

    pub fn begin(&mut self, to: To) -> u64 {
        self.last_job += 1;
        self.done = None;
        self.job = Some(Job {
            id: self.last_job,
            to,
            part: 0.0,
            stopping: false,
        });
        self.last_job
    }

    pub fn begin_zip(&mut self, files: Vec<String>) -> u64 {
        self.reset();
        self.to_shelf = true;
        self.picked = Some(Picked {
            kind: Kind::Any,
            files,
            skipped: 0,
            office: false,
        });
        self.begin(To::Zip)
    }

    /// Ghi nhận tin từ dịch vụ đổi tệp; trả về kết quả của lượt vừa xong.
    pub fn news(&mut self, news: News) -> Option<Outcome> {
        match news {
            News::Picked(picked) => {
                // Đóng hộp thoại mà không chọn thì giữ những gì đang có.
                if picked.is_some() {
                    self.reset();
                    self.picked = picked;
                    self.tab = Tab::Convert;
                }
                self.picking = false;
                None
            }
            News::NoneFit => {
                self.reset();
                self.none_fit = true;
                self.picking = false;
                self.tab = Tab::Convert;
                None
            }
            News::Progress { job, part } => {
                if let Some(j) = self.job.as_mut().filter(|j| j.id == job) {
                    j.part = part;
                }
                None
            }
            News::Done { job, outcome } => {
                self.job.take_if(|j| j.id == job)?;
                self.stop = None;
                self.unseen = !outcome.stopped;
                self.done = Some(outcome.clone());
                Some(outcome)
            }
        }
    }

    pub fn copy_result(&mut self, ok: bool, now: f64) {
        self.copied = Some((ok, now + NOTE_S));
    }

    pub fn rates_result(&mut self, ok: bool) {
        self.fetching = false;
        self.fetch_failed = !ok;
    }

    fn reset(&mut self) {
        self.picked = None;
        self.done = None;
        self.none_fit = false;
    }
}

/// Lời báo khi đổi xong mà bảng đang đóng: tiêu đề và dòng phụ.
pub fn finished_text(o: &Outcome) -> (String, String) {
    if o.made.is_empty() {
        return (t!("Couldn’t convert", "Không đổi được tệp").into(), o.why.clone());
    }
    let title = if o.failed.is_empty() {
        t!("Files converted", "Đã đổi tệp xong").into()
    } else {
        let n = o.failed.len();
        tf!("Converted, {n} failed", "Đổi xong, {n} tệp lỗi")
    };
    (title, file_name(&o.made[0]))
}

pub(super) fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

pub(super) fn bold(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold)
}

pub(super) fn dim(size: f32) -> TextStyle {
    TextStyle::new(size).color(palette::TEXT_DIM)
}

pub(super) fn wrapped(size: f32) -> TextStyle {
    TextStyle {
        wrap: true,
        vcenter: false,
        ..TextStyle::new(size)
    }
}

pub(super) fn sky(ui: &Ui) -> Color {
    if ui.c.look().light {
        Color::hex(0x125DA6)
    } else {
        Color::hex(0x82C6FF)
    }
}

pub(super) fn mint(ui: &Ui) -> Color {
    if ui.c.look().light {
        Color::hex(0x006D5A)
    } else {
        Color::hex(0x64E4CC)
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    if st.ui.tools.rename.open() {
        super::rename::draw(ui, st, body);
        return;
    }
    if st.ui.tools.sort.open {
        super::sorting::draw(ui, st, body);
        return;
    }
    if st.ui.tools.focus.open {
        super::focus::draw(ui, st, body);
        return;
    }
    let (blue, green) = (sky(ui), mint(ui));
    let x = body.x + PAD;
    let y = body.y + TABS_Y;
    let tabs = [
        (Tab::Convert, "tools.tab.convert", t!("Convert", "Đổi tệp")),
        (Tab::Calc, "tools.tab.calc", t!("Calculate", "Sổ tính")),
        (Tab::Text, "tools.tab.text", t!("Text", "Sửa chữ")),
        (Tab::More, "tools.tab.more", t!("More", "Thêm")),
    ];
    let mut at = x;
    let w = (SIDE - 15.0) / 4.0;
    // Có gì đang bật ở trang Thêm thì nhìn từ trang nào cũng thấy.
    let busy = st.ui.tools.awake || st.paste_queue.on() || st.recording.voice;
    for (tab, id, title) in tabs {
        let current = st.ui.tools.tab;
        // Ghi âm mở ra từ trang Thêm.
        let style = if current == tab || (tab == Tab::More && current == Tab::Voice) {
            PillStyle::Primary(blue)
        } else if tab == Tab::More && busy {
            PillStyle::Primary(green)
        } else {
            PillStyle::Utility
        };
        if ui.pill(wid(id), Rect::new(at, y, w, 30.0), title, None, style).clicked && st.ui.tools.tab != tab {
            ui.blur();
            st.ui.tools.tab = tab;
            st.ui.tools.copied = None;
            st.ui.tools.paste_there = false;
        }
        at += w + 5.0;
    }
    if st.ui.tools.copied.is_some_and(|c| c.1 <= ui.now) {
        st.ui.tools.copied = None;
    }
    if st.ui.tools.copied.is_some() {
        ui.request_live_fps(4.0);
    }
    let r = Rect::new(x, body.y + BODY_Y, SIDE, BODY_H);
    match st.ui.tools.tab {
        Tab::Convert => draw_convert(ui, st, r),
        Tab::Calc => draw_calc(ui, st, r),
        Tab::Text => draw_text(ui, st, r),
        Tab::Voice => draw_voice(ui, st, r),
        Tab::More => super::extras::draw(ui, st, r),
    }
}

pub(super) fn card(ui: &mut Ui, r: Rect) {
    ui.c.fill_rrect(r, 14.0, Color::white(0.055));
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 13.5, Color::white(0.10), 1.0);
}

/// Dòng báo "Đã chép", nếu vừa chép.
fn copied_note(ui: &mut Ui, st: &AppState, r: Rect, otherwise: &str) {
    let (text, color) = match st.ui.tools.copied {
        Some((true, _)) => (t!("Copied. Paste with Ctrl+V", "Đã chép. Dán bằng Ctrl+V"), mint(ui)),
        Some((false, _)) => (t!("Copy failed, try again", "Chưa chép được, hãy thử lại"), palette::ORANGE),
        None => (otherwise, palette::TEXT_DIM),
    };
    ui.c.text(text, r, &TextStyle::new(12.0).color(color));
}

// ---------------------------------------------------------------- đổi tệp

fn kind_icon(kind: Kind) -> Icon {
    match kind {
        Kind::Picture => Icon::Camera,
        Kind::Sheet => Icon::Grid,
        Kind::Slides => Icon::Monitor,
        Kind::Video => Icon::Video,
        Kind::Sound => Icon::Music,
        Kind::Document | Kind::Pdf | Kind::Any => Icon::File,
    }
}

fn draw_convert(ui: &mut Ui, st: &mut AppState, r: Rect) {
    card(ui, r);
    if let Some(job) = st.ui.tools.job {
        draw_job(ui, st, r, job);
    } else if st.ui.tools.done.is_some() {
        draw_done(ui, st, r);
    } else if st.ui.tools.picked.is_some() {
        draw_offers(ui, st, r);
    } else {
        draw_pick(ui, st, r);
    }
}

fn draw_pick(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let blue = sky(ui);
    ui.c.icon(Icon::File, Rect::new(r.center().x - 14.0, r.y + 28.0, 28.0, 28.0), blue);
    let title = if st.ui.tools.none_fit {
        t!("Those files can’t be converted", "Các tệp đó không đổi được")
    } else {
        t!("Convert files, originals stay as they are", "Đổi định dạng, tệp gốc giữ nguyên")
    };
    ui.c.text(title, Rect::new(r.x + 12.0, r.y + 68.0, r.w - 24.0, 22.0), &bold(14.5).center());
    ui.c.text(
        t!(
            "Office files, PDF, pictures, video and sound",
            "Word, Excel, PowerPoint, PDF, ảnh, video, âm thanh"
        ),
        Rect::new(r.x + 12.0, r.y + 91.0, r.w - 24.0, 20.0),
        &dim(12.5).center(),
    );
    let shelf = if st.settings.pages.shelf { st.store.shelf.items.len() } else { 0 };
    let (a, b, gap) = (130.0, 168.0, 8.0);
    let total = if shelf > 0 { a + gap + b } else { a };
    let y = r.y + 130.0;
    let x = r.center().x - total / 2.0;
    let (label, style) = if st.ui.tools.picking {
        (t!("Choosing…", "Đang chọn…"), PillStyle::Disabled)
    } else {
        (t!("Choose files", "Chọn tệp"), PillStyle::Primary(blue))
    };
    if ui
        .pill(wid("tools.pick"), Rect::new(x, y, a, 34.0), label, Some(Icon::Folder), style)
        .clicked
        && !st.ui.tools.picking
    {
        st.cmd(Command::Tool(ToolCmd::Pick));
    }
    if shelf > 0
        && ui
            .pill(
                wid("tools.shelf"),
                Rect::new(x + a + gap, y, b, 34.0),
                &tf!("From shelf ({shelf})", "Lấy từ Kệ tệp ({shelf})"),
                Some(Icon::Tray),
                PillStyle::Neutral,
            )
            .clicked
        && !st.ui.tools.picking
    {
        st.cmd(Command::Tool(ToolCmd::FromShelf));
    }
}

/// Hàng đầu của thẻ: biểu tượng, tên và dòng phụ.
pub(super) fn heading(ui: &mut Ui, r: Rect, icon: Icon, tint: Color, title: &str, sub: &str) {
    let art = Rect::new(r.x + 14.0, r.y + 14.0, 40.0, 40.0);
    ui.c.fill_rrect(art, 11.0, tint.with_alpha(0.16));
    ui.c.icon(icon, art.inset(10.0, 10.0), tint);
    let line = Rect::new(art.right() + 12.0, r.y + 14.0, r.w - 120.0, 21.0);
    ui.c.text(title, line, &bold(14.5));
    ui.c.text(sub, line.offset(0.0, 21.0), &dim(12.0));
}

fn files_text(p: &Picked) -> (String, String) {
    let n = p.files.len();
    let title = if n == 1 {
        file_name(&p.files[0])
    } else {
        let kind = p.kind.label();
        tf!("{n} files ({kind})", "{n} tệp {kind}")
    };
    let sub = if p.skipped > 0 {
        let k = p.skipped;
        tf!("{k} other files left out", "Bỏ qua {k} tệp khác loại hoặc không còn")
    } else {
        t!("Results go next to the originals", "Kết quả nằm cạnh tệp gốc").to_string()
    };
    (title, sub)
}

fn draw_offers(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let blue = sky(ui);
    let Some(p) = st.ui.tools.picked.clone() else { return };
    let (title, sub) = files_text(&p);
    heading(ui, r, kind_icon(p.kind), blue, &title, &sub);
    let x = Rect::new(r.right() - 44.0, r.y + 16.0, 32.0, 32.0);
    if ui.icon_button(wid("tools.reset"), x, Icon::Close, palette::TEXT_DIM, 14.0).clicked {
        st.ui.tools.reset();
        return;
    }
    let all = offers(p.kind, &p.files, p.office);
    let label = Rect::new(r.x + 14.0, r.y + 70.0, r.w - 28.0, 18.0);
    if all.is_empty() {
        ui.c.text(
            t!(
                "This needs Microsoft Office on this PC",
                "Loại tệp này cần Microsoft Office trên máy"
            ),
            label.offset(0.0, 10.0),
            &bold(13.0).color(palette::ORANGE),
        );
        return;
    }
    ui.c.text(t!("Convert to", "Đổi sang"), label, &dim(12.5));
    let mut at = r.x + 14.0;
    let y = r.y + 95.0;
    for to in all {
        let name = to.label();
        let w = ui.pill_width(&name, false, false).max(66.0);
        if ui
            .pill(
                wid_n("tools.to", to as u64),
                Rect::new(at, y, w, 34.0),
                &name,
                None,
                PillStyle::Primary(blue),
            )
            .clicked
        {
            st.cmd(Command::Tool(ToolCmd::Start(to)));
        }
        at += w + 7.0;
    }
    let hint = match p.kind {
        Kind::Picture if p.files.len() > 1 => t!("PDF joins the pictures into one file", "Chọn PDF sẽ ghép các ảnh thành một tệp"),
        Kind::Picture => t!("Smaller: for e-mail and chat", "Ảnh nhẹ: thu nhỏ để gửi mail, nhắn tin"),
        Kind::Video => t!(
            "Smaller: up to 720p, for e-mail and chat",
            "Video nhẹ: tối đa 720p, để gửi mail, nhắn tin"
        ),
        Kind::Sound => t!("Smaller: enough for speech", "Âm thanh nhẹ: đủ rõ cho giọng nói"),
        Kind::Any => "",
        Kind::Pdf if p.office => t!("Scanned pages stay pictures in Word", "Trang quét từ giấy vẫn là ảnh khi sang Word"),
        Kind::Pdf => t!(
            "Word and text need Microsoft Office",
            "Muốn sang Word hoặc văn bản, máy cần có Microsoft Office"
        ),
        Kind::Sheet => t!("CSV makes one file for each sheet", "CSV tạo một tệp cho mỗi trang tính"),
        Kind::Document | Kind::Slides => t!("Pictures: one for each page", "Chọn ảnh sẽ tạo một ảnh cho mỗi trang"),
    };
    ui.c.text(hint, Rect::new(r.x + 14.0, r.y + 142.0, r.w - 28.0, 18.0), &dim(12.0));
}

fn draw_job(ui: &mut Ui, st: &mut AppState, r: Rect, job: Job) {
    let blue = sky(ui);
    let name = st.ui.tools.picked.as_ref().map(|p| files_text(p).0).unwrap_or_default();
    let to = job.to.label();
    let title = tf!("Converting to {to}…", "Đang đổi sang {to}…");
    heading(ui, r, Icon::File, blue, &title, &name);
    let part = ui.motion(wid("tools.part"), job.part, 0.0, false);
    let bar = Rect::new(r.x + 14.0, r.y + 82.0, r.w - 78.0, 8.0);
    ui.progress_bar(wid("tools.bar"), bar, part, blue, false);
    ui.c.text(
        &format!("{:.0}%", part * 100.0),
        Rect::new(bar.right() + 8.0, bar.y - 6.0, 46.0, 20.0),
        &bold(12.5).tabular(),
    );
    let (label, style) = if job.stopping {
        (t!("Stopping…", "Đang dừng…"), PillStyle::Disabled)
    } else {
        (t!("Stop", "Dừng"), PillStyle::Neutral)
    };
    let stop = Rect::new(r.x + 14.0, r.y + 112.0, 110.0, 34.0);
    if ui.pill(wid("tools.stop"), stop, label, Some(Icon::Close), style).clicked && !job.stopping {
        if let Some(j) = st.ui.tools.job.as_mut() {
            j.stopping = true;
        }
        st.cmd(Command::Tool(ToolCmd::Stop));
    }
    ui.c.text(
        t!("You can close the bar meanwhile", "Có thể đóng thanh trong lúc chờ"),
        Rect::new(stop.right() + 12.0, stop.y, r.w - 150.0, stop.h),
        &dim(12.0),
    );
}

fn draw_done(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let (blue, green) = (sky(ui), mint(ui));
    st.ui.tools.unseen = false;
    let Some(o) = st.ui.tools.done.clone() else { return };
    let y = r.y + 126.0;
    let again = |ui: &mut Ui, st: &mut AppState, x: f32| {
        let b = Rect::new(x, y, 122.0, 34.0);
        if ui
            .pill(wid("tools.again"), b, t!("Another file", "Đổi tệp khác"), None, PillStyle::Neutral)
            .clicked
        {
            st.ui.tools.reset();
        }
    };
    let Some(first) = o.made.first() else {
        let title = if o.stopped {
            t!("Stopped", "Đã dừng")
        } else {
            t!("Couldn’t convert", "Không đổi được tệp")
        };
        let sub = if o.stopped {
            t!("The originals are unchanged", "Tệp gốc vẫn giữ nguyên")
        } else {
            ""
        };
        heading(ui, r, Icon::Close, palette::ORANGE, title, sub);
        ui.c.text(&o.why, Rect::new(r.x + 14.0, r.y + 66.0, r.w - 28.0, 50.0), &wrapped(13.0));
        again(ui, st, r.x + 14.0);
        return;
    };
    let n = o.made.len();
    let title = if n == 1 {
        file_name(first)
    } else {
        tf!("{n} files made", "Đã tạo {n} tệp")
    };
    heading(
        ui,
        r,
        Icon::Check,
        green,
        &title,
        t!("Saved next to the original", "Đã lưu cạnh tệp gốc"),
    );
    if !o.failed.is_empty() {
        let (k, name) = (o.failed.len(), file_name(&o.failed[0]));
        let why = &o.why;
        ui.c.text(
            &tf!("{k} failed ({name}): {why}", "{k} tệp lỗi ({name}): {why}"),
            Rect::new(r.x + 14.0, r.y + 66.0, r.w - 28.0, 50.0),
            &wrapped(12.5).color(palette::ORANGE),
        );
    }
    let folder = Path::new(first).is_dir();
    let mut x = r.x + 14.0;
    if n == 1 && !folder {
        let b = Rect::new(x, y, 106.0, 34.0);
        if ui
            .pill(
                wid("tools.open"),
                b,
                t!("Open file", "Mở tệp"),
                Some(Icon::Open),
                PillStyle::Primary(blue),
            )
            .clicked
        {
            st.cmd(Command::Tool(ToolCmd::Open(first.clone())));
        }
        x = b.right() + 8.0;
    }
    let b = Rect::new(x, y, 134.0, 34.0);
    if ui
        .pill(
            wid("tools.folder"),
            b,
            t!("Open folder", "Mở thư mục"),
            Some(Icon::Folder),
            PillStyle::Neutral,
        )
        .clicked
    {
        let dir = if folder && n == 1 {
            first.clone()
        } else {
            Path::new(first)
                .parent()
                .map_or_else(String::new, |p| p.to_string_lossy().into_owned())
        };
        st.cmd(Command::Tool(ToolCmd::Open(dir)));
    }
    again(ui, st, b.right() + 8.0);
}

// ---------------------------------------------------------------- ghi âm

fn draw_voice(ui: &mut Ui, st: &mut AppState, r: Rect) {
    card(ui, r);
    let blue = sky(ui);
    ui.c.icon(Icon::Mic, Rect::new(r.center().x - 14.0, r.y + 22.0, 28.0, 28.0), blue);
    ui.c.text(
        t!("Record the microphone to an M4A file", "Ghi âm từ micro ra tệp M4A"),
        Rect::new(r.x + 12.0, r.y + 58.0, r.w - 24.0, 22.0),
        &bold(14.5).center(),
    );
    ui.c.text(
        t!("Tell people before recording them", "Nhớ báo trước cho người được ghi âm"),
        Rect::new(r.x + 12.0, r.y + 81.0, r.w - 24.0, 20.0),
        &dim(12.5).center(),
    );
    let (a, b, gap) = (206.0, 130.0, 8.0);
    let x = r.center().x - (a + gap + b) / 2.0;
    let both = st.ui.tools.computer_sound;
    let (icon, style) = if both {
        (Icon::Check, PillStyle::Primary(mint(ui)))
    } else {
        (Icon::Volume, PillStyle::Neutral)
    };
    let label = t!("Computer sound too", "Thu cả tiếng trên máy");
    if ui
        .pill(wid("voice.both"), Rect::new(x, r.y + 126.0, a, 34.0), label, Some(icon), style)
        .clicked
    {
        st.ui.tools.computer_sound = !both;
    }
    let busy = st.recording.active;
    let (label, style) = if busy {
        (t!("Recording…", "Đang ghi…"), PillStyle::Disabled)
    } else {
        (t!("Record", "Ghi âm"), PillStyle::Primary(palette::RED))
    };
    let go = Rect::new(x + a + gap, r.y + 126.0, b, 34.0);
    if ui.pill(wid("voice.go"), go, label, Some(Icon::Mic), style).clicked && !busy {
        st.cmd(Command::Tool(ToolCmd::RecordVoice(both)));
    }
    ui.c.text(
        t!(
            "For online meetings, turn on computer sound",
            "Họp trực tuyến thì bật thêm tiếng trên máy"
        ),
        Rect::new(r.x + 12.0, r.y + 170.0, r.w - 24.0, 20.0),
        &dim(12.0).center(),
    );
}

// ---------------------------------------------------------------- sổ tính

const LINE_H: f32 = 27.0;
const VISIBLE: usize = 6;

/// Chuyển con trỏ sang dòng `at` của sổ.
fn focus_line(ui: &mut Ui, at: usize, text: &str) {
    let id = wid_n("calc.line", at as u64);
    ui.input.focused = Some(id);
    ui.input.edit = Some(FieldEdit {
        id,
        edit: TextEdit::new(text, MAX_INPUT),
        scroll: 0.0,
        measures: Memo::default(),
    });
    ui.request_repaint();
}

/// Phím dành cho cả sổ chứ không riêng dòng đang gõ.
fn for_sheet(key: &KeyInput, line: &str) -> bool {
    match key {
        KeyInput::Up | KeyInput::Down | KeyInput::Enter => true,
        KeyInput::Backspace => line.is_empty(),
        KeyInput::Paste(s) => s.trim_end().contains('\n'),
        _ => false,
    }
}

/// Đổi dòng theo `key`. Trả về dòng cần chuyển tới, và sổ có thay đổi hay không.
fn sheet_key(lines: &mut Vec<String>, at: usize, key: KeyInput) -> (Option<usize>, bool) {
    let below = (at + 1 < lines.len()).then_some(at + 1);
    match key {
        KeyInput::Up => (at.checked_sub(1), false),
        KeyInput::Down => (below, false),
        // Dòng trống có sẵn ở dưới thì dùng luôn.
        KeyInput::Enter if lines.len() >= MAX_LINES || below.is_some_and(|b| lines[b].is_empty()) => (below, false),
        KeyInput::Enter => {
            lines.insert(at + 1, String::new());
            (Some(at + 1), true)
        }
        KeyInput::Backspace if at > 0 => {
            lines.remove(at);
            (Some(at - 1), true)
        }
        KeyInput::Paste(s) => {
            // Mỗi dòng dán vào thành một dòng của sổ, thế chỗ dòng trống đang đứng.
            let from = if lines[at].is_empty() { at } else { at + 1 };
            let room = MAX_LINES - lines.len() + (at + 1 - from);
            let new = s.trim_end().lines().take(room);
            let new: Vec<String> = new.map(|l| l.trim().chars().take(MAX_INPUT).collect()).collect();
            if new.is_empty() {
                return (None, false);
            }
            let last = from + new.len() - 1;
            lines.splice(from..at + 1, new);
            (Some(last), true)
        }
        _ => (None, false),
    }
}

/// Xử lý phím của khung hình này theo đúng thứ tự gõ: hoặc một phím của sổ,
/// hoặc các phím của ô đang gõ. Phần còn lại chờ khung hình sau.
fn line_keys(ui: &mut Ui, waiting: &mut Vec<KeyInput>, lines: &mut Vec<String>, at: usize) -> (Option<usize>, bool) {
    let mut keys = std::mem::take(waiting);
    keys.append(&mut ui.input.keys);
    if keys.is_empty() {
        return (None, false);
    }
    let done = if for_sheet(&keys[0], &lines[at]) {
        sheet_key(lines, at, keys.remove(0))
    } else {
        // Từ phím thứ hai, dòng không còn chắc là trống: Backspace thuộc về ô.
        let own = keys.iter().take_while(|k| !for_sheet(k, "-")).count();
        let rest = keys.split_off(own);
        ui.input.keys = std::mem::replace(&mut keys, rest);
        (None, false)
    };
    *waiting = keys;
    ui.request_repaint();
    done
}

fn draw_calc(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let mut lines: Vec<String> = st.store.sheets.text().split('\n').map(str::to_string).collect();
    let focused = (0..lines.len()).find(|i| ui.input.focused == Some(wid_n("calc.line", *i as u64)));
    let mut changed = false;
    if let Some(at) = focused {
        let typing = !ui.input.keys.is_empty() || !st.ui.tools.waiting.is_empty();
        let (to, edited) = line_keys(ui, &mut st.ui.tools.waiting, &mut lines, at);
        changed = edited;
        if let Some(to) = to {
            focus_line(ui, to, &lines[to]);
        }
        let line = to.unwrap_or(at);
        st.ui.tools.line = line;
        if typing {
            let s = &mut st.ui.tools.scroll;
            *s = (*s).clamp((line + 1).saturating_sub(VISIBLE), line);
        }
    } else {
        st.ui.tools.waiting.clear();
    }
    let area = Rect::new(r.x, r.y, r.w, LINE_H * VISIBLE as f32 + 6.0);
    card(ui, area);
    let most = lines.len().saturating_sub(VISIBLE);
    let wheel = ui.wheel_in(area);
    let scroll = st.ui.tools.scroll.min(most);
    st.ui.tools.scroll = if wheel > 0.0 {
        scroll.saturating_sub(1)
    } else if wheel < 0.0 {
        (scroll + 1).min(most)
    } else {
        scroll
    };
    let scroll = st.ui.tools.scroll;
    let today = Date::of(&st.local);
    let rates = st.rates.as_ref();
    let key = (lines.join("\n"), today, rates.map(|r| r.next));
    let answers = {
        let text = key.0.clone();
        st.ui
            .tools
            .answers
            .get(key, || calc::sheet(&text, today, rates.map(|r| &r.rates)))
            .clone()
    };
    let blue = sky(ui);
    let hint = t!("5 million / 3, 250 km in miles…", "5 triệu / 3, 250 km sang dặm…");
    for (row, at) in (scroll..lines.len()).take(VISIBLE).enumerate() {
        let y = area.y + 3.0 + row as f32 * LINE_H;
        let field = Rect::new(area.x + 4.0, y + 1.0, 252.0, LINE_H - 2.0);
        let hint = if at == 0 && lines.len() == 1 { hint } else { "" };
        let resp = ui.text_field(wid_n("calc.line", at as u64), field, &mut lines[at], hint, MAX_INPUT);
        changed |= resp.changed;
        let out = Rect::new(field.right() + 6.0, y + 1.0, area.right() - field.right() - 12.0, LINE_H - 2.0);
        match answers.get(at) {
            Some(Line::Answer(v)) => {
                let hit = ui.interact(wid_n("calc.answer", at as u64), out, CursorKind::Hand);
                if hit.hovered {
                    ui.c.fill_rrect(out, 8.0, Color::white(0.10));
                }
                ui.c.text(
                    &v.shown(),
                    out.inset(8.0, 0.0),
                    &bold(13.5).color(blue).tabular().align(crate::gfx::Align::Right),
                );
                if hit.clicked {
                    st.ui.tools.line = at;
                    st.cmd(Command::Tool(ToolCmd::CopyAnswer(*v)));
                }
            }
            Some(Line::NeedsRates) => ui.c.text(
                t!("needs exchange rates", "cần tỷ giá"),
                out.inset(8.0, 0.0),
                &dim(12.0).align(crate::gfx::Align::Right),
            ),
            _ => {}
        }
    }
    if changed {
        st.store.sheets.set_text(lines.join("\n"));
        st.cmd(Command::SaveStore);
        ui.request_repaint();
    }
    let foot = Rect::new(r.x, area.bottom() + 6.0, r.w, 28.0);
    draw_calc_foot(ui, st, foot, &answers);
}

fn draw_calc_foot(ui: &mut Ui, st: &mut AppState, r: Rect, answers: &[Line]) {
    let mut x = r.x;
    let (count, current) = (st.store.sheets.count(), st.store.sheets.current());
    if count > 1 {
        for i in 0..count {
            let style = if i == current {
                PillStyle::Primary(sky(ui))
            } else {
                PillStyle::Utility
            };
            let b = Rect::new(x, r.y, 28.0, r.h);
            if ui.pill(wid_n("calc.sheet", i as u64), b, &(i + 1).to_string(), None, style).clicked && i != current {
                ui.blur();
                st.store.sheets.select(i);
                st.ui.tools.scroll = 0;
                st.ui.tools.line = 0;
                st.cmd(Command::SaveStore);
            }
            x += 32.0;
        }
    }
    if count < MAX_SHEETS {
        let b = Rect::new(x, r.y, 28.0, r.h);
        if ui.icon_button(wid("calc.add"), b, Icon::Plus, palette::TEXT_DIM, 13.0).clicked {
            ui.blur();
            st.store.sheets.add();
            st.ui.tools.scroll = 0;
            st.ui.tools.line = 0;
            st.cmd(Command::SaveStore);
        }
        x += 32.0;
    }
    let room = Rect::new(x + 4.0, r.y, r.right() - x - 4.0, r.h);
    if st.ui.tools.copied.is_some() {
        copied_note(ui, st, room, "");
        return;
    }
    let waiting = answers.contains(&Line::NeedsRates);
    let money = answers
        .iter()
        .any(|l| matches!(l, Line::Answer(Value::Of(_, u)) if u.dim == notchneik_core::units::Dim::Money));
    let old = st.rates.as_ref().is_some_and(|r: &RatesInfo| (st.wall as i64) >= r.next);
    if waiting || (money && old) {
        let (label, style) = if st.ui.tools.fetching {
            (t!("Getting rates…", "Đang lấy tỷ giá…"), PillStyle::Disabled)
        } else if st.ui.tools.fetch_failed {
            (t!("No rates, try again", "Chưa lấy được, thử lại"), PillStyle::Neutral)
        } else {
            (t!("Get exchange rates", "Lấy tỷ giá mới"), PillStyle::Neutral)
        };
        let w = 184.0;
        let b = Rect::new(r.right() - w, r.y, w, r.h);
        if ui.pill(wid("calc.rates"), b, label, Some(Icon::Reset), style).clicked && !st.ui.tools.fetching {
            st.ui.tools.fetching = true;
            st.cmd(Command::Tool(ToolCmd::FetchRates));
        }
        return;
    }
    // Đọc thành chữ kết quả của dòng đang gõ, hoặc dòng cuối có kết quả.
    let chosen = answers.get(st.ui.tools.line).copied().filter(|l| matches!(l, Line::Answer(_)));
    let chosen = chosen.or_else(|| answers.iter().rev().copied().find(|l| matches!(l, Line::Answer(_))));
    let words = match chosen {
        Some(Line::Answer(v)) => v.dong().filter(|n| *n >= 1000.0).and_then(money_words::dong),
        _ => None,
    };
    let mut room = room;
    if let Some(words) = &words {
        let w = 92.0;
        let b = Rect::new(r.right() - w, r.y, w, r.h);
        room.w -= w + 8.0;
        if ui
            .pill(
                wid("calc.words"),
                b,
                t!("Copy words", "Chép chữ"),
                Some(Icon::Copy),
                PillStyle::Neutral,
            )
            .clicked
        {
            st.cmd(Command::Tool(ToolCmd::Copy(words.clone())));
        }
    }
    if money && st.rates.is_some() {
        // Điều kiện sử dụng của nguồn tỷ giá: liên kết này luôn hiện khi dùng tỷ giá.
        let hit = ui.interact(wid("calc.credit"), room, CursorKind::Hand);
        ui.c.text("Rates By Exchange Rate API", room, &dim(12.0));
        if hit.clicked {
            st.cmd(Command::OpenUrl(CREDIT_URL.into()));
        }
    } else if let Some(words) = &words {
        ui.c.text(words, room, &dim(12.0));
    } else {
        ui.c.text(t!("Click an answer to copy it", "Bấm vào kết quả để chép"), room, &dim(12.0));
    }
}

// ---------------------------------------------------------------- sửa chữ

fn draw_text(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let blue = sky(ui);
    let clip = st.clips.items.iter().filter(|c| !c.is_image()).max_by_key(|c| (c.at, c.id));
    let clip = clip.map(|c| (c.line.clone(), c.text.clone()));
    let top = Rect::new(r.x, r.y, r.w, 58.0);
    card(ui, top);
    ui.c.icon(Icon::Clipboard, Rect::new(top.x + 14.0, top.center().y - 9.0, 18.0, 18.0), blue);
    let line = Rect::new(top.x + 44.0, top.y + 9.0, top.w - 58.0, 20.0);
    let Some((shown, text)) = clip else {
        ui.c.text(t!("Copy some text first", "Hãy chép một đoạn chữ trước"), line, &bold(14.0));
        let why = if st.settings.pages.clipboard {
            t!(
                "Select text in any app, press Ctrl+C, come back here",
                "Bôi đen chữ ở ứng dụng bất kỳ, nhấn Ctrl+C rồi quay lại đây"
            )
        } else {
            t!(
                "Turn on the Clipboard page in Settings to use this",
                "Cần bật trang Bộ nhớ tạm trong Cài đặt để dùng mục này"
            )
        };
        ui.c.text(why, line.offset(0.0, 20.0), &dim(12.0));
        return;
    };
    let whole = text.chars().count() < MAX_CHARS;
    ui.c.text(&shown, line, &bold(14.0));
    let sub = line.offset(0.0, 20.0);
    if !whole {
        ui.c.text(
            t!("Too long to change here", "Đoạn này quá dài, không sửa ở đây được"),
            sub,
            &TextStyle::new(12.0).color(palette::ORANGE),
        );
        return;
    }
    copied_note(ui, st, sub, t!("Latest copied text", "Chữ vừa chép gần nhất"));
    let (w, h, gap) = ((r.w - 3.0 * 7.0) / 4.0, 40.0, 7.0);
    for (i, tool) in TextTool::ALL.into_iter().enumerate() {
        let b = Rect::new(
            r.x + (i % 4) as f32 * (w + gap),
            top.bottom() + 12.0 + (i / 4) as f32 * (h + gap),
            w,
            h,
        );
        if ui
            .pill(wid_n("text.tool", i as u64), b, &tool.label(), None, PillStyle::Neutral)
            .clicked
        {
            st.cmd(Command::Tool(ToolCmd::Copy(tool.apply(&text))));
        }
    }
    let y = top.bottom() + 12.0 + 2.0 * (h + gap);
    let half = (r.w - gap) / 2.0;
    let to = [
        ("text.vi", "vi", t!("Translate to Vietnamese", "Dịch sang tiếng Việt")),
        ("text.en", "en", t!("Translate to English", "Dịch sang tiếng Anh")),
    ];
    for (i, (id, lang, label)) in to.into_iter().enumerate() {
        let b = Rect::new(r.x + i as f32 * (half + gap), y, half, 34.0);
        if ui.pill(wid(id), b, label, Some(Icon::Open), PillStyle::Primary(blue)).clicked {
            st.cmd(Command::Tool(ToolCmd::Translate(text.clone(), lang)));
        }
    }
    let hint = if st.ui.tools.paste_there {
        t!("Long text: press Ctrl+V on that page", "Đoạn dài: nhấn Ctrl+V vào trang vừa mở")
    } else {
        t!(
            "Translating sends the text to Google Translate",
            "Dịch sẽ gửi đoạn chữ này tới Google Dịch trên trình duyệt"
        )
    };
    ui.c.text(hint, Rect::new(r.x + 2.0, y + 38.0, r.w - 4.0, 18.0), &dim(12.0));
}
