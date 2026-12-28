//! How much of the Claude and Codex plans is used. The installed tools are asked with their own
//! sign-in: no token is read here and no model is called.
use super::{claude, codex, home, Failure, Pipe, Result};
use notchneik_core::agents::{claude_saved_limits, claude_text_limits, codex_limits, AgentApp, Limit};
use serde::Deserialize;
use serde_json::{json, Value};
use std::process::Command;

/// A reading younger than this is not asked for again.
const FRESH_MS: i64 = 5 * 60_000;

pub fn read(app: AgentApp) -> Result<Vec<Limit>> {
    let limits = match app {
        AgentApp::Claude => claude_limits()?,
        AgentApp::Codex => match codex::rate_limits() {
            Ok(v) => codex_limits(&v),
            Err(e @ (Failure::Unavailable | Failure::Timeout | Failure::OwnService)) => codex::logged_limits().ok_or(e)?,
            Err(e) => return Err(e),
        },
    };
    if limits.is_empty() {
        return Err(Failure::Unavailable);
    }
    Ok(limits)
}

/// The only field read from Claude Code's own settings file.
#[derive(Deserialize)]
struct Saved {
    #[serde(rename = "cachedUsageUtilization", default)]
    usage: Value,
}

fn saved() -> Option<(Vec<Limit>, i64)> {
    let file = std::fs::File::open(claude::settings_file().ok()?).ok()?;
    let s: Saved = serde_json::from_reader(std::io::BufReader::new(file)).ok()?;
    claude_saved_limits(&json!({ "cachedUsageUtilization": s.usage }))
}

fn claude_limits() -> Result<Vec<Limit>> {
    let exe = claude::cli()?;
    // Signed out, `/usage` has nothing to say, and the last reading belongs to nobody.
    if claude::signed_in(&exe) == Some(false) {
        return Err(Failure::SignedOut);
    }
    let before = saved();
    if let Some((limits, at)) = &before {
        if super::now_ms() - at < FRESH_MS {
            return Ok(limits.clone());
        }
    }
    let mut cmd = Command::new(exe);
    // `/usage` is answered by the tool itself. Should an old version take it for a question,
    // there are no tools to use and the smallest model answers.
    cmd.args([
        "--print",
        "/usage",
        "--output-format",
        "json",
        "--no-session-persistence",
        "--strict-mcp-config",
        "--tools",
        "",
        "--model",
        "haiku",
    ]);
    claude::plan_only(&mut cmd);
    cmd.current_dir(home()?);
    let mut pipe = Pipe::start(&mut cmd, 30)?;
    drop(pipe.child.stdin.take());
    let reply = pipe.read();
    pipe.close();
    // The saved reading also has the reset times; the text has only the shares.
    match saved().filter(|(_, at)| before.is_none_or(|(_, old)| *at > old)) {
        Some((limits, _)) => Ok(limits),
        None => Ok(claude_text_limits(reply?["result"].as_str().unwrap_or(""))),
    }
}
