//! Đổi tên tệp và thư mục trên Kệ. Mỗi lượt chạy trên một luồng riêng rồi thôi,
//! vì ổ mạng có thể chậm. Windows không bao giờ được phép ghi đè tệp có sẵn.

use crate::events::{AppEvent, EventSink};
use notchneik_core::rename::{run, undo, Item, Move, Report, Row, Why};
use windows::core::HSTRING;
use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVE_FILE_FLAGS};

#[derive(Clone, Debug)]
pub enum Job {
    Rename(Vec<Item>, Vec<Row>),
    Undo(Vec<Move>),
}

/// Kết quả của một lượt; `undone`: đó là lượt hoàn tác.
#[derive(Clone, Debug)]
pub struct Done {
    pub report: Report,
    pub undone: bool,
}

pub(super) fn mv(from: &str, to: &str) -> Result<(), Why> {
    // Không có MOVEFILE_REPLACE_EXISTING: tên đã có thì báo lỗi.
    unsafe { MoveFileExW(&HSTRING::from(from), &HSTRING::from(to), MOVE_FILE_FLAGS(0)) }.map_err(|e| Why::from_code(e.code().0 & 0xFFFF))
}

pub fn work(job: &Job) -> Done {
    let (report, undone) = match job {
        Job::Rename(items, rows) => (run(items, rows, &mut mv), false),
        Job::Undo(moves) => (undo(moves, &mut mv), true),
    };
    Done { report, undone }
}

/// `false`: không mở được luồng, chưa có gì thay đổi.
pub fn start(job: Job, sink: EventSink) -> bool {
    let run = move || sink.send(AppEvent::Renamed(work(&job)));
    std::thread::Builder::new()
        .name("namibar-rename".into())
        .spawn(run)
        .inspect_err(|e| crate::pwarn!("rename: thread failed ({e})"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use notchneik_core::datetime::Date;
    use notchneik_core::rename::{follow, items, preview, Recipe};

    #[test]
    fn files_on_disk_get_their_new_names_and_the_old_ones_back() {
        let dir = std::env::temp_dir().join(format!("namibar-rename-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Hồ sơ")).unwrap();
        let at = |n: &str| dir.join(n).to_string_lossy().into_owned();
        for n in ["Ảnh 02.txt", "x.txt", "taken 03.txt"] {
            std::fs::write(at(n), n).unwrap();
        }
        // "x" nhận tên mà "Ảnh 02" đang có.
        let list = items([(at("x.txt"), false), (at("Ảnh 02.txt"), false), (at("Hồ sơ"), true)]);
        let recipe = Recipe {
            name: "Ảnh".into(),
            number: true,
            ..Default::default()
        };
        let mut rows = preview(&list, &recipe, Date::default());
        rows[0].to = "Ảnh 02.txt".into();
        rows[1].to = "Ảnh 01.txt".into();
        let done = work(&Job::Rename(list.clone(), rows));
        assert_eq!((done.report.renamed, done.report.failed.len()), (3, 0));
        assert_eq!(std::fs::read_to_string(at("Ảnh 02.txt")).unwrap(), "x.txt");
        assert_eq!(std::fs::read_to_string(at("Ảnh 01.txt")).unwrap(), "Ảnh 02.txt");
        assert_eq!(follow(&list[2].path, &done.report.moves), at("Ảnh 03"));
        assert!(dir.join("Ảnh 03").is_dir());
        let back = work(&Job::Undo(done.report.moves));
        assert!(back.undone && back.report.failed.is_empty());
        assert_eq!(std::fs::read_to_string(at("x.txt")).unwrap(), "x.txt");
        assert!(dir.join("Hồ sơ").is_dir());
        // Tên đã có tệp khác thì tệp đó còn nguyên.
        let one = items([(at("x.txt"), false)]);
        let mut rows = preview(&one, &Recipe::default(), Date::default());
        rows[0].to = "taken 03.txt".into();
        let done = work(&Job::Rename(one, rows));
        assert_eq!(done.report.failed, [("x.txt".to_string(), Why::Taken)]);
        assert_eq!(std::fs::read_to_string(at("taken 03.txt")).unwrap(), "taken 03.txt");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
