//! Trang Tìm kiếm: gõ là ra tệp, thư mục và ứng dụng trên máy.
//!
//! Nhấp vào một dòng (hoặc Enter) để mở; rê chuột để hiện nút mở thư mục chứa,
//! chép đường dẫn và đưa lên Kệ tệp. Tệp do `services::search` tìm; những gì có
//! sẵn trong NamiBar do `local` tìm và đứng đầu danh sách.

mod local;
mod shortcuts;

use crate::commands::{Command, SearchCmd};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::search::{Kind, Query, Row, Shape, Status, Update};
use crate::state::AppState;
use crate::ui::{wid, wid_n, CursorKind, KeyInput, PillStyle, Ui};
use local::{Found, Verb};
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
/// Số mục của NamiBar đứng trên các tệp ở nhãn "Tất cả".
const MINE_ON_TOP: usize = 2;
const MAX_CHARS: usize = 200;
/// Thời gian hiện lời báo sau khi chép đường dẫn hoặc đưa lên kệ.
const NOTE_S: f64 = 1.8;
const ACCENT: Color = Color::hex(0x64D2FF);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    PathCopied,
    TextCopied,
    OnShelf,
}

/// Trạng thái tạm thời của trang.
#[derive(Debug, Default)]
pub struct SearchUi {
    extra: shortcuts::Extra,
    pub query: String,
    kind: Kind,
    /// Đang ở nhãn "NamiBar": chỉ hiện những gì có trong NamiBar.
    only_mine: bool,
    /// Những mục khớp trong NamiBar.
    mine: Vec<Found>,
    /// Chữ và nhãn của lần vẽ trước: đổi thì chọn lại từ dòng đầu.
    seen: (String, Kind, bool),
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
            only_mine: self.only_mine,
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
                let top = self.mine_shown();
                if self.selected >= top && !self.only_mine {
                    // Đang chọn một tệp: cùng câu hỏi thì đi theo tệp đó, câu
                    // hỏi mới thì về tệp đầu tiên.
                    let same = self.answered.as_ref() == Some(&query);
                    let keep = self.rows.get(self.selected - top).filter(|_| same).map(|r| r.id);
                    let at = keep.and_then(|id| rows.iter().position(|r| r.id == id));
                    let stay = if same { self.selected - top } else { 0 };
                    self.selected = top + at.unwrap_or(stay).min(rows.len().saturating_sub(1));
                }
                self.answered = Some(query);
                self.rows = rows;
                self.total = total;
                self.corrected = corrected;
                self.scroll = self.scroll.min(self.len().saturating_sub(VISIBLE));
            }
        }
    }

    /// Về nhãn "Tất cả".
    pub fn show_all(&mut self) {
        self.kind = Kind::All;
        self.only_mine = false;
    }

    /// Số mục của NamiBar trong danh sách đang hiện.
    fn mine_shown(&self) -> usize {
        match (self.only_mine, self.kind) {
            (true, _) => self.mine.len(),
            (false, Kind::All) => {
                let answer = usize::from(self.mine.first().is_some_and(Found::is_answer));
                self.mine.len().min(MINE_ON_TOP + answer)
            }
            _ => 0,
        }
    }

    /// Số dòng của danh sách đang hiện.
    fn len(&self) -> usize {
        self.mine_shown() + if self.only_mine { 0 } else { self.rows.len() }
    }

    fn select(&mut self, by: isize) {
        let last = self.len().saturating_sub(1);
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
    if shortcuts::draw(ui, st, body) {
        return;
    }
    let files_on = st.settings.search.enabled;
    let mut cmds = Vec::new();
    let now = ui.now;
    let shelf_on = st.settings.pages.shelf;
    let su = &mut st.ui.search;
    if !files_on {
        su.only_mine = true;
    }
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
    let hint = t!("Files, tasks, settings…", "Tệp, việc, cài đặt…");
    let field = ui.text_field(field_id, at(Rect { w: 264.0, ..FIELD }), &mut su.query, hint, MAX_CHARS);
    if files_on {
        chips(ui, su, body);
    }
    // Tìm lại ở mỗi lần vẽ: bộ nhớ tạm, ghi chú… có thể vừa đổi.
    let mine = local::find(st, &st.ui.search.query);
    let su = &mut st.ui.search;
    su.mine = mine;
    let seen = (su.query.clone(), su.kind, su.only_mine);
    if su.seen != seen {
        su.seen = seen;
        su.selected = 0;
        su.scroll = 0;
    }
    su.selected = su.selected.min(su.len().saturating_sub(1));
    let want = Query {
        text: su.query.clone(),
        kind: su.kind,
    };
    let empty = want.text.trim().is_empty();
    if files_on && su.sent.as_ref() != Some(&want) {
        su.sent = Some(want.clone());
        cmds.push(Command::Search(SearchCmd::Query(want.clone())));
        if empty {
            su.rows.clear();
            su.answered = None;
            su.total = 0;
        }
    }
    let current = su.answered.as_ref() == Some(&want);
    let top = su.mine_shown();
    if field.submitted {
        if su.selected < top {
            let f = &su.mine[su.selected];
            cmds.push(f.command.clone());
            if f.verb == Verb::Copy {
                su.note = Some((Note::TextCopied, now + NOTE_S));
            }
        } else if current && !su.only_mine {
            // Enter ngay sau khi gõ: chỉ mở khi danh sách đã khớp với chữ đang có.
            if let Some(r) = su.rows.get(su.selected - top) {
                cmds.push(Command::Search(SearchCmd::Open {
                    id: r.id,
                    path: r.path.clone(),
                }));
            }
        }
    }

    let list = at(LIST);
    let len = su.len();
    if len == 0 && empty && !files_on {
        welcome(ui, body, &mut cmds);
        st.cmds.extend(cmds);
        return;
    }
    if len == 0 {
        let (icon, text) = if su.failed && !su.only_mine {
            (Icon::Close, t!("File search could not start", "Chưa khởi động được phần tìm tệp"))
        } else if empty {
            (
                Icon::Search,
                t!("No need to type accents", "Gõ không dấu vẫn tìm được, ví dụ: bao gia"),
            )
        } else if !current && !su.only_mine {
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
            let max = len.saturating_sub(VISIBLE);
            su.scroll = su.scroll.saturating_add_signed(if w > 0.0 { -1 } else { 1 }).min(max);
        }
        for i in (su.scroll..len).take(VISIBLE) {
            let r = Rect::new(list.x, list.y + (i - su.scroll) as f32 * ROW_H, list.w, ROW_H - 2.0);
            if i < top {
                if mine_row(ui, &su.mine[i], r, i == su.selected) {
                    cmds.push(su.mine[i].command.clone());
                    if su.mine[i].verb == Verb::Copy {
                        su.note = Some((Note::TextCopied, now + NOTE_S));
                    }
                }
            } else if let Some(n) = file_row(ui, &su.rows[i - top], r, i == su.selected, shelf_on, &mut cmds) {
                su.note = Some((n, now + NOTE_S));
            }
        }
    }
    if !files_on {
        // Chưa bật tìm tệp: nhắc nhẹ ngay chỗ các nhãn.
        let label = t!("Also search files on this PC", "Tìm cả tệp trên máy");
        let r = Rect::new(body.x + FIELD.x, body.y + CHIPS_Y, ui.pill_width(label, false, true), CHIP_H);
        if ui.pill(wid("search.enable"), r, label, None, PillStyle::Utility).clicked {
            cmds.push(Command::Search(SearchCmd::Enable));
        }
    }
    let foot = footer(su, current && !empty, files_on, now);
    if su.note.is_some_and(|(_, until)| now < until) {
        ui.request_live_fps(4.0);
    }
    ui.c.text(&foot, at(FOOT), &TextStyle::new(11.5).color(palette::TEXT_DIM));
    st.cmds.extend(cmds);
}

/// Màu nhấn đủ đậm để đọc trên nền đang dùng.
fn legible(ui: &Ui, c: Color) -> Color {
    if ui.c.look().light {
        Color::rgba(c.r * 0.5, c.g * 0.5, c.b * 0.5, c.a)
    } else {
        c
    }
}

/// Các nhãn lọc: tất cả, NamiBar, rồi từng loại tệp.
fn chips(ui: &mut Ui, su: &mut SearchUi, body: Rect) {
    let mut x = body.x + FIELD.x;
    let mut chip = |ui: &mut Ui, n: u64, label: &str, on: bool| {
        let w = ui.pill_width(label, false, true);
        let style = if on {
            PillStyle::Primary(legible(ui, ACCENT))
        } else {
            PillStyle::Utility
        };
        let r = Rect::new(x, body.y + CHIPS_Y, w, CHIP_H);
        x += w + CHIP_GAP;
        ui.pill(wid_n("search.kind", n), r, label, None, style).clicked
    };
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        if chip(ui, i as u64, kind_label(k), !su.only_mine && su.kind == k) {
            su.kind = k;
            su.only_mine = false;
        }
        if k == Kind::All && chip(ui, 100, "NamiBar", su.only_mine) {
            su.kind = Kind::All;
            su.only_mine = true;
        }
    }
}

/// Nền, biểu tượng và hai dòng chữ chung của mọi dòng kết quả.
fn row_base(ui: &mut Ui, r: Rect, lit: (bool, bool), icon: (Icon, Color)) -> f32 {
    let (over, selected) = lit;
    let tint = legible(ui, icon.1);
    if over || selected {
        ui.c.fill_rrect(r, 10.0, Color::white(if over { 0.10 } else { 0.065 }));
    }
    let badge = Rect::new(r.x + 6.0, r.center().y - 14.0, 28.0, 28.0);
    ui.c.fill_rrect(badge, 8.0, tint.with_alpha(0.16));
    ui.c.icon(icon.0, badge.inset(6.5, 6.5), tint);
    badge.right() + 9.0
}

fn row_text(ui: &mut Ui, r: Rect, x: f32, right: f32, name: &str, detail: &str) {
    let w = (right - 6.0 - x).max(0.0);
    let bold = TextStyle::new(13.0).weight(Weight::Semibold).color(palette::TEXT);
    ui.c.text(name, Rect::new(x, r.y + 2.0, w, 18.0), &bold);
    let small = TextStyle::new(11.0).color(palette::TEXT_DIM);
    ui.c.text(detail, Rect::new(x, r.y + 19.0, w, 15.0), &small);
}

/// Một mục của NamiBar; trả về `true` khi được nhấp.
fn mine_row(ui: &mut Ui, f: &Found, r: Rect, selected: bool) -> bool {
    let hit = ui.interact(wid_n("search.mine", f.key), r, CursorKind::Hand);
    let over = ui.hovered(r);
    let x = row_base(ui, r, (over, selected), (f.icon, f.tint));
    let mut right = r.right() - 6.0;
    if over || selected {
        let verb = match f.verb {
            Verb::Open => t!("Open", "Mở"),
            Verb::Copy => t!("Copy", "Chép"),
        };
        right -= 40.0;
        let v = Rect::new(right, r.center().y - 9.0, 36.0, 18.0);
        ui.c.text(verb, v, &TextStyle::new(11.5).color(legible(ui, ACCENT)).center());
    }
    row_text(ui, r, x, right, &f.title, &f.detail);
    hit.clicked
}

/// Một tệp, thư mục hoặc ứng dụng; trả về lời báo nếu vừa bấm nút chép hay nút kệ.
fn file_row(ui: &mut Ui, row: &Row, r: Rect, selected: bool, shelf_on: bool, cmds: &mut Vec<Command>) -> Option<Note> {
    let hit = ui.interact(wid_n("search.row", row.id), r, CursorKind::Hand);
    let over = ui.hovered(r);
    let x = row_base(ui, r, (over, selected), row_icon(row.shape));
    let mut right = r.right() - 6.0;
    let mut pressed_button = false;
    let mut note = None;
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
            note = Some(Note::OnShelf);
        }
        if button(ui, "search.copy", Icon::Copy) {
            cmds.push(Command::CopyText(row.path.clone()));
            note = Some(Note::PathCopied);
        }
        if button(ui, "search.reveal", Icon::Folder) {
            cmds.push(Command::Search(SearchCmd::Reveal {
                id: row.id,
                path: row.path.clone(),
            }));
        }
    }
    let detail = match (&row.snippet, row.shape) {
        (Some(s), _) => s.as_str(),
        (None, Shape::App) => t!("App", "Ứng dụng"),
        (None, _) => row.dir.as_str(),
    };
    row_text(ui, r, x, right, &row.name, detail);
    if hit.clicked && !pressed_button {
        cmds.push(Command::Search(SearchCmd::Open {
            id: row.id,
            path: row.path.clone(),
        }));
    }
    note
}

/// Dòng chân trang: lời báo vừa xong, tiến độ lập danh sách hoặc số kết quả.
fn footer(su: &SearchUi, answered: bool, files_on: bool, now: f64) -> String {
    match su.note {
        Some((Note::PathCopied, until)) if now < until => return t!("Path copied", "Đã chép đường dẫn").into(),
        Some((Note::TextCopied, until)) if now < until => return t!("Copied", "Đã chép").into(),
        Some((Note::OnShelf, until)) if now < until => return t!("Added to the shelf", "Đã đưa lên Kệ tệp").into(),
        _ => {}
    }
    let mut parts = Vec::new();
    if su.only_mine {
        if !su.query.trim().is_empty() {
            let n = su.mine.iter().filter(|f| !f.is_answer()).count();
            // Chỉ có kết quả phép tính thì không cần nói "0 mục".
            if n > 0 || su.mine.is_empty() {
                parts.push(tf!("{n} in NamiBar", "{n} mục trong NamiBar"));
            }
        }
        if !files_on || !su.query.trim().is_empty() {
            return parts.join(" · ");
        }
    }
    if answered {
        let n = grouped(su.total);
        parts.push(tf!("{n} results", "{n} kết quả"));
        if su.corrected {
            parts.push(t!("closest spelling", "theo chữ gần đúng nhất").to_string());
        }
        let hidden = su.mine.len() - su.mine_shown();
        if su.kind == Kind::All && hidden > 0 {
            parts.push(tf!("{hidden} more in NamiBar", "còn {hidden} mục ở nhãn NamiBar"));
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

/// Chưa bật tìm tệp và chưa gõ gì: nói rõ NamiBar sẽ làm gì rồi mới lập danh sách tệp.
fn welcome(ui: &mut Ui, body: Rect, cmds: &mut Vec<Command>) {
    let c = body.center().x;
    let accent = legible(ui, ACCENT);
    let badge = Rect::new(c - 21.0, body.y + 88.0, 42.0, 42.0);
    ui.c.fill_circle(badge.center(), 21.0, accent.with_alpha(0.16));
    ui.c.icon(Icon::Search, badge.inset(11.0, 11.0), accent);
    let line = |y: f32| Rect::new(body.x + 24.0, body.y + y, body.w - 48.0, 20.0);
    let title = TextStyle::new(16.0).weight(Weight::Semibold).color(palette::TEXT).center();
    ui.c.text(t!("Search files on this PC too", "Tìm cả tệp trên máy"), line(139.0), &title);
    let text = TextStyle::new(13.0).color(palette::TEXT_DIM).center();
    for (y, s) in [
        (
            165.0,
            t!(
                "Finds files, folders and apps by name on every drive.",
                "Tìm tệp, thư mục và ứng dụng theo tên trên mọi ổ đĩa."
            ),
        ),
        (
            185.0,
            t!(
                "Also reads documents in Desktop, Documents, Downloads.",
                "Tìm cả chữ trong tài liệu ở Màn hình nền, Tài liệu, Tải xuống."
            ),
        ),
        (
            205.0,
            t!(
                "The first listing takes a few minutes and stays on this PC.",
                "Lần đầu cần vài phút lập danh sách. Dữ liệu chỉ nằm trên máy."
            ),
        ),
    ] {
        ui.c.text(s, line(y), &text);
    }
    let label = t!("Turn on file search", "Bật tìm tệp");
    let w = ui.pill_width(label, true, false) + 12.0;
    let r = Rect::new(c - w / 2.0, body.y + 240.0, w, 36.0);
    if ui
        .pill(wid("search.enable"), r, label, Some(Icon::Search), PillStyle::Primary(accent))
        .clicked
    {
        cmds.push(Command::Search(SearchCmd::Enable));
    }
    let hint = t!("Shortcut: Ctrl+Alt+F", "Phím tắt: Ctrl+Alt+F");
    ui.c.text(hint, line(286.0), &TextStyle::new(11.5).color(palette::TEXT_FAINT).center());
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
