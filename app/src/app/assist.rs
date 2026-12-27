//! Task suggestions: starts the Claude Code call, stores the reply and applies what the user picks.
use super::App;
use crate::commands::{AssistCmd, Command};
use crate::pages::assist::{AssistPhase, Preview};
use crate::platform::clock;
use crate::services;
use crate::services::sessions::assist::{ask, AssistReply};
use notchneik_core::assist::Input;
use notchneik_core::datetime::{Date, LocalDateTime};

/// The automatic run waits until this hour, so a late night does not use up the next day's plan.
const FIRST_HOUR: u8 = 5;
/// The network may not be up yet right after sign-in: a few spaced attempts, then wait for a click.
const RETRY_S: f64 = 600.0;
const MAX_TRIES: u8 = 3;

/// Automatic attempts made on one day.
#[derive(Debug, Default)]
pub(super) struct DailyTries {
    day: Option<Date>,
    count: u8,
    next_at: f64,
}

impl DailyTries {
    /// Records and allows an attempt if one is due now.
    fn take(&mut self, now: LocalDateTime, mono: f64, planned_on: Option<Date>) -> bool {
        let today = Date::of(&now);
        if self.day != Some(today) {
            *self = Self {
                day: Some(today),
                ..Default::default()
            };
        }
        if planned_on == Some(today) || now.hour < FIRST_HOUR || self.count >= MAX_TRIES || mono < self.next_at {
            return false;
        }
        self.count += 1;
        self.next_at = mono + RETRY_S;
        true
    }
}

impl App {
    /// Once each morning when the user has turned it on.
    pub(super) fn maybe_plan_day(&mut self) {
        let s = &self.st.settings;
        if !(s.pages.todo && s.todo.ai_daily) || self.st.ui.assist.phase == AssistPhase::Running {
            return;
        }
        if self
            .assist_tries
            .take(clock::local_now(), clock::mono(), self.st.store.assist.planned_on)
        {
            self.assist_cmd(AssistCmd::Plan);
        }
    }

    pub(super) fn assist_cmd(&mut self, c: AssistCmd) {
        let now = clock::local_now();
        let store = &mut self.st.store;
        let ui = &mut self.st.ui.assist;
        match c {
            AssistCmd::Plan | AssistCmd::Split(_) if ui.phase == AssistPhase::Running => {}
            AssistCmd::Plan => {
                let notes = self.st.settings.todo.ai_notes.then_some(&store.notes);
                let input = Input::plan(&store.todo, notes, &store.assist, now);
                ui.phase = AssistPhase::Running;
                pinfo!("assist: planning the day");
                ask(input, self.sink.clone());
            }
            AssistCmd::Split(text) => {
                ui.phase = AssistPhase::Running;
                pinfo!("assist: splitting a copied text");
                ask(Input::split(&store.todo, &text, now), self.sink.clone());
            }
            AssistCmd::Accept(id) => {
                if store.assist.accept(id, &mut store.todo, now).is_some() {
                    pinfo!("assist: accepted one");
                }
                self.store_changed();
            }
            AssistCmd::AcceptAll => {
                let ids: Vec<u64> = store.assist.items.iter().map(|s| s.id).collect();
                for id in ids {
                    store.assist.accept(id, &mut store.todo, now);
                }
                self.store_changed();
            }
            AssistCmd::Dismiss(id) => {
                if store.assist.dismiss(id) {
                    self.store_changed();
                }
            }
            AssistCmd::SetDaily(on) => {
                self.st.settings.todo.ai_daily = on;
                self.st.cmd(Command::SaveSettings);
                self.assist_tries = DailyTries::default();
                self.maybe_plan_day();
            }
            AssistCmd::Duet(text) => {
                if services::clipboard::set_text(self.hwnd, &text) {
                    ui.preview = Preview::None;
                    pinfo!("assist: copied today's tasks for Duet");
                    self.open_ai(notchneik_core::settings::AiTarget::Duet);
                } else {
                    pwarn!("assist: the clipboard is busy");
                }
            }
            AssistCmd::SetNotes(on) => {
                self.st.settings.todo.ai_notes = on;
                self.st.cmd(Command::SaveSettings);
            }
        }
    }

    pub(super) fn assist_reply(&mut self, reply: AssistReply) {
        let today = Date::of(&clock::local_now());
        let phase = match reply.result {
            Ok(value) => {
                let store = &mut self.st.store;
                match store.assist.receive(&value, reply.split, &store.todo, today) {
                    Some(n) => {
                        pinfo!("assist: {n} suggestions");
                        self.st.ui.assist.scroll = 0;
                        self.st.ui.assist.preview = Preview::None;
                        self.store_changed();
                        if n == 0 {
                            AssistPhase::NothingNew
                        } else {
                            AssistPhase::Idle
                        }
                    }
                    None => AssistPhase::Error(crate::services::sessions::assist::AssistError::Unavailable),
                }
            }
            Err(e) => {
                pwarn!("assist: failed ({e:?})");
                AssistPhase::Error(e)
            }
        };
        self.st.ui.assist.phase = phase;
        self.request_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_daily_plan_runs_once_and_gives_up_after_three_tries() {
        let at = |day, hour| LocalDateTime {
            year: 2026,
            month: 12,
            day,
            hour,
            minute: 0,
            second: 0,
        };
        let mut t = DailyTries::default();
        assert!(!t.take(at(28, 4), 0.0, None), "too early");
        assert!(t.take(at(28, 8), 10.0, None));
        assert!(!t.take(at(28, 8), 11.0, None), "spaced");
        assert!(t.take(at(28, 8), 700.0, None));
        assert!(t.take(at(28, 9), 1400.0, None));
        assert!(!t.take(at(28, 9), 9000.0, None), "three at most");
        assert!(t.take(at(29, 8), 90000.0, None), "a new day");
        let done = Some(Date::of(&at(30, 8)));
        assert!(!t.take(at(30, 8), 180000.0, done), "already planned");
    }
}
