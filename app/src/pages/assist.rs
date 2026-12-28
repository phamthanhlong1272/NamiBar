//! "Claude suggests" panel under the task list. Nothing is sent before a click (or the
//! daily switch), and a suggestion becomes a task only when the user picks it.
use crate::commands::{AgentCmd, AssistCmd, Command};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::sessions::assist::AssistError;
use crate::state::AppState;
use crate::ui::{wid, wid_n, PillStyle, Ui};
use notchneik_core::assist::{duet_message, Suggestion};
use notchneik_core::datetime::Date;
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::settings::AiTarget;
use notchneik_core::todo::{fmt_day, fmt_time};
use notchneik_core::{t, tf};

/// Page height while the panel is open; the same as the home page.
pub const OPEN_H: f32 = super::OFFICE_H;
const VISIBLE: usize = 3;
const ROW_H: f32 = 36.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssistPhase {
    #[default]
    Idle,
    Running,
    NothingNew,
    Error(AssistError),
}

/// The copied text shown for approval before it is sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Preview {
    #[default]
    None,
    Empty,
    Text(String),
    /// Today's tasks, to paste into Claude Duet.
    Duet(String),
    /// Nothing is open today.
    NoTasks,
}

#[derive(Debug, Default)]
pub struct AssistUi {
    /// `None` until the user opens or closes the panel: it then opens by itself for suggestions.
    pub open: Option<bool>,
    pub phase: AssistPhase,
    pub preview: Preview,
    pub scroll: usize,
}

pub fn is_open(st: &AppState) -> bool {
    st.ui.assist.open.unwrap_or(!st.store.assist.items.is_empty())
}

pub fn tint(ui: &Ui) -> Color {
    if ui.c.look().light {
        Color::hex(0x994A06)
    } else {
        Color::hex(0xFFBF82)
    }
}

fn status(phase: AssistPhase) -> Option<&'static str> {
    Some(match phase {
        AssistPhase::Idle => return None,
        AssistPhase::Running => t!("Claude is reading…", "Claude đang xem…"),
        AssistPhase::NothingNew => t!("Nothing more to suggest right now.", "Hiện không có gì cần gợi ý thêm."),
        AssistPhase::Error(AssistError::Missing) => t!(
            "Claude Code is not installed on this PC.",
            "Chưa tìm thấy Claude Code trên máy này."
        ),
        AssistPhase::Error(AssistError::SignedOut) => t!(
            "Claude Code is signed out. Sign in once, then retry.",
            "Claude Code chưa đăng nhập. Đăng nhập một lần rồi thử lại."
        ),
        AssistPhase::Error(AssistError::Limit) => t!(
            "Your Claude usage limit is reached. Try again later.",
            "Đã hết hạn mức Claude lúc này. Hãy thử lại sau."
        ),
        AssistPhase::Error(AssistError::Timeout) => t!("Claude took too long. Try again.", "Claude trả lời quá lâu. Hãy thử lại."),
        AssistPhase::Error(AssistError::Unavailable) => t!(
            "No usable answer. Check the network and update Claude Code.",
            "Chưa nhận được câu trả lời. Kiểm tra mạng và cập nhật Claude Code."
        ),
    })
}

/// The newest copied text, whatever its pinned order.
fn latest_clip(st: &AppState) -> Option<&str> {
    st.clips
        .items
        .iter()
        .filter(|c| !c.is_image() && !c.text.trim().is_empty())
        .max_by_key(|c| c.at)
        .map(|c| c.text.as_str())
}

fn suggestion_row(ui: &mut Ui, s: &Suggestion, r: Rect, today: Date) -> Option<AssistCmd> {
    let accent = tint(ui);
    if ui.hovered(r) {
        ui.c.fill_rrect(r, 9.0, Color::white(0.06));
    }
    let when = match (s.date.filter(|d| *d != today), s.time) {
        (Some(d), Some(m)) => format!("{} {}", fmt_day(d, today), fmt_time(m)),
        (Some(d), None) => fmt_day(d, today),
        (None, Some(m)) => fmt_time(m),
        (None, None) => String::new(),
    };
    let label = TextStyle::new(11.0).color(accent).right();
    let when_w = if when.is_empty() {
        0.0
    } else {
        ui.c.measure(&when, &label, 120.0).0 + 6.0
    };
    let buttons = Rect::new(r.right() - 66.0, r.y, 66.0, r.h);
    let text_w = buttons.x - r.x - 10.0;
    ui.c.text(
        &s.title,
        Rect::new(r.x + 8.0, r.y + 2.0, text_w - when_w, 18.0),
        &TextStyle::new(12.5).weight(Weight::Semibold),
    );
    if !when.is_empty() {
        ui.c.text(&when, Rect::new(buttons.x - when_w - 2.0, r.y + 2.0, when_w, 18.0), &label);
    }
    ui.c.text(
        &s.reason,
        Rect::new(r.x + 8.0, r.y + 18.0, text_w, 15.0),
        &TextStyle::new(11.0).color(palette::TEXT_DIM),
    );
    let half = Rect::new(buttons.x, r.y + 2.0, 32.0, 32.0);
    if ui.icon_button(wid_n("assist.add", s.id), half, Icon::Plus, accent, 16.0).clicked {
        return Some(AssistCmd::Accept(s.id));
    }
    let skip = ui.icon_button(
        wid_n("assist.skip", s.id),
        half.offset(33.0, 0.0),
        Icon::Close,
        palette::TEXT_DIM,
        14.0,
    );
    skip.clicked.then_some(AssistCmd::Dismiss(s.id))
}

/// Draws the panel in the part of the page below the normal task list.
pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(body.x + x, body.y + y, w, h);
    let accent = tint(ui);
    let today = Date::of(&st.local);
    let running = st.ui.assist.phase == AssistPhase::Running;
    let mut cmd = None;

    ui.c.line(
        Point::new(body.x + 40.0, body.y + 145.0),
        Point::new(body.x + 420.0, body.y + 145.0),
        Color::white(0.12),
        1.0,
    );
    ui.c.icon(Icon::Sparkles, at(40.0, 158.0, 15.0, 15.0), accent);
    let style = if running { PillStyle::Disabled } else { PillStyle::Neutral };
    let plan = ui.pill(
        wid("assist.plan"),
        at(62.0, 152.0, 110.0, 28.0),
        t!("Plan today", "Gợi ý hôm nay"),
        None,
        style,
    );
    let split = ui.pill(
        wid("assist.split"),
        at(177.0, 152.0, 140.0, 28.0),
        t!("From copied text", "Từ đoạn vừa chép"),
        Some(Icon::Clipboard),
        style,
    );
    let duet = ui.pill(
        wid("assist.duet"),
        at(322.0, 152.0, 98.0, 28.0),
        t!("Ask Duet", "Giao Duet"),
        Some(Icon::ArrowUpRight),
        style,
    );
    if !running && duet.clicked {
        st.ui.assist.phase = AssistPhase::Idle;
        st.ui.assist.preview = duet_message(&st.store.todo, today).map_or(Preview::NoTasks, Preview::Duet);
    }
    if !running && plan.clicked {
        st.ui.assist.preview = Preview::None;
        cmd = Some(AssistCmd::Plan);
    }
    if !running && split.clicked {
        st.ui.assist.phase = AssistPhase::Idle;
        st.ui.assist.preview = latest_clip(st).map_or(Preview::Empty, |s| Preview::Text(s.to_owned()));
    }

    let list = at(34.0, 186.0, 392.0, ROW_H * VISIBLE as f32);
    let body_text = TextStyle::new(12.5).color(palette::TEXT_DIM).wrap().top();
    let n = st.store.assist.items.len();
    let mut offer_all = false;
    if let Some(msg) = status(st.ui.assist.phase) {
        ui.c.text(msg, list.inset(12.0, 0.0), &TextStyle::new(13.0).center().wrap());
        let fix = match st.ui.assist.phase {
            AssistPhase::Error(AssistError::SignedOut) => Some((t!("Sign in to Claude", "Đăng nhập Claude"), AgentCmd::SignIn)),
            AssistPhase::Error(AssistError::Missing) => Some((t!("Set up", "Xem cách thiết lập"), AgentCmd::Open(AiTarget::Panel))),
            _ => None,
        };
        if let Some((label, action)) = fix {
            let r = Rect::from_center(Point::new(list.center().x, list.y + 14.0), 160.0, 28.0);
            if ui.pill(wid("assist.fix"), r, label, None, PillStyle::Primary(accent)).clicked {
                st.cmds.push(Command::Agents(action));
            }
        }
        if !running && n > 0 {
            let back = Rect::from_center(Point::new(list.center().x, list.bottom() - 14.0), 130.0, 28.0);
            if ui
                .pill(
                    wid("assist.back"),
                    back,
                    t!("Show suggestions", "Xem gợi ý cũ"),
                    None,
                    PillStyle::Neutral,
                )
                .clicked
            {
                st.ui.assist.phase = AssistPhase::Idle;
            }
        }
    } else if st.ui.assist.preview != Preview::None {
        let inner = list.inset(6.0, 0.0);
        if let Preview::Text(text) | Preview::Duet(text) = &st.ui.assist.preview {
            let duet = matches!(st.ui.assist.preview, Preview::Duet(_));
            let card = Rect::new(inner.x, inner.y, inner.w, if duet { 54.0 } else { 70.0 });
            if duet {
                ui.c.text(
                    t!(
                        "This text is copied. In Duet, press Ctrl + V, then send.",
                        "Đoạn này sẽ được chép sẵn. Sang Duet, bấm Ctrl + V rồi gửi."
                    ),
                    Rect::new(inner.x, card.bottom() + 2.0, inner.w, 18.0),
                    &TextStyle::new(11.5).color(palette::TEXT_DIM).center(),
                );
            }
            ui.c.fill_rrect(card, 10.0, Color::white(0.065));
            let text_r = card.inset(10.0, 6.0);
            ui.c.clip(text_r);
            let shown: String = text.trim().chars().take(400).collect();
            ui.c.text(&shown, text_r, &TextStyle::new(12.0).wrap().top());
            ui.c.unclip();
        } else if st.ui.assist.preview == Preview::NoTasks {
            ui.c.text(
                t!("No open task for today yet.", "Hôm nay chưa có việc nào đang mở."),
                inner,
                &body_text,
            );
        } else {
            ui.c.text(
                t!(
                    "No copied text yet. Copy an email or a message, then come back.",
                    "Chưa có đoạn chữ nào vừa chép. Hãy chép một email hoặc tin nhắn rồi quay lại."
                ),
                inner,
                &body_text,
            );
        }
        let y = list.bottom() - 30.0;
        let back = Rect::new(inner.x, y, 100.0, 30.0);
        let go = Rect::new(inner.right() - 180.0, y, 180.0, 30.0);
        if ui
            .pill(wid("assist.cancel"), back, t!("Back", "Quay lại"), None, PillStyle::Neutral)
            .clicked
        {
            st.ui.assist.preview = Preview::None;
        } else if let Preview::Text(text) = &st.ui.assist.preview {
            let label = t!("Send to Claude", "Gửi Claude tách việc");
            if ui
                .pill(wid("assist.send"), go, label, Some(Icon::Sparkles), PillStyle::Primary(accent))
                .clicked
            {
                cmd = Some(AssistCmd::Split(text.clone()));
            }
        } else if let Preview::Duet(text) = &st.ui.assist.preview {
            let label = t!("Copy and open Duet", "Chép và mở Duet");
            if ui
                .pill(
                    wid("assist.duet_go"),
                    go,
                    label,
                    Some(Icon::ArrowUpRight),
                    PillStyle::Primary(accent),
                )
                .clicked
            {
                cmd = Some(AssistCmd::Duet(text.clone()));
            }
        }
    } else if n == 0 {
        ui.c.text(
            t!(
                "Claude Code on this PC reads your open tasks and what you last asked in Claude Code sessions from the past 3 days, then suggests today's work. Each request uses your Claude plan. You choose what to add.",
                "Claude Code trên máy sẽ đọc việc đang mở và yêu cầu cuối trong các phiên Claude Code 3 ngày qua, rồi gợi ý việc nên làm hôm nay. Mỗi lần dùng một lượt trong gói Claude của bạn. Bạn chọn việc nào thì việc đó mới được thêm."
            ),
            list.inset(8.0, 4.0),
            &body_text,
        );
    } else {
        offer_all = true;
        let max = n.saturating_sub(VISIBLE);
        if max > 0 {
            let w = ui.wheel_in(list);
            if w > 0.0 {
                st.ui.assist.scroll = st.ui.assist.scroll.saturating_sub(1);
            } else if w < 0.0 {
                st.ui.assist.scroll += 1;
            }
        }
        st.ui.assist.scroll = st.ui.assist.scroll.min(max);
        let first = st.ui.assist.scroll;
        for (i, s) in st.store.assist.items.iter().skip(first).take(VISIBLE).enumerate() {
            let r = Rect::new(list.x, list.y + i as f32 * ROW_H, list.w - 6.0, ROW_H);
            cmd = suggestion_row(ui, s, r, today).or(cmd);
        }
        if max > 0 {
            let thumb = list.h * VISIBLE as f32 / n as f32;
            let y = list.y + (list.h - thumb) * first as f32 / max as f32;
            ui.c.fill_rrect(Rect::new(list.right() - 3.0, y, 3.0, thumb), 1.5, accent.with_alpha(0.7));
        }
    }

    let small = TextStyle::new(12.0).color(palette::TEXT_DIM);
    let daily = st.settings.todo.ai_daily;
    if ui.switch(wid("assist.daily"), at(40.0, 302.0, 34.0, 20.0), daily, accent) {
        cmd = Some(AssistCmd::SetDaily(!daily));
    }
    ui.c.text(t!("Every morning", "Tự gợi ý mỗi sáng"), at(80.0, 300.0, 102.0, 24.0), &small);
    let notes = st.settings.todo.ai_notes;
    if ui.switch(wid("assist.notes"), at(184.0, 302.0, 34.0, 20.0), notes, accent) {
        cmd = Some(AssistCmd::SetNotes(!notes));
    }
    ui.c.text(t!("Read my notes", "Đọc cả ghi chú"), at(223.0, 300.0, 97.0, 24.0), &small);
    if offer_all {
        let label = tf!("Add all {n}", "Thêm cả {n}");
        if ui
            .pill(
                wid("assist.all"),
                at(326.0, 298.0, 94.0, 28.0),
                &label,
                None,
                PillStyle::Primary(accent),
            )
            .clicked
        {
            cmd = Some(AssistCmd::AcceptAll);
        }
    }
    st.cmds.extend(cmd.map(Command::Assist));
}
