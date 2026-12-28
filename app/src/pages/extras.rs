//! Trang "Thêm" của bảng Công cụ: giữ máy thức, dán lần lượt, gõ tắt và các công cụ ít dùng.

use super::tools::{bold, card, dim, mint, sky};
use crate::commands::{Command, ToolCmd};
use crate::icons::Icon;
use crate::state::AppState;
use crate::ui::{wid, wid_n, CursorKind, KeyInput, PillStyle, Ui};
use notchneik_core::cliphist::one_line;
use notchneik_core::geom::{palette, Color, Rect};
use notchneik_core::snippets::{KeyProblem, MAX_KEY, MAX_TEXT};
use notchneik_core::{t, tf};

const ROW_H: f32 = 48.0;
const GAP: f32 = 6.0;
/// Hàng thứ năm.
pub(super) const EXTRA_H: f32 = ROW_H + GAP;
/// Dấu xuống dòng nhìn thấy được trong ô nhập một dòng.
const BREAK: &str = "⏎";

#[derive(Debug, Default)]
pub struct MoreUi {
    /// Màu vừa lấy.
    pub color: Option<u32>,
    pub color_until: f64,
    editor: Option<Editor>,
}

#[derive(Debug, Default)]
struct Editor {
    key: String,
    text: String,
    /// Mục đang sửa; `None`: thêm mục mới.
    at: Option<usize>,
    scroll: usize,
    problem: Option<KeyProblem>,
}

impl MoreUi {
    pub fn leave(&mut self) {
        self.editor = None;
    }
}

pub fn hex(rgb: u32) -> String {
    format!("#{rgb:06X}")
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, r: Rect) {
    if st.ui.tools.more.editor.is_some() {
        draw_editor(ui, st, r);
        return;
    }
    let (blue, green) = (sky(ui), mint(ui));
    let row = |i: usize| Rect::new(r.x, r.y + i as f32 * (ROW_H + GAP), r.w, ROW_H);
    let switch = |r: Rect| Rect::new(r.right() - 50.0, r.center().y - 10.0, 36.0, 20.0);

    let a = row(0);
    let awake = st.ui.tools.awake;
    let sub = t!("Screen and PC don’t sleep", "Màn hình và máy không tự tắt");
    line(ui, a, Icon::Coffee, green, t!("Keep awake", "Giữ máy thức"), sub, 60.0);
    if ui.switch(wid("tools.awake"), switch(a), awake, green) {
        st.cmd(Command::Tool(ToolCmd::KeepAwake(!awake)));
    }

    let a = row(1);
    let q = &st.paste_queue;
    let on = q.on();
    let sub = match q.next() {
        Some(next) => {
            let (n, next) = (q.len(), one_line(next));
            tf!("{n} waiting, next: {next}", "{n} mục chờ, tiếp theo: {next}")
        }
        None if on => t!("Copy items one after another", "Hãy chép từng mục, nhanh chậm tùy ý").to_string(),
        None => t!("Copy many, then Ctrl+V one by one", "Chép nhiều mục rồi Ctrl+V từng mục").to_string(),
    };
    let skip = on && !q.is_empty();
    let title = t!("Paste in turn", "Dán lần lượt");
    line(ui, a, Icon::Clipboard, blue, title, &sub, if skip { 120.0 } else { 60.0 });
    if skip {
        let b = Rect::new(a.right() - 112.0, a.center().y - 12.0, 56.0, 24.0);
        if ui.pill(wid("more.skip"), b, t!("Skip", "Bỏ qua"), None, PillStyle::Utility).clicked {
            st.cmd(Command::Tool(ToolCmd::SkipQueued));
        }
    }
    if ui.switch(wid("more.queue"), switch(a), on, blue) {
        st.cmd(Command::Tool(ToolCmd::PasteQueue(!on)));
    }

    let a = row(2);
    let list = &st.store.snippets;
    let (on, n) = (list.on, list.items.len());
    let sub = match list.items.first() {
        Some(s) => {
            let key = &s.key;
            tf!("Type {key} then a space", "Gõ {key} rồi dấu cách")
        }
        None => t!("A few letters become a whole text", "Gõ vài chữ ra cả đoạn văn mẫu").to_string(),
    };
    line(ui, a, Icon::Keyboard, green, t!("Text shortcuts", "Gõ tắt"), &sub, 150.0);
    let label = if n == 0 {
        t!("Add", "Thêm").to_string()
    } else {
        tf!("Edit ({n})", "Sửa ({n})")
    };
    let b = Rect::new(a.right() - 134.0, a.center().y - 12.0, 78.0, 24.0);
    if ui.pill(wid("more.snippets"), b, &label, None, PillStyle::Utility).clicked {
        st.ui.tools.more.editor = Some(Editor::default());
    }
    if ui.switch(wid("more.snippets.on"), switch(a), on && n > 0, green) {
        if n == 0 {
            st.ui.tools.more.editor = Some(Editor::default());
        } else {
            st.cmd(Command::Tool(ToolCmd::Snippets(!on)));
        }
    }

    let w = (r.w - GAP) / 2.0;
    let half = |i: usize, side: usize| Rect::new(r.x + side as f32 * (w + GAP), row(i).y, w, ROW_H);
    let door = |ui: &mut Ui, id: &str, b: Rect, (icon, tint): (Icon, Color), title: &str, sub: &str, right: f32| {
        let hit = ui.interact(wid(id), b, CursorKind::Hand);
        line(ui, b, icon, tint, title, sub, right);
        if hit.hovered {
            ui.c.fill_rrect(b, 14.0, Color::white(0.05));
        }
        hit.clicked
    };

    let recording = st.recording.voice;
    let sub = if recording {
        t!("Recording…", "Đang ghi…")
    } else {
        t!("Mic, computer sound", "Từ micro và tiếng trên máy")
    };
    let mic = (Icon::Mic, if recording { palette::RED } else { green });
    if door(ui, "more.voice", half(3, 0), mic, t!("Record sound", "Ghi âm"), sub, 12.0) {
        st.ui.tools.tab = super::tools::Tab::Voice;
    }

    let a = half(3, 1);
    let color = st.ui.tools.more.color;
    let copied = ui.now < st.ui.tools.more.color_until;
    let sub = match color {
        Some(c) if copied => {
            ui.request_live_fps(4.0);
            let c = hex(c);
            tf!("{c} copied", "Đã chép {c}")
        }
        Some(c) => hex(c),
        None => t!("Click a point on screen", "Bấm một điểm bất kỳ").to_string(),
    };
    let right = if color.is_some() { 40.0 } else { 12.0 };
    if door(
        ui,
        "more.color",
        a,
        (Icon::Palette, blue),
        t!("Pick a colour", "Lấy mã màu"),
        &sub,
        right,
    ) {
        st.cmd(Command::Tool(ToolCmd::PickColor));
    }
    if let Some(c) = color {
        let dot = Rect::new(a.right() - 34.0, a.center().y - 10.0, 20.0, 20.0);
        ui.c.fill_rrect(dot, 6.0, Color::hex(c));
        ui.c.stroke_rrect(dot.inset(0.5, 0.5), 5.5, Color::white(0.35), 1.0);
        if ui.interact(wid("more.color.copy"), dot, CursorKind::Hand).clicked {
            st.cmd(Command::Tool(ToolCmd::Copy(hex(c))));
            st.ui.tools.more.color_until = ui.now + 2.5;
        }
    }

    let blocking = st.settings.pomodoro.sends_away();
    let focus = if blocking {
        let n = st.settings.pomodoro.away_list.len();
        tf!("On for {n} apps", "Đang bật cho {n} ứng dụng")
    } else {
        t!("Minimise apps while focusing", "Thu nhỏ app khi tập trung").to_string()
    };
    let tidy = t!("Tidy up Downloads", "Dọn thư mục Tải xuống");
    if door(
        ui,
        "more.sort",
        half(4, 0),
        (Icon::Folder, green),
        t!("Sort files", "Sắp xếp tệp"),
        tidy,
        12.0,
    ) {
        st.cmd(Command::Tool(ToolCmd::OpenSort));
    }
    let title = t!("Block distractions", "Chặn xao nhãng");
    if door(ui, "more.focus", half(4, 1), (Icon::Timer, blue), title, &focus, 12.0) {
        st.cmd(Command::Tool(ToolCmd::OpenFocus));
    }
}

/// Một hàng: biểu tượng, tên, dòng phụ; `right` là chỗ chừa cho các nút.
fn line(ui: &mut Ui, r: Rect, icon: Icon, tint: Color, title: &str, sub: &str, right: f32) {
    card(ui, r);
    ui.c.icon(icon, Rect::new(r.x + 14.0, r.center().y - 9.0, 18.0, 18.0), tint);
    let w = r.w - 44.0 - right;
    ui.c.text(title, Rect::new(r.x + 44.0, r.y + 6.0, w, 19.0), &bold(13.5));
    ui.c.text(sub, Rect::new(r.x + 44.0, r.y + 24.0, w, 17.0), &dim(11.5));
}

fn draw_editor(ui: &mut Ui, st: &mut AppState, r: Rect) {
    card(ui, r);
    let blue = sky(ui);
    let Some(mut ed) = st.ui.tools.more.editor.take() else { return };
    let back = Rect::new(r.x + 8.0, r.y + 7.0, 28.0, 28.0);
    let mut stay = true;
    if ui
        .icon_button(wid("snip.back"), back, Icon::ChevronLeft, palette::TEXT, 14.0)
        .clicked
    {
        ui.blur();
        stay = false;
    }
    let title = Rect::new(back.right() + 6.0, r.y + 10.0, 220.0, 22.0);
    ui.c.text(t!("Text shortcuts", "Gõ tắt đoạn văn mẫu"), title, &bold(14.5));

    const SHOWN: usize = 3;
    let list = Rect::new(r.x + 10.0, r.y + 37.0, r.w - 20.0, SHOWN as f32 * 26.0);
    let most = st.store.snippets.items.len().saturating_sub(SHOWN);
    let wheel = ui.wheel_in(list);
    if wheel > 0.0 {
        ed.scroll = ed.scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        ed.scroll += 1;
    }
    ed.scroll = ed.scroll.min(most);
    let mut gone = None;
    if st.store.snippets.items.is_empty() {
        let sub = t!(
            "Example: ;tk becomes your bank details",
            "Ví dụ: ;tk thành cả dòng thông tin chuyển khoản"
        );
        ui.c.text(sub, Rect::new(list.x, list.y + 26.0, list.w, 20.0), &dim(12.5).center());
    }
    for (row, at) in (ed.scroll..st.store.snippets.items.len()).take(SHOWN).enumerate() {
        let s = &st.store.snippets.items[at];
        let a = Rect::new(list.x, list.y + row as f32 * 26.0, list.w, 25.0);
        let x = Rect::new(a.right() - 26.0, a.y + 0.5, 24.0, 24.0);
        let hit = ui.interact(wid_n("snip.row", at as u64), Rect::new(a.x, a.y, a.w - 30.0, a.h), CursorKind::Hand);
        if hit.hovered || ed.at == Some(at) {
            ui.c.fill_rrect(a, 8.0, Color::white(if ed.at == Some(at) { 0.12 } else { 0.07 }));
        }
        ui.c.text(&s.key, Rect::new(a.x + 8.0, a.y, 84.0, a.h), &bold(12.5).color(blue));
        ui.c.text(&one_line(&s.text), Rect::new(a.x + 96.0, a.y, a.w - 130.0, a.h), &dim(12.5));
        if hit.clicked {
            ui.blur();
            (ed.key, ed.text) = (s.key.clone(), s.text.replace('\n', BREAK));
            (ed.at, ed.problem) = (Some(at), None);
        }
        if ui
            .icon_button(wid_n("snip.del", at as u64), x, Icon::Trash, palette::TEXT_DIM, 12.0)
            .clicked
        {
            gone = Some(at);
        }
    }
    if let Some(at) = gone {
        st.store.snippets.remove(at);
        let scroll = ed.scroll;
        ed = Editor {
            scroll,
            ..Default::default()
        };
        st.cmd(Command::Tool(ToolCmd::SnippetsChanged));
    }

    let y = list.bottom() + 5.0;
    // Đoạn dán vào ô giữ nguyên chỗ xuống dòng, hiện bằng dấu ⏎.
    for k in &mut ui.input.keys {
        if let KeyInput::Paste(s) = k {
            *s = s.trim_end().replace("\r\n", "\n").replace('\n', BREAK);
        }
    }
    let key = Rect::new(r.x + 14.0, y, 84.0, 28.0);
    let text = Rect::new(key.right() + 6.0, y, r.right() - 14.0 - key.right() - 6.0, 28.0);
    let mut enter = false;
    let resp = ui.text_field(wid("snip.key"), key, &mut ed.key, t!("Short", "Chữ tắt"), MAX_KEY);
    let changed = resp.changed;
    enter |= resp.submitted;
    let hint = t!("Full text", "Đoạn văn đầy đủ");
    let resp = ui.text_field(wid("snip.text"), text, &mut ed.text, hint, MAX_TEXT);
    enter |= resp.submitted;
    if changed || resp.changed {
        ed.problem = None;
    }

    let y = y + 33.0;
    let clip = st.clips.items.iter().filter(|c| !c.is_image()).max_by_key(|c| c.at);
    let label = t!("Use what I copied", "Lấy đoạn vừa chép");
    let w = ui.pill_width(label, true, true);
    let b = Rect::new(r.x + 14.0, y, w, 28.0);
    if let Some(clip) = clip {
        if ui
            .pill(wid("snip.clip"), b, label, Some(Icon::Clipboard), PillStyle::Utility)
            .clicked
        {
            let text = clip.text.trim_end().replace("\r\n", "\n").replace('\n', BREAK);
            ed.text = text.chars().take(MAX_TEXT).collect();
            ed.problem = None;
        }
    }
    let save = Rect::new(r.right() - 14.0 - 76.0, y, 76.0, 28.0);
    let pressed = ui
        .pill(wid("snip.save"), save, t!("Save", "Lưu"), None, PillStyle::Primary(blue))
        .clicked;
    if ed.at.is_some() {
        let new = Rect::new(save.x - 82.0, y, 76.0, 28.0);
        if ui
            .pill(wid("snip.new"), new, t!("New", "Mục mới"), None, PillStyle::Utility)
            .clicked
        {
            ui.blur();
            ed = Editor {
                scroll: ed.scroll,
                ..Default::default()
            };
        }
    }
    if pressed || enter {
        let first = st.store.snippets.items.is_empty();
        match st.store.snippets.save(ed.key.trim(), &ed.text.replace(BREAK, "\n"), ed.at) {
            Ok(()) => {
                ui.blur();
                // Mục đầu tiên: người dùng rõ ràng muốn dùng ngay.
                st.store.snippets.on |= first;
                ed = Editor {
                    scroll: usize::MAX,
                    ..Default::default()
                };
                st.cmd(Command::Tool(ToolCmd::SnippetsChanged));
            }
            Err(p) => ed.problem = Some(p),
        }
        ui.request_repaint();
    }
    let note = Rect::new(r.x + 14.0, y + 31.0, r.w - 28.0, 17.0);
    match ed.problem {
        Some(p) => ui.c.text(&p.label(), note, &bold(12.0).color(palette::ORANGE)),
        None => ui.c.text(
            t!(
                "NamiBar watches typing only while this is on, and stores none of it",
                "Chỉ theo dõi phím khi đang bật, không lưu những gì được gõ"
            ),
            note,
            &dim(11.5),
        ),
    }
    if stay {
        st.ui.tools.more.editor = Some(ed);
    }
}
