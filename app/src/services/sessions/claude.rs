use super::*;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Seek, SeekFrom};
use std::time::SystemTime;

use notchneik_core::agents::{claude_agent, Agent};
use notchneik_core::assist::Work;

/// The Claude desktop app, as Windows names its package.
const DESKTOP_FAMILY: &str = "Claude_pzs8sxrjxfjjc";

pub(super) fn cli() -> Result<PathBuf> {
    let mut paths = vec![home()?.join(r".local\bin\claude.exe")];
    if let Some(dir) = std::env::var_os("APPDATA") {
        paths.push(PathBuf::from(dir).join(r"npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe"));
    }
    if let Some(exe) = paths.into_iter().find(|p| p.is_file()).or_else(|| on_path("claude.exe")) {
        return Ok(exe);
    }
    if let Some(exe) = desktop_roots().iter().find_map(|r| newest_bundled(r)) {
        return Ok(exe);
    }
    Err(if crate::platform::shell::packaged_app(DESKTOP_FAMILY).is_some() {
        Failure::AppOnly
    } else {
        Failure::Missing
    })
}

/// Where the desktop app keeps the Claude Code it downloads for its Code tab.
fn desktop_roots() -> Vec<PathBuf> {
    let var = |name| std::env::var_os(name).map(PathBuf::from);
    let mut roots = Vec::new();
    if let Some(local) = var("LOCALAPPDATA") {
        roots.push(local.join("Claude-Data").join(DESKTOP_FAMILY.to_lowercase()).join("claude-code"));
        roots.push(
            local
                .join("Packages")
                .join(DESKTOP_FAMILY)
                .join(r"LocalCache\Roaming\Claude\claude-code"),
        );
    }
    roots.extend(var("APPDATA").map(|d| d.join(r"Claude\claude-code")));
    roots
}

/// `<root>\<version>\claude.exe` or `<root>\<version>\<build>\claude.exe`, highest version first.
fn newest_bundled(root: &Path) -> Option<PathBuf> {
    let dirs = |p: &Path| -> Vec<PathBuf> {
        fs::read_dir(p)
            .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).take(64).collect())
            .unwrap_or_default()
    };
    let mut versions: Vec<(Vec<u32>, PathBuf)> = dirs(root)
        .into_iter()
        .filter_map(|p| {
            let v = p.file_name()?.to_str()?.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
            Some((v, p))
        })
        .collect();
    versions.sort_unstable_by(|a, b| b.cmp(a));
    versions.iter().find_map(|(_, dir)| {
        let mut builds: Vec<PathBuf> = std::iter::once(dir.clone())
            .chain(dirs(dir))
            .map(|d| d.join("claude.exe"))
            .filter(|p| p.is_file())
            .collect();
        builds.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
        builds.pop()
    })
}

/// Asks the tool itself; `None` when it gives no clear answer. No account detail is kept.
pub(super) fn signed_in(exe: &Path) -> Option<bool> {
    let mut cmd = Command::new(exe);
    cmd.args(["auth", "status"]);
    plan_only(&mut cmd);
    let v: Value = serde_json::from_str(&output(&mut cmd, 15)?).ok()?;
    v["loggedIn"].as_bool()
}

/// Opens the tool's own sign-in: a console window that sends the user to the browser.
/// Returns once that window is closed.
pub(super) fn sign_in() -> Result<()> {
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let mut cmd = Command::new(cli()?);
    cmd.args(["auth", "login"]).current_dir(home()?).creation_flags(CREATE_NEW_CONSOLE);
    plan_only(&mut cmd);
    let mut child = cmd.spawn().map_err(|_| Failure::Unavailable)?;
    child.wait().map_err(|_| Failure::Unavailable)?;
    Ok(())
}

/// Use the signed-in Claude plan. An API key left in the environment would be billed per call.
pub(super) fn plan_only(cmd: &mut Command) {
    cmd.env_remove("ANTHROPIC_API_KEY").env_remove("ANTHROPIC_AUTH_TOKEN");
}

fn config_dir() -> Result<PathBuf> {
    Ok(std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or(home()?.join(".claude")))
}

/// Claude Code's own settings file; it sits beside the folder unless the folder was moved.
pub(super) fn settings_file() -> Result<PathBuf> {
    Ok(match std::env::var_os("CLAUDE_CONFIG_DIR") {
        Some(dir) => PathBuf::from(dir).join(".claude.json"),
        None => home()?.join(".claude.json"),
    })
}

/// The sessions open right now, from the status file each one keeps.
pub(super) fn running() -> Vec<Agent> {
    let Ok(root) = config_dir() else {
        return Vec::new();
    };
    running_in(&root, super::native::created)
}

fn running_in(root: &Path, created: impl Fn(u32) -> u64) -> Vec<Agent> {
    /// Unix ms of a FILETIME.
    fn unix_ms(filetime: u64) -> i64 {
        (filetime / 10_000) as i64 - 11_644_473_600_000
    }
    let Ok(entries) = fs::read_dir(root.join("sessions")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .take(256)
        .filter(|e| e.path().extension().is_some_and(|s| s == "json"))
        .filter_map(|e| {
            let v: Value = serde_json::from_reader(File::open(e.path()).ok()?.take(128 * 1024)).ok()?;
            let agent = claude_agent(&v)?;
            // A crash leaves its file behind, and the pid may since belong to a younger process.
            let at = created(agent.pid?);
            let started = v["startedAt"].as_i64().unwrap_or(i64::MAX - 5000);
            (at != 0 && unix_ms(at) <= started + 5000).then_some(agent)
        })
        .collect()
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Meta {
    session_id: String,
    custom_title: String,
    cwd: String,
    is_sidechain: bool,
}

fn open_sessions(root: &Path) -> HashSet<String> {
    let mut ids = HashSet::new();
    if let Ok(entries) = fs::read_dir(root.join("sessions")) {
        for e in entries.flatten().take(256) {
            if e.path().extension().is_none_or(|s| s != "json") || !e.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let Ok(file) = File::open(e.path()) else { continue };
            if let Ok(m) = serde_json::from_reader::<_, Meta>(file.take(128 * 1024)) {
                ids.insert(m.session_id);
            }
        }
    }
    ids
}

// Parse only title/id/cwd fields in bounded head and tail slices. No prompt or reply is displayed.
fn read_metadata(path: &Path, open: &HashSet<String>) -> Option<Session> {
    let id = path.file_stem()?.to_str()?;
    if !valid_id(id) {
        return None;
    }
    let mut f = File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    let mut title = String::new();
    let mut project = String::new();
    const CHUNK: u64 = 96 * 1024;
    for start in [0, size.saturating_sub(CHUNK)] {
        f.seek(SeekFrom::Start(start)).ok()?;
        for line in BufReader::new((&mut f).take(CHUNK)).split(b'\n').flatten() {
            let Ok(m) = serde_json::from_slice::<Meta>(&line) else {
                continue;
            };
            if m.session_id != id || m.is_sidechain {
                continue;
            }
            if !m.custom_title.is_empty() {
                title = display_title(&m.custom_title);
            }
            if !m.cwd.is_empty() && project.is_empty() {
                project = Path::new(&m.cwd)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(display_title)
                    .unwrap_or_default();
            }
        }
        if size <= CHUNK {
            break;
        }
    }
    if project.is_empty() && title.is_empty() {
        return None;
    }
    if title.is_empty() {
        title = project.clone();
    }
    Some(Session {
        provider: Provider::Claude,
        id: id.into(),
        title,
        project,
        busy: open.contains(id),
    })
}

/// Transcripts of every project, newest first.
fn transcripts(root: &Path) -> Result<Vec<(SystemTime, PathBuf)>> {
    let mut files = Vec::new();
    for dir in fs::read_dir(root.join("projects")).map_err(|_| Failure::Unavailable)?.flatten() {
        if !dir.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(dir.path()) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|ext| ext == "jsonl")
                && p.file_stem().and_then(|s| s.to_str()).is_some_and(valid_id)
                && e.file_type().is_ok_and(|t| t.is_file())
            {
                if let Ok(mtime) = e.metadata().and_then(|m| m.modified()) {
                    files.push((mtime, p));
                }
            }
        }
    }
    files.sort_unstable_by_key(|f| std::cmp::Reverse(f.0));
    Ok(files)
}

pub(super) fn list() -> Result<Vec<Session>> {
    cli()?;
    let root = config_dir()?;
    let open = open_sessions(&root);
    let files = transcripts(&root)?;
    let mut seen = HashSet::new();
    Ok(files
        .iter()
        .take(150)
        .filter_map(|(_, p)| read_metadata(p, &open))
        .filter(|s| seen.insert(s.id.clone()))
        .take(100)
        .collect())
}

/// The last thing the user typed, from the tail of a transcript. Tool results, command
/// output and injected context are not something the user asked for, so they are skipped.
fn last_request(path: &Path, id: &str) -> Option<String> {
    const TAIL: u64 = 512 * 1024;
    const MAX: usize = 300;
    let mut f = File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(size.saturating_sub(TAIL))).ok()?;
    let mut last = None;
    for line in BufReader::new(f.take(TAIL)).split(b'\n').map_while(std::result::Result::ok) {
        let Ok(v) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if v["type"] != "user" || v["sessionId"] != id || v["isMeta"] == true || v["isSidechain"] == true {
            continue;
        }
        let content = &v["message"]["content"];
        let text = content
            .as_str()
            .or_else(|| content.as_array()?.iter().find(|c| c["type"] == "text")?["text"].as_str())
            .map(str::trim);
        if let Some(text) = text.filter(|t| !t.is_empty() && !t.starts_with('<')) {
            last = Some(text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX).collect());
        }
    }
    last
}

/// What the user worked on lately, for task suggestions. Empty when nothing can be read.
pub(super) fn recent_work() -> Vec<Work> {
    let Ok(root) = config_dir() else {
        return Vec::new();
    };
    work_since(&root, Duration::from_secs(3 * 24 * 3600))
}

fn work_since(root: &Path, age: Duration) -> Vec<Work> {
    const SESSIONS: usize = 8;
    let none = HashSet::new();
    transcripts(root)
        .unwrap_or_default()
        .into_iter()
        .take_while(|(at, _)| at.elapsed().is_ok_and(|e| e < age) || at.elapsed().is_err())
        .filter_map(|(_, path)| {
            let s = read_metadata(&path, &none)?;
            let last_request = last_request(&path, &s.id)?;
            Some(Work {
                project: s.project,
                title: s.title,
                last_request,
            })
        })
        .take(SESSIONS)
        .collect()
}

fn command(exe: &Path, id: &str) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args([
        "--resume",
        id,
        "--print",
        "--output-format",
        "json",
        "--safe-mode",
        "--tools",
        "",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--permission-mode",
        "dontAsk",
    ]);
    cmd
}

fn check_receipt(reply: &Value, id: &str) -> Result<()> {
    if reply["type"] == "result" && reply["subtype"] == "success" && reply["session_id"] == id && reply["is_error"] == false {
        Ok(())
    } else {
        Err(Failure::UnknownDelivery)
    }
}

pub(super) fn send(dest: &Session, text: &str) -> Result<()> {
    let current = list()?.into_iter().find(|s| s.id == dest.id).ok_or(Failure::Unavailable)?;
    if current.busy {
        return Err(Failure::Busy);
    }
    let mut cmd = command(&cli()?, &current.id);
    cmd.current_dir(home()?);
    let mut pipe = Pipe::start(&mut cmd, 90)?;
    let prompt = format!(
        "NamiBar: Please keep the following as a reference note only. Do not carry out any tasks. Acknowledge briefly.\n\n{text}\n"
    );
    pipe.write(prompt.as_bytes())?;
    drop(pipe.child.stdin.take());
    let reply = pipe.read().map_err(|_| Failure::UnknownDelivery)?;
    pipe.close();
    check_receipt(&reply, &current.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_newest_claude_code_of_the_desktop_app_is_found() {
        let root = std::env::temp_dir().join(format!("namibar-cli-{}", std::process::id()));
        assert_eq!(newest_bundled(&root), None);
        for dir in [r"2.1.99\claude.exe", r"2.1.358\30b9\claude.exe", r"2.2.0\half", r"notes\claude.exe"] {
            let file = root.join(dir);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "x").unwrap();
        }
        let found = newest_bundled(&root);
        let want = root.join("2.1.358").join("30b9").join("claude.exe");
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, Some(want), "a version still being downloaded is skipped");
    }
    #[test]
    fn claude_resume_requires_correct_session_and_no_tool_use() {
        let id = "0188f111-abcd-1234-aabc-aabc00000001";
        let cmd = command(Path::new("claude.exe"), id);
        let args: Vec<_> = cmd.get_args().collect();
        assert!(args.windows(2).any(|w| w[0] == "--resume" && w[1] == id));
        assert!(args.windows(2).any(|w| w[0] == "--tools" && w[1] == ""));
        assert!(!args.iter().any(|s| *s == "--continue"));
        let mut receipt = json!({"type":"result","subtype":"success","session_id":id,"is_error":false});
        assert!(check_receipt(&receipt, id).is_ok());
        assert!(check_receipt(&receipt, "another").is_err());
        receipt["is_error"] = json!(true);
        assert!(check_receipt(&receipt, id).is_err());
    }
    #[test]
    fn recent_work_keeps_only_what_the_user_typed() {
        let root = std::env::temp_dir().join(format!("namibar-work-{}", std::process::id()));
        let dir = root.join("projects").join("p");
        fs::create_dir_all(&dir).unwrap();
        let id = "0188f111-abcd-1234-aabc-aabc00000001";
        let lines = [
            json!({"type":"user","sessionId":id,"cwd":"C:\\Bao gia","message":{"role":"user","content":"Làm bảng\nbáo giá"}}),
            json!({"type":"user","sessionId":id,"message":{"role":"user","content":[{"type":"tool_result","content":"bí mật"}]}}),
            json!({"type":"user","sessionId":id,"isMeta":true,"message":{"role":"user","content":"meta"}}),
            json!({"type":"user","sessionId":id,"message":{"role":"user","content":"<command-name>/clear</command-name>"}}),
        ];
        let text: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        fs::write(dir.join(format!("{id}.jsonl")), text.join("\n")).unwrap();
        let work = work_since(&root, Duration::from_secs(60));
        let none = work_since(&root, Duration::ZERO);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(work.len(), 1);
        assert_eq!(
            (work[0].project.as_str(), work[0].last_request.as_str()),
            ("Bao gia", "Làm bảng báo giá")
        );
        assert!(none.is_empty());
    }
    #[test]
    fn a_status_file_counts_only_while_its_process_lives() {
        let root = std::env::temp_dir().join(format!("namibar-run-{}", std::process::id()));
        fs::create_dir_all(root.join("sessions")).unwrap();
        let v = json!({"pid":4321,"sessionId":"s","cwd":"C:\\Bao gia","startedAt":1_000_000,"status":"busy"});
        fs::write(root.join("sessions").join("4321.json"), v.to_string()).unwrap();
        fs::write(root.join("sessions").join("5.json"), "{cut").unwrap();
        let at = |ms: u64| (ms + 11_644_473_600_000) * 10_000;
        let live = running_in(&root, |_| at(999_000));
        let gone = running_in(&root, |_| 0);
        let reused = running_in(&root, |_| at(2_000_000));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!((live.len(), live[0].title.as_str()), (1, "Bao gia"));
        assert!(gone.is_empty() && reused.is_empty());
    }
    #[test]
    #[ignore = "reads installed Claude Code metadata only, no model call"]
    fn installed_claude_lists_sessions() {
        let rows = list().unwrap();
        assert!(!rows.is_empty());
        println!(
            "{} local Claude Code targets, {} open",
            rows.len(),
            rows.iter().filter(|s| s.busy).count()
        );
    }
}
