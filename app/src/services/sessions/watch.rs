//! Follows the Claude Code and Codex sessions of this PC from the status files the tools write
//! anyway: nothing is installed into them and no setting of theirs is changed.
use super::native::{self, created};
use super::{claude, codex, limits, now_ms, Result};
use crate::events::{AppEvent, EventSink};
use notchneik_core::agents::{self, Agent, AgentApp, AgentState, Limit, News, ProcId, Procs, Tracker, Watch};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something an agent started and that still runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobRow {
    pub root: ProcId,
    pub label: String,
    pub project: String,
    pub ports: Vec<u16>,
    pub left_running: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub agents: Vec<Agent>,
    pub jobs: Vec<JobRow>,
}

#[derive(Clone, Debug)]
pub enum Reply {
    State(Snapshot),
    News(Agent, News),
    Limits(AgentApp, Result<Vec<Limit>>),
    /// Whether the window of a session came to the front.
    Shown(AgentApp, bool),
    Stopped(bool),
}

enum Ask {
    /// The panel is on screen: read often for a few seconds.
    Watching,
    Show(Agent),
    Stop(ProcId),
    Limits,
    SignIn,
}

pub struct AgentService {
    tx: Sender<Ask>,
}

const WATCHING: Duration = Duration::from_secs(5);
const FAST: Duration = Duration::from_secs(2);
const NORMAL: Duration = Duration::from_secs(4);
const IDLE: Duration = Duration::from_secs(20);
const LIMITS_EVERY: Duration = Duration::from_secs(15 * 60);
const LIMITS_AGAIN: Duration = Duration::from_secs(20);

impl AgentService {
    pub fn start(sink: EventSink) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("namibar-agents".into()).spawn(move || {
            crate::services::background_thread();
            let mut w = Worker::new(sink);
            loop {
                let wait = w.tick();
                // Dropping the service closes the channel and ends the thread.
                match rx.recv_timeout(wait) {
                    Ok(ask) => w.answer(ask),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        })?;
        Ok(Self { tx })
    }
    pub fn watching(&self) {
        let _ = self.tx.send(Ask::Watching);
    }
    pub fn show(&self, agent: Agent) {
        let _ = self.tx.send(Ask::Show(agent));
    }
    pub fn stop(&self, root: ProcId) {
        let _ = self.tx.send(Ask::Stop(root));
    }
    /// Opens the sign-in of Claude Code, then reads the limits again.
    pub fn sign_in(&self) {
        let _ = self.tx.send(Ask::SignIn);
    }
    pub fn refresh_limits(&self) {
        let _ = self.tx.send(Ask::Limits);
    }
}

struct Worker {
    sink: EventSink,
    watch: Watch,
    tracker: Tracker,
    codex: codex::Log,
    last: Snapshot,
    /// Command lines do not change: read once per process.
    labels: HashMap<ProcId, String>,
    /// When a state began, for tools that do not say.
    since: HashMap<String, (AgentState, i64)>,
    watching_until: Option<Instant>,
    ticks: u32,
    limits_at: Option<Instant>,
    limits_busy: Arc<AtomicBool>,
    signing_in: Arc<AtomicBool>,
}

impl Worker {
    fn new(sink: EventSink) -> Self {
        Self {
            sink,
            watch: Watch::default(),
            tracker: Tracker::default(),
            codex: codex::Log::default(),
            last: Snapshot::default(),
            labels: HashMap::new(),
            since: HashMap::new(),
            watching_until: None,
            ticks: 0,
            limits_at: None,
            limits_busy: Arc::default(),
            signing_in: Arc::default(),
        }
    }

    fn send(&self, r: Reply) {
        self.sink.send(AppEvent::Agents(r));
    }

    fn agents(&mut self) -> Vec<Agent> {
        let now = now_ms();
        let mut all = claude::running();
        all.extend(self.codex.running(now));
        let mut since = HashMap::new();
        for a in &mut all {
            if a.app == AgentApp::Codex {
                let began = match self.since.get(&a.id) {
                    Some((state, at)) if *state == a.state => *at,
                    _ => a.since,
                };
                a.since = began;
                since.insert(a.id.clone(), (a.state, began));
            }
        }
        self.since = since;
        agents::sort(&mut all);
        all
    }

    fn jobs(&mut self, agents: &[Agent], procs: &Procs, ports: bool) -> Vec<JobRow> {
        let mut roots: Vec<(u32, String)> = agents.iter().filter_map(|a| Some((a.pid?, a.project.clone()))).collect();
        // Codex names no process for a session, so every running one counts.
        roots.extend(
            procs
                .iter()
                .filter(|(_, p)| p.1 == "codex.exe")
                .map(|(pid, _)| (*pid, "Codex".into())),
        );
        let found = self
            .tracker
            .walk(procs, &roots, created, crate::clock::filetime_now().max(0) as u64);
        let listening = if ports { native::listening_ports() } else { HashMap::new() };
        self.labels.retain(|k, _| found.iter().any(|j| j.root == *k));
        let mut rows: Vec<JobRow> = found
            .into_iter()
            .map(|j| {
                let label = self.labels.entry(j.root).or_insert_with(|| {
                    let exe = procs.get(&j.root.0).map_or("", |p| p.1.as_str());
                    agents::job_label(&native::command_line(j.root.0), exe)
                });
                let mut open: Vec<u16> = j.members.iter().filter_map(|m| listening.get(&m.0)).flatten().copied().collect();
                open.sort_unstable();
                open.dedup();
                JobRow {
                    root: j.root,
                    label: label.clone(),
                    project: j.project,
                    ports: open,
                    left_running: j.left_running,
                }
            })
            .collect();
        rows.sort_by_key(|r| (r.ports.is_empty(), r.root.1));
        rows
    }

    /// One reading. Returns how long to wait for the next.
    fn tick(&mut self) -> Duration {
        let watching = self.watching_until.is_some_and(|t| t > Instant::now());
        self.ticks = self.ticks.wrapping_add(1);
        let agents = self.agents();
        let busy = agents.iter().any(|a| a.state == AgentState::Busy);
        // The process list is only needed while something can start or is still running.
        let jobs = if watching || busy || !self.last.jobs.is_empty() || self.ticks % 8 == 1 {
            self.jobs(&agents, &native::processes(), watching)
        } else {
            Vec::new()
        };
        let news = self.watch.observe(&agents, now_ms());
        if !news.is_empty() {
            let procs = native::processes();
            for (agent, news) in news {
                // Already in front of the user.
                let seen = agent
                    .pid
                    .and_then(|p| native::window_of(p, &procs))
                    .is_some_and(native::is_foreground);
                if !seen {
                    self.send(Reply::News(agent, news));
                }
            }
        }
        if busy && self.limits_at.is_none_or(|t| t.elapsed() >= LIMITS_EVERY) {
            self.read_limits();
        }
        let wait = match (watching, agents.is_empty() && jobs.is_empty()) {
            (true, _) => FAST,
            (false, false) => NORMAL,
            (false, true) => IDLE,
        };
        let now = Snapshot { agents, jobs };
        if watching || now != self.last {
            self.last = now.clone();
            self.send(Reply::State(now));
        }
        wait
    }

    fn read_limits(&mut self) {
        if self.limits_busy.swap(true, Ordering::SeqCst) {
            return;
        }
        self.limits_at = Some(Instant::now());
        let (sink, busy) = (self.sink.clone(), self.limits_busy.clone());
        let spawned = std::thread::Builder::new().name("namibar-limits".into()).spawn(move || {
            crate::services::background_thread();
            for app in [AgentApp::Claude, AgentApp::Codex] {
                sink.send(AppEvent::Agents(Reply::Limits(app, limits::read(app))));
            }
            busy.store(false, Ordering::SeqCst);
        });
        if spawned.is_err() {
            self.limits_busy.store(false, Ordering::SeqCst);
        }
    }

    fn answer(&mut self, ask: Ask) {
        match ask {
            Ask::Watching => self.watching_until = Some(Instant::now() + WATCHING),
            Ask::Limits => {
                if self.limits_at.is_none_or(|t| t.elapsed() >= LIMITS_AGAIN) {
                    self.read_limits();
                }
            }
            Ask::SignIn => {
                if self.signing_in.swap(true, Ordering::SeqCst) {
                    return;
                }
                let (sink, busy) = (self.sink.clone(), self.signing_in.clone());
                let spawned = std::thread::Builder::new().name("namibar-signin".into()).spawn(move || {
                    let done = claude::sign_in();
                    busy.store(false, Ordering::SeqCst);
                    let limits = done.and_then(|_| limits::read(AgentApp::Claude));
                    sink.send(AppEvent::Agents(Reply::Limits(AgentApp::Claude, limits)));
                });
                if spawned.is_err() {
                    self.signing_in.store(false, Ordering::SeqCst);
                }
            }
            Ask::Show(agent) => {
                let procs = native::processes();
                let window = match agent.pid {
                    Some(pid) => native::window_of(pid, &procs),
                    None => codex_window(&procs),
                };
                self.send(Reply::Shown(agent.app, window.is_some_and(native::bring_back)));
            }
            Ask::Stop(root) => {
                let members = self.tracker.members(root, &native::processes(), created);
                let done = !members.is_empty() && native::end(&members);
                crate::pinfo!("agents: job stopped: {done} ({} processes)", members.len());
                self.send(Reply::Stopped(done));
            }
        }
    }
}

/// Which window a Codex session belongs to is only certain when Codex runs in one.
fn codex_window(procs: &Procs) -> Option<windows::Win32::Foundation::HWND> {
    let mut found = None;
    for (pid, _) in procs.iter().filter(|(_, p)| p.1 == "codex.exe") {
        if let Some(h) = native::window_of(*pid, procs) {
            if found.is_some_and(|f| f != h) {
                return None;
            }
            found = Some(h);
        }
    }
    found
}
