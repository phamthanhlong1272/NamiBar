//! Tìm trong chính NamiBar: trang, cài đặt, bộ nhớ tạm, ghi chú, công việc,
//! Kệ tệp và thông báo vừa đến; kèm kết quả phép tính gõ thẳng vào ô. Dữ liệu đã ở sẵn trong bộ nhớ nên không cần
//! bộ máy tìm tệp, và dùng được cả khi người dùng chưa bật tìm tệp.

use crate::commands::{ClipCmd, Command, NoteCmd, ShelfCmd, ToolCmd};
use crate::icons::Icon;
use crate::pages::tools::Tab;
use crate::pages::{enabled_pages, PageKind};
use crate::settings_window::search_entries;
use crate::state::AppState;
use notchneik_core::cliphist::{age_label, line_of};
use notchneik_core::datetime::Date;
use notchneik_core::finder::Needle;
use notchneik_core::geom::Color;
use notchneik_core::{calc, t, todo};

/// Nhấp vào mục thì chuyện gì xảy ra; quyết định chữ gợi ý bên phải dòng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Open,
    Copy,
}

/// Một mục tìm thấy trong NamiBar.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Ổn định giữa các lần vẽ: nguồn ở 8 bit đầu, số của mục ở phần còn lại.
    pub key: u64,
    pub icon: Icon,
    pub tint: Color,
    pub title: String,
    pub detail: String,
    pub verb: Verb,
    pub command: Command,
    score: u8,
}

impl Found {
    /// Kết quả phép tính, không phải một mục có sẵn.
    pub fn is_answer(&self) -> bool {
        self.key >> 56 == ANSWER
    }
}

/// Số mục tối đa của mỗi nguồn, để một nguồn không lấn hết danh sách.
const PER_SOURCE: usize = 8;
const ANSWER: u64 = 8;

/// Mọi mục khớp với `query`, đúng nhất đứng trước. Cùng mức thì theo thứ tự
/// nguồn, rồi theo thứ tự sẵn có của nguồn (thường là mới nhất trước).
pub fn find(st: &AppState, query: &str) -> Vec<Found> {
    let mut out: Vec<Found> = answer(st, query).into_iter().collect();
    let Some(n) = Needle::new(query) else {
        return out;
    };
    let on = &st.settings.pages;
    out.extend(pages(st, &n));
    out.extend(tools(&n));
    use crate::shell::WindowsSettings;
    for (i, (title, words, panel)) in [
        (
            t!("Task Manager", "Quản lý tác vụ"),
            "task manager taskmgr tien trinh cpu ram",
            WindowsSettings::TaskManager,
        ),
        (
            t!("Clean up storage", "Dọn dẹp ổ đĩa"),
            "don rac storage clean up tep tam",
            WindowsSettings::Storage,
        ),
        (t!("Startup apps", "Ứng dụng khởi động"), "startup apps", WindowsSettings::Startup),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(score) = n.score(title, words) {
            out.push(Found {
                key: key(10, i as u64),
                icon: Icon::Monitor,
                tint: Color::hex(0x64E4CC),
                title: title.to_owned(),
                detail: t!("Open in Windows", "Mở trong Windows").to_owned(),
                verb: Verb::Open,
                command: Command::SystemSettings(panel),
                score,
            });
        }
    }
    out.extend(settings(&n));
    if on.todo {
        out.extend(tasks(st, &n));
    }
    // Ghi chú và bộ nhớ tạm cùng nằm trên một trang.
    if on.clipboard {
        out.extend(notes(st, &n));
        out.extend(clips(st, &n));
    }
    if on.shelf {
        out.extend(shelf(st, &n));
    }
    out.extend(notices(st, &n));
    out.sort_by_key(|f| std::cmp::Reverse(f.score));
    out
}

fn best(mut found: Vec<Found>) -> Vec<Found> {
    found.sort_by_key(|f| std::cmp::Reverse(f.score));
    found.truncate(PER_SOURCE);
    found
}

fn key(source: u64, id: u64) -> u64 {
    (source << 56) | (id & 0x00FF_FFFF_FFFF_FFFF)
}

/// Kết quả nếu chữ đang gõ là phép tính hoặc phép đổi; luôn đứng đầu.
fn answer(st: &AppState, query: &str) -> Option<Found> {
    let today = Date::of(&st.local);
    let row = |title: String, detail: String, verb: Verb, command: Command| Found {
        key: key(ANSWER, 0),
        icon: Icon::Plus,
        tint: Color::hex(0x64E4CC),
        title,
        detail,
        verb,
        command,
        score: u8::MAX,
    };
    let copy = |v: calc::Value, detail: String| {
        let text = v.for_pasting(crate::shell::decimal_sign());
        row(format!("= {}", v.shown()), detail, Verb::Copy, Command::CopyText(text))
    };
    if let Some(v) = calc::quick(query, today, None) {
        return Some(copy(v, line_of(query)));
    }
    if let Some(r) = &st.rates {
        // Có tỷ giá mới ra kết quả: nguồn tỷ giá phải được ghi ngay cạnh.
        let v = calc::quick(query, today, Some(&r.rates))?;
        return Some(copy(
            v,
            t!("Rates: exchangerate-api.com", "Tỷ giá: exchangerate-api.com").to_string(),
        ));
    }
    (calc::sheet(query, today, None) == [calc::Line::NeedsRates]).then(|| {
        row(
            t!("Get exchange rates", "Lấy tỷ giá để đổi tiền").to_string(),
            t!("From exchangerate-api.com", "Tải từ exchangerate-api.com").to_string(),
            Verb::Open,
            Command::Tool(ToolCmd::FetchRates),
        )
    })
}

fn pages(st: &AppState, n: &Needle) -> Vec<Found> {
    let all = enabled_pages(&st.settings.pages).into_iter().filter(|p| *p != PageKind::Search);
    best(
        all.filter_map(|p| {
            Some(Found {
                key: key(1, p.index() as u64),
                icon: Icon::Grid,
                tint: Color::hex(0xC2A8FF),
                title: p.title().to_string(),
                detail: t!("NamiBar page", "Trang của NamiBar").to_string(),
                verb: Verb::Open,
                command: Command::SetPage(p),
                score: n.score(p.title(), p.short_title())?,
            })
        })
        .collect(),
    )
}

/// Công cụ nằm sâu trong Trang chủ: tìm theo tên hoặc theo việc cần làm.
fn tools(n: &Needle) -> Vec<Found> {
    let all = [
        (
            Icon::Wrench,
            t!("Convert files", "Đổi tệp"),
            "pdf word excel mp3 mp4 zip nen convert",
            ToolCmd::Show(Tab::Convert),
        ),
        (
            Icon::Plus,
            t!("Calculate", "Sổ tính"),
            "may tinh ty gia calculator",
            ToolCmd::Show(Tab::Calc),
        ),
        (
            Icon::Pen,
            t!("Fix text", "Sửa chữ"),
            "chu hoa bo dau dich translate",
            ToolCmd::Show(Tab::Text),
        ),
        (
            Icon::Mic,
            t!("Record sound", "Ghi âm"),
            "micro cuoc hop record voice",
            ToolCmd::Show(Tab::Voice),
        ),
        (
            Icon::Coffee,
            t!("Keep awake", "Giữ máy thức"),
            "khong ngu sleep",
            ToolCmd::Show(Tab::More),
        ),
        (
            Icon::Clipboard,
            t!("Paste in turn", "Dán lần lượt"),
            "nhieu muc paste",
            ToolCmd::Show(Tab::More),
        ),
        (
            Icon::Keyboard,
            t!("Text shortcuts", "Gõ tắt"),
            "van mau snippets",
            ToolCmd::Show(Tab::More),
        ),
        (Icon::Palette, t!("Pick a colour", "Lấy mã màu"), "color hex", ToolCmd::PickColor),
        (
            Icon::Folder,
            t!("Sort files", "Sắp xếp tệp"),
            "don tai xuong downloads",
            ToolCmd::OpenSort,
        ),
        (
            Icon::Timer,
            t!("Block distractions", "Chặn xao nhãng"),
            "tap trung focus",
            ToolCmd::OpenFocus,
        ),
        (Icon::Timer, t!("Timer", "Hẹn giờ"), "dem nguoc phut countdown", ToolCmd::ShowTimer),
        (
            Icon::Sliders,
            t!("Control center", "Bảng điều khiển"),
            "am luong loa mic do sang volume brightness",
            ToolCmd::ShowControls,
        ),
    ];
    best(
        all.into_iter()
            .enumerate()
            .filter_map(|(i, (icon, title, words, cmd))| {
                Some(Found {
                    key: key(9, i as u64),
                    icon,
                    tint: Color::hex(0x64E4CC),
                    title: title.to_string(),
                    detail: t!("NamiBar tool", "Công cụ của NamiBar").to_string(),
                    verb: Verb::Open,
                    command: Command::Tool(cmd),
                    score: n.score(title, words)?,
                })
            })
            .collect(),
    )
}

fn settings(n: &Needle) -> Vec<Found> {
    best(
        search_entries()
            .enumerate()
            .filter_map(|(i, (section, desc, words))| {
                Some(Found {
                    key: key(2, i as u64),
                    icon: section.icon(),
                    tint: Color::hex(0xB8C0CC),
                    title: section.title().to_string(),
                    detail: format!("{} · {desc}", t!("Settings", "Cài đặt")),
                    verb: Verb::Open,
                    command: Command::SettingsSection(section),
                    score: n.score(section.title(), "").or(n.phrase_in(&words).then_some(2))?,
                })
            })
            .collect(),
    )
}

fn tasks(st: &AppState, n: &Needle) -> Vec<Found> {
    let today = Date::of(&st.local);
    let mut all: Vec<&todo::Task> = st.store.todo.tasks.iter().collect();
    // Việc chưa xong trước, việc thêm sau cùng trước.
    all.sort_by_key(|t| (t.done, std::cmp::Reverse(t.id)));
    best(
        all.into_iter()
            .filter_map(|t| {
                let score = n.score(&t.title, &t.note)?;
                let mut detail = t!("Task", "Công việc").to_string();
                if t.done {
                    detail = format!("{detail} · {}", t!("done", "đã xong"));
                } else if let Some(d) = t.date {
                    detail = format!("{detail} · {}", todo::fmt_due(d, today));
                }
                Some(Found {
                    key: key(3, t.id),
                    icon: if t.done { Icon::CheckCircle } else { Icon::ListChecks },
                    tint: Color::hex(0x7FE0A8),
                    title: t.title.clone(),
                    detail,
                    verb: Verb::Open,
                    command: Command::OpenPlanner(Some(t.id)),
                    score: if t.done { 1 } else { score },
                })
            })
            .collect(),
    )
}

fn notes(st: &AppState, n: &Needle) -> Vec<Found> {
    best(
        st.store
            .notes
            .ordered()
            .into_iter()
            .filter_map(|note| {
                let (verb, command) = if note.is_url() {
                    (Verb::Open, Command::Note(NoteCmd::OpenUrl(note.text.clone())))
                } else {
                    (Verb::Copy, Command::Note(NoteCmd::Copy(note.text.clone())))
                };
                Some(Found {
                    key: key(4, note.id),
                    icon: Icon::Pen,
                    tint: Color::hex(0xFFD479),
                    title: line_of(&note.text),
                    detail: t!("Note", "Ghi chú").to_string(),
                    verb,
                    command,
                    score: n.score(&note.text, "")?,
                })
            })
            .collect(),
    )
}

fn clips(st: &AppState, n: &Needle) -> Vec<Found> {
    let now = st.wall as i64;
    best(
        st.clips
            .ordered()
            .filter(|c| !c.is_image())
            .filter_map(|c| {
                Some(Found {
                    key: key(5, c.id),
                    icon: Icon::Clipboard,
                    tint: Color::hex(0x82C6FF),
                    title: line_of(&c.text),
                    detail: format!("{} · {}", t!("Copied", "Đã sao chép"), age_label(now, c.at)),
                    verb: Verb::Copy,
                    command: Command::Clip(ClipCmd::Copy(c.id)),
                    score: n.score(&c.text, "")?,
                })
            })
            .collect(),
    )
}

fn shelf(st: &AppState, n: &Needle) -> Vec<Found> {
    best(
        st.store
            .shelf
            .items
            .iter()
            .filter_map(|item| {
                let name = item.path.rsplit(['\\', '/']).find(|s| !s.is_empty()).unwrap_or(&item.path);
                Some(Found {
                    key: key(6, item.id),
                    icon: Icon::Tray,
                    tint: Color::hex(0xFFBF82),
                    title: name.to_string(),
                    detail: t!("On the shelf", "Trên Kệ tệp").to_string(),
                    verb: Verb::Open,
                    command: Command::Shelf(ShelfCmd::Open(item.id)),
                    score: n.score(name, "")?,
                })
            })
            .collect(),
    )
}

fn notices(st: &AppState, n: &Needle) -> Vec<Found> {
    if !st.settings.notices.app_notifications {
        return Vec::new();
    }
    best(
        st.recent_notices
            .iter()
            .filter_map(|(id, note)| {
                let text = [note.title.as_str(), note.body.as_str()]
                    .into_iter()
                    .filter(|s| !s.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join(": ");
                Some(Found {
                    key: key(7, *id),
                    icon: Icon::Bell,
                    tint: Color::hex(0xFF8FA3),
                    title: line_of(&text),
                    detail: format!("{} · {}", t!("Notification", "Thông báo"), note.app),
                    verb: Verb::Copy,
                    score: n.score(&text, &note.app)?,
                    command: Command::CopyText(text),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use notchneik_core::app_notify::AppNotice;

    fn state() -> AppState {
        let mut st = AppState::new(Default::default(), Default::default());
        let now = st.local;
        st.settings.notices.app_notifications = true;
        st.store.todo.add("Gửi báo giá cho khách", None, now);
        st.store.notes.add("Mẫu báo giá: cộng VAT 10%".into(), 1);
        st.store.notes.add("https://example.com/bao-gia".into(), 2);
        st.clips.add("Báo giá quý IV\nđã duyệt", 3);
        st.clips.add("số điện thoại", 4);
        st.store.shelf.add(&[r"D:\Việc\Báo giá.xlsx".to_string()], now);
        st.keep_notice(AppNotice {
            app: "Zalo".into(),
            title: "Khách A".into(),
            body: "Xin báo giá".into(),
            ..Default::default()
        });
        st
    }

    #[test]
    fn one_query_reaches_every_place() {
        let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
        let found = find(&state(), "bao gia");
        let mut sources: Vec<u64> = found.iter().map(|f| f.key >> 56).collect();
        sources.sort_unstable();
        assert_eq!(sources, [3, 4, 4, 5, 6, 7]);
        assert!(!found.iter().any(|f| f.title.contains("điện thoại")));
        assert!(found.windows(2).all(|w| w[0].score >= w[1].score));
        let page = find(&state(), "cong viec");
        assert!(page.iter().any(|f| f.command == Command::SetPage(PageKind::Todo)));
        assert!(find(&state(), "thong bao")
            .iter()
            .any(|f| f.command == Command::SettingsSection(crate::settings_window::Section::Notices)));
    }

    #[test]
    fn tools_tucked_away_are_still_found() {
        let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
        for (query, cmd) in [
            ("ghi am", ToolCmd::Show(Tab::Voice)),
            ("mã màu", ToolCmd::PickColor),
            ("sap xep", ToolCmd::OpenSort),
            ("hen gio", ToolCmd::ShowTimer),
            ("độ sáng", ToolCmd::ShowControls),
        ] {
            assert!(
                find(&state(), query).iter().any(|f| f.command == Command::Tool(cmd.clone())),
                "{query}"
            );
        }
    }

    #[test]
    fn a_sum_typed_in_the_box_is_answered_first() {
        let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
        let mut st = state();
        st.clips.add("12*3 = ?", 5);
        let found = find(&st, "12*3");
        assert_eq!((found[0].title.as_str(), found[0].verb), ("= 36", Verb::Copy));
        assert_eq!(found[0].command, Command::CopyText("36".into()));
        assert!(found[0].is_answer() && found.len() > 1);
        assert!(find(&st, "250 km in miles")[0].title.starts_with("= 155,34"));
        assert!(!find(&st, "bao gia").iter().any(Found::is_answer));
        // Đổi tiền: chưa có tỷ giá thì mời tải, có rồi thì ra kết quả kèm nguồn.
        assert_eq!(find(&st, "100 usd in vnd")[0].command, Command::Tool(ToolCmd::FetchRates));
        st.rates = Some(crate::services::rates::RatesInfo {
            rates: [("USD".to_string(), 1.0), ("VND".to_string(), 26_000.0)].into(),
            next: 0,
        });
        let money = &find(&st, "100 usd in vnd")[0];
        assert_eq!(money.command, Command::CopyText("2600000".into()));
        assert!(money.detail.contains("exchangerate-api.com"));
    }

    #[test]
    fn text_is_copied_and_links_are_opened() {
        let found = find(&state(), "bao gia");
        let verb = |source: u64| found.iter().filter(|f| f.key >> 56 == source).map(|f| f.verb).collect::<Vec<_>>();
        assert!(verb(4).contains(&Verb::Open) && verb(4).contains(&Verb::Copy));
        assert_eq!(verb(5), [Verb::Copy]);
        assert_eq!(verb(6), [Verb::Open]);
    }

    #[test]
    fn a_page_or_notice_the_user_turned_off_is_not_searched() {
        let mut st = state();
        st.settings.pages.clipboard = false;
        st.settings.pages.todo = false;
        st.settings.notices.app_notifications = false;
        let sources: Vec<u64> = find(&st, "bao gia").iter().map(|f| f.key >> 56).collect();
        assert_eq!(sources, [6]);
    }

    #[test]
    fn only_the_latest_notices_are_kept() {
        let mut st = AppState::new(Default::default(), Default::default());
        for i in 0..80 {
            st.keep_notice(AppNotice {
                app: "Zalo".into(),
                title: format!("tin {i}"),
                body: String::new(),
                ..Default::default()
            });
        }
        assert_eq!(st.recent_notices.len(), crate::state::MAX_NOTICES);
        assert_eq!(st.recent_notices[0].1.title, "tin 79");
    }
}
