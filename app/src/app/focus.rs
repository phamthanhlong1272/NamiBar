//! Sorting files, and keeping distracting apps down while a focus phase runs.

use super::*;
use crate::commands::ToolCmd;
use crate::services::sorting::{self, Job, News};
use notchneik_core::notify::{Action, Notice};
use notchneik_core::pomodoro::Phase;
use notchneik_core::{t, tf};

/// How long "use it for 5 minutes" lasts.
const ALLOWED_S: f64 = 300.0;

/// What a focus phase remembers. Emptied when the phase ends.
#[derive(Default)]
pub(super) struct Keeper {
    on: bool,
    /// Allowed programs and until when.
    allowed: Vec<(String, f64)>,
    /// The window the notice on screen is about.
    asked: Option<(String, isize)>,
}

impl App {
    // ------------------------------------------------------------ sorting files

    pub(super) fn sort_cmd(&mut self, c: ToolCmd) {
        let u = &mut self.st.ui.tools.sort;
        if u.working || u.choosing {
            return;
        }
        match c {
            ToolCmd::LookIn(sorting::Place::Other) => u.choosing = sorting::start(Job::Choose, self.sink.clone()),
            ToolCmd::LookIn(place) => {
                u.looking(place);
                sorting::start(Job::Look(place), self.sink.clone());
            }
            ToolCmd::Sort => {
                let Some((folder, steps)) = u.plan() else { return };
                pinfo!("sort: {} file(s)", steps.len());
                u.working = sorting::start(Job::Sort(folder, steps), self.sink.clone());
            }
            _ => {
                let Some(last) = u.last.clone() else { return };
                u.working = sorting::start(Job::Undo(last.moves, last.made), self.sink.clone());
            }
        }
        self.request_frame();
    }

    pub(super) fn sorting_news(&mut self, news: News) {
        // Windows' dialog took the focus and closed the bar: open it again at the same place.
        let back = self.st.ui.tools.sort.choosing && !matches!(news, News::Done(_));
        if let News::Done(done) = &news {
            let (n, failed) = (done.report.renamed, done.report.failed.len());
            pinfo!("sort: {n} moved, {failed} failed (undo: {})", done.undone);
            for item in &mut self.st.store.shelf.items {
                item.path = notchneik_core::rename::follow(&item.path, &done.report.moves);
            }
            self.sync_landrop_files();
            self.refresh_shelf();
            self.store_changed();
            if !self.expanded {
                let (title, detail) = pages::sorting::finished_text(done);
                self.offer_system(PeekKind::ToolDone {
                    title,
                    detail,
                    ok: failed == 0,
                });
            }
        }
        self.st.ui.tools.sort.news(news);
        if back {
            self.st.ui.tools.open = true;
            self.set_page(PageKind::Dashboard);
            self.expand();
            self.arm_tray_auto_close();
        }
        self.request_frame();
    }

    // ------------------------------------------------------------ focus

    /// Called whenever the Pomodoro may have changed: acts only when focusing starts or ends.
    pub(super) fn sync_focus(&mut self) {
        let p = &self.st.pomodoro;
        let on = p.phase == Phase::Focus && p.is_running() && self.st.settings.pomodoro.sends_away();
        if on == self.keeper.on {
            return;
        }
        self.keeper = Keeper { on, ..Keeper::default() };
        if on {
            let n = shell::minimize_programs(&self.st.settings.pomodoro.away_list);
            pinfo!("focus: {n} window(s) minimised");
        }
    }

    /// Minimises the window in front if it belongs to a chosen app.
    pub(super) fn keep_focus(&mut self) {
        if !self.keeper.on {
            return;
        }
        let Some((hwnd, exe)) = shell::front_program() else { return };
        let now = clock::mono();
        self.keeper.allowed.retain(|(_, until)| *until > now);
        if self.keeper.allowed.iter().any(|(e, _)| *e == exe) {
            return;
        }
        let Some(app) = self.st.settings.pomodoro.away_list.iter().find(|a| a.exe == exe) else {
            return;
        };
        let name = app.name.clone();
        shell::minimize(hwnd);
        if self.blocked() || self.peek.is_some() {
            return;
        }
        self.show_peek(
            PeekKind::Notice(Notice {
                app: "NamiBar".into(),
                title: tf!("{name} was minimised", "Đã thu nhỏ {name}"),
                body: t!("You are focusing", "Đang trong phiên tập trung").into(),
                actions: vec![Action {
                    id: "allow".into(),
                    label: t!("5 minutes", "Dùng 5 phút").into(),
                }],
                ..Default::default()
            }),
            false,
        );
        self.keeper.asked = Some((exe, hwnd));
    }

    /// `true`: the button pressed was the one that allows an app for a while.
    pub(super) fn allow_asked(&mut self) -> bool {
        let Some((exe, hwnd)) = self.keeper.asked.take() else {
            return false;
        };
        self.keeper.allowed.push((exe, clock::mono() + ALLOWED_S));
        unsafe {
            SetTimer(self.hwnd, TIMER_FOCUS, (ALLOWED_S * 1000.0) as u32 + 50, None);
        }
        shell::restore(hwnd);
        true
    }

    pub(super) fn forget_asked(&mut self) {
        self.keeper.asked = None;
    }

    pub(super) fn set_focus(&mut self, cfg: notchneik_core::settings::PomodoroSettings) {
        let mut s = self.st.settings.clone();
        s.pomodoro = cfg;
        self.apply_settings(s);
        self.sync_focus();
        self.refresh_settings_window();
    }
}
