//! Puts the loose files of one folder into subfolders, by kind or by month. Folders, shortcuts and
//! unfinished downloads stay where they are, and no file is ever overwritten.
//!
//! No Windows calls here: `mkdir` and `mv` are passed in.

use crate::convert::ending_of;
use crate::rename::{split_name, Move, Report, Why};
use crate::t;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    #[default]
    Kind,
    Month,
    KindAndMonth,
}

/// A loose file. `month`: when it was last changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub month: Option<(i32, u8)>,
}

/// One file and the subfolder it goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    pub folder: String,
}

/// Files that must stay: shortcuts, half-finished downloads, Windows' own and Office's lock files.
pub fn stays(name: &str) -> bool {
    const ENDINGS: &[&str] = &["lnk", "url", "crdownload", "part", "partial", "download", "opdownload", "tmp"];
    let lower = name.to_lowercase();
    lower == "desktop.ini" || lower.starts_with("~$") || lower.starts_with('.') || ENDINGS.contains(&ending_of(name).as_str())
}

fn kind_folder(name: &str) -> &'static str {
    const PICTURES: &[&str] = &[
        "png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp", "heic", "svg", "ico", "psd", "ai", "raw",
    ];
    const DOCUMENTS: &[&str] = &["pdf", "docx", "doc", "docm", "rtf", "odt", "txt", "md", "epub"];
    const SHEETS: &[&str] = &["xlsx", "xls", "xlsm", "xlsb", "ods", "csv"];
    const SLIDES: &[&str] = &["pptx", "ppt", "pptm", "ppsx", "pps", "odp"];
    const VIDEO: &[&str] = &["mp4", "mkv", "mov", "avi", "wmv", "webm", "m4v", "flv"];
    const SOUND: &[&str] = &["mp3", "m4a", "wav", "flac", "aac", "ogg", "wma", "opus"];
    const PACKED: &[&str] = &["zip", "rar", "7z", "tar", "gz", "iso"];
    const SETUP: &[&str] = &["exe", "msi", "msix", "appx", "msixbundle", "appxbundle", "apk"];
    let ending = ending_of(name);
    let is = |list: &[&str]| list.contains(&ending.as_str());
    match () {
        _ if is(PICTURES) => t!("Pictures", "Ảnh"),
        _ if is(DOCUMENTS) => t!("Documents", "Tài liệu"),
        _ if is(SHEETS) => t!("Spreadsheets", "Bảng tính"),
        _ if is(SLIDES) => t!("Presentations", "Trình chiếu"),
        _ if is(VIDEO) => t!("Videos", "Video"),
        _ if is(SOUND) => t!("Audio", "Âm thanh"),
        _ if is(PACKED) => t!("Archives", "Tệp nén"),
        _ if is(SETUP) => t!("Installers", "Bộ cài"),
        _ => t!("Other files", "Tệp khác"),
    }
}

/// Where each file goes. A file without a readable date stays when sorting by month alone.
pub fn plan(files: &[Entry], by: By) -> Vec<Step> {
    let step = |e: &Entry| {
        let month = e.month.map(|(y, m)| format!("{y}-{m:02}"));
        let kind = kind_folder(&e.name);
        let folder = match by {
            By::Kind => kind.to_string(),
            By::Month => month?,
            By::KindAndMonth => month.map_or(kind.to_string(), |m| format!("{kind}\\{m}")),
        };
        Some(Step {
            name: e.name.clone(),
            folder,
        })
    };
    files.iter().filter_map(step).collect()
}

/// Subfolders with the number of files each gets and one of their names.
pub fn groups(steps: &[Step]) -> Vec<(String, usize, String)> {
    let mut all: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    for s in steps {
        all.entry(&s.folder).or_insert((0, &s.name)).0 += 1;
    }
    all.into_iter().map(|(f, (n, one))| (f.to_string(), n, one.to_string())).collect()
}

/// Whether `folder` may be sorted: an ordinary folder, not a whole drive, and not in one of the
/// places Windows and programs run from.
pub fn may_sort(folder: &str, protected: &[String]) -> bool {
    let tidy = |p: &str| p.trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase();
    let path = tidy(folder);
    if path.len() < 3 || path.ends_with(':') || path.starts_with(r"\\?\") {
        return false;
    }
    !protected
        .iter()
        .map(|p| tidy(p))
        .any(|p| !p.is_empty() && (path == p || path.starts_with(&format!("{p}\\"))))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sorted {
    pub report: Report,
    /// Folders created on the way, outermost first: undoing removes the ones left empty.
    pub made: Vec<String>,
}

/// Moves the files. `mkdir` returns whether it created the folder; `mv` must fail when the target
/// name is taken. Such a file gets the next free "name (2)".
pub fn run(
    folder: &str,
    steps: &[Step],
    mkdir: &mut dyn FnMut(&str) -> Result<bool, Why>,
    mv: &mut dyn FnMut(&str, &str) -> Result<(), Why>,
) -> Sorted {
    let root = folder.trim_end_matches(['\\', '/']);
    let mut out = Sorted::default();
    let mut ready: BTreeMap<&str, Result<(), Why>> = BTreeMap::new();
    for s in steps {
        let there = *ready.entry(&s.folder).or_insert_with(|| {
            let mut path = root.to_string();
            for part in s.folder.split('\\') {
                path = format!("{path}\\{part}");
                if mkdir(&path)? {
                    out.made.push(path.clone());
                }
            }
            Ok(())
        });
        match there.and_then(|()| place(root, s, mv)) {
            Ok(step) => {
                out.report.moves.push(step);
                out.report.renamed += 1;
            }
            Err(why) => out.report.failed.push((s.name.clone(), why)),
        }
    }
    out
}

fn place(root: &str, s: &Step, mv: &mut dyn FnMut(&str, &str) -> Result<(), Why>) -> Result<Move, Why> {
    let from = format!("{root}\\{}", s.name);
    let (stem, ending) = split_name(&s.name, false);
    for n in 1..100 {
        let name = if n == 1 { s.name.clone() } else { format!("{stem} ({n}){ending}") };
        let to = format!("{root}\\{}\\{name}", s.folder);
        match mv(&from, &to) {
            Ok(()) => return Ok((from, to)),
            Err(Why::Taken) => {}
            Err(why) => return Err(why),
        }
    }
    Err(Why::Taken)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rename::undo;
    use std::collections::BTreeSet;

    fn files(names: &[&str]) -> Vec<Entry> {
        let e = |n: &&str| Entry {
            name: n.to_string(),
            month: Some((2026, 9)),
        };
        names.iter().map(e).collect()
    }

    #[test]
    fn files_go_by_kind_month_or_both() {
        let _en = crate::i18n::scoped(crate::i18n::Lang::En);
        let mut list = files(&["a.PDF", "b.jpg", "c.xyz", "no ending"]);
        list[2].month = None;
        let to = |by| plan(&list, by).into_iter().map(|s| s.folder).collect::<Vec<_>>();
        assert_eq!(to(By::Kind), ["Documents", "Pictures", "Other files", "Other files"]);
        assert_eq!(to(By::Month), ["2026-09"; 3]);
        assert_eq!(
            to(By::KindAndMonth)[..3],
            ["Documents\\2026-09", "Pictures\\2026-09", "Other files"]
        );
        let all = plan(&list, By::Kind);
        assert_eq!(groups(&all)[1], ("Other files".to_string(), 2, "c.xyz".to_string()));
    }

    #[test]
    fn shortcuts_and_unfinished_downloads_stay() {
        for n in [
            "Excel.lnk",
            "phim.mp4.crdownload",
            "desktop.ini",
            "~$bao gia.docx",
            ".gitignore",
            "x.TMP",
        ] {
            assert!(stays(n), "{n}");
        }
        assert!(!stays("bao gia.docx"));
    }

    #[test]
    fn system_places_and_whole_drives_are_refused() {
        let no = [r"C:\Windows".to_string(), r"C:\Program Files".to_string(), String::new()];
        for p in [r"C:\", "D:", r"c:\windows", r"C:/Windows/Temp", r"C:\Program Files\App\", ""] {
            assert!(!may_sort(p, &no), "{p}");
        }
        assert!(may_sort(r"C:\Users\Nami\Downloads", &no));
        assert!(may_sort(r"C:\Windows old files", &no));
    }

    /// A disk with only names, on which moving onto a taken name fails.
    #[test]
    fn nothing_is_overwritten_and_undo_puts_everything_back() {
        let _en = crate::i18n::scoped(crate::i18n::Lang::En);
        let disk = std::cell::RefCell::new(BTreeSet::from([
            r"D:\In\a.pdf".to_string(),
            r"D:\In\open.pdf".into(),
            r"D:\In\b.jpg".into(),
            r"D:\In\Documents".into(),
            r"D:\In\Documents\a.pdf".into(),
        ]));
        let before = disk.borrow().clone();
        let mut mkdir = |p: &str| Ok(disk.borrow_mut().insert(p.to_string()));
        let mut mv = |from: &str, to: &str| {
            let mut d = disk.borrow_mut();
            if from.contains("open") {
                return Err(Why::Busy);
            }
            if d.contains(to) {
                return Err(Why::Taken);
            }
            if !d.remove(from) {
                return Err(Why::Gone);
            }
            d.insert(to.to_string());
            Ok(())
        };
        let steps = plan(&files(&["a.pdf", "open.pdf", "b.jpg"]), By::Kind);
        let done = run(r"D:\In\", &steps, &mut mkdir, &mut mv);
        assert_eq!(
            (done.report.renamed, done.made.as_slice()),
            (2, &[r"D:\In\Pictures".to_string()][..])
        );
        assert_eq!(done.report.failed, [("open.pdf".to_string(), Why::Busy)]);
        assert!(disk.borrow().contains(r"D:\In\Documents\a (2).pdf"));
        assert_eq!(undo(&done.report.moves, &mut mv).renamed, 2);
        disk.borrow_mut().remove(&done.made[0]);
        assert_eq!(*disk.borrow(), before);
    }
}
