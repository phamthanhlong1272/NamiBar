use super::*;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Seek, SeekFrom};

fn cli() -> Result<PathBuf> {
    let mut paths = vec![home()?.join(r".local\bin\claude.exe")];
    if let Some(dir) = std::env::var_os("APPDATA") {
        paths.push(PathBuf::from(dir).join(r"npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe"));
    }
    paths
        .into_iter()
        .find(|p| p.is_file())
        .or_else(|| on_path("claude.exe"))
        .ok_or(Failure::Missing)
}

fn config_dir() -> Result<PathBuf> {
    Ok(std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or(home()?.join(".claude")))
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

pub(super) fn list() -> Result<Vec<Session>> {
    cli()?;
    let root = config_dir()?;
    let open = open_sessions(&root);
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
    let mut seen = HashSet::new();
    Ok(files
        .iter()
        .take(150)
        .filter_map(|(_, p)| read_metadata(p, &open))
        .filter(|s| seen.insert(s.id.clone()))
        .take(100)
        .collect())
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
