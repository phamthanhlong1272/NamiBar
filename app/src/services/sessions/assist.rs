//! One-shot Claude Code call that returns task suggestions as schema-checked JSON.
//! No tools, no MCP servers and no saved session: the reply is only ever data.
use super::{claude, home, watch, Failure, Pipe};
use crate::events::{AppEvent, EventSink};
use notchneik_core::agents::{claude_event_limits, AgentApp};
use notchneik_core::assist::{Input, SCHEMA};
use serde_json::Value;
use std::path::Path;
use std::process::Command;

const TIMEOUT_S: u64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistError {
    /// Claude Code is not installed.
    Missing,
    SignedOut,
    /// The account's usage limit is reached.
    Limit,
    Timeout,
    Unavailable,
}

impl From<Failure> for AssistError {
    fn from(f: Failure) -> Self {
        match f {
            Failure::Missing => Self::Missing,
            Failure::Timeout => Self::Timeout,
            _ => Self::Unavailable,
        }
    }
}

/// `split` tells the receiver which request this answers.
#[derive(Clone, Debug)]
pub struct AssistReply {
    pub split: bool,
    pub result: Result<Value, AssistError>,
}

pub fn ask(input: Input, sink: EventSink) {
    let split = !input.wants_sessions();
    let target = sink.clone();
    let spawned = std::thread::Builder::new().name("namibar-assist".into()).spawn(move || {
        let result = run(input, &target);
        target.send(AppEvent::Assist(AssistReply { split, result }));
    });
    if spawned.is_err() {
        sink.send(AppEvent::Assist(AssistReply {
            split,
            result: Err(AssistError::Unavailable),
        }));
    }
}

fn run(mut input: Input, sink: &EventSink) -> Result<Value, AssistError> {
    let exe = claude::cli()?;
    if input.wants_sessions() {
        input.recent_claude_sessions = claude::recent_work();
    }
    let data = serde_json::to_vec(&input).map_err(|_| AssistError::Unavailable)?;
    let mut cmd = command(&exe, &input.instructions());
    cmd.current_dir(home()?);
    let mut pipe = Pipe::start(&mut cmd, TIMEOUT_S)?;
    pipe.write(&data)?;
    drop(pipe.child.stdin.take());
    let reply = loop {
        let line = pipe.read()?;
        if line["type"] == "rate_limit_event" {
            // Comes along with every answer: a free reading of the plan's limits.
            let limits = claude_event_limits(&line);
            if !limits.is_empty() {
                sink.send(AppEvent::Agents(watch::Reply::Limits(AgentApp::Claude, Ok(limits))));
            }
        } else if line["type"] == "result" {
            break line;
        }
    };
    pipe.close();
    parse(reply)
}

fn command(exe: &Path, instructions: &str) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args([
        "--print",
        "--output-format",
        "stream-json",
        "--verbose",
        "--no-session-persistence",
        "--safe-mode",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--permission-mode",
        "dontAsk",
        "--disallowedTools",
        "mcp__*",
        "--tools",
        "",
        "--model",
        "haiku",
        "--system-prompt",
        instructions,
        "--json-schema",
        SCHEMA,
    ]);
    // Use the signed-in Claude plan. An API key left in the environment would be billed per call.
    cmd.env_remove("ANTHROPIC_API_KEY").env_remove("ANTHROPIC_AUTH_TOKEN");
    cmd
}

fn parse(mut reply: Value) -> Result<Value, AssistError> {
    if reply["is_error"] != false || reply["subtype"] != "success" {
        let text = reply["result"].as_str().unwrap_or("").to_lowercase();
        return Err(match reply["api_error_status"].as_u64() {
            Some(401) => AssistError::SignedOut,
            Some(429) => AssistError::Limit,
            _ if text.contains("/login") || text.contains("not logged in") => AssistError::SignedOut,
            _ if text.contains("limit") => AssistError::Limit,
            _ => AssistError::Unavailable,
        });
    }
    let out = reply["structured_output"].take();
    if out.is_object() {
        return Ok(out);
    }
    reply["result"]
        .as_str()
        .and_then(|s| serde_json::from_str(s).ok())
        .ok_or(AssistError::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_call_has_no_tools_no_saved_session_and_no_api_key() {
        let cmd = command(Path::new("claude.exe"), "x");
        let args: Vec<_> = cmd.get_args().collect();
        assert!(args.windows(2).any(|w| w[0] == "--tools" && w[1] == ""));
        assert!(args.windows(2).any(|w| w[0] == "--disallowedTools" && w[1] == "mcp__*"));
        for flag in ["--no-session-persistence", "--safe-mode", "--strict-mcp-config"] {
            assert!(args.iter().any(|a| *a == flag));
        }
        assert!(cmd.get_envs().any(|(k, v)| k == "ANTHROPIC_API_KEY" && v.is_none()));
    }

    #[test]
    fn replies_and_errors_are_told_apart() {
        let ok = json!({"is_error": false, "subtype": "success", "result": "", "structured_output": {"tasks": []}});
        assert_eq!(parse(ok).unwrap(), json!({"tasks": []}));
        let text = json!({"is_error": false, "subtype": "success", "result": "{\"tasks\":[]}"});
        assert_eq!(parse(text).unwrap(), json!({"tasks": []}));
        let out = json!({"is_error": true, "subtype": "success", "result": "Not logged in · Please run /login"});
        assert_eq!(parse(out), Err(AssistError::SignedOut));
        let limit = json!({"is_error": true, "subtype": "success", "api_error_status": 429, "result": ""});
        assert_eq!(parse(limit), Err(AssistError::Limit));
        assert_eq!(parse(json!({"result": "hi"})), Err(AssistError::Unavailable));
    }
}
