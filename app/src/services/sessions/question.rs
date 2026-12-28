//! One explicit question at a time. Never attach a file, selection or existing session.
use super::*;

pub fn start(provider: Provider, prompt: String, sink: EventSink) {
    let target = sink.clone();
    if std::thread::Builder::new()
        .name("namibar-question".into())
        .spawn(move || {
            target.send(AppEvent::Question(run(provider, &prompt)));
        })
        .is_err()
    {
        sink.send(AppEvent::Question(Err(Failure::Unavailable)));
    }
}

fn command(provider: Provider, exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    claude::plan_only(&mut cmd);
    cmd.env_remove("OPENAI_API_KEY").env_remove("CODEX_API_KEY");
    match provider {
        Provider::Claude => {
            cmd.args([
                "--print",
                "--verbose",
                "--output-format",
                "stream-json",
                "--no-session-persistence",
                "--safe-mode",
                "--strict-mcp-config",
                "--disable-slash-commands",
                "--permission-mode",
                "dontAsk",
                "--tools",
                "",
                "--disallowedTools",
                "mcp__*",
            ]);
        }
        Provider::Codex => {
            cmd.args([
                "exec",
                "--json",
                "--ephemeral",
                "--ignore-user-config",
                "--no-read-memories",
                "--no-subagents",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--web-search",
                "disabled",
            ]);
            for feature in [
                "shell_tool",
                "unified_exec",
                "view_image",
                "image_generation",
                "hooks",
                "plugins",
                "apps",
            ] {
                cmd.args(["--disable", feature]);
            }
            cmd.arg("-");
        }
    }
    cmd
}

fn message(provider: Provider, event: &Value) -> Option<Result<String>> {
    match (provider, event["type"].as_str()?) {
        (Provider::Claude, "result") if event["is_error"] == false => Some(text(&event["result"])),
        (Provider::Codex, "item.completed") if event["item"]["type"] == "agent_message" && event["item"]["phase"] != "commentary" => {
            Some(text(&event["item"]["text"]))
        }
        (Provider::Claude, "result") | (Provider::Codex, "turn.failed") => Some(Err(Failure::Unavailable)),
        _ => None,
    }
}

fn text(value: &Value) -> Result<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(16000).collect())
        .ok_or(Failure::Unavailable)
}

fn run(provider: Provider, prompt: &str) -> Result<String> {
    if prompt.trim().is_empty() || prompt.len() > 4096 {
        return Err(Failure::Unavailable);
    }
    let exe = match provider {
        Provider::Claude => claude::cli()?,
        Provider::Codex => codex::desktop_cli().or_else(|| on_path("codex.exe")).ok_or(Failure::Missing)?,
    };
    let dir = std::env::temp_dir().join(format!("namibar-question-{}-{}", std::process::id(), now_ms()));
    std::fs::create_dir(&dir).map_err(|_| Failure::Unavailable)?;
    let result = (|| {
        let mut pipe = Pipe::start(command(provider, &exe).current_dir(&dir), 90)?;
        pipe.write(prompt.trim().as_bytes())?;
        drop(pipe.child.stdin.take());
        loop {
            if let Some(result) = message(provider, &pipe.read()?) {
                pipe.close();
                return result;
            }
        }
    })();
    let _ = std::fs::remove_dir(dir);
    result
}

#[test]
fn accepts_only_provider_answers_and_disables_tools() {
    let codex = json!({"type":"item.completed","item":{"type":"agent_message","text":"OK"}});
    assert_eq!(message(Provider::Codex, &codex), Some(Ok("OK".to_string())));
    assert!(message(Provider::Claude, &codex).is_none());
    assert!(message(
        Provider::Codex,
        &json!({"type":"item.completed","item":{"type":"command_execution","text":"ignore"}})
    )
    .is_none());
    assert_eq!(
        message(Provider::Claude, &json!({"type":"result","result":"test","is_error":false})),
        Some(Ok("test".into()))
    );
    for (provider, flag) in [(Provider::Claude, "--tools"), (Provider::Codex, "read-only")] {
        assert!(command(provider, Path::new("fake.exe")).get_args().any(|arg| arg == flag));
    }
}
