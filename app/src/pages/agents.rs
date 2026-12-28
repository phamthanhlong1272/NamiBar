//! AI panel: plan limits, open Claude Code and Codex sessions, and what they left running.
use super::clipboard::ClipTab;
use crate::commands::{AgentCmd, Command};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::sessions::watch::{JobRow, Snapshot};
use crate::state::AppState;
use crate::ui::{wid, wid_n, PillStyle, Ui};
use notchneik_core::agents::{Agent, AgentApp, AgentState, Ask, Limit, ProcId, Window};
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::settings::AiTarget;
use notchneik_core::{t, tf};

const ROW_H: f32 = 36.0;
const VISIBLE: usize = 4;
/// The second click of Stop counts for this long.
const CONFIRM_S: f64 = 4.0;
/// While on screen, the panel asks for fresh readings this often.
const PING_S: f64 = 1.5;
const NOTE_S: f64 = 5.0;

/// The last answer about one plan.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum LimitReading {
    #[default]
    Unknown,
    /// With the Unix time it was read.
    Read(Vec<Limit>, f64),
    /// The tool is not installed.
    Missing,
    /// The desktop app is there, but its Code tab was never opened.
    AppOnly,
    SignedOut,
    /// Codex runs on an API key or another service: there is no plan to show.
    OwnService,
    Failed,
}

/// Everything known about the agents on this PC.
#[derive(Debug, Default)]
pub struct AgentsState {
    pub now: Snapshot,
    pub claude: LimitReading,
    pub codex: LimitReading,
}

impl AgentsState {
    pub fn limits(&mut self, app: AgentApp) -> &mut LimitReading {
        match app {
            AgentApp::Claude => &mut self.claude,
            AgentApp::Codex => &mut self.codex,
        }
    }
    /// How many sessions wait for the user, and how many are working.
    pub fn counts(&self) -> (usize, usize) {
        let n = |f: fn(&Agent) -> bool| self.now.agents.iter().filter(|a| f(a)).count();
        (n(|a| matches!(a.state, AgentState::Waiting(_))), n(|a| a.state == AgentState::Busy))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    NoWindow,
    NotStopped,
    Stopped,
}

#[derive(Debug, Default)]
pub struct AgentsUi {
    pub question: Question,
    pub scroll: usize,
    confirm: Option<(ProcId, f64)>,
    pinged: f64,
    pub note: Option<(Note, f64)>,
}

impl AgentsUi {
    pub fn tell(&mut self, note: Note, now: f64) {
        self.note = Some((note, now + NOTE_S));
    }
}

fn accent(ui: &Ui) -> Color {
    super::assist::tint(ui)
}

fn green(ui: &Ui) -> Color {
    if ui.c.look().light {
        Color::hex(0x006D5A)
    } else {
        Color::hex(0x64E4CC)
    }
}

pub fn span(secs: i64) -> String {
    let m = (secs / 60).max(0);
    match m {
        0 => t!("under a minute", "dưới 1 phút").into(),
        1..=59 => tf!("{m} min", "{m} phút"),
        60..=1439 => {
            let (h, m) = (m / 60, m % 60);
            tf!("{h} h {m} min", "{h} giờ {m} phút")
        }
        _ => {
            let (d, h) = (m / 1440, m % 1440 / 60);
            tf!("{d} d {h} h", "{d} ngày {h} giờ")
        }
    }
}

/// Time to the reset, short enough for a limit card.
fn short_span(secs: i64) -> String {
    let m = secs / 60;
    if m >= 1440 {
        let d = m / 1440;
        tf!("{d} d left", "còn {d} ngày")
    } else if m >= 60 {
        let (h, m) = (m / 60, m % 60);
        tf!("{h}h{m:02} left", "còn {h}h{m:02}")
    } else {
        tf!("{m} min left", "còn {m} phút")
    }
}

pub fn window_name(w: Window) -> String {
    match w {
        Window::FiveHours => t!("5 hours", "5 giờ").into(),
        Window::Week => t!("7 days", "7 ngày").into(),
        Window::Minutes(0) => t!("Limit", "Hạn mức").into(),
        Window::Minutes(m) => span(i64::from(m) * 60),
    }
}

pub fn ask_name(ask: Ask) -> &'static str {
    match ask {
        Ask::Permission => t!("Needs your approval", "Chờ bạn cho phép"),
        Ask::Input => t!("Has a question for you", "Chờ bạn trả lời"),
        Ask::Other => t!("Needs you", "Đang chờ bạn"),
    }
}

fn state_text(a: &Agent, wall: f64) -> String {
    let name = match a.state {
        AgentState::Waiting(ask) => ask_name(ask),
        AgentState::Busy => t!("Working", "Đang làm"),
        AgentState::Idle => t!("Done, waiting for the next request", "Đã xong, chờ yêu cầu mới"),
        AgentState::Open => t!("Open", "Đang mở"),
    };
    let secs = wall as i64 - a.since / 1000;
    if a.since > 0 && secs >= 60 && a.state != AgentState::Open {
        format!("{name} · {}", span(secs))
    } else {
        name.into()
    }
}

fn limit_card(ui: &mut Ui, app: AgentApp, reading: &LimitReading, wall: f64, r: Rect) {
    ui.c.fill_rrect(r, 11.0, Color::white(0.055));
    let title = TextStyle::new(12.0).weight(Weight::Semibold);
    ui.c.text(app.name(), Rect::new(r.x + 11.0, r.y + 5.0, r.w - 22.0, 16.0), &title);
    let dim = TextStyle::new(11.0).color(palette::TEXT_DIM);
    let msg = match reading {
        LimitReading::Read(limits, _) if !limits.is_empty() => {
            for (i, l) in limits.iter().take(2).enumerate() {
                limit_line(ui, l, wall, Rect::new(r.x + 11.0, r.y + 23.0 + i as f32 * 17.0, r.w - 22.0, 15.0));
            }
            return;
        }
        LimitReading::Unknown => t!("Reading limits…", "Đang đọc hạn mức…"),
        LimitReading::Missing => t!("Not installed on this PC", "Máy này chưa cài"),
        LimitReading::AppOnly => t!("Open the Code tab in the Claude app once", "Mở thẻ Code trong app Claude một lần"),
        LimitReading::SignedOut => t!("Sign in to see the limits", "Đăng nhập để xem hạn mức"),
        LimitReading::OwnService => t!(
            "Runs on your own API: no limits noted yet",
            "Dùng qua API riêng, chưa có số hạn mức"
        ),
        _ => t!(
            "No limits yet. Try reading them again later.",
            "Chưa đọc được hạn mức. Lát nữa thử đọc lại."
        ),
    };
    ui.c.text(msg, Rect::new(r.x + 11.0, r.y + 23.0, r.w - 22.0, 32.0), &dim.wrap().top());
}

/// What one tool still needs, and the button that does it.
fn setup_step(app: AgentApp, reading: &LimitReading) -> (Color, &'static str, Option<(&'static str, AgentCmd)>) {
    let open = |target| Some((t!("Open", "Mở"), AgentCmd::Open(target)));
    let grey = Color::white(0.32);
    match (app, reading) {
        (_, LimitReading::Unknown) => (grey, t!("Checking this PC…", "Đang kiểm tra trên máy…"), None),
        (_, LimitReading::Read(..)) => (
            palette::GREEN,
            t!("Ready. Open sessions show up here", "Đã sẵn sàng. Phiên đang mở sẽ hiện ở đây"),
            None,
        ),
        (_, LimitReading::OwnService) => (
            palette::GREEN,
            t!(
                "On your own API. Sessions show up here",
                "Dùng API riêng. Phiên đang mở sẽ hiện ở đây"
            ),
            None,
        ),
        (_, LimitReading::Failed) => (
            palette::ORANGE,
            t!("Installed, but it did not answer", "Đã cài nhưng chưa trả lời"),
            Some((t!("Try again", "Thử lại"), AgentCmd::Limits)),
        ),
        (AgentApp::Claude, LimitReading::Missing) => (
            grey,
            t!("Install the Claude app and sign in", "Cài app Claude rồi đăng nhập"),
            Some((t!("Get it", "Tải về"), AgentCmd::GetClaude)),
        ),
        (AgentApp::Claude, LimitReading::AppOnly) => (
            palette::ORANGE,
            t!(
                "Open the Claude app, click the Code tab once",
                "Mở app Claude, bấm thẻ Code một lần"
            ),
            open(AiTarget::Claude),
        ),
        (AgentApp::Claude, LimitReading::SignedOut) => (
            palette::ORANGE,
            t!("Sign in once, in the browser", "Cần đăng nhập một lần trên trình duyệt"),
            Some((t!("Sign in", "Đăng nhập"), AgentCmd::SignIn)),
        ),
        (AgentApp::Codex, LimitReading::SignedOut) => (
            palette::ORANGE,
            t!(
                "In the Codex app: sign out, then sign in again",
                "Trong app Codex: đăng xuất rồi đăng nhập lại"
            ),
            open(AiTarget::Codex),
        ),
        (AgentApp::Codex, _) => (
            grey,
            t!("Install the Codex app and sign in", "Cài app Codex rồi đăng nhập"),
            open(AiTarget::Codex),
        ),
    }
}

/// Shown while no session is open: every tool with its state and the next step.
fn setup(ui: &mut Ui, claude: &LimitReading, codex: &LimitReading, area: Rect) -> Option<AgentCmd> {
    let mut cmd = None;
    let gemini = (
        Color::white(0.32),
        t!("Its sessions and limits can't be read yet", "Chưa đọc được phiên và hạn mức"),
        Some((t!("Open", "Mở"), AgentCmd::Open(AiTarget::Gemini))),
    );
    let rows = [
        (AgentApp::Claude.name(), setup_step(AgentApp::Claude, claude)),
        (AgentApp::Codex.name(), setup_step(AgentApp::Codex, codex)),
        ("Gemini", gemini),
    ];
    for (i, (name, (dot, text, button))) in rows.into_iter().enumerate() {
        let r = Rect::new(area.x, area.y + i as f32 * ROW_H, area.w - 6.0, ROW_H);
        row_base(ui, r, false, dot, name, text, 104.0);
        if let Some((label, action)) = button {
            let style = if matches!(action, AgentCmd::SignIn) {
                PillStyle::Primary(accent(ui))
            } else {
                PillStyle::Neutral
            };
            let b = Rect::new(r.right() - 98.0, r.y + 4.0, 92.0, 28.0);
            if ui.pill(wid_n("agents.setup", i as u64), b, label, None, style).clicked {
                cmd = Some(action);
            }
        }
    }
    ui.c.text(
        t!(
            "Chats on the claude.ai, ChatGPT and Gemini websites can't be read.",
            "Không đọc được trò chuyện trên web claude.ai, ChatGPT, Gemini."
        ),
        Rect::new(area.x, area.y + 3.0 * ROW_H, area.w, area.h - 3.0 * ROW_H),
        &TextStyle::new(11.5).color(palette::TEXT_DIM).center(),
    );
    cmd
}

fn limit_line(ui: &mut Ui, l: &Limit, wall: f64, r: Rect) {
    let dim = TextStyle::new(11.0).color(palette::TEXT_DIM);
    let left = l.resets_at - wall as i64;
    // Past its reset, the old share says nothing any more.
    let used = if l.resets_at > 0 && left <= 0 { 0.0 } else { l.used };
    let color = if used >= 95.0 {
        palette::RED
    } else if used >= 80.0 {
        palette::ORANGE
    } else {
        green(ui)
    };
    ui.c.text(&window_name(l.window), Rect::new(r.x, r.y, 42.0, r.h), &dim);
    let bar = Rect::new(r.x + 43.0, r.center().y - 2.5, 44.0, 5.0);
    ui.c.fill_rrect(bar, 2.5, Color::white(0.14));
    if used > 0.0 {
        let w = (bar.w * used / 100.0).max(5.0);
        ui.c.fill_rrect(Rect::new(bar.x, bar.y, w, bar.h), 2.5, color);
    }
    ui.c.text(
        &notchneik_core::i18n::percent(used.round() as u8),
        Rect::new(r.x + 90.0, r.y, 34.0, r.h),
        &TextStyle::new(11.0).weight(Weight::Semibold).right().tabular(),
    );
    if left > 0 {
        let left = short_span(left);
        ui.c.text(&left, Rect::new(r.x + 126.0, r.y, r.w - 126.0, r.h), &dim.right());
    }
}

fn row_base(ui: &mut Ui, r: Rect, hovered: bool, dot: Color, title: &str, sub: &str, right: f32) {
    if hovered {
        ui.c.fill_rrect(r, 9.0, Color::white(0.07));
    }
    ui.c.fill_circle(Point::new(r.x + 13.0, r.center().y), 4.0, dot);
    let w = r.w - 28.0 - right;
    ui.c.text(
        title,
        Rect::new(r.x + 28.0, r.y + 2.0, w, 18.0),
        &TextStyle::new(12.5).weight(Weight::Semibold),
    );
    ui.c.text(
        sub,
        Rect::new(r.x + 28.0, r.y + 18.0, w, 15.0),
        &TextStyle::new(11.0).color(palette::TEXT_DIM),
    );
}

fn agent_row(ui: &mut Ui, a: &Agent, i: usize, wall: f64, r: Rect) -> Option<AgentCmd> {
    let hit = ui.button(wid_n("agents.show", i as u64), r);
    let dot = match a.state {
        AgentState::Waiting(_) => palette::ORANGE,
        AgentState::Busy => green(ui),
        _ => Color::white(0.32),
    };
    let sub = if a.title == a.project {
        format!("{} · {}", a.app.name(), state_text(a, wall))
    } else {
        format!("{} · {} · {}", a.app.name(), a.project, state_text(a, wall))
    };
    row_base(ui, r, hit.hovered, dot, &a.title, &sub, 28.0);
    let icon = Rect::from_center(Point::new(r.right() - 16.0, r.center().y), 14.0, 14.0);
    ui.c.icon(
        Icon::ArrowUpRight,
        icon,
        if hit.hovered { palette::TEXT } else { palette::TEXT_DIM },
    );
    hit.clicked.then(|| AgentCmd::Show(a.app, a.id.clone()))
}

fn job_row(ui: &mut Ui, j: &JobRow, sure: bool, r: Rect) -> bool {
    let hovered = ui.hovered(r);
    let ports = j.ports.iter().take(3).map(|p| format!(":{p}")).collect::<Vec<_>>().join(" ");
    let title = if ports.is_empty() {
        j.label.clone()
    } else {
        format!("{ports} · {}", j.label)
    };
    let state = if j.left_running {
        t!("Still running after its session ended", "Phiên đã đóng nhưng vẫn còn chạy")
    } else {
        t!("Started by the AI", "Do AI mở")
    };
    let sub = format!("{} · {state}", j.project);
    let dot = if j.left_running { palette::ORANGE } else { Color::white(0.32) };
    row_base(ui, r, hovered, dot, &title, &sub, 104.0);
    let (label, style) = if sure {
        (t!("Really stop?", "Dừng thật?"), PillStyle::Primary(palette::RED))
    } else {
        (t!("Stop", "Dừng"), PillStyle::Neutral)
    };
    let b = Rect::new(r.right() - 98.0, r.y + 4.0, 92.0, 28.0);
    ui.pill(wid_n("agents.stop", u64::from(j.root.0)), b, label, None, style).clicked
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(body.x + x, body.y + y, w, h);
    if st.ui.agents.question.open {
        draw_question(ui, st, body);
        return;
    }
    let (now, wall) = (st.now, st.wall);
    let tint = accent(ui);
    let mut cmd = None;
    if now - st.ui.agents.pinged >= PING_S || st.ui.agents.pinged > now {
        st.ui.agents.pinged = now;
        st.cmds.push(Command::Agents(AgentCmd::Watching));
    }

    // The notes that go to a session live next door.
    let here = at(20.0, 38.0, 78.0, 30.0);
    if ui
        .pill(wid("agents.ask"), here, t!("Ask AI", "Hỏi AI"), None, PillStyle::Primary(tint))
        .clicked
    {
        st.ui.agents.question.open = true;
        ui.blur();
        return;
    }
    let notes = ui.pill(
        wid("agents.notes"),
        at(102.0, 38.0, 74.0, 30.0),
        t!("AI notes", "Ghi chú"),
        None,
        PillStyle::Neutral,
    );
    if notes.clicked {
        st.ui.clipboard.tab = ClipTab::Sessions;
        ui.blur();
        return;
    }
    for (key, target, label, x, w) in [
        ("agents.claude", AiTarget::Claude, "Claude", 184.0, 62.0),
        ("agents.duet", AiTarget::Duet, "Duet", 250.0, 50.0),
        ("agents.chatgpt", AiTarget::ChatGpt, "ChatGPT", 304.0, 74.0),
        ("agents.codex", AiTarget::Codex, "Codex", 382.0, 58.0),
    ] {
        if ui.pill(wid(key), at(x, 38.0, w, 30.0), label, None, PillStyle::Neutral).clicked {
            cmd = Some(AgentCmd::Open(target));
        }
    }

    if st.settings.ai.watch {
        limit_card(ui, AgentApp::Claude, &st.agents.claude, wall, at(20.0, 75.0, 207.0, 60.0));
        limit_card(ui, AgentApp::Codex, &st.agents.codex, wall, at(233.0, 75.0, 207.0, 60.0));
        cmd = list(ui, st, at(20.0, 140.0, 420.0, ROW_H * VISIBLE as f32)).or(cmd);
    } else {
        ui.c.text(
            t!(
                "NamiBar can show Claude Code and Codex sessions, their limits and what they left running. It only reads status on this PC.",
                "NamiBar có thể hiện các phiên Claude Code và Codex, hạn mức còn lại và những gì chúng để chạy. Chỉ đọc trạng thái ngay trên máy."
            ),
            at(50.0, 110.0, 360.0, 60.0),
            &TextStyle::new(13.0).center().wrap(),
        );
        let on = ui.pill(
            wid("agents.on"),
            at(170.0, 184.0, 120.0, 32.0),
            t!("Turn on", "Bật theo dõi"),
            None,
            PillStyle::Primary(tint),
        );
        if on.clicked {
            cmd = Some(AgentCmd::SetWatch(true));
        }
    }

    let small = TextStyle::new(12.0).color(palette::TEXT_DIM);
    let ai = &st.settings.ai;
    if ai.watch {
        if ui.switch(wid("agents.alerts"), at(20.0, 291.0, 34.0, 20.0), ai.alerts, tint) {
            cmd = Some(AgentCmd::SetAlerts(!ai.alerts));
        }
        ui.c.text(
            t!("Tell me when one needs me", "Báo khi cần tôi"),
            at(60.0, 289.0, 104.0, 24.0),
            &small,
        );
        if ui.switch(wid("agents.sound"), at(170.0, 291.0, 34.0, 20.0), ai.sound, tint) {
            cmd = Some(AgentCmd::SetSound(!ai.sound));
        }
        ui.c.text(t!("Sound", "Âm thanh"), at(210.0, 289.0, 66.0, 24.0), &small);
        let reload = ui.pill(
            wid("agents.reload"),
            at(306.0, 287.0, 134.0, 28.0),
            t!("Read limits", "Đọc lại hạn mức"),
            None,
            PillStyle::Neutral,
        );
        if reload.clicked {
            cmd = Some(AgentCmd::Limits);
        }
    }
    st.cmds.extend(cmd.map(Command::Agents));
}

use crate::services::sessions::{Failure, Provider};

#[derive(Default, Debug)]
pub struct Question {
    open: bool,
    provider: Provider,
    draft: String,
    waiting: bool,
    result: Option<Result<String, Failure>>,
    scroll: f32,
}

impl Question {
    pub fn finish(&mut self, result: Result<String, Failure>) {
        self.waiting = false;
        self.result = Some(result);
        self.scroll = 0.;
    }
}

fn draw_question(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let q = &mut st.ui.agents.question;
    let a = accent(ui);
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(body.x + x, body.y + y, w, h);
    if ui
        .pill(
            wid("ask.back"),
            at(20., 38., 107., 30.),
            t!("Sessions", "Phiên AI"),
            Some(Icon::ChevronLeft),
            PillStyle::Neutral,
        )
        .clicked
    {
        q.open = false;
        ui.blur();
        return;
    }
    for (id, provider, label, x) in [
        ("ask.claude", Provider::Claude, "Claude", 143.),
        ("ask.codex", Provider::Codex, "Codex", 238.),
    ] {
        let style = if q.provider == provider {
            PillStyle::Primary(a)
        } else {
            PillStyle::Neutral
        };
        if ui.pill(wid(id), at(x, 38., 90., 30.), label, None, style).clicked && !q.waiting && q.provider != provider {
            q.provider = provider;
            q.result = None;
            q.scroll = 0.;
        }
    }
    if !q.waiting
        && ui
            .pill(
                wid("ask.clear"),
                at(350., 38., 90., 30.),
                t!("Clear", "Xóa"),
                None,
                PillStyle::Neutral,
            )
            .clicked
    {
        ui.blur();
        q.draft.clear();
        q.result = None;
        q.scroll = 0.;
    }
    let msg = match &q.result {
        _ if q.waiting => t!("Waiting for a reply…", "Đang đợi trả lời…"),
        None => t!(
            "One question at a time. Send uses the selected CLI account and its quota. No files are attached.",
            "Mỗi lần hỏi là một cuộc trò chuyện mới. Bấm Gửi để dùng hạn mức tài khoản đã chọn. Không đính kèm tệp."
        ),
        Some(Ok(text)) => text.as_str(),
        Some(Err(Failure::Missing | Failure::AppOnly)) => {
            t!("The selected CLI is not installed.", "Chưa tìm thấy CLI của dịch vụ đã chọn.")
        }
        Some(Err(Failure::Timeout)) => t!("No response after 90 seconds.", "Chưa nhận được câu trả lời sau 90 giây."),
        Some(Err(_)) => t!(
            "Check the CLI version, sign-in and quota.",
            "Chưa nhận được trả lời. Kiểm tra phiên bản CLI, đăng nhập và hạn mức."
        ),
    };
    let area = at(20., 78., 420., 146.);
    ui.c.fill_rrect(area, 12., a.with_alpha(0.08));
    let view = area.inset(10., 8.);
    let style = TextStyle::new(13.).wrap();
    let h = ui.c.measure(msg, &style, view.w).1.max(view.h);
    q.scroll = (q.scroll - ui.wheel_in(area) * 38.).clamp(0., h - view.h);
    ui.c.clip(view);
    ui.c.text(msg, Rect::new(view.x, view.y - q.scroll, view.w, h), &style);
    ui.c.unclip();
    if let Some(Ok(text)) = &q.result {
        if ui
            .pill(
                wid("ask.copy"),
                at(20., 230., 142., 27.),
                t!("Copy answer", "Chép trả lời"),
                None,
                PillStyle::Neutral,
            )
            .clicked
        {
            st.cmds.push(Command::CopyText(text.clone()));
        }
    }
    ui.c.text(
        t!("Only Send submits · 1,000 characters", "Chỉ gửi khi bấm Gửi · 1.000 ký tự"),
        at(167., 230., 272., 27.),
        &TextStyle::new(11.5).right().color(palette::TEXT_DIM),
    );
    ui.text_field(
        wid("ask.input"),
        at(20., 266., 334., 36.),
        &mut q.draft,
        t!("Type your question…", "Nhập câu hỏi…"),
        1000,
    );
    let ready = !q.waiting && !q.draft.trim().is_empty();
    if ui
        .pill(
            wid("ask.send"),
            at(360., 266., 80., 36.),
            t!("Send", "Gửi"),
            None,
            if ready { PillStyle::Primary(a) } else { PillStyle::Neutral },
        )
        .clicked
        && ready
    {
        q.waiting = true;
        q.result = None;
        ui.blur();
        st.cmds.push(Command::Agents(AgentCmd::Ask(q.provider, q.draft.trim().to_owned())));
    }
}

fn list(ui: &mut Ui, st: &mut AppState, area: Rect) -> Option<AgentCmd> {
    let (now, wall) = (st.now, st.wall);
    let s = &mut st.ui.agents;
    let mut cmd = None;
    let mut area = area;
    s.note = s.note.filter(|(_, until)| *until > now);
    if let Some((note, _)) = s.note {
        let msg = match note {
            Note::NoWindow => t!("Its window was not found.", "Không tìm thấy cửa sổ của phiên này."),
            Note::NotStopped => t!(
                "It could not be stopped. Close it in the terminal.",
                "Chưa dừng được. Hãy đóng nó trong cửa sổ dòng lệnh."
            ),
            Note::Stopped => t!("Stopped.", "Đã dừng."),
        };
        ui.c.text(
            msg,
            Rect::new(area.x, area.bottom() - ROW_H, area.w, ROW_H),
            &TextStyle::new(12.5).center(),
        );
        area.h -= ROW_H;
    }
    let visible = (area.h / ROW_H).round() as usize;
    let all = &st.agents.now;
    let n = all.agents.len() + all.jobs.len();
    if n == 0 {
        return setup(ui, &st.agents.claude, &st.agents.codex, area);
    }
    let max = n.saturating_sub(visible);
    let wheel = if max > 0 { ui.wheel_in(area) } else { 0.0 };
    if wheel > 0.0 {
        s.scroll = s.scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        s.scroll += 1;
    }
    s.scroll = s.scroll.min(max);
    s.confirm = s.confirm.filter(|(_, until)| *until > now);
    for i in 0..visible.min(n) {
        let r = Rect::new(area.x, area.y + i as f32 * ROW_H, area.w - 6.0, ROW_H);
        let k = i + s.scroll;
        if let Some(a) = all.agents.get(k) {
            cmd = agent_row(ui, a, k, wall, r).or(cmd);
        } else if let Some(j) = all.jobs.get(k - all.agents.len()) {
            let sure = s.confirm.is_some_and(|(root, _)| root == j.root);
            if job_row(ui, j, sure, r) {
                if sure {
                    s.confirm = None;
                    cmd = Some(AgentCmd::Stop(j.root));
                } else {
                    s.confirm = Some((j.root, now + CONFIRM_S));
                }
            }
        }
    }
    if max > 0 {
        let thumb = area.h * visible as f32 / n as f32;
        let y = area.y + (area.h - thumb) * s.scroll as f32 / max as f32;
        ui.c.fill_rrect(Rect::new(area.right() - 3.0, y, 3.0, thumb), 1.5, accent(ui).with_alpha(0.7));
    }
    cmd
}
