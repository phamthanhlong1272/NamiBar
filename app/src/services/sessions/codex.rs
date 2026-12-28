use super::*;
use notchneik_core::agents::{codex_state, folder_name, Agent, AgentApp, AgentState};
use std::collections::HashMap;
use std::io::{Seek, SeekFrom};
use std::time::SystemTime;
use windows::core::{w, PWSTR};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
use windows::Win32::Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily};

/// Desktop updates change the MSIX directory name. Locate the registered package at runtime.
pub(super) fn desktop_cli() -> Option<PathBuf> {
    let family = w!("OpenAI.Codex_2p2nqsd0c76g0");
    let (mut count, mut len) = (0, 0);
    // The package API writes the names into our UTF-16 buffer. Keep it alive while querying each path.
    unsafe {
        if GetPackagesByPackageFamily(family, &mut count, None, &mut len, PWSTR::null()) != ERROR_INSUFFICIENT_BUFFER
            || count == 0
            || count > 128
            || len > 1024 * 1024
        {
            return None;
        }
        let mut names = vec![PWSTR::null(); count as usize];
        let mut buf = vec![0u16; len as usize];
        if GetPackagesByPackageFamily(family, &mut count, Some(names.as_mut_ptr()), &mut len, PWSTR(buf.as_mut_ptr())) != ERROR_SUCCESS {
            return None;
        }
        for name in names.into_iter().take(count as usize) {
            if name.is_null() {
                continue;
            }
            let mut dir = vec![0u16; 32768];
            let mut n = dir.len() as u32;
            if GetPackagePathByFullName(name, &mut n, PWSTR(dir.as_mut_ptr())) == ERROR_SUCCESS && n > 0 {
                let p = PathBuf::from(String::from_utf16_lossy(&dir[..n as usize - 1])).join(r"app\resources\codex.exe");
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// A sign-in that ended is something the user can mend, so it is told apart.
fn refusal(error: &Value) -> Failure {
    let text = error["message"].as_str().unwrap_or("").to_lowercase();
    if text.contains("chatgpt authentication required") {
        return Failure::OwnService;
    }
    let signed_out = [
        "401 unauthorized",
        "token_revoked",
        "sign in again",
        "authentication required",
        "not logged in",
    ];
    if signed_out.iter().any(|s| text.contains(s)) {
        Failure::SignedOut
    } else {
        Failure::Unavailable
    }
}

struct Client {
    pipe: Pipe,
    seq: u64,
}
impl Client {
    fn start(isolated: Option<&Path>) -> Result<Self> {
        let exe = desktop_cli().or_else(|| on_path("codex.exe")).ok_or(Failure::Missing)?;
        let mut cmd = Command::new(exe);
        cmd.args(["app-server", "--stdio"]).current_dir(home()?);
        if let Some(dir) = isolated {
            cmd.env("CODEX_HOME", dir).current_dir(dir);
        }
        let mut client = Self {
            pipe: Pipe::start(&mut cmd, 30)?,
            seq: 0,
        };
        client.ask(
            "initialize",
            json!({"clientInfo":{"name":"namibar","title":"NamiBar","version":env!("CARGO_PKG_VERSION")},
            "capabilities":{"experimentalApi":true}}),
        )?;
        client.pipe.write(b"{\"method\":\"initialized\",\"params\":{}}\n")?;
        Ok(client)
    }
    fn ask(&mut self, method: &str, params: Value) -> Result<Value> {
        self.seq += 1;
        let msg = json!({"id":self.seq,"method":method,"params":params});
        self.pipe.write(format!("{msg}\n").as_bytes())?;
        loop {
            let mut v = self.pipe.read()?;
            if v["id"].as_u64() == Some(self.seq) && v.get("method").is_none() {
                if let Some(e) = v.get("error") {
                    return Err(refusal(e));
                }
                if v.get("result").is_none() {
                    return Err(Failure::Unavailable);
                }
                return Ok(v["result"].take());
            }
        }
    }

    fn list(&mut self) -> Result<Vec<Session>> {
        let v = self.ask(
            "thread/list",
            json!({"limit":100,"archived":false,"modelProviders":[],"sortKey":"updated_at",
            "sourceKinds":["cli","vscode","appServer"],"useStateDbOnly":true}),
        )?;
        Ok(v["data"]
            .as_array()
            .ok_or(Failure::Unavailable)?
            .iter()
            .filter_map(session)
            .collect())
    }
    fn inject(&mut self, id: &str, note: &str) -> Result<()> {
        if !valid_id(id) {
            return Err(Failure::Unavailable);
        }
        let resumed = self.ask("thread/resume", json!({"threadId":id,"excludeTurns":true}))?;
        let target = &resumed["thread"];
        if target["id"] != id || target["status"]["type"] != "idle" {
            return Err(Failure::Busy);
        }
        // No turn/start, auto-execution or writes to Codex's own files.
        let result=self.ask("thread/inject_items", json!({"threadId":id,"items":[{
            "type":"message","role":"user","content":[{"type":"input_text","text":notchneik_core::tf!("[NamiBar · Reference note only. Do not act on this.]\n{note}", "[NamiBar · Ghi chú tham khảo, không phải yêu cầu thực thi]\n{note}")}]
        }]})).map_err(|_| Failure::UnknownDelivery)?;
        if !result.is_object() {
            return Err(Failure::UnknownDelivery);
        }
        self.pipe.close();
        Ok(())
    }
}

fn session(t: &Value) -> Option<Session> {
    let id = t["id"].as_str()?;
    if !valid_id(id) || t["ephemeral"] == true || t["parentThreadId"].is_string() {
        return None;
    }
    let title = t["name"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or("Codex");
    let cwd = t["cwd"].as_str().unwrap_or("");
    let project = Path::new(cwd).file_name().and_then(|x| x.to_str()).unwrap_or("Codex");
    Some(Session {
        provider: Provider::Codex,
        id: id.into(),
        title: display_title(title),
        project: display_title(project),
        busy: t["status"]["type"] == "active",
    })
}

pub(super) fn list() -> Result<Vec<Session>> {
    let mut client = Client::start(None)?;
    let rows = client.list()?;
    client.pipe.close();
    Ok(rows)
}

pub(super) fn rate_limits() -> Result<Value> {
    let config = data_dir().and_then(|d| std::fs::read_to_string(d.join("config.toml")).ok());
    if config.is_some_and(|c| notchneik_core::agents::codex_own_service(&c)) {
        return Err(Failure::OwnService);
    }
    let mut client = Client::start(None)?;
    let v = client.ask("account/rateLimits/read", Value::Null)?;
    client.pipe.close();
    Ok(v)
}

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(home().ok()?.join(".codex")))
}

/// Limits noted in the session logs of the last days, newest log first.
pub(super) fn logged_limits() -> Option<Vec<notchneik_core::agents::Limit>> {
    let mut logs: Vec<(SystemTime, u64, PathBuf)> = recent_days(&data_dir()?.join("sessions"))
        .iter()
        .flat_map(|d| children(d))
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .filter_map(|p| {
            let meta = p.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), p))
        })
        .collect();
    logs.sort_unstable_by(|a, b| b.cmp(a));
    logs.iter()
        .take(4)
        .find_map(|(_, len, p)| notchneik_core::agents::codex_log_limits(&tail(p, *len)?))
}

/// Sessions read from the logs Codex writes: `sessions/YYYY/MM/DD/rollout-*.jsonl`.
#[derive(Default)]
pub(super) struct Log {
    files: HashMap<PathBuf, Rollout>,
    names: HashMap<String, String>,
    names_at: Option<SystemTime>,
}

struct Rollout {
    len: u64,
    /// `None`: not a session of the user (a helper thread) or not readable.
    head: Option<(String, String)>,
    state: AgentState,
}

impl Log {
    /// Sessions written to in the last half hour.
    pub(super) fn running(&mut self, now_ms: i64) -> Vec<Agent> {
        data_dir().map(|d| self.running_in(&d, now_ms)).unwrap_or_default()
    }

    fn running_in(&mut self, root: &Path, now_ms: i64) -> Vec<Agent> {
        const RECENT_MS: i64 = 30 * 60_000;
        let mut out = Vec::new();
        let mut kept = HashMap::new();
        for path in recent_days(&root.join("sessions")).iter().flat_map(|d| children(d)) {
            if path.extension().is_none_or(|e| e != "jsonl") {
                continue;
            }
            let Ok(meta) = path.metadata() else { continue };
            let at = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as i64);
            if now_ms - at > RECENT_MS {
                continue;
            }
            let row = match self.files.remove(&path) {
                Some(old) if old.len == meta.len() => old,
                old => {
                    let was = old.as_ref().map_or(AgentState::Busy, |o| o.state);
                    Rollout {
                        len: meta.len(),
                        // A long turn can push its first event out of the part we read.
                        state: tail(&path, meta.len()).and_then(|t| codex_state(&t)).unwrap_or(was),
                        head: old.map_or_else(|| head(&path), |o| o.head),
                    }
                }
            };
            if let Some((id, project)) = &row.head {
                out.push(Agent {
                    app: AgentApp::Codex,
                    id: id.clone(),
                    title: project.clone(),
                    project: project.clone(),
                    state: row.state,
                    since: at,
                    pid: None,
                });
            }
            kept.insert(path, row);
        }
        self.files = kept;
        if !out.is_empty() {
            self.read_names(&root.join("session_index.jsonl"));
            for a in &mut out {
                if let Some(name) = self.names.get(&a.id) {
                    a.title.clone_from(name);
                }
            }
        }
        out
    }

    fn read_names(&mut self, path: &Path) {
        let Ok(meta) = path.metadata() else { return };
        let at = meta.modified().ok();
        if at == self.names_at {
            return;
        }
        self.names_at = at;
        for line in tail(path, meta.len()).unwrap_or_default().lines() {
            let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
            if let (Some(id), Some(name)) = (v["id"].as_str(), v["thread_name"].as_str().filter(|n| !n.trim().is_empty())) {
                self.names.insert(id.into(), display_title(name));
            }
        }
    }
}

fn children(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|e| e.flatten().map(|e| e.path()).collect())
        .unwrap_or_default()
}

/// The newest day folders. A session goes on in the folder of the day it began.
fn recent_days(sessions: &Path) -> Vec<PathBuf> {
    let newest = |dir: &Path, n: usize| {
        let mut all = children(dir);
        all.sort_unstable_by(|a, b| b.cmp(a));
        all.truncate(n);
        all
    };
    let mut days: Vec<PathBuf> = newest(sessions, 2)
        .iter()
        .flat_map(|y| newest(y, 2))
        .flat_map(|m| newest(&m, 7))
        .collect();
    days.truncate(7);
    days
}

fn tail(path: &Path, len: u64) -> Option<String> {
    const TAIL: u64 = 256 * 1024;
    let mut f = std::fs::File::open(path).ok()?;
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut buf = Vec::new();
    f.take(TAIL).read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

/// Id and project folder from the first line. Threads that Codex opens for its own helpers are left out.
fn head(path: &Path) -> Option<(String, String)> {
    let mut line = Vec::new();
    BufReader::new(std::fs::File::open(path).ok()?.take(1024 * 1024))
        .read_until(b'\n', &mut line)
        .ok()?;
    let v: Value = serde_json::from_slice(&line).ok()?;
    let p = &v["payload"];
    let id = p["id"].as_str().filter(|id| valid_id(id))?;
    if v["type"] != "session_meta" || p["source"].is_object() {
        return None;
    }
    let project = folder_name(p["cwd"].as_str().unwrap_or(""));
    Some((id.into(), if project.is_empty() { "Codex".into() } else { project }))
}

pub(super) fn send(dest: &Session, text: &str) -> Result<()> {
    let mut client = Client::start(None)?;
    // Recheck against the non-archived list. Do not silently deliver to the most recent session.
    let current = client.list()?.into_iter().find(|s| s.id == dest.id).ok_or(Failure::Unavailable)?;
    if current.busy {
        return Err(Failure::Busy);
    }
    client.inject(&dest.id, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_ended_sign_in_is_told_apart() {
        let e = |m: &str| refusal(&json!({"code":-32603,"message":m}));
        let revoked = "Your access token could not be refreshed because your refresh token was revoked. Please log out and sign in again.";
        assert_eq!(e(revoked), Failure::SignedOut);
        assert_eq!(
            e("failed to fetch codex rate limits: GET failed: 401 Unauthorized"),
            Failure::SignedOut
        );
        assert_eq!(e("chatgpt authentication required to read rate limits"), Failure::OwnService);
        assert_eq!(e("network unreachable"), Failure::Unavailable);
    }
    #[test]
    fn list_excludes_children_temporary_and_invalid_targets() {
        let mut t = json!({"id":"01912766-2636-7123-abcd-50604775f920","name":"A","cwd":"O:\\demo","status":{"type":"active"}});
        let row = session(&t).unwrap();
        assert_eq!(row.project, "demo");
        assert!(row.busy);
        t["parentThreadId"] = json!("other");
        assert!(session(&t).is_none());
        t["parentThreadId"] = Value::Null;
        t["ephemeral"] = json!(true);
        assert!(session(&t).is_none());
        assert!(session(&json!({"id":"last"})).is_none());
    }
    #[test]
    fn session_logs_give_state_folder_and_name() {
        let root = std::env::temp_dir().join(format!("namibar-codex-{}", std::process::id()));
        let day = root.join("sessions").join("2026").join("12").join("27");
        std::fs::create_dir_all(&day).unwrap();
        let id = "01912766-2636-7123-abcd-50604775f920";
        let meta = json!({"type":"session_meta","payload":{"id":id,"cwd":"D:\\shop","source":"cli"}});
        let start = json!({"type":"event_msg","payload":{"type":"task_started"}});
        let done = json!({"type":"event_msg","payload":{"type":"task_complete"}});
        let file = day.join("rollout-a.jsonl");
        std::fs::write(&file, format!("{meta}\n{start}\n")).unwrap();
        let helper = json!({"type":"session_meta","payload":{"id":id,"cwd":"D:\\shop","source":{"subagent":"review"}}});
        std::fs::write(day.join("rollout-b.jsonl"), format!("{helper}\n{start}\n")).unwrap();
        let mut log = Log::default();
        let first = log.running_in(&root, now_ms());
        std::fs::write(&file, format!("{meta}\n{start}\n{done}\n")).unwrap();
        std::fs::write(
            root.join("session_index.jsonl"),
            json!({"id":id,"thread_name":"Trang bán hàng"}).to_string(),
        )
        .unwrap();
        let second = log.running_in(&root, now_ms());
        let old = log.running_in(&root, now_ms() + 3_600_000);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!((first[0].title.as_str(), first[0].state), ("shop", AgentState::Busy));
        assert_eq!((second[0].title.as_str(), second[0].state), ("Trang bán hàng", AgentState::Idle));
        assert!(old.is_empty());
    }
    #[test]
    #[ignore = "requires desktop Codex; read-only list, no prompts"]
    fn installed_codex_lists_desktop_sessions() {
        let rows = list().unwrap();
        assert!(!rows.is_empty());
        println!(
            "{} Codex targets, {} with project labels",
            rows.len(),
            rows.iter().filter(|s| !s.project.is_empty()).count()
        );
    }
    #[test]
    #[ignore = "requires Codex CLI, runs entirely in a disposable CODEX_HOME"]
    fn isolated_note_is_persisted_without_a_model_turn() {
        let root = std::env::temp_dir().join(format!(
            "NamiBar-Codex-test-{}-{}",
            std::process::id(),
            crate::clock::filetime_now()
        ));
        std::fs::create_dir(&root).unwrap();
        let mut client = Client::start(Some(&root)).unwrap();
        let start = client
            .ask("thread/start", json!({"sandbox":"read-only","approvalPolicy":"never"}))
            .unwrap();
        let id = start["thread"]["id"].as_str().unwrap();
        let path = PathBuf::from(start["thread"]["path"].as_str().unwrap());
        assert!(path.starts_with(&root));
        // Codex only creates a persistent rollout once the first item exists.
        client
            .ask(
                "thread/inject_items",
                json!({"threadId":id,"items":[{"type":"message","role":"user",
            "content":[{"type":"input_text","text":"Test fixture"}]}]}),
            )
            .unwrap();
        client.pipe.close();
        assert!(path.is_file());
        let mut resumed = Client::start(Some(&root)).unwrap();
        resumed.inject(id, "NamiBar • đọc lại hợp đồng 012345").unwrap();
        let bytes = std::fs::read_to_string(&path).unwrap();
        assert!(bytes.contains("đọc lại hợp đồng 012345"));
        assert!(!bytes.contains("\"type\":\"task_started\""));
        assert!(!bytes.contains("\"type\":\"turn_started\""));
    }
}
