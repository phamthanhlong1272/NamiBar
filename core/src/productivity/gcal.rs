//! Lịch hẹn đọc từ Google Calendar qua "địa chỉ bí mật ở định dạng iCal": chỉ đọc.
//!
//! Google gửi cả lịch trong một tệp iCalendar (RFC 5545). Mô-đun này kiểm tra
//! liên kết, đọc tệp, trải các lịch lặp (crate `rrule`) và trộn kết quả vào danh
//! sách việc của một ngày. Việc tải tệp và đổi sang giờ của máy do lớp Windows lo.

use crate::datetime::{days_from_civil, days_in_month, Date, LocalDateTime};
use crate::todo::{DayEntry, DayMark, EntrySource, EntryState, ListColor, Todo};
use rrule::{RRule, RRuleSet, Tz, Unvalidated};
use std::collections::{HashMap, HashSet};

/// Màu của lịch hẹn trong danh sách và trên lưới tháng.
pub const EVENT_COLOR: ListColor = ListColor::Sky;
/// Liên kết dài hơn mức này chắc chắn không phải của Google.
const MAX_LINK: usize = 1024;
const MAX_TITLE: usize = 200;
/// Số lần lặp tối đa của một lịch trong khoảng được đọc.
const MAX_REPEATS: u16 = 2_000;
const DAY_S: i64 = 86_400;

// ---------------------------------------------------------------- liên kết

/// Liên kết iCal của Google Calendar trong `text`, đã đổi về `https`; `None` nếu
/// không phải. Chỉ nhận đúng máy chủ của Google để không tải nhầm từ nơi khác.
pub fn check_link(text: &str) -> Option<String> {
    let s = text.trim();
    let rest = ["https://", "webcal://"].iter().find_map(|p| s.strip_prefix(p))?;
    let path = rest.strip_prefix("calendar.google.com/calendar/ical/")?;
    let ok = s.len() <= MAX_LINK
        && path.ends_with("/basic.ics")
        && path.split('/').count() == 3
        && path.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/%@._-+#~".contains(&b))
        && !path.contains('#');
    ok.then(|| format!("https://calendar.google.com/calendar/ical/{path}"))
}

/// Địa chỉ của chủ lịch nằm trong liên kết, để nhận ra lời mời họ đã từ chối.
pub fn link_owner(link: &str) -> Option<String> {
    let id = link.split("/ical/").nth(1)?.split('/').next()?;
    Some(id.replace("%40", "@").to_lowercase())
}

/// Trang ngày `day` của Google Calendar trên trình duyệt.
pub fn day_url(day: Date) -> String {
    format!("https://calendar.google.com/calendar/r/day/{}/{}/{}", day.year, day.month, day.day)
}

// ---------------------------------------------------------------- tệp iCalendar

/// Một dòng `TÊN;THAM SỐ=…:giá trị`.
struct Line {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Line {
    fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// Dòng dài bị cắt xuống dòng và bắt đầu bằng khoảng trắng: nối lại.
fn unfold(ics: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in ics.lines() {
        match (l.strip_prefix([' ', '\t']), out.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => out.push(l.to_string()),
        }
    }
    out
}

fn parse_line(s: &str) -> Option<Line> {
    // Dấu `:` và `;` trong ngoặc kép thuộc về tham số.
    let mut parts = Vec::new();
    let (mut from, mut quoted, mut value) = (0, false, None);
    for (i, c) in s.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' | ':' if !quoted => {
                parts.push(&s[from..i]);
                from = i + 1;
                if c == ':' {
                    value = Some(&s[from..]);
                    break;
                }
            }
            _ => {}
        }
    }
    let mut parts = parts.into_iter();
    Some(Line {
        name: parts.next()?.to_ascii_uppercase(),
        value: value?.to_string(),
        params: parts
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| (k.to_ascii_uppercase(), v.trim_matches('"').to_string()))
            .collect(),
    })
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(c) => out.push(c),
                None => {}
            },
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_TITLE)
        .collect()
}

/// Mốc thời gian của một lịch: `at` là giây tính như thể giờ ghi trong tệp là UTC.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stamp {
    at: i64,
    zone: Zone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Zone {
    /// Cả ngày.
    Day,
    /// Không ghi múi giờ: giờ của máy.
    Floating,
    Named(Tz),
}

/// `20261228` hoặc `20261228T093000` (có thể kèm `Z`), dạng giây.
fn digits(s: &str) -> Option<(i64, bool)> {
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        let part = s.get(r)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let (y, m, d) = (num(0..4)? as i32, num(4..6)? as u8, num(6..8)? as u8);
    if !(1..=12).contains(&m) || !(1..=days_in_month(y, m)).contains(&d) {
        return None;
    }
    let day = days_from_civil(y, m, d) * DAY_S;
    match s.as_bytes().get(8) {
        None => Some((day, false)),
        Some(b'T') => {
            let (h, min, sec) = (num(9..11)?, num(11..13)?, num(13..15)?);
            (h < 24 && min < 60 && sec <= 60).then_some((day + h * 3600 + min * 60 + sec, true))
        }
        _ => None,
    }
}

fn stamp(l: &Line, value: &str, home: Option<Tz>) -> Option<Stamp> {
    let (at, timed) = digits(value)?;
    let zone = if !timed {
        Zone::Day
    } else if value.ends_with('Z') {
        Zone::Named(Tz::UTC)
    } else {
        match l.param("TZID") {
            // Tên múi giờ lạ (tệp nhập từ Outlook): dùng múi giờ của cả lịch.
            Some(id) => id
                .parse::<chrono_tz::Tz>()
                .ok()
                .map(Tz::from)
                .or(home)
                .map_or(Zone::Floating, Zone::Named),
            None => Zone::Floating,
        }
    };
    Some(Stamp { at, zone })
}

impl Stamp {
    /// Dạng `rrule` hiểu: cả ngày và giờ không múi được coi như UTC.
    fn date_time(self) -> Option<chrono::DateTime<Tz>> {
        use chrono::TimeZone;
        let naive = chrono::DateTime::from_timestamp(self.at, 0)?.naive_utc();
        match self.zone {
            // Giờ bị nhảy qua khi đổi giờ mùa hè: lấy giờ ngay sau đó.
            Zone::Named(tz) => tz
                .from_local_datetime(&naive)
                .earliest()
                .or_else(|| tz.from_local_datetime(&(naive + chrono::Duration::hours(1))).earliest()),
            _ => Tz::UTC.from_local_datetime(&naive).earliest(),
        }
    }

    /// Mốc để so khớp giữa các lần lặp của cùng một lịch.
    fn key(self) -> Option<i64> {
        self.date_time().map(|t| t.timestamp())
    }
}

/// `P1DT2H30M`, dạng giây.
fn duration(s: &str) -> Option<i64> {
    let (mut total, mut n) = (0i64, 0i64);
    for c in s.strip_prefix('+').unwrap_or(s).strip_prefix('P')?.chars() {
        let unit = match c {
            '0'..='9' => {
                n = n.checked_mul(10)?.checked_add(c as i64 - '0' as i64)?;
                continue;
            }
            'T' => continue,
            'W' => 7 * DAY_S,
            'D' => DAY_S,
            'H' => 3600,
            'M' => 60,
            'S' => 1,
            _ => return None,
        };
        total = total.checked_add(n.checked_mul(unit)?)?;
        n = 0;
    }
    Some(total)
}

#[derive(Default)]
struct Raw {
    uid: String,
    title: String,
    start: Option<Stamp>,
    end: Option<Stamp>,
    lasts: Option<i64>,
    rule: Option<String>,
    skipped: Vec<Stamp>,
    added: Vec<Stamp>,
    /// Lịch này thay cho một lần lặp của lịch cùng `uid`.
    replaces: Option<Stamp>,
    cancelled: bool,
    declined: bool,
}

/// Các lịch trong tệp; `None` nếu không phải tệp iCalendar.
fn raw_events(ics: &str, owner: Option<&str>) -> Option<Vec<Raw>> {
    let lines: Vec<Line> = unfold(ics.trim_start_matches('\u{feff}'))
        .iter()
        .filter_map(|l| parse_line(l))
        .collect();
    if !lines
        .first()
        .is_some_and(|l| l.name == "BEGIN" && l.value.eq_ignore_ascii_case("VCALENDAR"))
    {
        return None;
    }
    let home = lines
        .iter()
        .find(|l| l.name == "X-WR-TIMEZONE")
        .and_then(|l| l.value.parse::<chrono_tz::Tz>().ok())
        .map(Tz::from);
    let mut out = Vec::new();
    // Các khối đang mở; lời nhắc (VALARM) nằm trong lịch và bị bỏ qua.
    let mut open: Vec<String> = Vec::new();
    let mut now = Raw::default();
    for l in &lines {
        match l.name.as_str() {
            "BEGIN" => {
                open.push(l.value.to_ascii_uppercase());
                if open.last().is_some_and(|b| b == "VEVENT") {
                    now = Raw::default();
                }
            }
            "END" => {
                if open.pop().is_some_and(|b| b == "VEVENT") {
                    out.push(std::mem::take(&mut now));
                }
            }
            _ if open.last().is_none_or(|b| b != "VEVENT") => {}
            "UID" => now.uid = l.value.clone(),
            "SUMMARY" => now.title = unescape(&l.value),
            "DTSTART" => now.start = stamp(l, &l.value, home),
            "DTEND" => now.end = stamp(l, &l.value, home),
            "DURATION" => now.lasts = duration(&l.value),
            "RRULE" => now.rule = Some(l.value.clone()),
            "EXDATE" => now.skipped.extend(l.value.split(',').filter_map(|v| stamp(l, v, home))),
            "RDATE" => now.added.extend(l.value.split(',').filter_map(|v| stamp(l, v, home))),
            "RECURRENCE-ID" => now.replaces = stamp(l, &l.value, home),
            "STATUS" => now.cancelled = l.value.eq_ignore_ascii_case("CANCELLED"),
            "ATTENDEE" => {
                let who = l.value.to_lowercase();
                let me = owner.is_some_and(|o| who.strip_prefix("mailto:") == Some(o));
                if me && l.param("PARTSTAT").is_some_and(|p| p.eq_ignore_ascii_case("DECLINED")) {
                    now.declined = true;
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// Ngày kết thúc ghi thiếu giờ hoặc thiếu múi giờ là thứ `rrule` từ chối: viết lại
/// đầy đủ theo UTC (chỉ ngày thì tính đến hết ngày đó).
fn tidy_rule(rule: &str) -> String {
    rule.split(';')
        .map(|p| match p.split_once('=') {
            Some((k, v)) if k.eq_ignore_ascii_case("UNTIL") => match v.len() {
                8 => format!("UNTIL={v}T235959Z"),
                15 => format!("UNTIL={v}Z"),
                _ => p.to_string(),
            },
            _ => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Các lần xảy ra của `e` bắt đầu trong khoảng (giây UTC), sớm nhất trước.
fn starts(e: &Raw, start: Stamp, range: (i64, i64)) -> Vec<chrono::DateTime<Tz>> {
    let Some(first) = start.date_time() else {
        return Vec::new();
    };
    let inside = |t: &chrono::DateTime<Tz>| (range.0..range.1).contains(&t.timestamp());
    let rule = e.rule.as_ref().filter(|_| e.replaces.is_none());
    if rule.is_none() && e.added.is_empty() {
        return Some(first).filter(inside).into_iter().collect();
    }
    let edge = |t| chrono::DateTime::from_timestamp(t, 0).map(|t| t.with_timezone(&Tz::UTC));
    let times = |v: &[Stamp]| v.iter().filter_map(|s| s.date_time()).collect::<Vec<_>>();
    let (Some(from), Some(to)) = (edge(range.0), edge(range.1)) else {
        return Vec::new();
    };
    let mut set = RRuleSet::new(first).set_exdates(times(&e.skipped)).set_rdates(times(&e.added));
    match rule.map(|r| tidy_rule(r).parse::<RRule<Unvalidated>>().and_then(|r| r.validate(first))) {
        Some(Ok(r)) => set = set.rrule(r),
        // Không hiểu quy tắc lặp: vẫn giữ lần đầu.
        Some(Err(_)) | None => set = set.rdate(first),
    }
    set.after(from)
        .before(to)
        .all(MAX_REPEATS)
        .dates
        .into_iter()
        .filter(inside)
        .collect()
}

/// Một lịch hẹn trong một ngày. Lịch kéo dài nhiều ngày có một mục cho mỗi ngày.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Event {
    pub day: Date,
    /// Phút bắt đầu trong ngày; `None` là cả ngày.
    pub start: Option<u16>,
    /// Phút kết thúc trong ngày, tối đa 24:00; `None` khi kéo hết ngày.
    pub end: Option<u16>,
    pub title: String,
}

/// Đọc tệp của Google: các lịch hẹn từ ngày `from` trong `days` ngày, theo thứ tự
/// thời gian. `owner` là chủ lịch (bỏ qua lời mời họ đã từ chối); `to_local` đổi
/// giây UTC sang giờ của máy. `None` nếu nội dung không phải lịch.
pub fn read(ics: &str, owner: Option<&str>, from: Date, days: i64, to_local: &dyn Fn(i64) -> Option<LocalDateTime>) -> Option<Vec<Event>> {
    let raw = raw_events(ics, owner)?;
    let mut replaced: HashMap<&str, HashSet<i64>> = HashMap::new();
    for e in &raw {
        if let Some(k) = e.replaces.and_then(Stamp::key) {
            replaced.entry(&e.uid).or_default().insert(k);
        }
    }
    let last = from.add_days(days - 1);
    let mut out = Vec::new();
    for e in raw.iter().filter(|e| !e.cancelled && !e.declined) {
        let Some(start) = e.start else { continue };
        let default = if start.zone == Zone::Day { DAY_S } else { 0 };
        let lasts = match (e.end, start.date_time()) {
            (Some(end), Some(s)) => end.date_time().map_or(default, |t| t.timestamp() - s.timestamp()),
            _ => e.lasts.unwrap_or(default),
        }
        .max(default);
        // Dư một ngày mỗi đầu cho chênh lệch múi giờ; phần thừa bị bỏ khi chia ngày.
        let range = ((from.days() - 1) * DAY_S - lasts, (last.days() + 2) * DAY_S);
        let gone = replaced.get(e.uid.as_str()).filter(|_| e.replaces.is_none());
        for t in starts(e, start, range) {
            let at = t.timestamp();
            if gone.is_some_and(|g| g.contains(&at)) {
                continue;
            }
            split_days(e, start.zone, at, at + lasts, (from, last), to_local, &mut out);
        }
    }
    out.sort();
    out.dedup();
    Some(out)
}

/// Chia khoảng `at..until` (giây UTC) thành từng ngày của máy và thêm vào `out`.
fn split_days(
    e: &Raw,
    zone: Zone,
    at: i64,
    until: i64,
    (from, last): (Date, Date),
    to_local: &dyn Fn(i64) -> Option<LocalDateTime>,
    out: &mut Vec<Event>,
) {
    let local = |t: i64| match zone {
        // Chưa đổi múi giờ: ngày và phút nằm sẵn trong số giây.
        Zone::Day | Zone::Floating => Some((Date::from_days(t.div_euclid(DAY_S)), (t.rem_euclid(DAY_S) / 60) as u16)),
        Zone::Named(_) => to_local(t).map(|l| (Date::of(&l), l.minute_of_day() as u16)),
    };
    let (Some((first, start)), Some((mut end_day, mut end))) = (local(at), local(until)) else {
        return;
    };
    // Kết thúc đúng nửa đêm thuộc về ngày trước đó.
    if end == 0 && end_day > first {
        end_day = end_day.add_days(-1);
        end = 24 * 60;
    }
    let mut day = first.max(from);
    while day <= end_day.min(last) {
        let start = (zone != Zone::Day && day == first).then_some(start);
        out.push(Event {
            day,
            start,
            end: (zone != Zone::Day && day == end_day).then_some(end),
            title: e.title.clone(),
        });
        day = day.add_days(1);
    }
}

// ---------------------------------------------------------------- trộn với việc cần làm

/// Các lịch hẹn đã đọc, theo ngày và giờ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Calendar {
    events: Vec<Event>,
}

impl Calendar {
    /// `events` phải theo thứ tự như [`read`] trả về.
    pub fn new(events: Vec<Event>) -> Self {
        Self { events }
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Lịch hẹn của một ngày kèm vị trí của nó: cả ngày trước, rồi theo giờ.
    pub fn on(&self, day: Date) -> impl Iterator<Item = (usize, &Event)> {
        let from = self.events.partition_point(|e| e.day < day);
        self.events[from..]
            .iter()
            .enumerate()
            .map(move |(i, e)| (from + i, e))
            .take_while(move |(_, e)| e.day == day)
    }

    /// Ngày của lịch hẹn ở vị trí `at`.
    pub fn day_of(&self, at: usize) -> Option<Date> {
        self.events.get(at).map(|e| e.day)
    }

    /// Lịch hẹn có giờ gần nhất còn lại hôm nay.
    pub fn next(&self, now: &LocalDateTime) -> Option<&Event> {
        let minute = now.minute_of_day() as u16;
        self.on(Date::of(now))
            .map(|(_, e)| e)
            .find(|e| e.start.is_some_and(|s| s >= minute))
    }

    /// Danh sách của một ngày: việc cần làm cùng lịch hẹn. Quá hạn vẫn đứng đầu, rồi
    /// lịch cả ngày, rồi lịch và việc có giờ xen nhau.
    pub fn day_view<'a>(&'a self, todo: &'a Todo, day: Date, now: &LocalDateTime) -> Vec<DayEntry<'a>> {
        let today = Date::of(now);
        let mut out = todo.day_view(day, today);
        let mut at = out.iter().take_while(|e| matches!(e.state, EntryState::Overdue(_))).count();
        for (i, e) in self.on(day) {
            let ended = day < today || (day == today && e.end.is_some_and(|end| end <= now.minute_of_day() as u16));
            while e.start.is_some()
                && out.get(at).is_some_and(|t| {
                    matches!(t.state, EntryState::Open | EntryState::Projected) && t.time.is_some_and(|time| Some(time) < e.start)
                })
            {
                at += 1;
            }
            out.insert(
                at,
                DayEntry {
                    source: EntrySource::Event(i),
                    title: &e.title,
                    time: e.start,
                    color: EVENT_COLOR,
                    state: if ended { EntryState::Ended } else { EntryState::Open },
                },
            );
            at += 1;
        }
        out
    }

    /// Như `Todo::agenda`, kèm lịch hẹn.
    pub fn agenda<'a>(&'a self, todo: &'a Todo, now: &LocalDateTime, days: i64) -> Vec<(Date, Vec<DayEntry<'a>>)> {
        (0..days)
            .map(|n| Date::of(now).add_days(n))
            .map(|d| (d, self.day_view(todo, d, now)))
            .filter(|(_, e)| !e.is_empty())
            .collect()
    }

    /// Thêm chấm của lịch hẹn vào những ngày chưa có chấm của việc cần làm.
    pub fn mark(&self, marks: &mut [DayMark], first: Date) {
        for (n, m) in marks.iter_mut().enumerate() {
            if m.dot.is_none() && self.on(first.add_days(n as i64)).next().is_some() {
                m.dot = Some(EVENT_COLOR);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    /// Giờ Việt Nam: UTC+7 quanh năm.
    fn vn(t: i64) -> Option<LocalDateTime> {
        let t = t + 7 * 3600;
        let d = Date::from_days(t.div_euclid(DAY_S));
        let s = t.rem_euclid(DAY_S);
        Some(LocalDateTime {
            year: d.year,
            month: d.month,
            day: d.day,
            hour: (s / 3600) as u8,
            minute: (s / 60 % 60) as u8,
            second: 0,
        })
    }

    fn cal(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-TIMEZONE:Asia/Ho_Chi_Minh\r\n{body}END:VCALENDAR\r\n")
    }

    fn event(body: &str) -> String {
        format!("BEGIN:VEVENT\r\n{body}\r\nEND:VEVENT\r\n")
    }

    /// (tháng, ngày, giờ bắt đầu, giờ kết thúc, tên) trong 60 ngày từ 1/12/2026.
    fn seen(body: &str) -> Vec<(u8, u8, Option<u16>, Option<u16>, String)> {
        read(&cal(body), Some("nami@example.com"), day(2026, 12, 1), 60, &vn)
            .unwrap()
            .into_iter()
            .map(|e| (e.day.month, e.day.day, e.start, e.end, e.title))
            .collect()
    }

    fn at(m: u8, d: u8, start: u16, end: u16, title: &str) -> (u8, u8, Option<u16>, Option<u16>, String) {
        (m, d, Some(start), Some(end), title.into())
    }

    #[test]
    fn only_google_links_are_taken() {
        let good = "https://calendar.google.com/calendar/ical/nami%40example.com/private-0a1b/basic.ics";
        assert_eq!(check_link(&format!("  {good}\n")).as_deref(), Some(good));
        assert_eq!(check_link(&good.replace("https", "webcal")).as_deref(), Some(good));
        assert_eq!(link_owner(good).as_deref(), Some("nami@example.com"));
        for bad in [
            "",
            "https://calendar.google.com/calendar/u/0/r",
            "https://calendar.google.com/calendar/embed?src=nami",
            "http://calendar.google.com/calendar/ical/a/private-b/basic.ics",
            "https://calendar.google.com.evil.com/calendar/ical/a/private-b/basic.ics",
            "https://evil.com/calendar.google.com/calendar/ical/a/private-b/basic.ics",
            "https://calendar.google.com/calendar/ical/../x/basic.ics",
            "https://calendar.google.com/calendar/ical/a/private-b/basic.ics?x=1",
            "https://calendar.google.com/calendar/ical/a b/private-b/basic.ics",
        ] {
            assert_eq!(check_link(bad), None, "{bad}");
        }
    }

    #[test]
    fn one_time_events_land_on_the_local_day() {
        let body = event("DTSTART:20261227T180000Z\r\nDTEND:20261227T190000Z\r\nSUMMARY:Gọi cho bên in\\, chốt giá")
            + &event("DTSTART;TZID=Asia/Ho_Chi_Minh:20261228T093000\r\nDURATION:PT45M\r\nSUMMARY:Họp ngắn")
            + &event("DTSTART;TZID=\"Lạ: hoắc\":20261228T140000\r\nDTEND;TZID=\"Lạ: hoắc\":20261228T150000\r\nSUMMARY:Từ Outlook");
        assert_eq!(
            seen(&body),
            [
                at(12, 28, 60, 120, "Gọi cho bên in, chốt giá"),
                at(12, 28, 570, 615, "Họp ngắn"),
                at(12, 28, 840, 900, "Từ Outlook"),
            ]
        );
    }

    #[test]
    fn all_day_and_overnight_events_show_on_each_day() {
        let body = event("DTSTART;VALUE=DATE:20261230\r\nDTEND;VALUE=DATE:20270102\r\nSUMMARY:Nghỉ Tết")
            + &event("DTSTART;VALUE=DATE:20261224\r\nSUMMARY:Giáng sinh")
            + &event("DTSTART;TZID=Asia/Ho_Chi_Minh:20261226T220000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20261227T010000\r\nSUMMARY:Đêm")
            + &event("DTSTART;TZID=Asia/Ho_Chi_Minh:20261228T220000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20261229T000000\r\nSUMMARY:Tối");
        let all = |m, d, t: &str| (m, d, None, None, t.to_string());
        assert_eq!(
            seen(&body),
            [
                all(12, 24, "Giáng sinh"),
                (12, 26, Some(1320), None, "Đêm".into()),
                (12, 27, None, Some(60), "Đêm".into()),
                at(12, 28, 1320, 1440, "Tối"),
                all(12, 30, "Nghỉ Tết"),
                all(12, 31, "Nghỉ Tết"),
                all(1, 1, "Nghỉ Tết"),
            ]
        );
    }

    #[test]
    fn repeats_follow_the_rule_and_its_changes() {
        // Thứ Hai hằng tuần từ 2024: bỏ ngày 7, dời ngày 14 sang chiều 15, hủy ngày 21.
        let base =
            "UID:hop\r\nSUMMARY:Họp tuần\r\nDTSTART;TZID=Asia/Ho_Chi_Minh:20240101T090000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20240101T100000";
        let body = event(&format!(
            "{base}\r\nRRULE:FREQ=WEEKLY;UNTIL=20270104T020000Z;BYDAY=MO\r\nEXDATE;TZID=Asia/Ho_Chi_Minh:20261207T090000"
        )) + &event(
            "UID:hop\r\nSUMMARY:Họp tuần (dời)\r\nRECURRENCE-ID;TZID=Asia/Ho_Chi_Minh:20261214T090000\r\nDTSTART;TZID=Asia/Ho_Chi_Minh:20261215T140000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20261215T150000",
        ) + &event("UID:hop\r\nSTATUS:CANCELLED\r\nRECURRENCE-ID:20261221T020000Z\r\nDTSTART:20261221T020000Z");
        assert_eq!(
            seen(&body),
            [
                at(12, 15, 840, 900, "Họp tuần (dời)"),
                at(12, 28, 540, 600, "Họp tuần"),
                at(1, 4, 540, 600, "Họp tuần"),
            ]
        );
    }

    #[test]
    fn whole_day_repeats_and_loose_until_dates_work() {
        let body = event("DTSTART;VALUE=DATE:20200115\r\nRRULE:FREQ=YEARLY\r\nSUMMARY:Sinh nhật")
            + &event("DTSTART;VALUE=DATE:20261210\r\nRRULE:FREQ=DAILY;UNTIL=20261212\r\nSUMMARY:Khóa học")
            + &event("DTSTART:20261201T010000\r\nDTEND:20261201T020000\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=-1;COUNT=2\r\nSUMMARY:Chốt sổ");
        let days: Vec<_> = seen(&body).into_iter().map(|e| (e.0, e.1, e.2, e.4)).collect();
        let all = |m, d, t: &str| (m, d, None, t.to_string());
        assert_eq!(
            days[..3],
            [all(12, 10, "Khóa học"), all(12, 11, "Khóa học"), all(12, 12, "Khóa học")]
        );
        assert_eq!(days[3], (12, 31, Some(60), "Chốt sổ".into()));
        assert_eq!(days[4], all(1, 15, "Sinh nhật"));
        assert_eq!(days.len(), 5);
    }

    /// Họp theo giờ New York vẫn đúng khi bên đó đổi giờ mùa hè (8/3/2026).
    #[test]
    fn daylight_saving_abroad_moves_the_local_time() {
        let body =
            event("DTSTART;TZID=America/New_York:20260306T090000\r\nDTEND;TZID=America/New_York:20260306T093000\r\nRRULE:FREQ=WEEKLY;COUNT=2\r\nSUMMARY:Sync");
        let got = read(&cal(&body), None, day(2026, 3, 1), 30, &vn).unwrap();
        let times: Vec<_> = got.iter().map(|e| (e.day.day, e.start)).collect();
        assert_eq!(times, [(6, Some(21 * 60)), (13, Some(20 * 60))]);
    }

    #[test]
    fn declined_and_broken_events_are_left_out() {
        let time = "DTSTART:20261228T020000Z\r\nDTEND:20261228T030000Z";
        let body = event(&format!(
            "{time}\r\nSUMMARY:Từ chối\r\nATTENDEE;PARTSTAT=DECLINED;CN=\"Nami: a\":mailto:Na\r\n mi@example.com"
        )) + &event(&format!(
            "{time}\r\nSUMMARY:Người khác từ chối\r\nATTENDEE;PARTSTAT=DECLINED:mailto:b@example.com"
        )) + &event("DTSTART:hôm nay\r\nSUMMARY:Hỏng")
            + &event(&format!("{time}\r\nRRULE:FREQ=LINH TINH\r\nSUMMARY:Quy tắc lạ"))
            + &event(&format!(
                "{time}\r\nBEGIN:VALARM\r\nSUMMARY:Lời nhắc\r\nEND:VALARM\r\nSUMMARY:Có lời nhắc"
            ));
        let titles: Vec<_> = seen(&body).into_iter().map(|e| e.4).collect();
        assert_eq!(titles, ["Có lời nhắc", "Người khác từ chối", "Quy tắc lạ"]);
        assert_eq!(read("<html>Đăng nhập</html>", None, day(2026, 12, 1), 60, &vn), None);
        assert_eq!(read(&cal(""), None, day(2026, 12, 1), 60, &vn), Some(vec![]));
    }

    #[test]
    fn events_are_mixed_into_the_day() {
        let now = LocalDateTime {
            year: 2026,
            month: 12,
            day: 28,
            hour: 9,
            minute: 41,
            second: 0,
        };
        let today = Date::of(&now);
        let mut todo = Todo::default();
        todo.add("Việc cũ", Some(today.add_days(-1)), now);
        todo.add("Việc không giờ", Some(today), now);
        let ten = todo.add("Việc 10 giờ", Some(today), now).unwrap();
        todo.set_time(ten, Some(600));
        let e = |d: Date, start, end, title: &str| Event {
            day: d,
            start,
            end,
            title: title.into(),
        };
        let mut events = vec![
            e(today, None, None, "Cả ngày"),
            e(today, Some(480), Some(510), "Đã xong"),
            e(today, Some(600), Some(660), "Họp"),
            e(today, Some(900), Some(960), "Chiều"),
            e(today.add_days(2), Some(900), Some(960), "Ngày kia"),
        ];
        events.sort();
        let c = Calendar::new(events);
        let v = c.day_view(&todo, today, &now);
        let titles: Vec<_> = v.iter().map(|e| e.title).collect();
        assert_eq!(
            titles,
            ["Việc cũ", "Cả ngày", "Đã xong", "Họp", "Việc 10 giờ", "Chiều", "Việc không giờ"]
        );
        assert_eq!(v[2].state, EntryState::Ended);
        assert_eq!(v[1].state, EntryState::Open);
        assert_eq!(c.next(&now).unwrap().title, "Họp");
        let week = c.agenda(&todo, &now, 7);
        assert_eq!(week.iter().map(|(d, _)| d.day).collect::<Vec<_>>(), [28, 30]);
        let mut marks = todo.marks(today, 3, today);
        c.mark(&mut marks, today);
        assert_eq!(marks[1].dot, None);
        assert_eq!(marks[2].dot, Some(EVENT_COLOR));
        assert_eq!(Calendar::default().day_view(&todo, today, &now), todo.today_view(today));
    }
}
