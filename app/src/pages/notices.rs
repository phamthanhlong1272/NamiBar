//! Danh sách thông báo gần đây, mở từ chuông trên Trang chủ hoặc khi bấm vào một thông báo.
//! Chọn một dòng để đọc đủ, trả lời ngay tại đây hoặc mở ứng dụng.

use super::tools::{bold, card, dim, mint, sky, wrapped};
use crate::commands::{Command, NoticeCmd};
use crate::icons::Icon;
use crate::services::toast_reply::{can_open, Outcome};
use crate::state::AppState;
use crate::ui::{wid, wid_n, CursorKind, PillStyle, Ui};
use notchneik_core::app_notify::AppNotice;
use notchneik_core::cliphist::age_label;
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::toast_reply::MAX_REPLY;
use notchneik_core::{t, tf};
use std::collections::HashMap;

pub const NOTICES_H: f32 = 326.0;
const TOP: f32 = 44.0;
const ROW_H: f32 = 38.0;
const VISIBLE: usize = 6;
/// Số dòng còn lại khi có một thông báo đang mở đủ.
const VISIBLE_OPEN: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    Sending,
    Done(Outcome),
}

#[derive(Debug, Default)]
pub struct NoticesUi {
    pub open: bool,
    pub selected: Option<u64>,
    scroll: usize,
    draft: String,
    /// Đặt con trỏ vào ô trả lời ở khung hình tới.
    pub focus: bool,
    /// Mã thông báo mới nhất đã xem.
    pub seen: u64,
    pub sent: HashMap<u64, Sent>,
}

impl NoticesUi {
    /// Mở danh sách, hoặc thẳng tới một thông báo.
    pub fn show(&mut self, id: Option<u64>) {
        self.open = true;
        self.scroll = 0;
        self.select(id);
    }

    fn select(&mut self, id: Option<u64>) {
        if self.selected != id {
            self.draft.clear();
        }
        self.selected = id;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.focus = false;
    }

    /// Ứng dụng đã trả lời. Chưa gửi được thì giữ chữ lại để chép.
    pub fn replied(&mut self, id: u64, outcome: Outcome) {
        self.sent.insert(id, Sent::Done(outcome));
        if outcome == Outcome::Taken && self.selected == Some(id) {
            self.draft.clear();
        }
    }
}

/// Số thông báo chưa xem.
pub fn unseen(st: &AppState) -> usize {
    st.recent_notices.iter().take_while(|(id, _)| *id > st.ui.notices.seen).count()
}

fn heading_of(n: &AppNotice) -> &str {
    if n.title.is_empty() {
        &n.body
    } else {
        &n.title
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let area = Rect::new(body.x + 16.0, body.y + TOP, body.w - 32.0, NOTICES_H - TOP - 12.0);
    st.ui.notices.seen = st.recent_notices.front().map_or(0, |(id, _)| *id);
    let n = st.recent_notices.len();
    let title = if n == 0 {
        t!("Notifications", "Thông báo").to_string()
    } else {
        tf!("Notifications · {n}", "Thông báo · {n}")
    };
    ui.c.text(&title, Rect::new(area.x + 4.0, area.y, 220.0, 28.0), &bold(14.0));
    if n > 0 {
        let label = t!("Clear all", "Xóa hết");
        let w = ui.pill_width(label, false, true);
        let r = Rect::new(area.right() - w, area.y, w, 28.0);
        if ui.pill(wid("notices.clear"), r, label, None, PillStyle::Utility).clicked {
            ui.blur();
            st.cmd(Command::Notice(NoticeCmd::Forget(None)));
            return;
        }
    }
    let list = Rect::new(area.x, area.y + 32.0, area.w, ROW_H * VISIBLE as f32);
    if n == 0 {
        let text = if st.settings.notices.app_notifications {
            t!(
                "Nothing new since NamiBar started. The list is kept in memory only and is empty again after you quit.",
                "Chưa có thông báo nào từ lúc mở NamiBar. Danh sách chỉ nằm trong bộ nhớ, thoát ứng dụng là hết."
            )
        } else {
            t!(
                "Windows app notifications are off. Turn them on under Settings, Notifications.",
                "Đang tắt thông báo ứng dụng Windows. Bật lại trong Cài đặt, mục Thông báo."
            )
        };
        ui.c.text(text, list.inset(50.0, 70.0), &wrapped(13.0).center().color(palette::TEXT_DIM));
        return;
    }
    let open = st
        .ui
        .notices
        .selected
        .and_then(|id| st.recent_notices.iter().position(|(k, _)| *k == id));
    let visible = if open.is_some() { VISIBLE_OPEN } else { VISIBLE };
    let list = Rect::new(list.x, list.y, list.w, ROW_H * visible as f32);
    let max = n.saturating_sub(visible);
    let wheel = if max > 0 { ui.wheel_in(list) } else { 0.0 };
    let u = &mut st.ui.notices;
    if wheel > 0.0 {
        u.scroll = u.scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        u.scroll += 1;
    }
    u.scroll = u.scroll.min(max);
    let scroll = u.scroll;
    let wall = st.wall as i64;
    let mut pick = None;
    let mut forget = None;
    for (i, (id, note)) in st.recent_notices.iter().skip(scroll).take(visible).enumerate() {
        let r = Rect::new(list.x, list.y + i as f32 * ROW_H, list.w - 6.0, ROW_H - 2.0);
        let on = st.ui.notices.selected == Some(*id);
        let hit = ui.interact(wid_n("notices.row", *id), r, CursorKind::Hand);
        let over = hit.hovered || ui.hovered(r);
        if on || over {
            let fill = if on { sky(ui).with_alpha(0.16) } else { Color::white(0.07) };
            ui.c.fill_rrect(r, 10.0, fill);
        }
        let answered = st.ui.notices.sent.get(id) == Some(&Sent::Done(Outcome::Taken));
        let (icon, tint) = if answered {
            (Icon::Check, mint(ui))
        } else if note.reply.is_some() {
            (Icon::Bubble, sky(ui))
        } else {
            (Icon::Bell, palette::TEXT_DIM)
        };
        ui.c.icon(icon, Rect::from_center(Point::new(r.x + 16.0, r.center().y), 15.0, 15.0), tint);
        ui.c.text(heading_of(note), Rect::new(r.x + 34.0, r.y + 1.0, r.w - 116.0, 18.0), &bold(12.5));
        let sub = if note.title.is_empty() || note.body.is_empty() {
            note.app.clone()
        } else {
            format!("{} · {}", note.app, note.body)
        };
        ui.c.text(&sub, Rect::new(r.x + 34.0, r.y + 18.0, r.w - 116.0, 16.0), &dim(11.5));
        let end = Rect::new(r.right() - 76.0, r.y, 68.0, r.h);
        if over {
            if note.reply.is_some() && !answered {
                let reply = Rect::new(end.x - 6., end.y, 53., end.h);
                if ui
                    .pill(wid_n("notices.quick", *id), reply, t!("Reply", "Trả lời"), None, PillStyle::Neutral)
                    .clicked
                {
                    pick = Some(Some(*id));
                }
            }
            let x = Rect::from_center(Point::new(r.right() - 17.0, r.center().y), 26.0, 26.0);
            if ui
                .icon_button(wid_n("notices.forget", *id), x, Icon::Close, palette::TEXT_DIM, 9.0)
                .clicked
            {
                forget = Some(*id);
            }
        } else {
            ui.c.text(&age_label(wall, note.at), end, &dim(11.0).right());
        }
        if hit.clicked {
            pick = Some(if on { None } else { Some(*id) });
        }
    }
    if max > 0 {
        let thumb = list.h * visible as f32 / n as f32;
        let y = list.y + (list.h - thumb) * scroll as f32 / max as f32;
        ui.c.fill_rrect(Rect::new(list.right() - 3.0, y, 3.0, thumb), 1.5, sky(ui).with_alpha(0.7));
    }
    if let Some(at) = open {
        let (id, note) = st.recent_notices[at].clone();
        let r = Rect::new(area.x, list.bottom() + 6.0, area.w, area.bottom() - list.bottom() - 6.0);
        draw_open(ui, st, id, &note, r);
    }
    if let Some(id) = forget {
        ui.blur();
        st.cmd(Command::Notice(NoticeCmd::Forget(Some(id))));
    } else if let Some(id) = pick {
        ui.blur();
        st.ui.notices.select(id);
        st.ui.notices.focus = id.is_some_and(|picked| st.recent_notices.iter().any(|(k, n)| *k == picked && n.reply.is_some()));
        ui.request_repaint();
    }
}

/// Thông báo đang chọn: đọc đủ, ô trả lời và nút mở ứng dụng.
fn draw_open(ui: &mut Ui, st: &mut AppState, id: u64, note: &AppNotice, r: Rect) {
    card(ui, r);
    let blue = sky(ui);
    let u = &mut st.ui.notices;
    let mut right = r.right() - 10.0;
    if can_open(&note.aumid) {
        let label = tf!("Open {}", "Mở {}", note.app);
        let w = ui.pill_width(&label, false, true).min(130.0);
        let b = Rect::new(right - w, r.y + 8.0, w, 26.0);
        if ui.pill(wid("notices.open"), b, &label, None, PillStyle::Neutral).clicked {
            st.cmds.push(Command::Notice(NoticeCmd::Launch(id)));
        }
        right = b.x - 8.0;
    }
    let x = r.x + 12.0;
    ui.c.text(heading_of(note), Rect::new(x, r.y + 9.0, right - x, 22.0), &bold(13.0));
    let text = if note.title.is_empty() { "" } else { note.body.as_str() };
    ui.c.text(text, Rect::new(x, r.y + 33.0, r.w - 24.0, 36.0), &wrapped(12.5));
    let line = Rect::new(x, r.bottom() - 40.0, r.w - 24.0, 32.0);
    let Some(reply) = &note.reply else {
        let why = t!("This notification has no reply box.", "Thông báo này không kèm ô trả lời.");
        ui.c.text(why, line, &dim(12.0));
        return;
    };
    let state = u.sent.get(&id).copied();
    match state {
        Some(Sent::Sending) => {
            let msg = tf!("Handing it to {}…", "Đang chuyển cho {}…", note.app);
            ui.c.text(&msg, line, &dim(12.5));
            return;
        }
        Some(Sent::Done(Outcome::Taken)) => {
            let msg = tf!("Your reply went to {}", "Đã chuyển câu trả lời cho {}", note.app);
            ui.c.icon(Icon::Check, Rect::new(line.x, line.center().y - 7.0, 14.0, 14.0), mint(ui));
            ui.c.text(
                &msg,
                Rect::new(line.x + 22.0, line.y, line.w - 22.0, line.h),
                &bold(12.5).color(mint(ui)),
            );
            return;
        }
        Some(Sent::Done(Outcome::Unsure)) => {
            let msg = tf!(
                "Not sure {} got it. Check there before you send it again.",
                "Chưa chắc {} đã nhận. Hãy xem trong ứng dụng trước khi gửi lại.",
                note.app
            );
            ui.c.text(&msg, line, &wrapped(12.0).color(palette::ORANGE));
            return;
        }
        Some(Sent::Done(Outcome::NoWay)) => {
            let msg = tf!(
                "{} doesn't take replies from here. Nothing was sent.",
                "{} không nhận trả lời từ bên ngoài. Chưa gửi gì cả.",
                note.app
            );
            let copy = !u.draft.trim().is_empty();
            let w = if copy { 110.0 } else { 0.0 };
            ui.c.text(
                &msg,
                Rect::new(line.x, line.y, line.w - w - 6.0, line.h),
                &wrapped(12.0).color(palette::ORANGE),
            );
            let b = Rect::new(line.right() - w, line.y + 2.0, w, 28.0);
            if copy
                && ui
                    .pill(wid("notices.copy"), b, t!("Copy my text", "Chép lại chữ"), None, PillStyle::Neutral)
                    .clicked
            {
                st.cmds.push(Command::CopyText(u.draft.clone()));
            }
            return;
        }
        None => {}
    }
    let send_w = 64.0;
    let field = Rect::new(line.x, line.y, line.w - send_w - 6.0, line.h);
    let hint = if reply.hint.is_empty() {
        t!("Write a reply…", "Nhập câu trả lời…")
    } else {
        &reply.hint
    };
    if std::mem::take(&mut u.focus) {
        ui.focus_field(wid("notices.reply"), &u.draft, MAX_REPLY);
    }
    let edit = ui.text_field(wid("notices.reply"), field, &mut u.draft, hint, MAX_REPLY);
    let ready = !u.draft.trim().is_empty();
    let style = if ready { PillStyle::Primary(blue) } else { PillStyle::Neutral };
    let send = ui.pill(
        wid("notices.send"),
        Rect::new(line.right() - send_w, line.y + 1.0, send_w, 30.0),
        t!("Send", "Gửi"),
        None,
        style,
    );
    if (send.clicked || edit.submitted) && ready {
        u.sent.insert(id, Sent::Sending);
        st.cmds.push(Command::Notice(NoticeCmd::Reply(id, u.draft.trim().to_string())));
        ui.blur();
    }
}

/// Chuông trên đầu Trang chủ, kèm số thông báo chưa xem.
pub(super) fn bell(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let hit = ui.interact(wid("office.notices"), r, CursorKind::Hand);
    ui.c.fill_circle(r.center(), r.w / 2.0, Color::white(if hit.hovered { 0.17 } else { 0.07 }));
    ui.c.icon(Icon::Bell, Rect::from_center(r.center(), 15.0, 15.0), palette::TEXT);
    let n = unseen(st);
    if n > 0 {
        let label = if n > 9 { "9+".to_string() } else { n.to_string() };
        let w = if n > 9 { 20.0 } else { 15.0 };
        let badge = Rect::new(r.right() - w + 4.0, r.y - 2.0, w, 15.0);
        ui.c.fill_rrect(badge, 7.5, palette::RED);
        ui.c.text(&label, badge, &bold(10.0).center().color(Color::hex(0xFFFFFF)));
    }
    if hit.clicked {
        st.ui.controls.close();
        st.ui.tools.close();
        st.ui.dashboard.widgets = false;
        st.ui.notices.show(None);
    }
}
