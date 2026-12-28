//! AI panel: stores what the watcher reads, decides which alerts to show, runs the buttons.
use super::*;
use crate::commands::AgentCmd;
use crate::pages::agents::{LimitReading, Note};
use crate::pages::clipboard::ClipTab;
use crate::services::sessions::watch::Reply;
use crate::services::sessions::Failure;
use notchneik_core::agents::{Agent, AgentState, News};
use notchneik_core::settings::AiTarget;

/// More than this waiting at once would only be a pile of old news.
const MAX_WAITING: usize = 4;

/// Whether a delayed alert still tells the truth.
fn still_true(kind: &PeekKind, agents: &[Agent]) -> bool {
    match kind {
        PeekKind::Agent(a, news) => agents
            .iter()
            .find(|now| now.app == a.app && now.id == a.id)
            .is_some_and(|now| match news {
                News::NeedsYou(_) => matches!(now.state, AgentState::Waiting(_)),
                News::Finished => now.state == AgentState::Idle,
            }),
        _ => true,
    }
}

impl App {
    pub(super) fn agents_reply(&mut self, reply: Reply) {
        let now = clock::mono();
        match reply {
            Reply::State(s) => {
                self.st.agents.now = s;
                // An alert for a question already answered goes away by itself.
                if self.peek.as_ref().is_some_and(|k| !still_true(k, &self.st.agents.now.agents)) {
                    self.end_peek();
                }
            }
            Reply::News(agent, news) => self.offer_agent(PeekKind::Agent(agent, news)),
            Reply::Limits(app, Ok(limits)) => {
                let warn = self.limit_watch.observe(app, &limits);
                *self.st.agents.limits(app) = LimitReading::Read(limits, self.st.wall);
                if let Some(limit) = warn {
                    self.offer_agent(PeekKind::AgentLimit(app, limit));
                }
            }
            Reply::Limits(app, Err(e)) => {
                pinfo!("agents: no limits for {} ({e:?})", app.name());
                let slot = self.st.agents.limits(app);
                // Keep the last good reading: its reset time tells how old it is.
                match e {
                    Failure::Missing => *slot = LimitReading::Missing,
                    Failure::AppOnly => *slot = LimitReading::AppOnly,
                    Failure::SignedOut => *slot = LimitReading::SignedOut,
                    Failure::OwnService => *slot = LimitReading::OwnService,
                    _ if matches!(slot, LimitReading::Read(..)) => {}
                    _ => *slot = LimitReading::Failed,
                }
            }
            Reply::Shown(notchneik_core::agents::AgentApp::Codex, false) => self.open_ai(AiTarget::Codex),
            Reply::Shown(_, true) => self.collapse(),
            Reply::Shown(_, false) => self.st.ui.agents.tell(Note::NoWindow, now),
            Reply::Stopped(ok) => self.st.ui.agents.tell(if ok { Note::Stopped } else { Note::NotStopped }, now),
        }
        self.request_frame();
    }

    fn offer_agent(&mut self, kind: PeekKind) {
        if self.st.ui.dashboard.quiet || !system_peek_allowed(&kind, &self.st.settings) {
            return;
        }
        if self.alert_must_wait() {
            // The newest word about a session replaces the older one.
            if let PeekKind::Agent(a, _) = &kind {
                self.agent_alerts
                    .retain(|k| !matches!(k, PeekKind::Agent(b, _) if b.app == a.app && b.id == a.id));
            }
            self.agent_alerts.push_back(kind);
            while self.agent_alerts.len() > MAX_WAITING {
                self.agent_alerts.pop_front();
            }
        } else {
            pinfo!("peek: {}", system_log_name(&kind));
            self.show_peek(kind, self.st.settings.ai.sound);
        }
    }

    /// Called when the notch is free and no reminder is waiting.
    pub(super) fn show_next_agent_alert(&mut self) {
        while let Some(kind) = self.agent_alerts.pop_front() {
            if system_peek_allowed(&kind, &self.st.settings) && still_true(&kind, &self.st.agents.now.agents) {
                self.show_peek(kind, self.st.settings.ai.sound);
                return;
            }
        }
    }

    pub(super) fn agents_cmd(&mut self, c: AgentCmd) {
        let service = self.services.as_ref().and_then(|s| s.agents());
        match c {
            AgentCmd::Ask(provider, prompt) => services::sessions::question::start(provider, prompt, self.sink.clone()),
            AgentCmd::Watching => {
                if let Some(s) = service {
                    s.watching();
                    let stale = |r: &LimitReading| match r {
                        LimitReading::Unknown => true,
                        LimitReading::Read(_, at) => self.st.wall - at > 300.0,
                        _ => false,
                    };
                    if stale(&self.st.agents.claude) || stale(&self.st.agents.codex) {
                        s.refresh_limits();
                    }
                }
            }
            AgentCmd::Limits => {
                if let Some(s) = service {
                    s.refresh_limits();
                }
            }
            AgentCmd::SignIn => {
                if let Some(s) = service {
                    pinfo!("agents: opening the Claude Code sign-in");
                    s.sign_in();
                    self.collapse();
                }
            }
            AgentCmd::GetClaude => {
                shell::open_url("https://claude.com/download");
                self.collapse();
            }
            AgentCmd::Show(app, id) => {
                let agent = self.st.agents.now.agents.iter().find(|a| a.app == app && a.id == id).cloned();
                if let (Some(s), Some(agent)) = (service, agent) {
                    s.show(agent);
                }
                if matches!(self.peek, Some(PeekKind::Agent(..))) {
                    self.end_peek();
                }
            }
            AgentCmd::Stop(root) => {
                if let Some(s) = service {
                    s.stop(root);
                }
            }
            AgentCmd::Open(target) => self.open_ai(target),
            AgentCmd::SetWatch(on) => self.set_ai(|a| a.watch = on),
            AgentCmd::SetAlerts(on) => self.set_ai(|a| a.alerts = on),
            AgentCmd::SetSound(on) => self.set_ai(|a| a.sound = on),
        }
    }

    fn set_ai(&mut self, change: impl FnOnce(&mut notchneik_core::settings::AiSettings)) {
        let mut s = self.st.settings.clone();
        change(&mut s.ai);
        self.apply_settings(s);
        self.refresh_settings_window();
    }

    pub(super) fn open_ai(&mut self, target: AiTarget) {
        match target {
            AiTarget::Panel => {
                if self.peek.is_some() {
                    self.dismiss_peek();
                }
                self.st.ui.clipboard.tab = ClipTab::Agents;
                self.set_page(PageKind::Clipboard);
                self.expand();
            }
            target => {
                pinfo!("agents: opening {target:?}");
                shell::open_ai_app(target);
                self.collapse();
            }
        }
        self.request_frame();
    }

    /// The hotkey: opens the panel, or closes it when it is already there.
    pub(super) fn ai_hotkey(&mut self) {
        let target = self.st.settings.ai.hotkey_opens;
        let here = self.expanded && self.st.page == PageKind::Clipboard && self.st.ui.clipboard.tab == ClipTab::Agents;
        if target == AiTarget::Panel && here {
            self.collapse();
        } else {
            self.open_ai(target);
            if target == AiTarget::Panel {
                // The pointer may be far away: close again unless it comes to the panel.
                self.arm_tray_auto_close();
            }
        }
    }

    /// Registers the hotkey again after a change. Free while a new one is being recorded.
    pub(super) fn sync_ai_hotkey(&self) {
        let ai = &self.st.settings.ai;
        let usable = ai.hotkey_opens != AiTarget::Panel || self.st.settings.pages.clipboard;
        services::hotkey::set_ai(self.hwnd, if usable { &ai.hotkey } else { "" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notchneik_core::agents::{AgentApp, Ask};

    #[test]
    fn a_delayed_alert_is_dropped_once_the_session_moved_on() {
        let mut a = Agent {
            app: AgentApp::Claude,
            id: "a".into(),
            title: "t".into(),
            project: "p".into(),
            state: AgentState::Waiting(Ask::Input),
            since: 0,
            pid: None,
        };
        let peek = PeekKind::Agent(a.clone(), News::NeedsYou(Ask::Input));
        assert!(still_true(&peek, std::slice::from_ref(&a)));
        a.state = AgentState::Busy;
        assert!(!still_true(&peek, &[a]));
        assert!(!still_true(&peek, &[]));
    }
}
