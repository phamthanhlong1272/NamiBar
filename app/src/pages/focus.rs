//! Choosing the apps that are minimised while a Pomodoro focus phase runs.

use super::tools::{bold, card, dim, mint, sky, wrapped};
use crate::commands::{Command, PomodoroCmd, ToolCmd};
use crate::icons::Icon;
use crate::state::AppState;
use crate::ui::{wid, wid_n, PillStyle, Ui};
use notchneik_core::geom::{palette, Rect};
use notchneik_core::pomodoro::Phase;
use notchneik_core::settings::{AwayApp, PomodoroSettings};
use notchneik_core::{t, tf};

const COLUMNS: usize = 3;
const ROWS: usize = 3;
const ROW_H: f32 = 34.0;

#[derive(Debug, Default)]
pub struct FocusUi {
    pub open: bool,
    /// Programs with a window right now.
    pub running: Vec<AwayApp>,
    scroll: usize,
}

/// The chosen apps first, then the other open ones.
fn listed(chosen: &[AwayApp], running: &[AwayApp]) -> Vec<(AwayApp, bool)> {
    let new = running.iter().filter(|a| !chosen.iter().any(|c| c.exe == a.exe));
    let chosen = chosen.iter().map(|a| (a.clone(), true));
    chosen.chain(new.map(|a| (a.clone(), false))).collect()
}

fn toggled(cfg: &PomodoroSettings, app: &AwayApp) -> PomodoroSettings {
    let mut cfg = cfg.clone();
    let before = cfg.away_list.len();
    cfg.away_list.retain(|a| a.exe != app.exe);
    if cfg.away_list.len() == before {
        cfg.away_list.push(app.clone());
        // Ticking the first app is how this gets turned on.
        cfg.away |= before == 0;
    }
    cfg
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let r = super::sorting::panel(body);
    card(ui, r);
    let (blue, green) = (sky(ui), mint(ui));
    let close = Rect::new(r.right() - 38.0, r.y + 6.0, 30.0, 30.0);
    if ui
        .icon_button(wid("focus.close"), close, Icon::Close, palette::TEXT_DIM, 13.0)
        .clicked
    {
        st.ui.tools.focus.open = false;
        return;
    }
    let left = r.x + 14.0;
    let cfg = st.settings.pomodoro.clone();
    ui.c.text(
        t!("Block distractions", "Chặn xao nhãng"),
        Rect::new(left, r.y + 10.0, 200.0, 22.0),
        &bold(14.5),
    );
    let mut cmds = Vec::new();
    let on = cfg.sends_away();
    let switch = Rect::new(close.x - 44.0, r.y + 11.0, 36.0, 20.0);
    if ui.switch(wid("focus.on"), switch, on, green) && !cfg.away_list.is_empty() {
        cmds.push(ToolCmd::SetFocus(PomodoroSettings { away: !on, ..cfg.clone() }));
    }
    let sub = t!(
        "The apps you tick are minimised while you focus. Nothing is closed.",
        "Ứng dụng được chọn sẽ tự thu nhỏ khi đang tập trung, không bị đóng."
    );
    ui.c.text(sub, Rect::new(left, r.y + 34.0, r.w - 28.0, 18.0), &dim(12.0));

    let u = &mut st.ui.tools.focus;
    let all = listed(&cfg.away_list, &u.running);
    let grid = Rect::new(left, r.y + 62.0, r.w - 28.0, ROWS as f32 * ROW_H);
    if all.is_empty() {
        let text = t!(
            "Open the apps that distract you, then come back here to tick them",
            "Hãy mở ứng dụng hay gây xao nhãng, rồi quay lại đây để chọn"
        );
        ui.c.text(text, grid.inset(10.0, 30.0), &wrapped(12.5).center().color(palette::TEXT_DIM));
    }
    let most = all.len().div_ceil(COLUMNS).saturating_sub(ROWS);
    let wheel = ui.wheel_in(grid);
    if wheel > 0.0 {
        u.scroll = u.scroll.saturating_sub(1);
    } else if wheel < 0.0 {
        u.scroll += 1;
    }
    u.scroll = u.scroll.min(most);
    let w = (grid.w - 6.0 * (COLUMNS - 1) as f32) / COLUMNS as f32;
    let first = u.scroll * COLUMNS;
    for (i, (app, chosen)) in all.iter().enumerate().skip(first).take(ROWS * COLUMNS) {
        let (row, col) = ((i - first) / COLUMNS, (i - first) % COLUMNS);
        let b = Rect::new(grid.x + col as f32 * (w + 6.0), grid.y + row as f32 * ROW_H, w, 28.0);
        let (icon, style) = if *chosen {
            (Icon::Check, PillStyle::Primary(blue))
        } else {
            (Icon::Plus, PillStyle::Utility)
        };
        if ui.pill(wid_n("focus.app", i as u64), b, &app.name, Some(icon), style).clicked {
            cmds.push(ToolCmd::SetFocus(toggled(&cfg, app)));
        }
    }
    if most > 0 {
        let k = grid.h / (most + ROWS) as f32;
        let thumb = Rect::new(r.right() - 8.0, grid.y + u.scroll as f32 * k, 3.0, ROWS as f32 * k);
        ui.c.fill_rrect(thumb, 1.5, notchneik_core::geom::Color::white(0.28));
    }

    let p = &st.pomodoro;
    let running = p.phase == Phase::Focus && p.is_running();
    let foot = r.bottom() - 42.0;
    let min = cfg.focus_min;
    let note = if running && on {
        t!(
            "Focusing. These apps stay down.",
            "Đang tập trung, các ứng dụng này được giữ thu nhỏ."
        )
        .to_string()
    } else {
        t!(
            "You can still allow an app for 5 minutes.",
            "Khi cần vẫn có thể cho dùng tạm 5 phút."
        )
        .to_string()
    };
    ui.c.text(&note, Rect::new(left, foot + 6.0, r.w - 190.0, 20.0), &dim(12.0));
    let b = Rect::new(r.right() - 14.0 - 146.0, foot, 146.0, 32.0);
    let (label, style) = if running {
        (t!("Pause", "Tạm dừng").to_string(), PillStyle::Neutral)
    } else {
        (tf!("Focus for {min} min", "Tập trung {min} phút"), PillStyle::Primary(green))
    };
    let start = ui.pill(wid("focus.start"), b, &label, None, style).clicked;
    for c in cmds {
        st.cmd(Command::Tool(c));
    }
    if start {
        if st.pomodoro.phase != Phase::Focus {
            st.cmd(Command::Pomodoro(PomodoroCmd::SetPhase(Phase::Focus)));
        }
        st.cmd(Command::Pomodoro(PomodoroCmd::Toggle));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticking_the_first_app_turns_blocking_on_and_the_list_keeps_closed_apps() {
        let app = |e: &str| AwayApp {
            exe: e.into(),
            name: e.to_uppercase(),
        };
        let cfg = toggled(&PomodoroSettings::default(), &app("zalo"));
        assert!(cfg.sends_away());
        // Switched off by hand, a second app doesn't switch it back on.
        let off = PomodoroSettings { away: false, ..cfg };
        let two = toggled(&off, &app("game"));
        assert!(!two.away && two.away_list.len() == 2);
        assert_eq!(toggled(&two, &app("zalo")).away_list, [app("game")]);
        let all = listed(&two.away_list, &[app("game"), app("chrome")]);
        assert_eq!(
            all.iter().map(|(a, on)| (a.exe.as_str(), *on)).collect::<Vec<_>>(),
            [("zalo", true), ("game", true), ("chrome", false)]
        );
    }
}
