//! Sổ tính: mỗi dòng một phép tính, có tên gọi, đơn vị, tiền tệ và ngày tháng.
//!
//! ```text
//! tiền nhà = 5 triệu
//! tiền nhà / 3 + 10%
//! 250 km sang dặm
//! 31/12/2026 - hôm nay
//! ```
//!
//! Phần tính một dòng phỏng theo `src/search/calc.rs` của PixelPerch (MIT, xem
//! LICENSE); ý tưởng sổ nhiều dòng theo QNotch. Nhận số viết kiểu Việt Nam lẫn
//! kiểu Anh; "a + 10%" cộng thêm 10% của a.

use crate::datetime::{days_in_month, Date};
use crate::i18n::is_en;
use crate::units::{self, Dim, Unit};
use std::collections::BTreeMap;

/// Dòng dài nhất được tính.
pub const MAX_INPUT: usize = 120;
const PLACES: usize = 10;

/// Tỷ giá: một đô la Mỹ đổi được bao nhiêu, theo mã tiền ("VND").
pub type Rates = BTreeMap<String, f64>;

/// Tỷ giá trong câu trả lời của `open.er-api.com/v6/latest/USD`: chỉ giữ các
/// loại tiền sổ tính biết. Kèm thời điểm (giây Unix) có tỷ giá mới.
pub fn parse_rates(json: &str) -> Option<(Rates, i64)> {
    #[derive(serde::Deserialize)]
    struct Reply {
        result: String,
        base_code: String,
        time_next_update_unix: i64,
        rates: Rates,
    }
    let mut r: Reply = serde_json::from_str(json).ok()?;
    if r.result != "success" || r.base_code != "USD" {
        return None;
    }
    r.rates
        .retain(|code, rate| rate.is_finite() && *rate > 0.0 && units::currencies().any(|c| c == code));
    (r.rates.len() > 1).then_some((r.rates, r.time_next_update_unix))
}

/// Một kết quả, kèm đơn vị của nó.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    /// Một lượng, tính bằng chính đơn vị đó.
    Of(f64, &'static Unit),
    Day(Date),
}

impl Value {
    /// Để đọc: "1.500 km", "31/12/2026".
    pub fn shown(self) -> String {
        match self {
            Value::Number(n) => shown(n),
            Value::Of(n, u) => format!("{} {}", grouped(n, u.places()), u.shown()),
            Value::Day(d) => format!("{:02}/{:02}/{}", d.day, d.month, d.year),
        }
    }

    /// Để dán vào Excel: chỉ con số, không phân nhóm, dấu thập phân của Windows.
    pub fn for_pasting(self, decimal: char) -> String {
        match self {
            Value::Number(n) => for_pasting(n, decimal),
            Value::Of(n, u) => plain(n, u.places()).replace('.', &decimal.to_string()),
            Value::Day(_) => self.shown(),
        }
    }

    /// Số tiền Việt Nam có thể đọc thành chữ: số trơn hoặc tiền đồng.
    pub fn dong(self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(n),
            Value::Of(n, u) if u.dim == Dim::Money && u.label == "VND" => Some(n),
            _ => None,
        }
    }
}

/// Kết quả của một dòng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Line {
    /// Dòng trống, ghi chú, hoặc chưa thành phép tính.
    Nothing,
    Answer(Value),
    /// Tính được nếu có tỷ giá.
    NeedsRates,
}

/// Tính cả sổ từ trên xuống. Tên đặt ở dòng trên dùng được ở dòng dưới; "tổng"
/// cộng các kết quả phía trên cho tới dòng trống gần nhất.
pub fn sheet(text: &str, today: Date, rates: Option<&Rates>) -> Vec<Line> {
    let mut names = BTreeMap::new();
    let mut above: Vec<Value> = Vec::new();
    text.lines()
        .map(|line| {
            if line.trim().is_empty() {
                above.clear();
                return Line::Nothing;
            }
            let (name, formula) = match line.split_once('=') {
                Some((n, f)) => (name_of(n), f),
                None => (None, line),
            };
            if line.contains('=') && name.is_none() {
                return Line::Nothing;
            }
            let total = is_total(formula);
            let done = if total {
                sum(&above, rates)
            } else {
                Sum::new(formula, &names, today, rates).and_then(Sum::whole)
            };
            match done {
                Ok(v) => {
                    if total {
                        above.clear();
                    }
                    above.push(v);
                    if let Some(name) = name {
                        names.insert(name, v);
                    }
                    Line::Answer(v)
                }
                Err(Fail::Rates) => Line::NeedsRates,
                Err(Fail::Not) => Line::Nothing,
            }
        })
        .collect()
}

/// Một dòng gõ vào ô tìm kiếm: kết quả nếu nó thật sự là phép tính hoặc phép
/// đổi. Số trơn, chữ, tên tệp, ngày tháng và số điện thoại không có kết quả.
pub fn quick(text: &str, today: Date, rates: Option<&Rates>) -> Option<Value> {
    let text = text.trim().trim_end_matches('=').trim_end();
    if !text.chars().any(|c| c.is_ascii_digit()) || looks_like_a_code(text) {
        return None;
    }
    let names = BTreeMap::new();
    let mut s = Sum::new(text, &names, today, rates).ok()?;
    let v = s.conversion().ok()?;
    (s.at_end() && s.worked).then_some(v)
}

/// "0912-345-678", "2026-12-27", "28/12": số nối bằng gạch, không phải phép tính.
fn looks_like_a_code(text: &str) -> bool {
    if text.contains(char::is_whitespace) || !text.chars().all(|c| c.is_ascii_digit() || "-/.+()".contains(c)) {
        return false;
    }
    let parts: Vec<&str> = text.split(['-', '/', '(', ')', '+']).filter(|p| !p.is_empty()).collect();
    let zero_first = parts.iter().any(|p| p.len() > 1 && p.starts_with('0') && !p.contains('.'));
    let dashes = text.matches('-').count() >= 2 && !text.contains(['/', '+', '(']);
    let slashes = text.matches('/').count() >= 2 && !text.contains(['-', '+', '(']);
    // "+84-912-345"
    let phone = text.starts_with('+') && text.contains('-');
    zero_first || dashes || slashes || phone
}

/// Tên đặt cho một dòng: viết thường, cách nhau một dấu cách, bắt đầu bằng chữ.
fn name_of(text: &str) -> Option<String> {
    let name = text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let ok = name.chars().next().is_some_and(char::is_alphabetic)
        && name.chars().count() <= 40
        && name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '_' || is_mark(c));
    ok.then_some(name)
}

/// Dấu tiếng Việt viết rời (macOS và vài bộ gõ).
fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36F}').contains(&c)
}

fn is_total(text: &str) -> bool {
    matches!(text.trim().to_lowercase().as_str(), "tổng" | "tổng cộng" | "total" | "sum")
}

fn sum(all: &[Value], rates: Option<&Rates>) -> Result<Value, Fail> {
    let (first, rest) = all.split_first().ok_or(Fail::Not)?;
    rest.iter().try_fold(*first, |a, b| add(a, *b, 1.0, rates))
}

/// Vì sao không có kết quả.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fail {
    Not,
    Rates,
}

type Answer = Result<Value, Fail>;

/// Tối đa `places` chữ số thập phân, bỏ số 0 thừa, dấu chấm thập phân.
fn plain(v: f64, places: usize) -> String {
    let text = format!("{v:.places$}");
    let text = if places == 0 {
        text.as_str()
    } else {
        text.trim_end_matches('0').trim_end_matches('.')
    };
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// Số để dán vào Excel: không phân nhóm, dùng dấu thập phân của Windows.
pub fn for_pasting(v: f64, decimal: char) -> String {
    plain(v, PLACES).replace('.', &decimal.to_string())
}

/// Số để đọc: phân nhóm ba chữ số theo ngôn ngữ giao diện.
pub fn shown(v: f64) -> String {
    grouped(v, PLACES)
}

fn grouped(v: f64, places: usize) -> String {
    let (group, decimal) = if is_en() { (',', '.') } else { ('.', ',') };
    let text = plain(v, places);
    let (sign, digits) = text.strip_prefix('-').map_or(("", text.as_str()), |d| ("-", d));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(group);
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push(decimal);
        out.push_str(part);
    }
    out
}

/// Đọc một số viết theo kiểu Việt Nam (1.200.000,5) hoặc kiểu Anh (1,200,000.5).
/// Một dấu duy nhất đứng trước đúng ba chữ số là dấu phân nhóm ("1.500" là một
/// nghìn rưỡi), trừ khi phần trước là 0 hoặc dài hơn ba chữ số.
fn number(token: &str) -> Option<f64> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let ungrouped = |s: &str, sep: char| {
        let mut parts = s.split(sep);
        let first = parts.next().unwrap_or("");
        (digits(first) && first.len() <= 3 && parts.all(|p| digits(p) && p.len() == 3)).then(|| s.replace(sep, ""))
    };
    let dots = token.matches('.').count();
    let commas = token.matches(',').count();
    let text = match (dots, commas) {
        (0, 0) => digits(token).then(|| token.to_string())?,
        (d, c) if d > 0 && c > 0 => {
            let decimal = if token.rfind('.') > token.rfind(',') { '.' } else { ',' };
            let (whole, part) = token.rsplit_once(decimal)?;
            let whole = ungrouped(whole, if decimal == '.' { ',' } else { '.' })?;
            digits(part).then(|| format!("{whole}.{part}"))?
        }
        (d, c) => {
            let sep = if d > 0 { '.' } else { ',' };
            if d + c > 1 {
                ungrouped(token, sep)?
            } else {
                let (whole, part) = token.split_once(sep)?;
                if !digits(whole) || !digits(part) {
                    return None;
                }
                if part.len() == 3 && whole.len() <= 3 && !whole.starts_with('0') {
                    format!("{whole}{part}")
                } else {
                    format!("{whole}.{part}")
                }
            }
        }
    };
    text.parse().ok()
}

fn finite(v: Value) -> Answer {
    match v {
        Value::Number(n) | Value::Of(n, _) if !n.is_finite() => Err(Fail::Not),
        v => Ok(v),
    }
}

/// `n` đơn vị `from` là bao nhiêu `to`.
fn convert(n: f64, from: &Unit, to: &Unit, rates: Option<&Rates>) -> Result<f64, Fail> {
    if from.dim != to.dim {
        return Err(Fail::Not);
    }
    if from == to {
        return Ok(n);
    }
    if from.dim != Dim::Money {
        return Ok((n * from.factor + from.offset - to.offset) / to.factor);
    }
    let per_dollar = |u: &Unit| rates.and_then(|r| r.get(u.label)).copied().filter(|r| *r > 0.0).ok_or(Fail::Rates);
    Ok(n / per_dollar(from)? * per_dollar(to)?)
}

/// `a + sign * b`. Số trơn nhận đơn vị của bên kia; ngày cộng số trơn là cộng ngày.
fn add(a: Value, b: Value, sign: f64, rates: Option<&Rates>) -> Answer {
    use Value::*;
    finite(match (a, b) {
        (Number(a), Number(b)) => Number(a + sign * b),
        (Of(a, u), Number(b)) => Of(a + sign * b, u),
        (Number(a), Of(b, u)) => Of(a + sign * b, u),
        (Of(a, u), Of(b, w)) => Of(a + sign * convert(b, w, u, rates)?, u),
        (Day(a), Day(b)) if sign < 0.0 => Of((a.days() - b.days()) as f64, units::day()),
        (Day(d), Number(n)) => later(d, sign * n)?,
        (Day(d), Of(n, u)) if u.dim == Dim::Time => later(d, sign * convert(n, u, units::day(), rates)?)?,
        (Number(n), Day(d)) if sign > 0.0 => later(d, n)?,
        (Of(n, u), Day(d)) if sign > 0.0 && u.dim == Dim::Time => later(d, convert(n, u, units::day(), rates)?)?,
        _ => return Err(Fail::Not),
    })
}

/// Chỉ cộng trọn ngày, trong khoảng năm có bốn chữ số.
fn later(d: Date, days: f64) -> Answer {
    if days.fract() != 0.0 || days.abs() > 4_000_000.0 {
        return Err(Fail::Not);
    }
    let to = d.add_days(days as i64);
    (1000..=9999).contains(&to.year).then_some(Value::Day(to)).ok_or(Fail::Not)
}

/// Đọc phép tính từ trái sang phải; mỗi tầng ưu tiên cao hơn tầng trước.
struct Sum<'a> {
    /// Chữ thường, để so với tên và đơn vị.
    chars: Vec<char>,
    at: usize,
    depth: u8,
    /// Số hạng vừa đọc chỉ là một tỷ lệ phần trăm ("10%").
    percent: bool,
    /// Đã tính hoặc đổi thứ gì đó, không chỉ đọc một số.
    worked: bool,
    names: &'a BTreeMap<String, Value>,
    today: Date,
    rates: Option<&'a Rates>,
}

impl<'a> Sum<'a> {
    fn new(text: &str, names: &'a BTreeMap<String, Value>, today: Date, rates: Option<&'a Rates>) -> Result<Self, Fail> {
        if text.chars().count() > MAX_INPUT {
            return Err(Fail::Not);
        }
        let chars = text
            .chars()
            .map(|c| if c == '−' { '-' } else { c.to_lowercase().next().unwrap_or(c) });
        Ok(Sum {
            chars: chars.collect(),
            at: 0,
            depth: 0,
            percent: false,
            worked: false,
            names,
            today,
            rates,
        })
    }

    fn whole(mut self) -> Answer {
        let v = self.conversion()?;
        self.at_end().then_some(v).ok_or(Fail::Not)
    }

    fn at_end(&mut self) -> bool {
        self.skip_spaces();
        self.at == self.chars.len()
    }

    /// Biểu thức lồng nhau dùng ngăn xếp của luồng UI: giới hạn độ sâu.
    fn nested(&mut self, read: fn(&mut Self) -> Answer) -> Answer {
        if self.depth >= 32 {
            return Err(Fail::Not);
        }
        self.depth += 1;
        let result = read(self);
        self.depth -= 1;
        result
    }

    fn skip_spaces(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn eat(&mut self, any: &[char]) -> Option<char> {
        self.skip_spaces();
        let c = self.chars.get(self.at).copied().filter(|c| any.contains(c))?;
        self.at += 1;
        Some(c)
    }

    /// `word` nằm ngay tại đây (nhiều dấu cách tính như một): vị trí sau nó.
    fn after(&self, word: &str) -> Option<usize> {
        let mut at = self.at;
        for w in word.chars() {
            if w == ' ' {
                let start = at;
                while self.chars.get(at).is_some_and(|c| c.is_whitespace()) {
                    at += 1;
                }
                if at == start {
                    return None;
                }
            } else {
                (self.chars.get(at) == Some(&w)).then_some(())?;
                at += 1;
            }
        }
        // Hết từ: "m" không khớp với đầu chữ "mai".
        let letters = word.chars().next_back().is_some_and(char::is_alphanumeric);
        let goes_on = self.chars.get(at).is_some_and(|c| c.is_alphanumeric() || is_mark(*c));
        (!letters || !goes_on).then_some(at)
    }

    /// Từ dài nhất trong `words` khớp tại đây.
    fn longest<'w, T>(&mut self, words: impl Iterator<Item = (&'w str, T)>) -> Option<T> {
        self.skip_spaces();
        let (at, found) = words.filter_map(|(w, t)| Some((self.after(w)?, t))).max_by_key(|m| m.0)?;
        self.at = at;
        Some(found)
    }

    fn unit(&mut self) -> Option<&'static Unit> {
        self.longest(units::names())
    }

    /// Phép tính, rồi có thể "sang" một đơn vị khác.
    fn conversion(&mut self) -> Answer {
        const INTO: [&str; 8] = ["in", "to", "sang", "ra", "thành", "đổi ra", "->", "→"];
        let v = self.expr()?;
        if self.longest(INTO.map(|w| (w, ())).into_iter()).is_none() {
            return Ok(v);
        }
        let to = self.unit().ok_or(Fail::Not)?;
        let n = match v {
            Value::Of(n, from) => convert(n, from, to, self.rates)?,
            _ => return Err(Fail::Not),
        };
        self.worked = true;
        finite(Value::Of(n, to))
    }

    fn expr(&mut self) -> Answer {
        let mut v = self.term()?;
        while let Some(op) = self.eat(&['+', '-']) {
            let sign = if op == '+' { 1.0 } else { -1.0 };
            let r = self.term()?;
            v = match (v, r) {
                (Value::Number(a), Value::Number(p)) if self.percent => finite(Value::Number(a + sign * a * p))?,
                (Value::Of(a, u), Value::Number(p)) if self.percent => finite(Value::Of(a + sign * a * p, u))?,
                _ => add(v, r, sign, self.rates)?,
            };
            self.worked = true;
            self.percent = false;
        }
        Ok(v)
    }

    fn term(&mut self) -> Answer {
        use Value::*;
        let mut v = self.unary()?;
        while let Some(op) = self.eat(&['*', 'x', '×', '/', ':', '÷']) {
            let r = self.unary()?;
            v = finite(if matches!(op, '/' | ':' | '÷') {
                if matches!(r, Number(0.0) | Of(0.0, _)) {
                    return Err(Fail::Not);
                }
                match (v, r) {
                    (Number(a), Number(b)) => Number(a / b),
                    (Of(a, u), Number(b)) => Of(a / b, u),
                    (Of(a, u), Of(b, w)) => Number(a / convert(b, w, u, self.rates)?),
                    _ => return Err(Fail::Not),
                }
            } else {
                match (v, r) {
                    (Number(a), Number(b)) => Number(a * b),
                    (Of(a, u), Number(b)) | (Number(b), Of(a, u)) => Of(a * b, u),
                    _ => return Err(Fail::Not),
                }
            })?;
            self.worked = true;
            self.percent = false;
        }
        Ok(v)
    }

    /// Dấu trừ đứng trước tính sau lũy thừa, như máy tính: -2^2 là -4.
    fn unary(&mut self) -> Answer {
        if self.eat(&['-']).is_some() {
            return match self.nested(Self::unary)? {
                Value::Number(n) => Ok(Value::Number(-n)),
                Value::Of(n, u) => Ok(Value::Of(-n, u)),
                Value::Day(_) => Err(Fail::Not),
            };
        }
        if self.eat(&['+']).is_some() {
            return self.nested(Self::unary);
        }
        self.power()
    }

    /// `^` gom về bên phải: 2^3^2 là 2^9.
    fn power(&mut self) -> Answer {
        let base = self.postfix()?;
        if self.eat(&['^']).is_none() {
            return Ok(base);
        }
        let exponent = self.nested(Self::unary)?;
        self.percent = false;
        self.worked = true;
        match (base, exponent) {
            (Value::Number(a), Value::Number(b)) => finite(Value::Number(a.powf(b))),
            _ => Err(Fail::Not),
        }
    }

    fn postfix(&mut self) -> Answer {
        let v = self.atom()?;
        self.percent = false;
        match v {
            Value::Number(n) if self.eat(&['%']).is_some() => {
                self.percent = true;
                Ok(Value::Number(n / 100.0))
            }
            v => Ok(v),
        }
    }

    fn atom(&mut self) -> Answer {
        if self.eat(&['(']).is_some() {
            let v = self.nested(Self::expr)?;
            self.eat(&[')']).ok_or(Fail::Not)?;
            return Ok(v);
        }
        let names = self.names;
        if let Some(v) = self.longest(names.iter().map(|(n, v)| (n.as_str(), *v))) {
            return Ok(v);
        }
        let days = [
            ("hôm nay", 0),
            ("today", 0),
            ("ngày mai", 1),
            ("tomorrow", 1),
            ("hôm qua", -1),
            ("yesterday", -1),
        ];
        if let Some(n) = self.longest(days.into_iter()) {
            return Ok(Value::Day(self.today.add_days(n)));
        }
        if let Some(d) = self.date() {
            return Ok(Value::Day(d));
        }
        // "$5", "€ 20"
        if let Some(sign) = self.eat(&['$', '€', '£', '¥', '₫']) {
            let unit = units::find(&sign.to_string()).ok_or(Fail::Not)?;
            return Ok(Value::Of(self.amount()?, unit));
        }
        let n = self.amount()?;
        match self.unit() {
            Some(u) => finite(Value::Of(n, u)),
            None => finite(Value::Number(n)),
        }
    }

    /// "31/12/2026" hoặc "31-12-2026".
    fn date(&mut self) -> Option<Date> {
        self.skip_spaces();
        let rest: String = self.chars[self.at..]
            .iter()
            .take_while(|c| c.is_ascii_digit() || "/-".contains(**c))
            .collect();
        let mut parts = rest.split(['/', '-']);
        let mut next = |len: std::ops::RangeInclusive<usize>| parts.next().filter(|p| len.contains(&p.len()))?.parse::<i32>().ok();
        let (day, month, year) = (next(1..=2)?, next(1..=2)?, next(4..=4)?);
        let used = rest.match_indices(['/', '-']).nth(1)?.0 + 5;
        if rest.contains('/') && rest[..used].contains('-') || !(1..=12).contains(&month) || year < 1000 {
            return None;
        }
        (day >= 1 && day <= days_in_month(year, month as u8) as i32).then_some(())?;
        self.at += used;
        Some(Date {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    /// Một số, có thể kèm "nghìn", "triệu", "tỷ".
    fn amount(&mut self) -> Result<f64, Fail> {
        const TIMES: [(&str, f64); 13] = [
            ("k", 1e3),
            ("nghìn", 1e3),
            ("ngàn", 1e3),
            ("thousand", 1e3),
            ("tr", 1e6),
            ("triệu", 1e6),
            ("million", 1e6),
            ("tỷ", 1e9),
            ("tỉ", 1e9),
            ("billion", 1e9),
            ("chục", 1e1),
            ("trăm", 1e2),
            ("vạn", 1e4),
        ];
        self.skip_spaces();
        let start = self.at;
        while self
            .chars
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        {
            self.at += 1;
        }
        let token: String = self.chars[start..self.at].iter().collect();
        let mut n = number(&token).ok_or(Fail::Not)?;
        while let Some(times) = self.longest(TIMES.into_iter()) {
            n *= times;
        }
        n.is_finite().then_some(n).ok_or(Fail::Not)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{scoped, Lang};

    const TODAY: Date = Date {
        year: 2026,
        month: 12,
        day: 27,
    };

    fn eval(text: &str) -> Option<f64> {
        match sheet(text, TODAY, None).first() {
            Some(Line::Answer(Value::Number(n))) => Some(*n),
            _ => None,
        }
    }

    fn answers(text: &str, rates: Option<&Rates>) -> Vec<String> {
        let lines = sheet(text, TODAY, rates).into_iter();
        lines
            .map(|l| match l {
                Line::Nothing => String::new(),
                Line::NeedsRates => "?".into(),
                Line::Answer(v) => v.shown(),
            })
            .collect()
    }

    #[test]
    fn sums_follow_the_usual_order() {
        for (text, is) in [
            ("12*7+3", 87.0),
            ("(2+3)^2", 25.0),
            ("2^3^2", 512.0),
            ("-4+10/4", -1.5),
            (" 1 + 2 * 3 ", 7.0),
            ("6x7", 42.0),
            ("6×7", 42.0),
            ("42÷6", 7.0),
            ("42:6", 7.0),
            ("-2^2", -4.0),
            ("2^-1", 0.5),
            ("−2×3−4", -10.0),
            ("42", 42.0),
        ] {
            assert_eq!(eval(text), Some(is), "{text}");
        }
    }

    #[test]
    fn a_percentage_is_taken_of_what_stands_before_it() {
        assert_eq!(eval("1.200.000 + 10%"), Some(1_320_000.0));
        assert_eq!(eval("1.200.000 - 10%"), Some(1_080_000.0));
        assert_eq!(eval("200*15%"), Some(30.0));
        assert_eq!(eval("15%"), Some(0.15));
        assert_eq!(eval("100 + 2*10%"), Some(100.2), "chỉ khi số hạng là một tỷ lệ");
        assert_eq!(eval("100 + (10%)"), Some(100.1));
        assert_eq!(eval("100 + 10% + 5"), Some(115.0));
    }

    #[test]
    fn numbers_are_read_the_vietnamese_and_the_english_way() {
        for (text, is) in [
            ("1.500", 1500.0),
            ("1,500", 1500.0),
            ("1.500.000", 1_500_000.0),
            ("1,500,000.25", 1_500_000.25),
            ("1.500.000,25", 1_500_000.25),
            ("1,5", 1.5),
            ("1.5", 1.5),
            ("0,125", 0.125),
            ("1234,567", 1234.567),
        ] {
            assert_eq!(eval(text), Some(is), "{text}");
        }
    }

    #[test]
    fn malformed_input_has_no_answer() {
        for text in [
            "", "x", "abc", "1/0", "(1+2", "1+", "2..5+1", "0^-1", "1 2+3", "1.50.000", "1,2.3,4", "1.000,", ",5", "1,,000",
        ] {
            assert_eq!(eval(text), None, "{text:?}");
        }
        assert_eq!(eval(&format!("{}1", "-".repeat(500))), None);
        assert_eq!(eval(&format!("1/{}", "9".repeat(400))), None);
    }

    #[test]
    fn answers_are_grouped_to_read_and_plain_to_paste() {
        let _vi = scoped(Lang::Vi);
        assert_eq!(shown(1_320_000.0), "1.320.000");
        assert_eq!(shown(-1234.5), "-1.234,5");
        assert_eq!(shown(1.0 / 3.0), "0,3333333333");
        assert_eq!(shown(0.1 + 0.2), "0,3");
        assert_eq!(shown(-0.0), "0");
        assert_eq!(shown(999.0), "999");
        assert_eq!(for_pasting(1_320_000.0, ','), "1320000");
        assert_eq!(for_pasting(2.75, ','), "2,75");
        assert_eq!(for_pasting(2.75, '.'), "2.75");
        drop(_vi);
        let _en = scoped(Lang::En);
        assert_eq!(shown(1_320_000.5), "1,320,000.5");
    }

    #[test]
    fn lines_can_be_named_and_used_below() {
        let _vi = scoped(Lang::Vi);
        let text = "Tiền  nhà = 5 triệu\ntiền điện = 850k\ntiền nhà + tiền điện\nTiền nhà / 4 + 10%\n\n# ghi chú\n3 = 4";
        assert_eq!(answers(text, None), ["5.000.000", "850.000", "5.850.000", "1.375.000", "", "", ""]);
        // Đặt lại tên thì các dòng sau dùng giá trị mới.
        assert_eq!(answers("a = 2\na = a * 3\na", None), ["2", "6", "6"]);
        assert_eq!(
            answers("tổng\n1\n2 tỷ\n\n10 km\n500 m\ntổng", None),
            ["", "1", "2.000.000.000", "", "10 km", "500 m", "10,5 km"]
        );
    }

    #[test]
    fn units_are_converted_within_their_kind() {
        let _vi = scoped(Lang::Vi);
        for (text, is) in [
            ("250 km in miles", "155,3428 mi"),
            ("15 min * 5 * 3 in hours", "3,75 giờ"),
            ("1,5 tấn sang kg", "1.500 kg"),
            ("30 độ c sang độ f", "86 °F"),
            ("212 °F ra °C", "100 °C"),
            ("2 ha sang m2", "20.000 m²"),
            ("1 GB sang MB", "1.024 MB"),
            ("5 km + 300 m", "5,3 km"),
            ("10 km / 4 km", "2,5"),
            ("2 tuần sang ngày", "14 ngày"),
        ] {
            assert_eq!(answers(text, None), [is], "{text}");
        }
        for text in ["5 km sang kg", "5 km + 2 kg", "3 km * 2 km", "5 sang km", "5 km sang", "5 maily"] {
            assert_eq!(answers(text, None), [""], "{text}");
        }
    }

    #[test]
    fn money_needs_rates_only_to_change_currency() {
        let _vi = scoped(Lang::Vi);
        // Số tròn cho dễ tính, không phải tỷ giá thật.
        let rates = Rates::from([("USD".into(), 1.0), ("VND".into(), 25_000.0), ("EUR".into(), 0.8)]);
        assert_eq!(
            answers("$20 + 5%\n100 usd sang vnd\n2 triệu đồng / 4", None),
            ["21 USD", "?", "500.000 VND"]
        );
        assert_eq!(answers("100 usd sang vnd\n8 € ra $", Some(&rates)), ["2.500.000 VND", "10 USD"]);
        assert_eq!(answers("1 usd + 25.000đ", Some(&rates)), ["2 USD"]);
    }

    #[test]
    fn days_are_counted_between_dates() {
        let _vi = scoped(Lang::Vi);
        for (text, is) in [
            ("31/12/2026 - hôm nay", "4 ngày"),
            ("1/3/2028 - 1/2/2028", "29 ngày"),
            ("hôm nay + 45", "10/02/2027"),
            ("hôm nay + 2 tuần", "10/01/2027"),
            ("27-12-2026", "27/12/2026"),
            ("31/02/2026 - hôm nay", ""),
            ("hôm nay + 999999999", ""),
            ("hôm nay * 2", ""),
        ] {
            assert_eq!(answers(text, None), [is], "{text}");
        }
    }

    #[test]
    fn the_search_box_only_answers_real_sums() {
        let ok = |t: &str| quick(t, TODAY, None).is_some();
        for text in [
            "250 km in miles",
            "12*7",
            "(2+3)^2",
            "1.200.000 + 10%",
            "10/4",
            "5 triệu / 3",
            "3 + 4 =",
            "31/12/2026 - hôm nay",
        ] {
            assert!(ok(text), "{text}");
        }
        for text in [
            "báo cáo",
            "báo cáo 2026.docx",
            "2026",
            "15%",
            "5 km",
            "0912 345 678",
            "0912-345-678",
            "0912345678",
            "028/3825",
            "+84-912-345",
            "2026-12-27",
            "27/12/2026",
            "27/12/26",
            "hôm nay",
            "a = 5",
            "100 usd sang vnd",
            "",
        ] {
            assert!(!ok(text), "{text}");
        }
    }

    #[test]
    fn a_rates_reply_is_read_and_an_error_is_not() {
        let json = r#"{"result":"success","base_code":"USD","time_next_update_unix":99,"rates":{"USD":1,"VND":25000.5,"XYZ":3,"EUR":0}}"#;
        let (rates, next) = parse_rates(json).unwrap();
        assert_eq!((rates.len(), rates["VND"], next), (2, 25_000.5, 99));
        assert!(parse_rates(r#"{"result":"error","error-type":"unsupported-code"}"#).is_none());
        assert!(parse_rates("<html>").is_none());
    }
}
