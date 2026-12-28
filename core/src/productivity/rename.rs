//! Đổi tên nhiều tệp và thư mục trên Kệ: tính tên mới từ một công thức, chỉ ra
//! tên không dùng được, rồi đổi theo thứ tự không bao giờ ghi đè lên tệp khác.
//!
//! Phần này không gọi Windows: việc đổi thật do hàm `mv` được truyền vào làm.

use crate::datetime::Date;
use crate::i18n::Text;
use crate::text_tools::TextTool;
use std::collections::HashSet;

/// Tên dài nhất NTFS nhận (đơn vị UTF-16).
const MAX_NAME: usize = 255;
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// Một thứ cần đổi tên.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub path: String,
    pub folder: bool,
}

/// Cách làm ra tên mới. Các bước chạy theo thứ tự khai báo; đuôi tệp giữ nguyên.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recipe {
    /// Tên mới hoàn toàn, chưa kể đuôi. Trống: giữ tên cũ.
    pub name: String,
    pub find: String,
    pub replace: String,
    pub no_marks: bool,
    pub before: String,
    pub after: String,
    /// Thêm số thứ tự " 01", " 02"… ở cuối.
    pub number: bool,
    /// Thêm ngày "2026-12-28 " ở đầu.
    pub date: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Empty,
    BadChar,
    Reserved,
    TooLong,
    /// Trùng với tên mới của một mục khác.
    Twice,
}

impl Problem {
    pub fn label(self) -> Text {
        match self {
            Problem::Empty => Text::new("The name is empty", "Tên đang trống"),
            Problem::BadChar => Text::new("Not allowed: \\ / : * ? \" < > |", "Tên không được có \\ / : * ? \" < > |"),
            Problem::Reserved => Text::new("Windows keeps this name for itself", "Windows không cho dùng tên này"),
            Problem::TooLong => Text::new("The name is too long", "Tên quá dài"),
            Problem::Twice => Text::new("Two items would get the same name", "Có hai mục trùng tên mới"),
        }
    }
}

/// Tên cũ và tên mới của một mục.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub from: String,
    pub to: String,
    pub problem: Option<Problem>,
}

impl Row {
    pub fn changes(&self) -> bool {
        self.from != self.to
    }
}

/// Các mục đổi tên được trong số `items`: ổ đĩa thì không.
pub fn items(items: impl IntoIterator<Item = (String, bool)>) -> Vec<Item> {
    let items = items.into_iter().map(|(path, folder)| Item { path, folder });
    items.filter(|i| !split(&i.path).0.is_empty()).collect()
}

/// Thư mục chứa (kể cả dấu phân cách cuối) và tên.
fn split(path: &str) -> (&str, &str) {
    let path = path.trim_end_matches(['\\', '/']);
    path.split_at(path.rfind(['\\', '/']).map_or(0, |i| i + 1))
}

/// Tên và đuôi (kể cả dấu chấm). Thư mục và tên kiểu ".gitignore" không có đuôi.
pub fn split_name(name: &str, folder: bool) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 && !folder => name.split_at(i),
        _ => (name, ""),
    }
}

pub fn name_of(path: &str) -> &str {
    split(path).1
}

fn key(path: &str) -> String {
    path.replace('/', "\\").to_lowercase()
}

fn check(stem: &str, name: &str) -> Option<Problem> {
    if stem.is_empty() {
        return Some(Problem::Empty);
    }
    if name.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c)) {
        return Some(Problem::BadChar);
    }
    // Windows xét phần trước dấu chấm đầu tiên: "con.txt" cũng không được.
    let base = name.split('.').next().unwrap_or_default().trim_end().to_lowercase();
    let port = base.strip_prefix("com").or_else(|| base.strip_prefix("lpt"));
    if DEVICES.contains(&base.as_str()) || port.is_some_and(|n| n.len() == 1 && ("1"..="9").contains(&n)) {
        return Some(Problem::Reserved);
    }
    (name.encode_utf16().count() > MAX_NAME).then_some(Problem::TooLong)
}

/// Tên mới của từng mục, theo đúng thứ tự của `items`.
pub fn preview(items: &[Item], r: &Recipe, today: Date) -> Vec<Row> {
    let digits = items.len().to_string().len().max(2);
    let mut rows: Vec<Row> = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let old = name_of(&item.path);
        let (stem, ending) = split_name(old, item.folder);
        let mut new = if r.name.trim().is_empty() {
            stem.to_string()
        } else {
            r.name.clone()
        };
        if !r.find.is_empty() {
            new = new.replace(&r.find, &r.replace);
        }
        if r.no_marks {
            new = TextTool::NoAccents.apply(&new);
        }
        new = format!("{}{new}{}", r.before, r.after);
        if r.number {
            new = format!("{} {:0digits$}", new.trim_end(), i + 1);
        }
        if r.date {
            new = format!("{:04}-{:02}-{:02} {}", today.year, today.month, today.day, new.trim_start());
        }
        // Windows tự bỏ dấu cách và dấu chấm ở cuối: bỏ trước để thấy đúng tên.
        let mut new = new.trim();
        if ending.is_empty() {
            new = new.trim_end_matches(['.', ' ']);
        }
        let to = format!("{new}{ending}");
        rows.push(Row {
            problem: (to != old).then(|| check(new, &to)).flatten(),
            from: old.to_string(),
            to,
        });
    }
    let target = |i: usize| key(&format!("{}{}", split(&items[i].path).0, rows[i].to));
    let mut seen = HashSet::new();
    let twice: Vec<String> = (0..rows.len()).map(target).filter(|t| !seen.insert(t.clone())).collect();
    let both: Vec<usize> = (0..rows.len()).filter(|i| twice.contains(&target(*i))).collect();
    for i in both {
        rows[i].problem.get_or_insert(Problem::Twice);
    }
    rows
}

/// Một lần đổi đã làm xong: đường dẫn cũ, đường dẫn mới.
pub type Move = (String, String);

/// Vì sao một mục không đổi được.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Đang mở ở ứng dụng khác.
    Busy,
    /// Đã có tệp mang tên đó.
    Taken,
    Denied,
    Gone,
    Other,
}

impl Why {
    /// Theo mã lỗi của Windows.
    pub fn from_code(code: i32) -> Self {
        match code {
            32 | 33 => Why::Busy,
            80 | 183 => Why::Taken,
            5 | 19 => Why::Denied,
            2 | 3 => Why::Gone,
            _ => Why::Other,
        }
    }

    pub fn label(self) -> Text {
        match self {
            Why::Busy => Text::new("open in another app", "đang mở ở ứng dụng khác"),
            Why::Taken => Text::new("that name is taken", "đã có tệp mang tên đó"),
            // Thư mục có tệp đang mở cũng báo lỗi này.
            Why::Denied => Text::new(
                "no permission, or a file inside is open",
                "không có quyền, hoặc có tệp bên trong đang mở",
            ),
            Why::Gone => Text::new("no longer there", "không còn ở chỗ cũ"),
            Why::Other => Text::new("Windows refused", "Windows không cho đổi"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Mọi lần đổi đã xong, đúng thứ tự: dùng để sửa đường dẫn và để hoàn tác.
    pub moves: Vec<Move>,
    /// Số mục đã mang tên mới.
    pub renamed: usize,
    /// Tên các mục không đổi được và lý do.
    pub failed: Vec<(String, Why)>,
}

/// Đường dẫn của `path` sau các lần đổi, kể cả khi thư mục chứa nó đổi tên.
pub fn follow(path: &str, moves: &[Move]) -> String {
    let mut path = path.to_string();
    for (from, to) in moves {
        // So từng ký tự: chữ hoa và chữ thường có thể dài khác nhau.
        let mut rest = path.chars();
        let same = from
            .chars()
            .all(|c| rest.next().is_some_and(|p| key(&p.to_string()) == key(&c.to_string())));
        let rest = rest.as_str();
        if same && (rest.is_empty() || rest.starts_with(['\\', '/'])) {
            path = format!("{to}{rest}");
        }
    }
    path
}

/// Tên tạm trong cùng thư mục, để hai mục có thể đổi tên cho nhau.
fn parked(path: &str, n: usize) -> String {
    format!("{}~namibar-{n}.tmp", split(path).0)
}

/// Đổi tên theo `rows` (từ [`preview`]). `mv` phải báo lỗi nếu tên mới đã có.
/// Mục có vấn đề hoặc không đổi gì được bỏ qua.
pub fn run(items: &[Item], rows: &[Row], mv: &mut dyn FnMut(&str, &str) -> Result<(), Why>) -> Report {
    let mut out = Report::default();
    // Mục nằm sâu đổi trước, khi thư mục chứa nó vẫn còn tên cũ.
    let depth = |p: &str| p.matches(['\\', '/']).count();
    let mut jobs: Vec<(String, String, String)> = items
        .iter()
        .zip(rows)
        .filter(|(_, r)| r.changes() && r.problem.is_none())
        .map(|(i, r)| {
            let path = i.path.trim_end_matches(['\\', '/']).to_string();
            let to = format!("{}{}", split(&path).0, r.to);
            (path, to, r.from.clone())
        })
        .collect();
    jobs.sort_by_key(|(path, ..)| std::cmp::Reverse(depth(path)));
    let mut i = 0;
    while i < jobs.len() {
        let level = depth(&jobs[i].0);
        let end = i + jobs[i..].iter().take_while(|j| depth(&j.0) == level).count();
        level_run(&jobs[i..end], mv, &mut out);
        i = end;
    }
    out
}

/// Các mục cùng một độ sâu. Mục nào nhắm vào tên đang có của mục khác thì được
/// cất sang tên tạm trước.
fn level_run(jobs: &[(String, String, String)], mv: &mut dyn FnMut(&str, &str) -> Result<(), Why>, out: &mut Report) {
    let wanted: HashSet<String> = jobs.iter().filter(|j| key(&j.0) != key(&j.1)).map(|j| key(&j.1)).collect();
    let mut at: Vec<Option<String>> = Vec::new();
    for (n, (from, _, name)) in jobs.iter().enumerate() {
        let here = if wanted.contains(&key(from)) {
            let tmp = parked(from, out.moves.len() + n);
            match mv(from, &tmp) {
                Ok(()) => {
                    out.moves.push((from.clone(), tmp.clone()));
                    Some(tmp)
                }
                Err(why) => {
                    out.failed.push((name.clone(), why));
                    None
                }
            }
        } else {
            Some(from.clone())
        };
        at.push(here);
    }
    let mut back = Vec::new();
    for ((from, to, name), here) in jobs.iter().zip(at) {
        let Some(here) = here else { continue };
        match mv(&here, to) {
            Ok(()) => {
                out.moves.push((here, to.clone()));
                out.renamed += 1;
            }
            Err(why) => {
                out.failed.push((name.clone(), why));
                if here != *from {
                    back.push((here, from, to));
                }
            }
        }
    }
    // Trả mục đang mang tên tạm về tên cũ; tên cũ đã có mục khác dùng thì lấy
    // tên gần nhất còn trống, để không tệp nào nằm lại dưới tên tạm.
    for (here, from, to) in back {
        let (dir, old) = split(from);
        let (stem, ending) = split_name(old, false);
        let names = std::iter::once(from.clone())
            .chain([to.clone()])
            .chain((2..100).map(|n| format!("{dir}{stem} ({n}){ending}")));
        for name in names {
            match mv(&here, &name) {
                Ok(()) => {
                    out.moves.push((here, name));
                    break;
                }
                Err(Why::Taken) => {}
                Err(_) => break,
            }
        }
    }
}

/// Trả lại các tên trước lượt `moves`. `renamed` đếm số mục đã về tên cũ.
pub fn undo(moves: &[Move], mv: &mut dyn FnMut(&str, &str) -> Result<(), Why>) -> Report {
    let mut out = Report::default();
    // Đường dẫn thật hiện giờ có thể khác nếu một bước trước đó không trả lại được.
    let temporary = |p: &str| name_of(p).starts_with("~namibar-");
    let mut stuck: Vec<Move> = Vec::new();
    for (from, to) in moves.iter().rev() {
        let here = stuck.iter().find(|(want, _)| want == to).map_or(to, |(_, is)| is).clone();
        match mv(&here, from) {
            Ok(()) => {
                out.moves.push((here, from.clone()));
                if !temporary(from) {
                    out.renamed += 1;
                }
            }
            Err(why) => {
                // Đang ở tên tạm mà tên cũ bị chiếm: về lại tên mới thay vì kẹt ở đó.
                if temporary(&here) {
                    let now = moves.iter().find(|(f, _)| *f == here).map(|(_, t)| t.clone());
                    if let Some(now) = now.filter(|n| mv(&here, n).is_ok()) {
                        out.moves.push((here.clone(), now));
                    }
                    out.failed.push((name_of(from).to_string(), why));
                } else {
                    // Chưa rời tên mới; bước kế tiếp của mục này phải bắt đầu từ đây.
                    if temporary(from) {
                        stuck.push((from.clone(), here));
                    } else {
                        out.failed.push((name_of(&here).to_string(), why));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const TODAY: Date = Date {
        year: 2026,
        month: 12,
        day: 28,
    };

    /// Ổ đĩa giả: tên (không phân biệt hoa thường) và nội dung; không bao giờ ghi đè.
    #[derive(Default)]
    struct Disk {
        files: BTreeMap<String, (String, String)>,
        busy: Vec<String>,
    }

    impl Disk {
        fn of(paths: &[&str]) -> Disk {
            let files = paths.iter().map(|p| (key(p), (p.to_string(), p.to_string()))).collect();
            Disk { files, busy: Vec::new() }
        }

        fn mv(&mut self, from: &str, to: &str) -> Result<(), Why> {
            if self.busy.iter().any(|b| b == from) {
                return Err(Why::Busy);
            }
            let inside = format!("{}\\", key(from));
            let moved: Vec<String> = self
                .files
                .keys()
                .filter(|k| **k == key(from) || k.starts_with(&inside))
                .cloned()
                .collect();
            if moved.is_empty() {
                return Err(Why::Gone);
            }
            if key(from) != key(to) && self.files.contains_key(&key(to)) {
                return Err(Why::Taken);
            }
            for k in moved {
                let (path, content) = self.files.remove(&k).unwrap();
                let path = format!("{to}{}", &path[from.len()..]);
                self.files.insert(key(&path), (path, content));
            }
            Ok(())
        }

        /// Tên hiện tại của tệp ban đầu là `was`.
        fn now(&self, was: &str) -> &str {
            &self.files.values().find(|f| f.1 == was).expect("no file is ever lost").0
        }
    }

    fn files(paths: &[&str]) -> Vec<Item> {
        items(paths.iter().map(|p| (p.to_string(), !name_of(p).contains('.'))))
    }

    fn names(items: &[Item], r: &Recipe) -> Vec<String> {
        preview(items, r, TODAY).into_iter().map(|r| r.to).collect()
    }

    fn rows(to: &[(&str, &str)]) -> Vec<Row> {
        let row = |(a, b): &(&str, &str)| Row {
            from: name_of(a).into(),
            to: b.to_string(),
            problem: None,
        };
        to.iter().map(row).collect()
    }

    #[test]
    fn a_recipe_keeps_the_ending() {
        let two = files(&["C:\\a\\Báo giá.final.docx", "C:\\a\\Hồ sơ"]);
        assert_eq!(names(&two, &Recipe::default()), ["Báo giá.final.docx", "Hồ sơ"]);
        let r = Recipe {
            find: "ồ".into(),
            replace: "ô".into(),
            before: "[A] ".into(),
            after: " x".into(),
            ..Default::default()
        };
        assert_eq!(names(&two, &r), ["[A] Báo giá.final x.docx", "[A] Hô sơ x"]);
        let r = Recipe {
            no_marks: true,
            number: true,
            date: true,
            ..Default::default()
        };
        assert_eq!(names(&two, &r), ["2026-12-28 Bao gia.final 01.docx", "2026-12-28 Ho so 02"]);
        let r = Recipe {
            name: "Ảnh".into(),
            number: true,
            ..Default::default()
        };
        assert_eq!(names(&two, &r), ["Ảnh 01.docx", "Ảnh 02"]);
        assert_eq!(split_name(".gitignore", false), (".gitignore", ""));
    }

    #[test]
    fn bad_names_are_pointed_out() {
        let one = files(&["C:\\a\\x.txt"]);
        let problem = |name: &str| {
            let r = Recipe {
                name: name.into(),
                ..Default::default()
            };
            preview(&one, &r, TODAY)[0].problem
        };
        assert_eq!(problem("a/b"), Some(Problem::BadChar));
        assert_eq!(problem("CON"), Some(Problem::Reserved));
        assert_eq!(problem("com1.x"), Some(Problem::Reserved));
        assert_eq!(problem("company"), None);
        assert_eq!(problem(&"ấ".repeat(252)), Some(Problem::TooLong));
        let gone = Recipe {
            find: "x".into(),
            ..Default::default()
        };
        assert_eq!(preview(&one, &gone, TODAY)[0].problem, Some(Problem::Empty));
        // Cùng tên ở hai thư mục khác nhau thì được.
        let r = Recipe {
            name: "b".into(),
            ..Default::default()
        };
        let two = files(&["C:\\a\\x.txt", "C:\\a\\y.TXT", "C:\\c\\z.txt"]);
        let got: Vec<_> = preview(&two, &r, TODAY).into_iter().map(|r| r.problem).collect();
        assert_eq!(got, [Some(Problem::Twice), Some(Problem::Twice), None]);
        assert!(items([("D:\\".to_string(), true)]).is_empty());
    }

    #[test]
    fn names_can_be_passed_along_and_swapped() {
        let list = ["C:\\a\\1.txt", "C:\\a\\2.txt", "C:\\a\\3.txt"];
        for to in [
            ["2.txt", "3.txt", "1.txt"],
            ["2.txt", "3.txt", "4.txt"],
            ["1.TXT", "3.txt", "2.txt"],
        ] {
            let mut d = Disk::of(&list);
            let r = rows(&[(list[0], to[0]), (list[1], to[1]), (list[2], to[2])]);
            let got = run(&files(&list), &r, &mut |a, b| d.mv(a, b));
            assert_eq!((got.renamed, got.failed.len()), (3, 0));
            for i in 0..3 {
                assert_eq!(name_of(d.now(list[i])), to[i]);
                assert_eq!(follow(list[i], &got.moves), d.now(list[i]));
            }
            let back = undo(&got.moves, &mut |a, b| d.mv(a, b));
            assert_eq!((back.renamed, back.failed.len()), (3, 0));
            assert!(list.iter().all(|p| d.now(p) == *p));
        }
    }

    #[test]
    fn nothing_is_overwritten_and_nothing_stays_under_a_passing_name() {
        let list = ["C:\\a\\1.txt", "C:\\a\\2.txt"];
        // Tên đã có tệp khác, không thuộc lượt này.
        let mut d = Disk::of(&["C:\\a\\1.txt", "C:\\a\\2.txt", "C:\\a\\9.txt"]);
        let r = rows(&[(list[0], "2.txt"), (list[1], "9.txt")]);
        let got = run(&files(&list), &r, &mut |a, b| d.mv(a, b));
        assert_eq!(got.failed, [("2.txt".to_string(), Why::Taken)]);
        assert_eq!(d.now("C:\\a\\9.txt"), "C:\\a\\9.txt");
        // "1" đã thành "2", nên "2" nhận tên gần nhất còn trống.
        assert_eq!(d.now(list[1]), "C:\\a\\2 (2).txt");
        assert_eq!(follow(list[1], &got.moves), d.now(list[1]));
        // Tệp đang mở giữ nguyên tên, tệp cần tên đó cũng vậy.
        let mut d = Disk::of(&list);
        d.busy = vec![list[1].into()];
        let r = rows(&[(list[0], "2.txt"), (list[1], "3.txt")]);
        let got = run(&files(&list), &r, &mut |a, b| d.mv(a, b));
        assert_eq!((got.renamed, got.failed.len()), (0, 2));
        assert!(list.iter().all(|p| d.now(p) == *p));
    }

    #[test]
    fn a_folder_and_what_is_in_it_go_together() {
        let list = ["C:\\Hồ sơ", "C:\\Hồ sơ\\a.txt"];
        let mut d = Disk::of(&["C:\\Hồ sơ", "C:\\Hồ sơ\\a.txt", "C:\\Hồ sơ\\khác.txt"]);
        let r = rows(&[(list[0], "HS"), (list[1], "b.txt")]);
        let got = run(&files(&list), &r, &mut |a, b| d.mv(a, b));
        assert_eq!(got.renamed, 2);
        assert_eq!(follow(list[1], &got.moves), "C:\\HS\\b.txt");
        assert_eq!(d.now(list[1]), "C:\\HS\\b.txt");
        assert_eq!(follow("C:\\Hồ sơ\\khác.txt", &got.moves), "C:\\HS\\khác.txt");
        assert_eq!(follow("C:\\Hồ sơ 2\\a.txt", &got.moves), "C:\\Hồ sơ 2\\a.txt");
        undo(&got.moves, &mut |a, b| d.mv(a, b));
        assert!(list.iter().all(|p| d.now(p) == *p));
    }

    #[test]
    fn an_undo_that_cannot_finish_leaves_real_names() {
        let list = ["C:\\a\\1.txt", "C:\\a\\2.txt"];
        for busy in ["C:\\a\\1.txt", "C:\\a\\2.txt"] {
            let mut d = Disk::of(&list);
            let r = rows(&[(list[0], "2.txt"), (list[1], "1.txt")]);
            let done = run(&files(&list), &r, &mut |a, b| d.mv(a, b));
            assert_eq!(done.renamed, 2);
            d.busy = vec![busy.into()];
            let back = undo(&done.moves, &mut |a, b| d.mv(a, b));
            assert_eq!(back.failed.len(), 2);
            for p in list {
                assert!(!d.now(p).contains('~'), "{busy}: {}", d.now(p));
                assert_eq!(follow(&follow(p, &done.moves), &back.moves), d.now(p));
            }
        }
    }
}
