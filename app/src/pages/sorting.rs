//! Sorting a folder: what to sort and how at the top, where the files would go below. Nothing
//! moves until the button is pressed.

use super::tools::{bold, card, dim, heading, mint, sky, wrapped, PAD, SIDE, TABS_Y, TOOLS_H};
use crate::commands::{Command, ToolCmd};
use crate::icons::Icon;
use crate::services::sorting::{Done, News, Place, Refused};
use crate::state::AppState;
use crate::ui::{wid, wid_n, PillStyle, Ui};
use notchneik_core::geom::{palette, Rect};
use notchneik_core::rename::name_of;
use notchneik_core::sorting::{groups, plan, By, Entry, Step};
use notchneik_core::{t, tf};

const ROW_H: f32 = 23.0;
const VISIBLE: usize = 4;

#[derive(Debug, Default)]
pub struct SortUi {
    pub open: bool,
    place: Place,
    folder: String,
    by: By,
    files: Option<Result<Vec<Entry>, Refused>>,
    scroll: usize,
    /// Files are moving.
    pub working: bool,
    /// Windows' folder dialog is open.
    pub choosing: bool,
    done: Option<Done>,
    /// The last run, for undoing it.
    pub last: Option<Done>,
}

impl SortUi {
    pub fn show(&mut self) {
        self.open = true;
        if !self.working {
            self.done = None;
        }
    }

    pub fn leave(&mut self) {
        if !self.working && !self.choosing {
            self.open = false;
            self.done = None;
            self.files = None;
        }
    }

    pub fn looking(&mut self, place: Place) {
        self.place = place;
        self.files = None;
        self.scroll = 0;
    }

    pub fn plan(&self) -> Option<(String, Vec<Step>)> {
        let Some(Ok(files)) = &self.files else { return None };
        let steps = plan(files, self.by);
        (!steps.is_empty() && !self.working).then(|| (self.folder.clone(), steps))
    }

    pub fn news(&mut self, news: News) {
        match news {
            News::Looked(place, folder, files) => {
                // An answer for a folder that is no longer the chosen one.
                if place != Place::Other && place != self.place {
                    return;
                }
                self.choosing = false;
                (self.place, self.folder, self.files, self.scroll) = (place, folder, Some(files), 0);
            }
            News::NotChosen => self.choosing = false,
            News::Done(done) => {
                self.working = false;
                self.files = None;
                self.last = (!done.moves.is_empty()).then(|| done.clone());
                self.done = Some(done);
            }
        }
    }
}

pub fn finished_text(d: &Done) -> (String, String) {
    let (n, k) = (d.report.renamed, d.folders);
    let title = match (d.undone, n) {
        (_, 0) => t!("No file was moved", "Chưa chuyển được tệp nào").to_string(),
        (true, _) => tf!("{n} files are back", "Đã trả {n} tệp về chỗ cũ"),
        (false, _) => tf!("{n} files sorted into {k} folders", "Đã xếp {n} tệp vào {k} thư mục"),
    };
    let why = match &d.report.failed[..] {
        [] => String::new(),
        [(name, why)] => format!("{name}: {}", why.label()),
        [(name, why), rest @ ..] => {
            let (k, why) = (rest.len(), why.label());
            tf!("{name}: {why}. {k} more stayed", "{name}: {why}. Còn {k} tệp khác cũng chưa chuyển")
        }
    };
    (title, why)
}

pub(super) fn panel(body: Rect) -> Rect {
    Rect::new(body.x + PAD, body.y + TABS_Y, SIDE, TOOLS_H - TABS_Y - 14.0)
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let r = panel(body);
    card(ui, r);
    let (blue, green) = (sky(ui), mint(ui));
    let close = Rect::new(r.right() - 38.0, r.y + 6.0, 30.0, 30.0);
    if ui
        .icon_button(wid("sort.close"), close, Icon::Close, palette::TEXT_DIM, 13.0)
        .clicked
    {
        st.ui.tools.sort.leave();
        return;
    }
    let u = &mut st.ui.tools.sort;
    if let Some(done) = u.done.clone() {
        draw_done(ui, st, r, &done);
        return;
    }
    let mut cmd = None;
    let left = r.x + 14.0;
    ui.c.text(
        t!("Sort files", "Sắp xếp tệp"),
        Rect::new(left, r.y + 10.0, 180.0, 22.0),
        &bold(14.5),
    );
    if u.last.is_some() && !u.working {
        let label = t!("Undo the last one", "Hoàn tác lần trước");
        let w = ui.pill_width(label, true, true);
        let b = Rect::new(close.x - w - 4.0, r.y + 9.0, w, 24.0);
        if ui
            .pill(wid("sort.undo_last"), b, label, Some(Icon::Undo), PillStyle::Utility)
            .clicked
        {
            cmd = Some(ToolCmd::UndoSort);
        }
    }

    let busy = u.working || u.choosing;
    let other = if u.place == Place::Other && !u.folder.is_empty() {
        name_of(&u.folder).to_string()
    } else {
        t!("Other…", "Chỗ khác…").to_string()
    };
    let places = [
        (Place::Downloads, t!("Downloads", "Tải xuống")),
        (Place::Desktop, t!("Desktop", "Màn hình nền")),
        (Place::Documents, t!("Documents", "Tài liệu")),
        (Place::Other, other.as_str()),
    ];
    let each = (r.w - 28.0 - 18.0) / 4.0;
    for (i, (place, label)) in places.into_iter().enumerate() {
        let b = Rect::new(left + i as f32 * (each + 6.0), r.y + 40.0, each, 28.0);
        let style = if u.place == place {
            PillStyle::Primary(blue)
        } else {
            PillStyle::Utility
        };
        if ui.pill(wid_n("sort.place", i as u64), b, label, None, style).clicked && !busy {
            cmd = Some(ToolCmd::LookIn(place));
        }
    }
    let ways = [
        (By::Kind, t!("By type", "Theo loại")),
        (By::Month, t!("By month", "Theo tháng")),
        (By::KindAndMonth, t!("Type, then month", "Loại rồi tháng")),
    ];
    let each = (r.w - 28.0 - 12.0) / 3.0;
    for (i, (by, label)) in ways.into_iter().enumerate() {
        let b = Rect::new(left + i as f32 * (each + 6.0), r.y + 74.0, each, 28.0);
        let style = if u.by == by { PillStyle::Primary(blue) } else { PillStyle::Utility };
        if ui.pill(wid_n("sort.by", i as u64), b, label, None, style).clicked && !busy {
            u.by = by;
            u.scroll = 0;
        }
    }

    let list = Rect::new(left, r.y + 110.0, r.w - 28.0, VISIBLE as f32 * ROW_H);
    let say = |ui: &mut Ui, text: &str| {
        ui.c.text(text, list.inset(10.0, 26.0), &wrapped(12.5).center().color(palette::TEXT_DIM))
    };
    let plan = u.plan();
    let steps = plan.as_ref().map_or(&[][..], |p| &p.1);
    match &u.files {
        _ if u.working => say(ui, t!("Moving files…", "Đang chuyển tệp…")),
        _ if u.choosing => say(
            ui,
            t!("Choose a folder in the window that opened", "Hãy chọn thư mục trong cửa sổ vừa mở"),
        ),
        None => say(ui, t!("Reading the folder…", "Đang đọc thư mục…")),
        Some(Err(Refused::Protected)) => say(
            ui,
            t!(
                "Windows and its programs live here, so NamiBar leaves it alone",
                "Đây là chỗ của Windows và phần mềm nên NamiBar không động vào"
            ),
        ),
        Some(Err(Refused::Unreadable)) => say(ui, t!("This folder can't be opened", "Không mở được thư mục này")),
        Some(Ok(_)) if steps.is_empty() => say(ui, t!("Nothing to sort here", "Thư mục này đã gọn, không có tệp lẻ")),
        Some(Ok(_)) => draw_groups(ui, &mut u.scroll, &groups(steps), list),
    }

    let foot = r.bottom() - 40.0;
    let n = steps.len();
    let note = if n > 0 {
        tf!(
            "{n} files. Folders and shortcuts stay.",
            "{n} tệp. Thư mục con và lối tắt giữ nguyên."
        )
    } else {
        String::new()
    };
    ui.c.text(&note, Rect::new(left, foot + 5.0, r.w - 150.0, 20.0), &dim(12.0));
    let go = Rect::new(r.right() - 14.0 - 104.0, foot, 104.0, 30.0);
    let style = if plan.is_some() {
        PillStyle::Primary(green)
    } else {
        PillStyle::Disabled
    };
    if ui.pill(wid("sort.go"), go, t!("Sort", "Sắp xếp"), None, style).clicked && plan.is_some() {
        cmd = Some(ToolCmd::Sort);
    }
    if let Some(cmd) = cmd {
        st.cmd(Command::Tool(cmd));
    }
}

fn draw_groups(ui: &mut Ui, scroll: &mut usize, all: &[(String, usize, String)], r: Rect) {
    let most = all.len().saturating_sub(VISIBLE);
    let wheel = ui.wheel_in(r);
    if wheel > 0.0 {
        *scroll = scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        *scroll += 1;
    }
    *scroll = (*scroll).min(most);
    let tint = sky(ui);
    for (i, (folder, n, one)) in all.iter().skip(*scroll).take(VISIBLE).enumerate() {
        let y = r.y + i as f32 * ROW_H;
        ui.c.icon(Icon::Folder, Rect::new(r.x + 2.0, y + 4.0, 14.0, 14.0), tint);
        ui.c.text(&folder.replace('\\', " › "), Rect::new(r.x + 24.0, y, 150.0, ROW_H), &bold(12.5));
        let text = match n {
            1 => one.clone(),
            _ => {
                let k = n - 1;
                tf!("{one} and {k} more", "{one} và {k} tệp nữa")
            }
        };
        ui.c.text(&text, Rect::new(r.x + 180.0, y, r.w - 188.0, ROW_H), &dim(12.0));
    }
    if most > 0 {
        let k = r.h / all.len() as f32;
        let thumb = Rect::new(r.right() - 3.0, r.y + *scroll as f32 * k, 3.0, VISIBLE as f32 * k);
        ui.c.fill_rrect(thumb, 1.5, notchneik_core::geom::Color::white(0.28));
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
    let sub = if ok {
        ""
    } else {
        t!("No file was overwritten", "Không có tệp nào bị ghi đè")
    };
    heading(ui, r, icon, tint, &title, sub);
    let text = Rect::new(r.x + 14.0, r.y + 68.0, r.w - 28.0, 70.0);
    ui.c.text(&why, text, &wrapped(13.0).color(palette::ORANGE));
    let y = r.y + 150.0;
    let mut x = r.x + 14.0;
    let u = &mut st.ui.tools.sort;
    let mut cmd = None;
    if u.last.is_some() {
        let b = Rect::new(x, y, 128.0, 34.0);
        let style = if u.working { PillStyle::Disabled } else { PillStyle::Neutral };
        let label = t!("Undo", "Hoàn tác");
        if ui.pill(wid("sort.undo"), b, label, Some(Icon::Undo), style).clicked && !u.working {
            cmd = Some(ToolCmd::UndoSort);
        }
        x = b.right() + 8.0;
    }
    let b = Rect::new(x, y, 150.0, 34.0);
    let style = PillStyle::Primary(sky(ui));
    if ui.pill(wid("sort.more"), b, t!("Sort more", "Sắp xếp tiếp"), None, style).clicked && !u.working {
        u.done = None;
        cmd = Some(ToolCmd::LookIn(if u.place == Place::Other { Place::Downloads } else { u.place }));
    }
    if let Some(cmd) = cmd {
        st.cmd(Command::Tool(cmd));
    }
}
