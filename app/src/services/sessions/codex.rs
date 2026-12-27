use super::*;
use windows::core::{w, PWSTR};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
use windows::Win32::Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily};

/// Desktop updates change the MSIX directory name. Locate the registered package at runtime.
fn desktop_cli() -> Option<PathBuf> {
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
                if v.get("error").is_some() || v.get("result").is_none() {
                    return Err(Failure::Unavailable);
                }
                return Ok(v["result"].take());
            }
        }
    }

    fn list(&mut self) -> Result<Vec<Session>> {
        let v = self.ask(
            "thread/list",
            json!({"limit":100,"archived":false,"sortKey":"updated_at",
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
