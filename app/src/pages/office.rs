//! NamiBar's home view. Only display actions backed by the user's enabled pages.
//! It starts short; "Show more" adds system figures, volume, timer and the control center.
use super::{clipboard::ClipTab, PageKind};
use crate::commands::{Command, MediaCmd, PomodoroCmd};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::state::AppState;
use crate::ui::{wid, CursorKind, Ui};
use notchneik_core::datetime::{fmt_countdown, Date};
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::pomodoro::phase_name;
use notchneik_core::todo::{fmt_time, EntryState};
use notchneik_core::{t, tf};

const MINT: Color = Color::hex(0x64E4CC);
const LILAC: Color = Color::hex(0xC2A8FF);
const SKY: Color = Color::hex(0x82C6FF);
const AMBER: Color = Color::hex(0xFFBF82);

fn accent(ui: &Ui, color: Color) -> Color {
    if !ui.c.look().light {
        color
    } else if color == MINT {
        Color::hex(0x006D5A)
    } else if color == LILAC {
        Color::hex(0x6641A6)
    } else if color == AMBER {
        Color::hex(0x994A06)
    } else {
        Color::hex(0x125DA6)
    }
}

fn label(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold).color(palette::TEXT)
}

const INFO_Y: f32 = 173.0;
const NOW_H: f32 = 55.0;
const SOUND_H: f32 = 47.0;
const ROW_H: f32 = 39.0;

/// What the panel in the middle of Home shows: media or system figures, volume and timer.
/// The short Home keeps only what is going on, so that it can be stopped there.
fn info_parts(st: &AppState) -> (bool, bool) {
    if st.settings.home_full {
        return (true, true);
    }
    let d = &st.ui.dashboard;
    let media = st.media.is_some() && st.settings.pages.music;
    (media, d.timer_end.is_some() || d.timer_done || d.choosing_timer || d.quiet)
}

fn info_height(parts: (bool, bool)) -> f32 {
    match parts {
        (true, true) => NOW_H + SOUND_H - 1.0,
        (true, false) => NOW_H,
        (false, true) => SOUND_H,
        (false, false) => 0.0,
    }
}

fn shortcuts_y(st: &AppState) -> f32 {
    let h = info_height(info_parts(st));
    INFO_Y + if h > 0.0 { h + 8.0 } else { 0.0 }
}

pub(super) fn height(st: &AppState) -> f32 {
    shortcuts_y(st) + ROW_H + 15.0
}

pub(super) fn header(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let cy = body.y + 22.0;
    let x = body.x + 21.0;
    let grip = Rect::new(x - 6.0, cy - 16.0, 115.0, 32.0);
    let drag = ui.button(wid("office.drag"), grip);
    if drag.hovered {
        ui.c.fill_rrect(grip, 12.0, Color::white(0.09));
    }
    for dx in [0.0, 4.0] {
        for dy in [-4.0, 0.0, 4.0] {
            ui.c.fill_circle(Point::new(x + 97.0 + dx, cy + dy), 1.2, palette::TEXT_DIM);
        }
    }
    crate::settings_window::draw_brand_emblem(ui, Rect::new(x, cy - 11.0, 22.0, 22.0));
    ui.c.text("NamiBar", Rect::new(x + 28.0, cy - 11.0, 68.0, 22.0), &label(14.5));
    let widgets = st.ui.dashboard.widgets || st.ui.controls.open || st.ui.tools.open || st.ui.notices.open;
    let button = widgets || st.settings.home_full;
    let w = if button { 98.0 } else { 0.0 };
    // Without the button the round ones move to the edge.
    let r = Rect::new(body.right() - if button { 114.0 } else { 10.0 }, cy - 15.0, w, 30.0);
    let mut clicked = false;
    if button {
        let resp = ui.interact(wid("office.widgets"), r, CursorKind::Hand);
        clicked = resp.clicked;
        ui.c.fill_rrect(r, 15.0, Color::white(if resp.hovered { 0.17 } else { 0.07 }));
        let (icon, text) = if widgets {
            (Icon::ChevronLeft, t!("Home", "Trang chủ"))
        } else {
            (Icon::Grid, t!("Widgets", "Tiện ích"))
        };
        ui.c.icon(icon, Rect::new(r.x + 11.0, cy - 7.0, 14.0, 14.0), palette::TEXT);
        ui.c.text(text, Rect::new(r.x + 31.0, r.y, r.w - 33.0, r.h), &label(12.5));
    }
    if st.settings.pages.search {
        let find = Rect::new(r.x - 36.0, cy - 15.0, 30.0, 30.0);
        let hit = ui.interact(wid("office.search"), find, CursorKind::Hand);
        ui.c.fill_circle(find.center(), 15.0, Color::white(if hit.hovered { 0.17 } else { 0.07 }));
        ui.c.icon(Icon::Search, Rect::from_center(find.center(), 15.0, 15.0), palette::TEXT);
        if hit.clicked {
            st.cmd(Command::SetPage(PageKind::Search));
        }
    }
    if st.settings.notices.app_notifications && !st.ui.notices.open {
        let step = if st.settings.pages.search { 72.0 } else { 36.0 };
        super::notices::bell(ui, st, Rect::new(r.x - step, cy - 15.0, 30.0, 30.0));
    }
    if clicked {
        st.ui.controls.open = false;
        st.ui.tools.close();
        st.ui.notices.close();
        ui.blur();
        st.ui.dashboard.widgets = !widgets;
    }
}

fn surface(ui: &mut Ui, r: Rect, tint: Color, hovered: bool) {
    let a = if hovered { 0.23 } else { 0.13 };
    ui.c.fill_rrect_gradient(r, 15.0, tint.with_alpha(a), tint.with_alpha(a * 0.32), true);
    ui.c.stroke_rrect_gradient(r.inset(0.5, 0.5), 14.5, tint.with_alpha(a + 0.12), Color::white(0.09), 1.0);
}

fn tasks(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let hit = ui.interact(wid("office.today"), r, CursorKind::Hand);
    let entries = st.store.todo.today_view(Date::of(&st.local));
    let next = entries.iter().find(|e| e.state != EntryState::Done);
    let total = entries.len();
    let done = entries.iter().filter(|e| e.state == EntryState::Done).count();
    let overdue = next.is_some_and(|e| matches!(e.state, EntryState::Overdue(_)));
    let tint = accent(ui, if overdue { AMBER } else { MINT });
    surface(ui, r, tint, hit.hovered);
    let p = Point::new(r.x + 26.0, r.center().y);
    let progress = if total == 0 { 0.0 } else { done as f32 / total as f32 };
    ui.c.ring(p, 14.5, 2.5, progress, tint.with_alpha(0.23), tint);
    ui.c.icon(
        if total == 0 { Icon::Plus } else { Icon::ListChecks },
        Rect::from_center(p, 16.0, 16.0),
        tint,
    );
    let heading = if total == 0 {
        t!("Today", "Hôm nay").to_string()
    } else if overdue {
        tf!("Overdue · {done}/{total} done", "Quá hạn · xong {done}/{total}")
    } else {
        tf!("Today · {done}/{total} done", "Hôm nay · xong {done}/{total}")
    };
    let ideas = st.store.assist.items.len();
    let heading = if ideas > 0 && next.is_some() {
        format!("{heading} · AI +{ideas}")
    } else {
        heading
    };
    // Lịch hẹn sắp tới đứng trước việc nào không có giờ sớm hơn nó.
    let meeting = st
        .calendar
        .events
        .next(&st.local)
        .filter(|m| !overdue && next.and_then(|e| e.time).is_none_or(|t| m.start.is_some_and(|s| s <= t)));
    let detail = match (next, next.and_then(|e| e.time)) {
        _ if meeting.is_some() => meeting
            .map(|m| format!("{}  {}", fmt_time(m.start.unwrap_or_default()), m.title))
            .unwrap_or_default(),
        (Some(e), Some(time)) if !overdue => format!("{}  {}", fmt_time(time), e.title),
        (Some(e), _) => e.title.to_owned(),
        (None, _) if ideas > 0 => tf!("Claude suggests {ideas}", "Claude gợi ý {ideas} việc"),
        (None, _) if total == 0 => t!("Add a task", "Thêm việc cần làm").to_owned(),
        (None, _) => t!("All done for today", "Đã xong việc hôm nay").to_owned(),
    };
    let line = Rect::new(r.x + 51.0, r.y + 10.0, r.w - 72.0, 20.0);
    ui.c.text(&heading, line, &label(12.5).color(tint));
    ui.c.text(&detail, line.offset(0.0, 22.0), &label(14.5));
    ui.c.icon(
        Icon::ChevronRight,
        Rect::from_center(Point::new(r.right() - 14.0, p.y), 12.0, 12.0),
        palette::TEXT_DIM,
    );
    if hit.clicked {
        st.cmd(Command::SetPage(PageKind::Todo));
    }
}

fn focus(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let main = Rect::new(r.x, r.y, r.w - 52.0, r.h);
    let button = Rect::from_center(Point::new(r.right() - 29.0, r.center().y), 42.0, 42.0);
    let hit = ui.interact(wid("office.focus"), main, CursorKind::Hand);
    let toggle = ui.interact(wid("office.toggle"), button, CursorKind::Hand);
    let lilac = accent(ui, LILAC);
    surface(ui, r, lilac, hit.hovered);
    let title = phase_name(&st.settings.pomodoro, st.pomodoro.phase);
    ui.c.icon(Icon::Timer, Rect::new(r.x + 14.0, r.y + 13.0, 14.0, 14.0), lilac);
    ui.c.text(
        title,
        Rect::new(r.x + 32.0, r.y + 10.0, main.w - 32.0, 19.0),
        &label(12.5).color(lilac),
    );
    ui.c.text(
        &fmt_countdown(st.pomodoro.remaining(st.wall)),
        Rect::new(r.x + 14.0, r.y + 27.0, main.w - 15.0, 30.0),
        &label(23.0).tabular(),
    );
    ui.c.fill_circle(button.center(), 20.0, lilac.with_alpha(if toggle.hovered { 0.35 } else { 0.16 }));
    ui.c.ring(
        button.center(),
        20.0,
        1.7,
        st.pomodoro.progress(st.wall),
        lilac.with_alpha(0.21),
        lilac,
    );
    let icon = if st.pomodoro.is_running() { Icon::Pause } else { Icon::Play };
    ui.c.icon(icon, Rect::from_center(button.center(), 18.0, 18.0), palette::TEXT);
    if hit.clicked {
        st.cmd(Command::SetPage(PageKind::Pomodoro));
    } else if toggle.clicked {
        st.cmd(Command::Pomodoro(PomodoroCmd::Toggle));
    }
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let r = Rect::new(body.x + 16.0, body.y + 44.0, body.w - 32.0, 66.0);
    let enabled = &st.settings.pages;
    let (todo, pomo, clips, shelf) = (enabled.todo, enabled.pomodoro, enabled.clipboard, enabled.shelf);
    let mut row = r.offset(0.0, 74.0);
    row.h = 46.0;
    match (todo, pomo) {
        (true, true) => {
            tasks(ui, st, Rect::new(r.x, r.y, r.w - 174.0, r.h));
            focus(ui, st, Rect::new(r.right() - 166.0, r.y, 166.0, r.h));
        }
        (true, false) => tasks(ui, st, r),
        (false, true) => focus(ui, st, r),
        (false, false) => {
            row.y = r.y + 12.0;
            row.h = 78.0;
        }
    }
    let ai = match st.agents.counts() {
        (0, 0) => t!("AI", "AI").to_owned(),
        (0, n) => tf!("AI · {n} busy", "AI · {n} chạy"),
        (n, _) => tf!("AI · {n} waiting", "AI · {n} chờ"),
    };
    let tools = [
        (
            clips,
            "office.history",
            Icon::Clipboard,
            SKY,
            t!("Clipboard", "Nhớ tạm"),
            Some(ClipTab::History),
            Command::SetPage(PageKind::Clipboard),
        ),
        (
            clips,
            "office.notes",
            Icon::Sparkles,
            AMBER,
            &ai,
            Some(ClipTab::Agents),
            Command::SetPage(PageKind::Clipboard),
        ),
        (
            shelf,
            "office.shelf",
            Icon::Folder,
            MINT,
            t!("File shelf", "Kệ tệp"),
            None,
            Command::SetPage(PageKind::Shelf),
        ),
        (
            true,
            "office.capture",
            Icon::ScanText,
            LILAC,
            t!("Capture", "Chụp OCR"),
            None,
            Command::StartCapture,
        ),
    ];
    let n = tools.iter().filter(|t| t.0).count() as f32;
    let w = (row.w + 6.0) / n - 6.0;
    for (i, (_, id, icon, tint, title, tab, command)) in tools.into_iter().filter(|t| t.0).enumerate() {
        let tint = accent(ui, tint);
        let tile = Rect::new(row.x + i as f32 * (w + 6.0), row.y, w, row.h);
        let resp = ui.interact(wid(id), tile, CursorKind::Hand);
        let fill = if resp.pressed {
            tint.with_alpha(0.24)
        } else if resp.hovered {
            tint.with_alpha(0.15)
        } else {
            Color::white(0.055)
        };
        ui.c.fill_rrect(tile, 13.0, fill);
        ui.c.stroke_rrect(
            tile.inset(0.5, 0.5),
            12.5,
            if resp.hovered { tint.with_alpha(0.42) } else { Color::white(0.085) },
            1.0,
        );
        let style = label(13.0);
        let tw = ui.c.measure(title, &style, w - 30.0).0;
        let x = tile.center().x - (tw + 21.0) / 2.0;
        ui.c.icon(icon, Rect::new(x, tile.center().y - 7.5, 15.0, 15.0), tint);
        ui.c.text(title, Rect::new(x + 21.0, tile.y, tw + 2.0, tile.h), &style);
        if resp.clicked {
            if let Some(tab) = tab {
                st.ui.clipboard.tab = tab;
            }
            st.cmd(command);
        }
    }
    let parts = info_parts(st);
    let bottom = shortcuts_y(st);
    let info = Rect::new(body.x + 16.0, body.y + INFO_Y, body.w - 32.0, info_height(parts));
    if info.h > 0.0 {
        draw_info(ui, st, info, parts);
    }
    super::controls::shortcuts(ui, st, Rect::new(body.x + 16.0, body.y + bottom, body.w - 32.0, ROW_H));
}

// The secondary panel is part of the island, so crossing its edge never dismisses the bar.
fn draw_info(ui: &mut Ui, st: &mut AppState, r: Rect, (now, sound): (bool, bool)) {
    let sky = accent(ui, SKY);
    let surface_tint = st
        .media
        .as_ref()
        .and_then(|m| m.art_color)
        .filter(|_| st.settings.cover_tint && st.settings.pages.music)
        .unwrap_or(sky);
    ui.c.fill_rrect_gradient(r, 18.0, surface_tint.with_alpha(0.15), Color::white(0.045), true);
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 17.5, Color::white(0.12), 1.0);
    if now {
        draw_now(ui, st, r);
    }
    if now && sound {
        ui.c.line(
            Point::new(r.x + 12.0, r.y + 54.0),
            Point::new(r.right() - 12.0, r.y + 54.0),
            Color::white(0.12),
            1.0,
        );
    }
    if sound {
        draw_sound(ui, st, r, r.bottom() - 40.0);
    }
}

/// What is playing, or how busy the PC is.
fn draw_now(ui: &mut Ui, st: &mut AppState, r: Rect) {
    use crate::ui::PillStyle;
    let (mint, sky) = (accent(ui, MINT), accent(ui, SKY));
    let x = r.x + 12.0;
    let art = Rect::new(x, r.y + 9.0, 38.0, 38.0);
    let title = Rect::new(art.right() + 10.0, r.y + 8.0, r.w - 188.0, 21.0);
    let caption = title.offset(0.0, 19.0);
    let small = TextStyle::new(12.0).color(palette::TEXT_DIM);
    let info = Rect::new(x, r.y + 6.0, r.w - 142.0, 43.0);
    if let Some(media) = st.media.as_ref().filter(|_| st.settings.pages.music) {
        if let Some(img) = &media.art {
            ui.c.image(img, art, 10.0);
        } else {
            ui.c.fill_rrect(art, 10.0, sky.with_alpha(0.12));
            ui.c.icon(Icon::Music, art.inset(8.0, 8.0), sky);
        }
        ui.c.text(&media.title, title, &label(14.0));
        let subtitle = if media.artist.is_empty() {
            media.app_name.clone()
        } else {
            format!("{} · {}", media.app_name, media.artist)
        };
        ui.c.text(&subtitle, caption, &small);
        let controls = [
            ("info.prev", Icon::Prev, media.can_prev, MediaCmd::Prev),
            (
                "info.play",
                if media.is_playing() { Icon::Pause } else { Icon::Play },
                media.can_play_pause,
                MediaCmd::PlayPause,
            ),
            ("info.next", Icon::Next, media.can_next, MediaCmd::Next),
        ];
        for (i, (key, icon, can, cmd)) in controls.into_iter().enumerate() {
            let b = Rect::new(r.right() - 126.0 + i as f32 * 39.0, r.y + 9.0, 36.0, 38.0);
            if i == 1 {
                ui.c.fill_circle(b.center(), 18.0, sky.with_alpha(0.18));
            }
            if can {
                if ui.icon_button(wid(key), b, icon, palette::TEXT, 19.0).clicked {
                    st.cmds.push(Command::Media(cmd));
                }
            } else {
                ui.c.icon(icon, Rect::from_center(b.center(), 18.0, 18.0), Color::white(0.24));
            }
        }
        if ui.button(wid("info.music"), info).clicked {
            st.cmd(Command::SetPage(PageKind::Music));
        }
    } else {
        ui.c.fill_rrect(art, 11.0, mint.with_alpha(0.13));
        ui.c.icon(Icon::Activity, art.inset(8.0, 8.0), mint);
        let t = &st.telemetry;
        let available = st.settings.telemetry_enabled && t.ram_total_gb > 0.0;
        let primary = if available {
            format!("CPU {:.0}%    RAM {:.0}%", t.cpu_pct, t.ram_pct)
        } else {
            t!("Your workspace", "Không gian làm việc").to_owned()
        };
        let secondary = if available {
            format!(
                "↓ {}    ↑ {}",
                notchneik_core::telemetry::fmt_speed(t.net_down_kbps),
                notchneik_core::telemetry::fmt_speed(t.net_up_kbps)
            )
        } else if st.settings.telemetry_enabled {
            t!("Reading system data…", "Đang đọc thông số máy…").to_owned()
        } else {
            t!("System stats are off", "Đã tắt thông số hệ thống").to_owned()
        };
        ui.c.text(&primary, title, &label(14.0).tabular());
        ui.c.text(&secondary, caption, &small.tabular());
        if ui.button(wid("info.system"), info).clicked {
            st.ui.dashboard.widgets = true;
            st.ui.dashboard.right = 1;
        }
        let b = Rect::new(r.right() - 125.0, r.y + 11.0, 113.0, 34.0);
        if st.settings.pages.music
            && ui
                .pill(wid("info.music"), b, t!("Music", "Mở nhạc"), Some(Icon::Music), PillStyle::Neutral)
                .clicked
        {
            st.cmd(Command::SetPage(PageKind::Music));
        }
    }
}

/// Volume, timer and quiet mode.
fn draw_sound(ui: &mut Ui, st: &mut AppState, r: Rect, y: f32) {
    use crate::ui::PillStyle;
    let mint = accent(ui, MINT);
    let x = r.x + 12.0;
    let small = TextStyle::new(12.0).color(palette::TEXT_DIM);
    if st.ui.dashboard.choosing_timer {
        ui.c.text(t!("Timer", "Hẹn giờ"), Rect::new(x + 4.0, y, 69.0, 32.0), &label(13.0));
        for (i, m) in [5u32, 15, 30, 60].into_iter().enumerate() {
            let slot = Rect::new(x + 69.0 + i as f32 * 74.0, y, 68.0, 32.0);
            if ui
                .pill(
                    crate::ui::wid_n("timer.m", m as u64),
                    slot,
                    &tf!("{m} min", "{m} phút"),
                    None,
                    PillStyle::Neutral,
                )
                .clicked
            {
                st.cmd(Command::QuickTimer(Some(m)));
            }
        }
        if ui
            .icon_button(
                wid("timer.back"),
                Rect::new(r.right() - 44.0, y, 32.0, 32.0),
                Icon::Close,
                palette::TEXT,
                15.0,
            )
            .clicked
        {
            st.ui.dashboard.choosing_timer = false;
        }
        return;
    }
    let v = st.volume;
    if v.known {
        let icon = if v.muted { Icon::VolumeMute } else { Icon::Volume };
        if ui
            .icon_button(wid("info.mute"), Rect::new(x - 4.0, y, 32.0, 32.0), icon, palette::TEXT, 18.0)
            .clicked
        {
            st.cmd(Command::SetMute(!v.muted));
        }
        let track = Rect::new(x + 32.0, y + 13.0, 87.0, 6.0);
        let scrub = ui.scrub_bar(
            wid("info.volume"),
            track,
            v.level,
            if v.muted { palette::TEXT_DIM } else { mint },
            true,
            32.0,
        );
        let level = scrub.held.or(scrub.released).unwrap_or(v.level).clamp(0.0, 1.0);
        ui.c.fill_circle(Point::new(track.x + level * track.w, track.center().y), 5.0, palette::TEXT);
        if (level - v.level).abs() >= 0.001 {
            st.cmd(Command::SetVolume(level));
        }
        ui.c.text(
            &format!("{:.0}%", level * 100.0),
            Rect::new(x + 125.0, y, 42.0, 32.0),
            &label(12.0).tabular().center(),
        );
    } else {
        ui.c.text(
            t!("Audio unavailable", "Chưa có âm thanh"),
            Rect::new(x + 2.0, y, 163.0, 32.0),
            &small,
        );
    }
    let d = &mut st.ui.dashboard;
    let timer = Rect::new(r.right() - 239.0, y, 104.0, 32.0);
    let (text, icon) = if let Some(end) = d.timer_end {
        ui.request_live_fps(2.0);
        (fmt_countdown((end - st.wall).max(0.0)), Icon::Close)
    } else if d.timer_done {
        (t!("Time’s up", "Hết giờ").to_owned(), Icon::Check)
    } else {
        (t!("Timer", "Hẹn giờ").to_owned(), Icon::Timer)
    };
    let running = d.timer_end.is_some() || d.timer_done;
    let style = if running { PillStyle::Primary(mint) } else { PillStyle::Neutral };
    if ui.pill(wid("info.timer"), timer, &text, Some(icon), style).clicked {
        if running {
            st.cmds.push(Command::QuickTimer(None));
        } else {
            d.choosing_timer = true;
        }
    }
    let quiet = Rect::new(timer.right() + 7.0, y, 116.0, 32.0);
    let (text, icon, style) = if d.quiet {
        (t!("Quiet on", "Đang yên tĩnh"), Icon::Check, PillStyle::Primary(mint))
    } else {
        (t!("Quiet", "Yên tĩnh"), Icon::Bell, PillStyle::Neutral)
    };
    if ui.pill(wid("info.quiet"), quiet, text, Some(icon), style).clicked {
        d.quiet = !d.quiet;
    }
}
