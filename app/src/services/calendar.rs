//! Đọc Google Calendar qua liên kết iCal riêng của người dùng, mỗi 10 phút. Chỉ tải
//! về, không gửi gì lên. Liên kết là bí mật: không bao giờ ghi vào nhật ký.

use crate::events::{AppEvent, EventSink};
use crate::services::http::{self, Client};
use notchneik_core::datetime::{Date, LocalDateTime};
use notchneik_core::gcal::{self, Event};
use std::hash::{Hash, Hasher};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::Duration;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::Time::{GetTimeZoneInformationForYear, SystemTimeToTzSpecificLocalTime, TIME_ZONE_INFORMATION};

const REFRESH_EVERY: Duration = Duration::from_secs(10 * 60);
const RETRY_AFTER: Duration = Duration::from_secs(60);
/// Google từ chối liên kết: chỉ thử lại thưa thớt.
const REFUSED_AFTER: Duration = Duration::from_secs(60 * 60);
const TIMEOUT: Duration = Duration::from_secs(40);
/// Google gửi cả lịch, gồm mọi năm trước.
const MAX_BYTES: u64 = 32 * 1024 * 1024;
const USER_AGENT: &str = concat!("NotchNeik/", env!("CARGO_PKG_VERSION"), " (Windows; Calendar)");
/// Khoảng được giữ lại quanh hôm nay.
const DAYS_BACK: i64 = 62;
const DAYS_AHEAD: i64 = 400;

/// Kết quả của một lần đọc.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Read(Vec<Event>),
    /// Vẫn như lần trước.
    Same,
    /// Không có mạng hoặc máy chủ đang bận: sẽ thử lại.
    Offline,
    /// Liên kết không còn dùng được.
    Refused,
}

enum Msg {
    Refresh,
    Shutdown,
}

pub struct CalendarService {
    /// Liên kết đã khóa mà dịch vụ này đang đọc, để biết khi nào phải thay.
    pub sealed: String,
    tx: Sender<Msg>,
    thread: Option<JoinHandle<()>>,
}

impl CalendarService {
    pub fn start(sink: EventSink, sealed: String) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let mine = sealed.clone();
        let thread = std::thread::Builder::new()
            .name("notchneik-calendar".into())
            .spawn(move || worker_main(sink, rx, mine))?;
        Ok(Self {
            sealed,
            tx,
            thread: Some(thread),
        })
    }

    pub fn refresh(&self) {
        let _ = self.tx.send(Msg::Refresh);
    }
}

impl Drop for CalendarService {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Giây UTC sang giờ của máy, theo quy tắc giờ mùa hè của chính năm đó.
fn to_local(t: i64) -> Option<LocalDateTime> {
    let day = Date::from_days(t.div_euclid(86_400));
    let s = t.rem_euclid(86_400);
    let utc = SYSTEMTIME {
        wYear: u16::try_from(day.year).ok()?,
        wMonth: day.month as u16,
        wDay: day.day as u16,
        wHour: (s / 3600) as u16,
        wMinute: (s / 60 % 60) as u16,
        wSecond: (s % 60) as u16,
        ..Default::default()
    };
    let mut zone = TIME_ZONE_INFORMATION::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        GetTimeZoneInformationForYear(utc.wYear, None, &mut zone).ok()?;
        SystemTimeToTzSpecificLocalTime(Some(&zone), &utc, &mut local).ok()?;
    }
    Some(LocalDateTime {
        year: local.wYear as i32,
        month: local.wMonth as u8,
        day: local.wDay as u8,
        hour: local.wHour as u8,
        minute: local.wMinute as u8,
        second: local.wSecond as u8,
    })
}

/// Một câu trả lời của máy chủ thành kết quả; `last` là dấu của nội dung lần trước.
fn judge(status: u16, body: &[u8], owner: Option<&str>, today: Date, last: &mut Option<u64>) -> News {
    match status {
        200 => {}
        400..=499 if status != 408 && status != 429 => return News::Refused,
        _ => return News::Offline,
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    // Sang ngày mới thì khoảng được giữ cũng dời.
    (body, today).hash(&mut h);
    let mark = Some(h.finish());
    if *last == mark {
        return News::Same;
    }
    let text = String::from_utf8_lossy(body);
    match gcal::read(&text, owner, today.add_days(-DAYS_BACK), DAYS_BACK + DAYS_AHEAD, &to_local) {
        Some(events) => {
            *last = mark;
            News::Read(events)
        }
        // Trang đăng nhập hoặc trang lỗi thay vì lịch.
        None => News::Refused,
    }
}

fn worker_main(sink: EventSink, rx: mpsc::Receiver<Msg>, sealed: String) {
    crate::services::background_thread();
    let _com = http::MtaGuard::new();
    // Tệp cài đặt chép từ máy khác không mở được: người dùng cần dán lại liên kết.
    let link = crate::platform::secret::open(&sealed).and_then(|l| gcal::check_link(&l));
    let owner = link.as_deref().and_then(gcal::link_owner);
    let mut last = None;
    loop {
        let news = match (&link, Client::new(USER_AGENT)) {
            (None, _) => News::Refused,
            (Some(link), Ok(client)) => match client.get_bytes(link, TIMEOUT, MAX_BYTES) {
                Ok((status, body)) => {
                    let today = Date::of(&crate::clock::local_now());
                    let news = judge(status, &body, owner.as_deref(), today, &mut last);
                    if matches!(news, News::Offline | News::Refused) {
                        crate::pwarn!("calendar: not read (HTTP {status}, {} bytes)", body.len());
                    }
                    news
                }
                Err(e) => {
                    // Chỉ ghi loại lỗi: lời của Windows có thể nhắc lại địa chỉ.
                    let kind = match e {
                        http::FetchError::Timeout => "timed out",
                        http::FetchError::Network(_) => "network",
                        http::FetchError::Other(_) => "other",
                    };
                    crate::pwarn!("calendar: download failed ({kind})");
                    News::Offline
                }
            },
            (_, Err(e)) => {
                crate::pwarn!("calendar: no HTTP client ({e})");
                News::Offline
            }
        };
        let wait = match news {
            News::Offline => RETRY_AFTER,
            News::Refused => REFUSED_AFTER,
            _ => REFRESH_EVERY,
        };
        sink.send(AppEvent::Calendar {
            sealed: sealed.clone(),
            news,
        });
        match rx.recv_timeout(wait) {
            Ok(Msg::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(Msg::Refresh) | Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_judged() {
        let today = Date {
            year: 2026,
            month: 12,
            day: 28,
        };
        let ics = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261228\r\nSUMMARY:A\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let mut last = None;
        let ask = |status, body: &[u8], today, last: &mut Option<u64>| judge(status, body, None, today, last);
        let News::Read(v) = ask(200, ics, today, &mut last) else {
            panic!("the calendar is read");
        };
        assert_eq!((v.len(), v[0].title.as_str(), v[0].day), (1, "A", today));
        assert_eq!(ask(200, ics, today, &mut last), News::Same);
        assert_eq!(ask(503, b"", today, &mut last), News::Offline);
        assert_eq!(ask(429, b"", today, &mut last), News::Offline);
        assert_eq!(ask(404, b"", today, &mut last), News::Refused);
        assert_eq!(ask(200, b"<html>", today, &mut last), News::Refused);
        assert!(
            matches!(ask(200, ics, today.add_days(1), &mut last), News::Read(_)),
            "a new day reads again"
        );
    }

    #[test]
    fn utc_becomes_the_time_of_this_pc() {
        let now = crate::clock::unix_now();
        let (got, want) = (to_local(now).unwrap(), crate::clock::local_now());
        let minutes = |t: &LocalDateTime| Date::of(t).days() * 1440 + t.minute_of_day() as i64;
        assert!((minutes(&got) - minutes(&want)).abs() <= 1, "{got:?} {want:?}");
    }
}
