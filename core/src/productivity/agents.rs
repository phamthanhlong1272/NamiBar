//! AI coding agents (Claude Code, Codex) running on this PC: their state, the moments worth an
//! alert, what they left running and how much of the plan is used. Pure logic: the app reads
//! the files and processes. Only status fields are kept, never a prompt or a reply.

use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentApp {
    Claude,
    Codex,
}

impl AgentApp {
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }
}

/// What the agent is waiting for (`waitingFor` in Claude Code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ask {
    Permission,
    Input,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentState {
    Waiting(Ask),
    Busy,
    Idle,
    /// Open, but this version of the tool does not say what it is doing.
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub app: AgentApp,
    pub id: String,
    pub title: String,
    pub project: String,
    pub state: AgentState,
    /// When the state began, in Unix ms; 0 if unknown.
    pub since: i64,
    /// Codex does not publish the process of a session.
    pub pid: Option<u32>,
}

fn clean(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(120)
        .collect()
}

/// Last part of a Windows or Unix path.
pub fn folder_name(path: &str) -> String {
    clean(path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(""))
}

/// One `~/.claude/sessions/<pid>.json`. `None` for anything that is not a running session.
pub fn claude_agent(v: &Value) -> Option<Agent> {
    let id = v["sessionId"].as_str().filter(|s| !s.is_empty())?;
    let pid = v["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).filter(|p| *p > 4)?;
    let state = match v["status"].as_str() {
        Some("busy" | "shell") => AgentState::Busy,
        Some("idle") => AgentState::Idle,
        Some("waiting") => AgentState::Waiting(match v["waitingFor"].as_str() {
            Some("permission prompt" | "sandbox request") => Ask::Permission,
            Some("input needed") => Ask::Input,
            _ => Ask::Other,
        }),
        _ => AgentState::Open,
    };
    let project = folder_name(v["cwd"].as_str().unwrap_or(""));
    // A derived name ("folder-3f") says less than the folder itself.
    let named = v["name"].as_str().filter(|_| v["nameSource"] != "derived").map(clean);
    Some(Agent {
        app: AgentApp::Claude,
        id: id.to_owned(),
        title: named.filter(|s| !s.is_empty()).unwrap_or_else(|| project.clone()),
        project,
        state,
        since: v["statusUpdatedAt"].as_i64().or_else(|| v["startedAt"].as_i64()).unwrap_or(0),
        pid: Some(pid),
    })
}

/// The state of a Codex session from the last lines of its log. `None`: these lines do not say.
pub fn codex_state(tail: &str) -> Option<AgentState> {
    tail.lines().rev().find_map(|line| {
        if !line.contains("\"event_msg\"") {
            return None;
        }
        let v: Value = serde_json::from_str(line).ok()?;
        match v["payload"]["type"].as_str()? {
            "task_started" | "turn_started" => Some(AgentState::Busy),
            "task_complete" | "turn_complete" | "turn_aborted" => Some(AgentState::Idle),
            _ => None,
        }
    })
}

/// Needs the user first, then working, then the rest; newest first within a group.
pub fn sort(agents: &mut [Agent]) {
    let rank = |s: AgentState| match s {
        AgentState::Waiting(_) => 0,
        AgentState::Busy => 1,
        _ => 2,
    };
    agents.sort_by(|a, b| {
        rank(a.state)
            .cmp(&rank(b.state))
            .then(b.since.cmp(&a.since))
            .then_with(|| a.id.cmp(&b.id))
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    NeedsYou(Ask),
    Finished,
}

/// A turn shorter than this ends while the user is still looking at it.
const SHORT_TURN_MS: i64 = 10_000;

/// Finds the moments worth an alert by comparing one reading with the one before.
#[derive(Debug, Default)]
pub struct Watch {
    /// State and when this watch first saw it, by session.
    seen: HashMap<(AgentApp, String), (AgentState, i64)>,
}

impl Watch {
    pub fn observe(&mut self, agents: &[Agent], now_ms: i64) -> Vec<(Agent, News)> {
        let mut news = Vec::new();
        let mut next = HashMap::with_capacity(agents.len());
        for a in agents {
            let key = (a.app, a.id.clone());
            let before = self.seen.get(&key).copied();
            let entry = match before {
                Some((state, at)) if state == a.state => (state, at),
                _ => (a.state, now_ms),
            };
            next.insert(key, entry);
            // The first reading of a session is not news: it may have been waiting for hours.
            let Some((was, at)) = before.filter(|(s, _)| *s != a.state) else {
                continue;
            };
            match a.state {
                AgentState::Waiting(ask) if !matches!(was, AgentState::Waiting(_)) => news.push((a.clone(), News::NeedsYou(ask))),
                AgentState::Idle if was == AgentState::Busy && now_ms - at >= SHORT_TURN_MS => news.push((a.clone(), News::Finished)),
                _ => {}
            }
        }
        self.seen = next;
        news
    }
}

// ---------------------------------------------------------------- plan limits

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Window {
    FiveHours,
    Week,
    /// Any other length, in minutes.
    Minutes(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    pub window: Window,
    /// 0..=100.
    pub used: f32,
    /// Unix seconds; 0 if unknown.
    pub resets_at: i64,
}

fn limit(window: Window, used: Option<f64>, resets_at: Option<i64>) -> Option<Limit> {
    let used = used.filter(|u| u.is_finite())?;
    Some(Limit {
        window,
        used: used.clamp(0.0, 100.0) as f32,
        resets_at: resets_at.unwrap_or(0).max(0),
    })
}

/// Seconds since 1970 from a number or from "2026-12-27T18:00:00.5+00:00" (always UTC here).
fn unix_seconds(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_i64() {
        return Some(n);
    }
    let s = v.as_str()?;
    let part = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let (hh, mm, ss) = (part(11, 13)?, part(14, 16)?, part(17, 19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days from the civil calendar (Howard Hinnant).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(days * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// A `rate_limit_event` line of Claude Code's stream output (shares of 1).
pub fn claude_event_limits(v: &Value) -> Vec<Limit> {
    let w = &v["rate_limit_info"]["unifiedWindows"];
    [(Window::FiveHours, "five_hour"), (Window::Week, "seven_day")]
        .into_iter()
        .filter_map(|(k, key)| limit(k, w[key]["utilization"].as_f64().map(|u| u * 100.0), w[key]["resetsAt"].as_i64()))
        .collect()
}

/// The last reading Claude Code saved for its own screens, with the time it was taken (Unix ms).
pub fn claude_saved_limits(settings: &Value) -> Option<(Vec<Limit>, i64)> {
    let c = &settings["cachedUsageUtilization"];
    let at = c["fetchedAtMs"].as_i64()?;
    let w = if c["utilization"].is_object() { &c["utilization"] } else { c };
    let limits: Vec<Limit> = [(Window::FiveHours, "five_hour"), (Window::Week, "seven_day")]
        .into_iter()
        .filter_map(|(k, key)| limit(k, w[key]["utilization"].as_f64(), unix_seconds(&w[key]["resets_at"])))
        .collect();
    (!limits.is_empty()).then_some((limits, at))
}

/// The answer of Claude Code's own `/usage` command: "Current session: 45% used · resets …".
pub fn claude_text_limits(text: &str) -> Vec<Limit> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let window = if line.starts_with("Current session") {
                Window::FiveHours
            } else if line.starts_with("Current week (all models)") {
                Window::Week
            } else {
                return None;
            };
            let head = line.split_once('%')?.0;
            let digits = head.rsplit(|c: char| !c.is_ascii_digit() && c != '.').next()?;
            limit(window, digits.parse().ok(), None)
        })
        .collect()
}

/// The result of Codex's `account/rateLimits/read`.
pub fn codex_limits(v: &Value) -> Vec<Limit> {
    codex_windows(&v["rateLimits"], ["windowDurationMins", "usedPercent", "resetsAt"])
}

/// The last limits Codex noted in a session log, for when the tool itself does not answer.
pub fn codex_log_limits(tail: &str) -> Option<Vec<Limit>> {
    tail.lines().rev().find_map(|line| {
        if !line.contains("\"rate_limits\"") {
            return None;
        }
        let v: Value = serde_json::from_str(line).ok()?;
        let limits = codex_windows(&v["payload"]["rate_limits"], ["window_minutes", "used_percent", "resets_at"]);
        // Without the reset time an old share cannot be told from a current one.
        (!limits.is_empty() && limits.iter().all(|l| l.resets_at > 0)).then_some(limits)
    })
}

/// Whether `config.toml` sends Codex to a service other than OpenAI's own. Only the top-level
/// provider name is looked at: the tables below it can hold keys.
pub fn codex_own_service(config: &str) -> bool {
    config
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.strip_prefix("model_provider")?.trim_start().strip_prefix('='))
        .filter_map(|v| v.trim_start().split(['"', '\'']).nth(1))
        .any(|name| name != "openai")
}

fn codex_windows(v: &Value, [minutes, used, resets]: [&str; 3]) -> Vec<Limit> {
    ["primary", "secondary"]
        .into_iter()
        .filter_map(|key| {
            let w = &v[key];
            let window = match w[minutes].as_u64() {
                Some(300) => Window::FiveHours,
                Some(10_080) => Window::Week,
                n => Window::Minutes(n.and_then(|n| u32::try_from(n).ok()).unwrap_or(0)),
            };
            limit(window, w[used].as_f64(), w[resets].as_i64())
        })
        .collect()
}

/// Shares of a limit that are worth a warning.
const WARN_AT: [u8; 2] = [80, 95];

/// Warns once per threshold and period.
#[derive(Debug, Default)]
pub struct LimitWatch {
    /// Highest threshold already told, and the reset time it was told for.
    told: HashMap<(AgentApp, Window), (u8, i64)>,
}

impl LimitWatch {
    pub fn observe(&mut self, app: AgentApp, limits: &[Limit]) -> Option<Limit> {
        let mut out: Option<Limit> = None;
        for l in limits {
            let level = WARN_AT.into_iter().rfind(|w| l.used >= f32::from(*w)).unwrap_or(0);
            let told = self.told.entry((app, l.window)).or_insert((0, l.resets_at));
            // The reset time drifts by seconds between readings; a new period moves it by hours.
            if (l.resets_at - told.1).abs() > 1800 || level == 0 {
                *told = (0, l.resets_at);
            }
            if level > told.0 {
                told.0 = level;
                if out.is_none_or(|o| l.used > o.used) {
                    out = Some(*l);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- what agents started

/// A running process: parent and lower-case exe name.
pub type Procs = HashMap<u32, (u32, String)>;
/// Pid and creation time: together they name one process for good.
pub type ProcId = (u32, u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub root: ProcId,
    pub project: String,
    pub members: Vec<ProcId>,
    /// Its agent or its shell is gone, so nothing else will stop it.
    pub left_running: bool,
}

#[derive(Debug)]
struct Node {
    parent: ProcId,
    /// 0: an agent or a shell on the way down, tracked but not shown.
    root: u32,
    agent: u32,
    created: u64,
    is_agent: bool,
    dead: bool,
    project: String,
}

/// The shells agents run commands through. Helpers an agent starts directly (MCP servers) are its own business.
const TOOL_SHELLS: [&str; 4] = ["bash.exe", "sh.exe", "powershell.exe", "pwsh.exe"];
/// Younger ones are git calls and the like. In 100 ns units.
const MIN_AGE: u64 = 5 * 10_000_000;

/// Processes started by agents. Windows never reparents, so once a process is known its children
/// are found even after the chain above it ended.
#[derive(Debug, Default)]
pub struct Tracker {
    nodes: HashMap<u32, Node>,
}

impl Tracker {
    fn parent_alive(&self, n: &Node) -> Option<&Node> {
        self.nodes.get(&n.parent.0).filter(|p| p.created == n.parent.1)
    }

    /// `agents`: pid and project. `created` gives a creation time, 0 when the process is out of reach.
    pub fn walk(&mut self, procs: &Procs, agents: &[(u32, String)], created: impl Fn(u32) -> u64, now: u64) -> Vec<Job> {
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        for (pid, (parent, _)) in procs {
            children.entry(*parent).or_default().push(*pid);
        }
        for (pid, project) in agents {
            let at = if procs.contains_key(pid) { created(*pid) } else { 0 };
            if at == 0 {
                continue;
            }
            match self.nodes.get_mut(pid) {
                Some(n) if n.created == at && n.is_agent => n.project.clone_from(project),
                _ => {
                    self.nodes.insert(
                        *pid,
                        Node {
                            parent: (0, 0),
                            root: 0,
                            agent: *pid,
                            created: at,
                            is_agent: true,
                            dead: false,
                            project: project.clone(),
                        },
                    );
                }
            }
        }
        // Look below the living, and once below the newly dead: later their pid may be reused.
        let mut open = VecDeque::new();
        let known: Vec<u32> = self.nodes.keys().copied().collect();
        for pid in known {
            if procs.contains_key(&pid) {
                let at = created(pid);
                if at != 0 && at != self.nodes[&pid].created {
                    self.nodes.remove(&pid);
                    continue;
                }
                open.push_back(pid);
            } else if let Some(n) = self.nodes.get_mut(&pid).filter(|n| !n.dead) {
                n.dead = true;
                open.push_back(pid);
            }
        }
        while let Some(pid) = open.pop_front() {
            for c in children.get(&pid).into_iter().flatten() {
                if self.nodes.contains_key(c) {
                    continue;
                }
                let exe = procs[c].1.as_str();
                let up = &self.nodes[&pid];
                let shell = TOOL_SHELLS.contains(&exe);
                if exe == "conhost.exe" || (up.is_agent && !shell) {
                    continue;
                }
                let at = created(*c);
                if at == 0 || at < up.created {
                    continue;
                }
                let root = match up.root {
                    0 if up.is_agent || shell || exe == "cmd.exe" => 0,
                    0 => *c,
                    r => r,
                };
                let node = Node {
                    parent: (pid, up.created),
                    root,
                    agent: up.agent,
                    created: at,
                    is_agent: false,
                    dead: false,
                    project: up.project.clone(),
                };
                self.nodes.insert(*c, node);
                open.push_back(*c);
            }
        }
        // Keep the living and the dead that still lead to them.
        let mut keep = HashSet::new();
        for (pid, n) in self.nodes.iter().filter(|(_, n)| !n.dead) {
            let mut at = Some((*pid, n));
            while let Some((_, n)) = at.filter(|(pid, _)| keep.insert(*pid)) {
                at = self.parent_alive(n).map(|p| (n.parent.0, p));
            }
        }
        self.nodes.retain(|pid, _| keep.contains(pid));

        let mut groups: HashMap<u32, Vec<ProcId>> = HashMap::new();
        for (pid, n) in self.nodes.iter().filter(|(_, n)| n.root != 0 && !n.dead) {
            groups.entry(n.root).or_default().push((*pid, n.created));
        }
        let mut jobs: Vec<Job> = groups
            .into_iter()
            .filter_map(|(root, mut members)| {
                members.sort_by_key(|m| (m.0 != root, m.1, m.0));
                let top = self.nodes.get(&root).or_else(|| self.nodes.get(&members[0].0))?;
                if now.saturating_sub(top.created) < MIN_AGE {
                    return None;
                }
                let mut left_running = false;
                let mut at = top;
                while !at.is_agent {
                    match self.parent_alive(at) {
                        Some(up) if !at.dead => at = up,
                        _ => {
                            left_running = true;
                            break;
                        }
                    }
                }
                Some(Job {
                    root: (root, top.created),
                    project: top.project.clone(),
                    left_running: left_running || at.dead,
                    members,
                })
            })
            .collect();
        jobs.sort_by_key(|j| j.root.1);
        jobs
    }

    /// What to end for the job `root`, its top process first so it starts nothing new.
    /// Children born since the last walk are included. Empty when the job is not one of ours.
    pub fn members(&self, root: ProcId, procs: &Procs, created: impl Fn(u32) -> u64) -> Vec<ProcId> {
        let mut out: Vec<ProcId> = self
            .nodes
            .iter()
            .filter(|(pid, n)| n.root == root.0 && !n.dead && procs.contains_key(pid))
            .map(|(pid, n)| (*pid, n.created))
            .collect();
        out.sort_by_key(|m| (m.0 != root.0, m.1));
        if out.first().is_some_and(|m| m.0 == root.0 && m.1 != root.1) {
            return Vec::new();
        }
        let mut i = 0;
        while i < out.len() {
            for (pid, (parent, _)) in procs {
                if *parent == out[i].0 && !out.iter().any(|m| m.0 == *pid) {
                    let at = created(*pid);
                    if at >= out[i].1 {
                        out.push((*pid, at));
                    }
                }
            }
            i += 1;
        }
        out
    }
}

/// "node vite.js --port 3000": a command line with every path cut to its file name.
pub fn job_label(command_line: &str, exe: &str) -> String {
    let stem = |s: &str| {
        let s = s.strip_suffix(".exe").or_else(|| s.strip_suffix(".EXE")).unwrap_or(s);
        s.to_owned()
    };
    let mut parts: Vec<String> = Vec::new();
    let mut part = String::new();
    let mut quoted = false;
    for ch in command_line.chars().chain([' ']) {
        match ch {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !part.is_empty() {
                    parts.push(std::mem::take(&mut part));
                }
            }
            c => part.push(c),
        }
    }
    let file = |s: &str| s.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_owned();
    let Some(first) = parts.first_mut() else {
        return stem(exe);
    };
    *first = stem(&file(first));
    for p in parts.iter_mut().skip(1) {
        if !p.contains("://") && p.find(['\\', '/']).is_some_and(|i| i > 0) {
            *p = file(p);
        }
    }
    // A key passed on the command line must not end up on screen.
    let mut hide = false;
    for p in parts.iter_mut().skip(1) {
        let low = p.to_lowercase();
        let secret = ["token", "secret", "password", "api-key", "api_key", "apikey"]
            .iter()
            .any(|k| low.contains(k));
        if std::mem::take(&mut hide) && !p.starts_with('-') {
            *p = "…".into();
        } else if secret {
            match p.split_once('=') {
                Some((k, _)) => *p = format!("{k}=…"),
                None => hide = p.starts_with('-'),
            }
        }
    }
    clean(&parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn agent(id: &str, state: AgentState) -> Agent {
        Agent {
            app: AgentApp::Claude,
            id: id.into(),
            title: id.into(),
            project: "p".into(),
            state,
            since: 0,
            pid: Some(10),
        }
    }

    #[test]
    fn a_claude_session_file_gives_title_state_and_process() {
        let mut v = json!({"pid":22179,"sessionId":"s1","cwd":"D:\\Viec\\bao-gia","name":"bao-gia-c4",
            "nameSource":"derived","status":"busy","statusUpdatedAt":1798394878449_i64,"startedAt":1});
        let a = claude_agent(&v).unwrap();
        assert_eq!((a.title.as_str(), a.project.as_str()), ("bao-gia", "bao-gia"));
        assert_eq!((a.state, a.since, a.pid), (AgentState::Busy, 1798394878449, Some(22179)));
        v["name"] = json!("Báo giá  quý I");
        v["nameSource"] = json!("user");
        v["status"] = json!("waiting");
        v["waitingFor"] = json!("permission prompt");
        let a = claude_agent(&v).unwrap();
        assert_eq!((a.title.as_str(), a.state), ("Báo giá quý I", AgentState::Waiting(Ask::Permission)));
        v["waitingFor"] = json!("something new");
        assert_eq!(claude_agent(&v).unwrap().state, AgentState::Waiting(Ask::Other));
        v["status"] = Value::Null;
        assert_eq!(claude_agent(&v).unwrap().state, AgentState::Open);
        v["pid"] = json!(0);
        assert!(claude_agent(&v).is_none());
    }

    #[test]
    fn codex_state_comes_from_the_last_turn_event() {
        let start = r#"{"type":"event_msg","payload":{"type":"task_started"}}"#;
        let tokens = r#"{"type":"event_msg","payload":{"type":"token_count"}}"#;
        let done = r#"{"type":"event_msg","payload":{"type":"task_complete"}}"#;
        assert_eq!(codex_state(&format!("{done}\n{start}\n{tokens}\n{{cut")), Some(AgentState::Busy));
        assert_eq!(codex_state(&format!("{start}\n{done}\n{tokens}")), Some(AgentState::Idle));
        assert_eq!(codex_state(tokens), None);
    }

    #[test]
    fn alerts_come_from_changes_only() {
        let mut w = Watch::default();
        let waiting = AgentState::Waiting(Ask::Input);
        assert!(w.observe(&[agent("a", waiting), agent("b", AgentState::Busy)], 0).is_empty());
        let news = w.observe(&[agent("a", AgentState::Busy), agent("b", AgentState::Idle)], 60_000);
        assert_eq!(news.len(), 1);
        assert_eq!((news[0].0.id.as_str(), news[0].1), ("b", News::Finished));
        // A quick turn ends without a word; a question is always told, once.
        assert!(w.observe(&[agent("a", AgentState::Idle)], 63_000).is_empty());
        assert_eq!(w.observe(&[agent("a", waiting)], 64_000)[0].1, News::NeedsYou(Ask::Input));
        assert!(w.observe(&[agent("a", AgentState::Waiting(Ask::Permission))], 65_000).is_empty());
        assert!(w.observe(&[], 70_000).is_empty());
    }

    #[test]
    fn every_source_of_limits_gives_the_same_numbers() {
        let event = json!({"type":"rate_limit_event","rate_limit_info":{"unifiedWindows":{
            "five_hour":{"utilization":0.45,"resetsAt":1798406400},"seven_day":{"utilization":0.58,"resetsAt":1798531200}}}});
        let want = [
            Limit {
                window: Window::FiveHours,
                used: 45.0,
                resets_at: 1798406400,
            },
            Limit {
                window: Window::Week,
                used: 58.0,
                resets_at: 1798531200,
            },
        ];
        assert_eq!(claude_event_limits(&event), want);
        let saved = json!({"cachedUsageUtilization":{"fetchedAtMs":5,"utilization":{
            "five_hour":{"utilization":45,"resets_at":"2026-12-27T21:20:00.123+00:00"},
            "seven_day":{"utilization":58.0,"resets_at":1798531200}}}});
        assert_eq!(claude_saved_limits(&saved), Some((want.to_vec(), 5)));
        assert_eq!(claude_saved_limits(&json!({})), None);
        let text = claude_text_limits("Current session: 45% used · resets 9pm\nCurrent week (all models): 58% used\nUsage: 0 input");
        assert_eq!(text.iter().map(|l| l.used).collect::<Vec<_>>(), [45.0, 58.0]);
        assert!(claude_text_limits("Estimated cost: $0.0000\nUsage: 0 input").is_empty());
        let codex = json!({"rateLimits":{"primary":{"usedPercent":45,"windowDurationMins":300,"resetsAt":1798406400},
            "secondary":{"usedPercent":58,"windowDurationMins":10080,"resetsAt":1798531200}}});
        assert_eq!(codex_limits(&codex), want);
        assert!(codex_limits(&json!({"rateLimits":{"primary":null}})).is_empty());
        let line = json!({"type":"event_msg","payload":{"type":"token_count","rate_limits":{
            "primary":{"used_percent":12.5,"window_minutes":300,"resets_at":1_800_000_000},"secondary":null}}});
        let empty = json!({"type":"event_msg","payload":{"type":"token_count","rate_limits":null}});
        let got = codex_log_limits(&format!("cut\"rate_limits\"\n{line}\n{empty}\n")).unwrap();
        assert_eq!((got.len(), got[0].window, got[0].used), (1, Window::FiveHours, 12.5));
        assert_eq!(codex_log_limits(&empty.to_string()), None);
    }

    #[test]
    fn codex_through_another_service_is_told_from_openai() {
        assert!(codex_own_service(
            "model = \"x\"\nmodel_provider = \"codex_local_access\" # local\n[model_providers.a]\n"
        ));
        assert!(codex_own_service("\u{feff}\nmodel_provider='proxy'"));
        assert!(!codex_own_service("model_provider = \"openai\"\n"));
        assert!(!codex_own_service(
            "model_providers = \"x\"\n[profiles.a]\nmodel_provider = \"other\"\n"
        ));
        assert!(!codex_own_service(""));
    }

    #[test]
    fn a_limit_warns_once_per_threshold_and_again_in_the_next_period() {
        let mut w = LimitWatch::default();
        let at = |used, resets_at| {
            [Limit {
                window: Window::FiveHours,
                used,
                resets_at,
            }]
        };
        let app = AgentApp::Claude;
        assert!(w.observe(app, &at(40.0, 100_000)).is_none());
        assert!(w.observe(app, &at(81.0, 100_000)).is_some());
        assert!(w.observe(app, &at(85.0, 100_010)).is_none());
        assert!(w.observe(app, &at(96.0, 100_000)).is_some());
        assert!(w.observe(app, &at(99.0, 100_000)).is_none());
        assert!(w.observe(app, &at(82.0, 118_000)).is_some(), "a new period");
    }

    const LATE: u64 = 1_000_000_000;

    fn procs(list: &[(u32, u32, &str)]) -> Procs {
        list.iter().map(|(p, up, exe)| (*p, (*up, exe.to_string()))).collect()
    }

    #[test]
    fn a_dev_server_is_found_under_its_agent_and_after_the_agent_ended() {
        let mut t = Tracker::default();
        let created = |pid: u32| u64::from(pid);
        let agents = [(10, "shop".to_string())];
        // 20: MCP server started by the agent itself. 30: tool shell. 40: dev server with a child.
        let all = procs(&[
            (10, 1, "claude.exe"),
            (20, 10, "node.exe"),
            (30, 10, "bash.exe"),
            (35, 30, "cmd.exe"),
            (40, 35, "node.exe"),
            (41, 40, "esbuild.exe"),
            (42, 40, "conhost.exe"),
            (50, 1, "node.exe"),
        ]);
        let jobs = t.walk(&all, &agents, created, LATE);
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].members, [(40, 40), (41, 41)]);
        assert!(!jobs[0].left_running);
        assert_eq!(jobs[0].project, "shop");
        // Too young to list.
        assert!(Tracker::default().walk(&all, &agents, created, 100).is_empty());
        // The session and its shells are gone.
        let rest = procs(&[(40, 35, "node.exe"), (41, 40, "esbuild.exe"), (50, 1, "node.exe")]);
        let jobs = t.walk(&rest, &[], created, LATE);
        assert_eq!(jobs.len(), 1);
        assert!(jobs[0].left_running);
        // A child born since is stopped too; the top process goes first.
        let more = procs(&[
            (40, 35, "node.exe"),
            (41, 40, "esbuild.exe"),
            (60, 41, "x.exe"),
            (50, 1, "node.exe"),
        ]);
        assert_eq!(t.members((40, 40), &more, created), [(40, 40), (41, 41), (60, 60)]);
        assert!(t.members((40, 99), &more, created).is_empty(), "another process with that pid");
        assert!(t.members((50, 50), &more, created).is_empty(), "not started by an agent");
        assert!(t.walk(&procs(&[(50, 1, "node.exe")]), &[], created, LATE).is_empty());
        assert!(t.nodes.is_empty());
    }

    #[test]
    fn a_reused_pid_is_not_mistaken_for_the_old_process() {
        let mut t = Tracker::default();
        let all = procs(&[(10, 1, "claude.exe"), (30, 10, "bash.exe"), (40, 30, "node.exe")]);
        t.walk(&all, &[(10, "p".into())], u64::from, LATE);
        let jobs = t.walk(&all, &[(10, "p".into())], |p| if p == 40 { 5 } else { u64::from(p) }, LATE);
        assert!(jobs.is_empty());
    }

    #[test]
    fn labels_drop_folders_and_secrets() {
        let cmd = r#""C:\Program Files\nodejs\node.exe" "D:\web\node_modules\vite\bin\vite.js" --port 3000 --token abc http://localhost/x"#;
        assert_eq!(job_label(cmd, "node.exe"), "node vite.js --port 3000 --token … http://localhost/x");
        assert_eq!(job_label("app --api-key=123", "app.exe"), "app --api-key=…");
        assert_eq!(job_label("", "python.exe"), "python");
    }
}
