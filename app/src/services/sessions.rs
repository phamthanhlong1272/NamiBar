//! User-initiated note delivery. Only pipe data over stdin, never interpolate it in a shell.
use crate::events::{AppEvent, EventSink};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

pub mod assist;
mod claude;
mod codex;
mod limits;
mod native;
pub mod question;
pub mod watch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Provider {
    #[default]
    Codex,
    Claude,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub provider: Provider,
    pub id: String,
    pub title: String,
    pub project: String,
    pub busy: bool,
}

impl Session {
    pub fn short_id(&self) -> &str {
        self.id.get(self.id.len().saturating_sub(6)..).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Missing,
    /// The desktop app is there, but not yet the command line tool it downloads on first use.
    AppOnly,
    SignedOut,
    /// Codex runs on an API key or another service, which has no plan limits to ask for.
    OwnService,
    Unavailable,
    Busy,
    UnknownDelivery,
    Timeout,
}
type Result<T> = std::result::Result<T, Failure>;

#[derive(Clone, Debug)]
pub enum Reply {
    List(Provider, Result<Vec<Session>>),
    Sent(Result<()>),
}

fn dispatch(sink: EventSink, fallback: Reply, work: impl FnOnce() -> Reply + Send + 'static) {
    let target = sink.clone();
    if std::thread::Builder::new()
        .name("namibar-note".into())
        .spawn(move || {
            target.send(AppEvent::Sessions(work()));
        })
        .is_err()
    {
        sink.send(AppEvent::Sessions(fallback));
    }
}

pub fn load(provider: Provider, sink: EventSink) {
    dispatch(sink, Reply::List(provider, Err(Failure::Unavailable)), move || {
        let sessions = match provider {
            Provider::Codex => codex::list(),
            Provider::Claude => claude::list(),
        };
        Reply::List(provider, sessions)
    });
}

pub fn send(session: Session, text: String, sink: EventSink) {
    dispatch(sink, Reply::Sent(Err(Failure::Unavailable)), move || {
        let result = if !valid_id(&session.id) || text.trim().is_empty() || text.chars().count() > notchneik_core::notes::MAX_NOTE_CHARS {
            Err(Failure::Unavailable)
        } else if session.busy {
            Err(Failure::Busy)
        } else {
            match session.provider {
                Provider::Codex => codex::send(&session, text.trim()),
                Provider::Claude => claude::send(&session, text.trim()),
            }
        };
        Reply::Sent(result)
    });
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

fn display_title(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .take(160)
        .collect()
}

fn home() -> Result<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from).ok_or(Failure::Missing)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn on_path(file: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(file))
        .find(|p| p.is_file())
}

/// Everything a short command prints, or `None` when it takes longer than `secs`.
fn output(cmd: &mut Command, secs: u64) -> Option<String> {
    let mut child = cmd
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.take(256 * 1024).read_to_string(&mut text);
        let _ = tx.send(text);
    });
    let text = rx.recv_timeout(Duration::from_secs(secs)).ok();
    let _ = child.kill();
    let _ = child.wait();
    text
}

// Read newline-delimited messages on a bounded pipe. An unresponsive CLI cannot block the UI.
struct Pipe {
    child: Child,
    rx: Receiver<Value>,
    until: Instant,
}

impl Pipe {
    fn start(cmd: &mut Command, secs: u64) -> Result<Self> {
        let mut child = cmd
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Failure::Missing)?;
        let stdout = child.stdout.take().ok_or(Failure::Unavailable)?;
        let (tx, rx) = mpsc::sync_channel(8);
        let pipe = Self {
            child,
            rx,
            until: Instant::now() + Duration::from_secs(secs),
        };
        std::thread::Builder::new()
            .name("namibar-reply".into())
            .spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.take(32 * 1024 * 1024).lines().map_while(std::result::Result::ok) {
                    if let Ok(value) = serde_json::from_str::<Value>(&line) {
                        if tx.send(value).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(|_| Failure::Unavailable)?;
        Ok(pipe)
    }
    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let input = self.child.stdin.as_mut().ok_or(Failure::Unavailable)?;
        input.write_all(bytes).and_then(|_| input.flush()).map_err(|_| Failure::Unavailable)
    }
    fn read(&self) -> Result<Value> {
        self.rx
            .recv_timeout(self.until.saturating_duration_since(Instant::now()))
            .map_err(|err| match err {
                mpsc::RecvTimeoutError::Timeout => Failure::Timeout,
                _ => Failure::Unavailable,
            })
    }
    fn close(&mut self) {
        drop(self.child.stdin.take());
        let end = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < end {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ids_and_titles_are_safe_for_the_picker() {
        assert!(valid_id("0188f111-abcd-1234-aabc-aabc00000001"));
        assert!(!valid_id("--last"));
        assert!(!valid_id("0188f111-abcd-1234-aabc-aabc0000000&"));
        assert_eq!(display_title("  Họp\n  tháng\t 2\u{202e} "), "Họp tháng 2");
    }
}
