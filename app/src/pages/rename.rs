//! Bảng đổi tên các mục trên Kệ: công thức ở trên, tên cũ và tên mới ở dưới.
//! Không có gì thay đổi trên ổ đĩa cho tới khi bấm Đổi tên.

use super::tools::{bold, card, dim, heading, mint, sky, wrapped, PAD, SIDE, TABS_Y};
use crate::commands::{Command, ToolCmd};
use crate::icons::Icon;
use crate::services::rename::Done;
use crate::state::AppState;
use crate::ui::{wid, wid_n, PillStyle, Ui};
use notchneik_core::datetime::Date;
use notchneik_core::geom::{palette, Color, Rect};
use notchneik_core::rename::{name_of, preview, split_name, Item, Move, Recipe, Row};
use notchneik_core::{t, tf};

const ROW_H: f32 = 23.0;
const VISIBLE: usize = 4;
const MAX_TYPED: usize = 200;

#[derive(Debug, Default)]
pub struct RenameUi {
    items: Vec<Item>,
    pub recipe: Recipe,
    scroll: usize,
    pub working: bool,
    done: Option<Done>,
    /// Lượt đổi tên gần nhất, để hoàn tác.
    pub last: Vec<Move>,
}

impl RenameUi {
    pub fn show(&mut self, items: Vec<Item>) {
        if self.working || items.is_empty() {
            return;
        }
        self.recipe = Recipe::default();
        if let [one] = &items[..] {
            self.recipe.name = split_name(name_of(&one.path), one.folder).0.to_string();
        }
        self.items = items;
        self.scroll = 0;
        self.done = None;
    }

    pub fn open(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn leave(&mut self) {
        if !self.working {
            self.items.clear();
            self.done = None;
        }
    }

    /// Các mục và tên mới của chúng, khi mọi tên đều dùng được.
    pub fn plan(&self, today: Date) -> Option<(Vec<Item>, Vec<Row>)> {
        let rows = preview(&self.items, &self.recipe, today);
        let ok = rows.iter().any(Row::changes) && rows.iter().all(|r| r.problem.is_none());
        ok.then(|| (self.items.clone(), rows))
    }

    pub fn finished(&mut self, done: Done) {
        self.working = false;
        self.last = if done.undone { Vec::new() } else { done.report.moves.clone() };
        self.done = Some(done);
    }
}

/// Lời báo khi xong: tiêu đề, và mục đầu tiên không đổi được nếu có.
pub fn finished_text(d: &Done) -> (String, String) {
    let n = d.report.renamed;
    let title = match (d.undone, n) {
        (_, 0) => t!("Nothing was renamed", "Chưa đổi được tên nào").to_string(),
        (true, _) => tf!("{n} old names are back", "Đã trả lại {n} tên cũ"),
        (false, _) => tf!("{n} renamed", "Đã đổi tên {n} mục"),
    };
    let why = match &d.report.failed[..] {
        [] => String::new(),
        [(name, why)] => format!("{name}: {}", why.label()),
        [(name, why), rest @ ..] => {
            let (k, why) = (rest.len(), why.label());
            tf!("{name}: {why}. {k} more failed", "{name}: {why}. Còn {k} mục khác cũng lỗi")
        }
    };
    (title, why)
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let r = Rect::new(body.x + PAD, body.y + TABS_Y, SIDE, super::tools::TOOLS_H - TABS_Y - 14.0);
    card(ui, r);
    if let Some(done) = st.ui.tools.rename.done.clone() {
        draw_done(ui, st, r, &done);
        return;
    }
    let today = Date::of(&st.local);
    let blue = sky(ui);
    let close = Rect::new(r.right() - 38.0, r.y + 6.0, 30.0, 30.0);
    if ui
        .icon_button(wid("rename.close"), close, Icon::Close, palette::TEXT_DIM, 13.0)
        .clicked
    {
        st.ui.tools.rename.leave();
        st.ui.tools.open = false;
        st.cmd(Command::SetPage(super::PageKind::Shelf));
        return;
    }
    let ren = &mut st.ui.tools.rename;
    let n = ren.items.len();
    let title = if n == 1 {
        t!("Rename", "Đổi tên").to_string()
    } else {
        tf!("Rename {n} items", "Đổi tên {n} mục")
    };
    ui.c.text(&title, Rect::new(r.x + 14.0, r.y + 10.0, 200.0, 22.0), &bold(14.5));
    let mut cmd = None;
    if !ren.last.is_empty() && !ren.working {
        let label = t!("Undo the last one", "Hoàn tác lần trước");
        let w = ui.pill_width(label, true, true);
        let b = Rect::new(close.x - w - 4.0, r.y + 9.0, w, 24.0);
        if ui
            .pill(wid("rename.undo_last"), b, label, Some(Icon::Undo), PillStyle::Utility)
            .clicked
        {
            cmd = Some(ToolCmd::UndoRename);
        }
    }

    let gap = 6.0;
    let w = r.w - 28.0;
    let mut y = r.y + 40.0;
    let recipe = &mut ren.recipe;
    let mut submitted = false;
    let mut row = |ui: &mut Ui, y: f32, fields: Vec<(&str, &mut String, &str)>| {
        let each = (w - gap * (fields.len() - 1) as f32) / fields.len() as f32;
        for (i, (id, buf, hint)) in fields.into_iter().enumerate() {
            let f = Rect::new(r.x + 14.0 + i as f32 * (each + gap), y, each, 27.0);
            submitted |= ui.text_field(wid(id), f, buf, hint, MAX_TYPED).submitted;
        }
    };
    if n == 1 {
        row(ui, y, vec![("rename.name", &mut recipe.name, t!("New name", "Tên mới"))]);
        y += 33.0;
    } else {
        row(
            ui,
            y,
            vec![
                ("rename.find", &mut recipe.find, t!("Find", "Tìm chữ")),
                ("rename.replace", &mut recipe.replace, t!("Replace with", "Thay bằng")),
                ("rename.name", &mut recipe.name, t!("New name for all", "Tên chung mới")),
            ],
        );
        row(
            ui,
            y + 33.0,
            vec![
                ("rename.before", &mut recipe.before, t!("Add before the name", "Thêm vào trước tên")),
                ("rename.after", &mut recipe.after, t!("Add after the name", "Thêm vào sau tên")),
            ],
        );
        y += 66.0;
    }
    let mut x = r.x + 14.0;
    for (id, label, on, many) in [
        ("rename.number", t!("Number", "Đánh số"), &mut recipe.number, true),
        ("rename.date", t!("Date", "Thêm ngày"), &mut recipe.date, false),
        ("rename.marks", t!("No accents", "Bỏ dấu"), &mut recipe.no_marks, false),
    ] {
        if many && n == 1 {
            continue;
        }
        let w = ui.pill_width(label, true, true);
        let style = if *on { PillStyle::Primary(blue) } else { PillStyle::Utility };
        let icon = if *on { Icon::Check } else { Icon::Plus };
        if ui.pill(wid(id), Rect::new(x, y, w, 28.0), label, Some(icon), style).clicked {
            *on = !*on;
        }
        x += w + 5.0;
    }
    let rows = preview(&ren.items, &ren.recipe, today);
    let ready = ren.plan(today).is_some() && !ren.working;
    let go = Rect::new(r.right() - 14.0 - 96.0, y, 96.0, 28.0);
    let style = if ready { PillStyle::Primary(mint(ui)) } else { PillStyle::Disabled };
    let label = if ren.working {
        t!("Renaming…", "Đang đổi…")
    } else {
        t!("Rename", "Đổi tên")
    };
    if (ui.pill(wid("rename.go"), go, label, None, style).clicked || submitted) && ready {
        cmd = Some(ToolCmd::Rename);
    }
    y += 34.0;
    draw_rows(
        ui,
        &mut ren.scroll,
        &rows,
        Rect::new(r.x + 8.0, y, r.w - 16.0, r.bottom() - y - 6.0),
    );
    if let Some(cmd) = cmd {
        st.cmd(Command::Tool(cmd));
    }
}

fn draw_rows(ui: &mut Ui, scroll: &mut usize, rows: &[Row], r: Rect) {
    let most = rows.len().saturating_sub(VISIBLE);
    let wheel = ui.wheel_in(r);
    if wheel > 0.0 {
        *scroll = scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        *scroll += 1;
    }
    *scroll = (*scroll).min(most);
    let half = (r.w - 34.0) / 2.0;
    for (i, row) in rows.iter().skip(*scroll).take(VISIBLE).enumerate() {
        let line = Rect::new(r.x + 6.0, r.y + i as f32 * ROW_H, half, ROW_H);
        ui.c.text(&row.from, line, &dim(12.0));
        let arrow = Rect::new(line.right() + 4.0, line.center().y - 5.0, 10.0, 10.0);
        ui.c.icon(Icon::ChevronRight, arrow, palette::TEXT_FAINT);
        let to = Rect::new(line.right() + 18.0, line.y, half, ROW_H);
        match row.problem {
            Some(p) => ui.c.text(&p.label(), to, &bold(11.5).color(palette::ORANGE)),
            None if row.changes() => ui.c.text(&row.to, to, &bold(12.0)),
            None => ui.c.text(t!("stays the same", "giữ nguyên"), to, &dim(12.0)),
        }
    }
    if most > 0 {
        let k = VISIBLE as f32 / rows.len() as f32;
        let track = Rect::new(r.right() - 3.0, r.y, 3.0, VISIBLE as f32 * ROW_H);
        let thumb = Rect::new(
            track.x,
            track.y + track.h * (*scroll as f32 / rows.len() as f32),
            3.0,
            (track.h * k).max(10.0),
        );
        ui.c.fill_rrect(thumb, 1.5, Color::white(0.28));
    }
}

fn draw_done(ui: &mut Ui, st: &mut AppState, r: Rect, done: &Done) {
    let (title, why) = finished_text(done);
    let ok = done.report.failed.is_empty();
    let (icon, tint) = if ok {
        (Icon::Check, mint(ui))
    } else {
        (Icon::Info, palette::ORANGE)
    };
    heading(
        ui,
        r,
        icon,
        tint,
        &title,
        if ok {
            ""
        } else {
            t!("No file was overwritten", "Không có tệp nào bị ghi đè")
        },
    );
    ui.c.text(
        &why,
        Rect::new(r.x + 14.0, r.y + 68.0, r.w - 28.0, 70.0),
        &wrapped(13.0).color(palette::ORANGE),
    );
    let y = r.y + 150.0;
    let mut x = r.x + 14.0;
    if !st.ui.tools.rename.last.is_empty() {
        let working = st.ui.tools.rename.working;
        let style = if working { PillStyle::Disabled } else { PillStyle::Neutral };
        let b = Rect::new(x, y, 128.0, 34.0);
        let label = t!("Undo", "Hoàn tác");
        if ui.pill(wid("rename.undo"), b, label, Some(Icon::Undo), style).clicked && !working {
            st.cmd(Command::Tool(ToolCmd::UndoRename));
        }
        x = b.right() + 8.0;
    }
    let b = Rect::new(x, y, 128.0, 34.0);
    let style = PillStyle::Primary(sky(ui));
    if ui
        .pill(wid_n("rename.back", 0), b, t!("Back to the shelf", "Về Kệ tệp"), None, style)
        .clicked
    {
        st.ui.tools.rename.leave();
        st.ui.tools.open = false;
        st.cmd(Command::SetPage(super::PageKind::Shelf));
    }
}
