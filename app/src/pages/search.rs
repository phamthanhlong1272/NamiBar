//! Trang Tìm kiếm: gõ là ra tệp, thư mục và ứng dụng trên máy.
//!
//! Nhấp vào một dòng (hoặc Enter) để mở; rê chuột để hiện nút mở thư mục chứa,
//! chép đường dẫn và đưa lên Kệ tệp. Việc tìm chạy ở `services::search`.

use crate::commands::{Command, SearchCmd};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::search::{Kind, Query, Row, Shape, Status, Update};
use crate::state::AppState;
use crate::ui::{wid, wid_n, CursorKind, KeyInput, PillStyle, Ui};
use notchneik_core::geom::{palette, Color, Rect};
use notchneik_core::{t, tf};

/// Bố cục tương đối theo phần thân 460×340.
const FIELD: Rect = Rect::new(20.0, 40.0, 420.0, 34.0);
const CHIPS_Y: f32 = 82.0;
const CHIP_H: f32 = 26.0;
const CHIP_GAP: f32 = 5.0;
const LIST: Rect = Rect::new(20.0, 115.0, 420.0, 195.0);
const FOOT: Rect = Rect::new(24.0, 314.0, 412.0, 18.0);
const ROW_H: f32 = 39.0;
const VISIBLE: usize = 5;
const BTN: f32 = 28.0;
const MAX_CHARS: usize = 200;
/// Thời gian hiện lời báo sau khi chép đường dẫn hoặc đưa lên kệ.
const NOTE_S: f64 = 1.8;
const ACCENT: Color = Color::hex(0x64D2FF);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    PathCopied,
    OnShelf,
}

/// Trạng thái tạm thời của trang.
#[derive(Debug, Default)]
pub struct SearchUi {
    pub query: String,
    kind: Kind,
    /// Đặt con trỏ vào ô tìm ở khung hình tiếp theo.
    pub focus: bool,
    /// Yêu cầu gần nhất đã gửi cho bộ máy.
    sent: Option<Query>,
    /// Kết quả đang hiển thị trả lời cho yêu cầu nào.
    answered: Option<Query>,
    rows: Vec<Row>,
    total: usize,
    corrected: bool,
    scroll: usize,
    selected: usize,
    status: Option<Status>,
    failed: bool,
    note: Option<(Note, f64)>,
}

impl SearchUi {
    /// Xóa chữ và kết quả khi rời trang; giữ trạng thái đã biết của bộ máy.
    pub fn reset(&mut self) {
        *self = Self {
            status: self.status.take(),
            failed: self.failed,
            kind: self.kind,
            ..Self::default()
        };
    }

    pub fn receive(&mut self, update: Update) {
        match update {
            Update::Status(s) => {
                self.status = Some(s);
                self.failed = false;
            }
            Update::Failed => self.failed = true,
            Update::Results {
                query,
                rows,
                total,
                corrected,
            } => {
                // Trả lời cho chữ đã bị sửa tiếp: bỏ qua.
                if self.sent.as_ref() != Some(&query) {
                    return;
                }
                if self.answered.as_ref() == Some(&query) {
                    // Cùng câu hỏi, danh sách tệp vừa đổi: giữ dòng đang chọn.
                    let keep = self.rows.get(self.selected).map(|r| r.id);
                    let at = keep.and_then(|id| rows.iter().position(|r| r.id == id));
                    self.selected = at.unwrap_or(self.selected).min(rows.len().saturating_sub(1));
                } else {
                    self.selected = 0;
                    self.scroll = 0;
                }
                self.answered = Some(query);
                self.rows = rows;
                self.total = total;
                self.corrected = corrected;
                self.scroll = self.scroll.min(self.rows.len().saturating_sub(VISIBLE));
            }
        }
    }

    fn select(&mut self, by: isize) {
        let last = self.rows.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(by).min(last);
        self.scroll = self.scroll.clamp((self.selected + 1).saturating_sub(VISIBLE), self.selected);
    }
}

/// `1234567` thành `1.234.567` (tiếng Việt) hoặc `1,234,567`.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(t!(",", "."));
        }
        out.push(c);
    }
    out
}

fn kind_label(k: Kind) -> &'static str {
    match k {
        Kind::All => t!("All", "Tất cả"),
        Kind::Folders => t!("Folders", "Thư mục"),
        Kind::Documents => t!("Documents", "Tài liệu"),
        Kind::Images => t!("Images", "Ảnh"),
        Kind::Videos => t!("Videos", "Video"),
    }
}

fn row_icon(s: Shape) -> (Icon, Color) {
    match s {
        Shape::Folder => (Icon::Folder, Color::hex(0xFFBF82)),
        Shape::App => (Icon::Grid, Color::hex(0xC2A8FF)),
        Shape::Image => (Icon::Camera, Color::hex(0x64E4CC)),
        Shape::Media => (Icon::Video, Color::hex(0xFF8FA3)),
        Shape::File => (Icon::File, Color::hex(0x82C6FF)),
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let at = |r: Rect| Rect::new(body.x + r.x, body.y + r.y, r.w, r.h);
    if !st.settings.search.enabled {
        welcome(ui, st, body);
        return;
    }
    let mut cmds = Vec::new();
    let now = ui.now;
    let shelf_on = st.settings.pages.shelf;
    let su = &mut st.ui.search;
    let field_id = wid("search.field");
    if std::mem::take(&mut su.focus) {
        ui.focus_field(field_id, &su.query, MAX_CHARS);
    }
    // Mũi tên chọn dòng; ô nhập chữ không dùng tới hai phím này.
    if ui.input.focused == Some(field_id) {
        for k in &ui.input.keys {
            match k {
                KeyInput::Up => su.select(-1),
                KeyInput::Down => su.select(1),
                _ => {}
            }
        }
    }
    let hint = t!("File, folder, app or words inside…", "Tên tệp, thư mục, ứng dụng, chữ trong tệp…");
    let field = ui.text_field(field_id, at(FIELD), &mut su.query, hint, MAX_CHARS);
    let mut x = body.x + FIELD.x;
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        let label = kind_label(k);
        let w = ui.pill_width(label, false, true);
        let style = if su.kind == k {
            PillStyle::Primary(ACCENT)
        } else {
            PillStyle::Utility
        };
        let r = Rect::new(x, body.y + CHIPS_Y, w, CHIP_H);
        if ui.pill(wid_n("search.kind", i as u64), r, label, None, style).clicked {
            su.kind = k;
        }
        x += w + CHIP_GAP;
    }
    let want = Query {
        text: su.query.clone(),
        kind: su.kind,
    };
    if su.sent.as_ref() != Some(&want) {
        su.sent = Some(want.clone());
        cmds.push(Command::Search(SearchCmd::Query(want.clone())));
        if want.text.trim().is_empty() {
            su.rows.clear();
            su.answered = None;
            su.total = 0;
        }
    }
    let current = su.answered.as_ref() == Some(&want);
    // Enter ngay sau khi gõ: chỉ mở khi danh sách đã khớp với chữ đang có.
    if field.submitted && current {
        if let Some(r) = su.rows.get(su.selected) {
            cmds.push(Command::Search(SearchCmd::Open {
                id: r.id,
                path: r.path.clone(),
            }));
        }
    }

    let list = at(LIST);
    if su.rows.is_empty() {
        let (icon, text) = if su.failed {
            (Icon::Close, t!("Search could not start", "Chưa khởi động được phần tìm kiếm"))
        } else if want.text.trim().is_empty() {
            (
                Icon::Search,
                t!("No need to type accents", "Gõ không dấu vẫn tìm được, ví dụ: bao gia"),
            )
        } else if !current {
            (Icon::Search, t!("Searching…", "Đang tìm…"))
        } else {
            (Icon::Search, t!("Nothing found", "Không tìm thấy kết quả nào"))
        };
        let c = list.center();
        ui.c.icon(icon, Rect::new(c.x - 13.0, c.y - 34.0, 26.0, 26.0), palette::TEXT_FAINT);
        let line = Rect::new(list.x, c.y + 2.0, list.w, 20.0);
        ui.c.text(text, line, &TextStyle::new(13.0).color(palette::TEXT_DIM).center());
    } else {
        let w = ui.wheel_in(list);
        if w != 0.0 {
            let max = su.rows.len().saturating_sub(VISIBLE);
            su.scroll = su.scroll.saturating_add_signed(if w > 0.0 { -1 } else { 1 }).min(max);
        }
        for (i, row) in su.rows.iter().enumerate().skip(su.scroll).take(VISIBLE) {
            let r = Rect::new(list.x, list.y + (i - su.scroll) as f32 * ROW_H, list.w, ROW_H - 2.0);
            let hit = ui.interact(wid_n("search.row", row.id), r, CursorKind::Hand);
            let over = ui.hovered(r);
            if over || i == su.selected {
                ui.c.fill_rrect(r, 10.0, Color::white(if over { 0.10 } else { 0.065 }));
            }
            let (icon, tint) = row_icon(row.shape);
            let badge = Rect::new(r.x + 6.0, r.center().y - 14.0, 28.0, 28.0);
            ui.c.fill_rrect(badge, 8.0, tint.with_alpha(0.16));
            ui.c.icon(icon, badge.inset(6.5, 6.5), tint);
            let mut right = r.right() - 6.0;
            let mut pressed_button = false;
            if over {
                let mut button = |ui: &mut Ui, key: &str, icon: Icon| {
                    right -= BTN;
                    let b = Rect::new(right, r.center().y - BTN / 2.0, BTN, BTN);
                    let hit = ui.icon_button(wid_n(key, row.id), b, icon, palette::TEXT, 14.0);
                    pressed_button |= hit.clicked;
                    hit.clicked
                };
                if shelf_on && row.shape != Shape::App && button(ui, "search.shelf", Icon::Tray) {
                    cmds.push(Command::Search(SearchCmd::ToShelf(row.path.clone())));
                    su.note = Some((Note::OnShelf, now + NOTE_S));
                }
                if button(ui, "search.copy", Icon::Copy) {
                    cmds.push(Command::CopyText(row.path.clone()));
                    su.note = Some((Note::PathCopied, now + NOTE_S));
                }
                if button(ui, "search.reveal", Icon::Folder) {
                    cmds.push(Command::Search(SearchCmd::Reveal {
                        id: row.id,
                        path: row.path.clone(),
                    }));
                }
            }
            let tx = badge.right() + 9.0;
            let tw = (right - 6.0 - tx).max(0.0);
            let name = TextStyle::new(13.0).weight(Weight::Semibold).color(palette::TEXT);
            ui.c.text(&row.name, Rect::new(tx, r.y + 2.0, tw, 18.0), &name);
            let detail = match (&row.snippet, row.shape) {
                (Some(s), _) => s.as_str(),
                (None, Shape::App) => t!("App", "Ứng dụng"),
                (None, _) => row.dir.as_str(),
            };
            let small = TextStyle::new(11.0).color(palette::TEXT_DIM);
            ui.c.text(detail, Rect::new(tx, r.y + 19.0, tw, 15.0), &small);
            if hit.clicked && !pressed_button {
                cmds.push(Command::Search(SearchCmd::Open {
                    id: row.id,
                    path: row.path.clone(),
                }));
            }
        }
    }
    let foot = footer(su, current && !want.text.trim().is_empty(), now);
    if su.note.is_some_and(|(_, until)| now < until) {
        ui.request_live_fps(4.0);
    }
    ui.c.text(&foot, at(FOOT), &TextStyle::new(11.5).color(palette::TEXT_DIM));
    st.cmds.extend(cmds);
}

/// Dòng chân trang: lời báo vừa xong, tiến độ lập danh sách hoặc số kết quả.
fn footer(su: &SearchUi, answered: bool, now: f64) -> String {
    match su.note {
        Some((Note::PathCopied, until)) if now < until => return t!("Path copied", "Đã chép đường dẫn").into(),
        Some((Note::OnShelf, until)) if now < until => return t!("Added to the shelf", "Đã đưa lên Kệ tệp").into(),
        _ => {}
    }
    let mut parts = Vec::new();
    if answered {
        let n = grouped(su.total);
        parts.push(tf!("{n} results", "{n} kết quả"));
        if su.corrected {
            parts.push(t!("closest spelling", "theo chữ gần đúng nhất").to_string());
        }
    }
    match &su.status {
        Some(s) if s.busy && s.pending > 0 => {
            let n = grouped(s.pending);
            parts.push(tf!("reading {n} documents", "còn đọc {n} tài liệu"));
        }
        Some(s) if s.busy => {
            let n = grouped(s.entries);
            parts.push(tf!("listing files: {n}", "đang lập danh sách: {n} mục"));
        }
        Some(s) if !answered => {
            let n = grouped(s.entries);
            parts.push(tf!("{n} files and folders", "{n} tệp và thư mục"));
        }
        Some(_) => {}
        None if su.failed => {}
        None => parts.push(t!("getting ready…", "đang chuẩn bị…").to_string()),
    }
    parts.join(" · ")
}

/// Lần đầu mở trang: nói rõ NamiBar sẽ làm gì rồi mới lập danh sách tệp.
fn welcome(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let c = body.center().x;
    let badge = Rect::new(c - 26.0, body.y + 62.0, 52.0, 52.0);
    ui.c.fill_circle(badge.center(), 26.0, ACCENT.with_alpha(0.16));
    ui.c.icon(Icon::Search, badge.inset(14.0, 14.0), ACCENT);
    let line = |y: f32| Rect::new(body.x + 24.0, body.y + y, body.w - 48.0, 20.0);
    let title = TextStyle::new(17.0).weight(Weight::Semibold).color(palette::TEXT).center();
    ui.c.text(t!("Search this PC", "Tìm mọi thứ trên máy"), line(126.0), &title);
    let text = TextStyle::new(13.0).color(palette::TEXT_DIM).center();
    for (y, s) in [
        (
            154.0,
            t!(
                "Finds files, folders and apps by name on every drive.",
                "Tìm tệp, thư mục và ứng dụng theo tên trên mọi ổ đĩa."
            ),
        ),
        (
            175.0,
            t!(
                "Also reads documents in Desktop, Documents, Downloads.",
                "Tìm cả chữ trong tài liệu ở Màn hình nền, Tài liệu, Tải xuống."
            ),
        ),
        (
            196.0,
            t!(
                "The first listing takes a few minutes and stays on this PC.",
                "Lần đầu cần vài phút lập danh sách. Dữ liệu chỉ nằm trên máy."
            ),
        ),
    ] {
        ui.c.text(s, line(y), &text);
    }
    let label = t!("Turn on search", "Bật tìm kiếm");
    let w = ui.pill_width(label, true, false) + 12.0;
    let r = Rect::new(c - w / 2.0, body.y + 236.0, w, 36.0);
    if ui
        .pill(wid("search.enable"), r, label, Some(Icon::Search), PillStyle::Primary(ACCENT))
        .clicked
    {
        st.cmd(Command::Search(SearchCmd::Enable));
    }
    let hint = t!("Shortcut: Ctrl+Alt+F", "Phím tắt: Ctrl+Alt+F");
    ui.c.text(hint, line(284.0), &TextStyle::new(11.5).color(palette::TEXT_FAINT).center());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u64) -> Row {
        Row {
            id,
            name: format!("{id}.txt"),
            dir: r"D:\".into(),
            path: format!(r"D:\{id}.txt"),
            shape: Shape::File,
            snippet: None,
        }
    }

    fn results(text: &str, ids: std::ops::Range<u64>) -> Update {
        Update::Results {
            query: Query {
                text: text.into(),
                kind: Kind::All,
            },
            total: ids.clone().count(),
            rows: ids.map(row).collect(),
            corrected: false,
        }
    }

    fn asked(text: &str) -> SearchUi {
        SearchUi {
            sent: Some(Query {
                text: text.into(),
                kind: Kind::All,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn a_late_answer_to_older_text_is_ignored() {
        let mut su = asked("báo giá");
        su.receive(results("báo", 0..3));
        assert!(su.rows.is_empty());
        su.receive(results("báo giá", 0..2));
        assert_eq!(su.rows.len(), 2);
    }

    #[test]
    fn the_selection_stays_visible_and_follows_its_file() {
        let mut su = asked("a");
        su.receive(results("a", 0..10));
        for _ in 0..7 {
            su.select(1);
        }
        assert_eq!((su.selected, su.scroll), (7, 3));
        // Một tệp mới chen lên đầu danh sách: vẫn chọn đúng tệp cũ.
        su.receive(results("a", 0..10));
        assert_eq!(su.rows[su.selected].id, 7);
        su.receive(results("a", 5..10));
        assert_eq!(su.rows[su.selected].id, 7);
        su.select(-9);
        assert_eq!((su.selected, su.scroll), (0, 0));
    }

    #[test]
    fn numbers_are_grouped() {
        let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1234567), "1.234.567");
    }
}
