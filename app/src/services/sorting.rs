//! Reading a folder and moving its loose files into subfolders. Each job has its own thread,
//! because a network drive can be slow. Windows is never allowed to overwrite a file.

use super::rename::mv;
use crate::events::{AppEvent, EventSink};
use notchneik_core::rename::{undo, Move, Report, Why};
use notchneik_core::sorting::{may_sort, run, stays, Entry, Step};
use std::os::windows::fs::MetadataExt;
use windows::core::{GUID, HSTRING};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, FILETIME, SYSTEMTIME};
use windows::Win32::Storage::FileSystem::{CreateDirectoryW, FileTimeToLocalFileTime, RemoveDirectoryW};
use windows::Win32::System::Time::FileTimeToSystemTime;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_LocalAppData, FOLDERID_ProgramData, FOLDERID_ProgramFiles,
    FOLDERID_ProgramFilesX86, FOLDERID_RoamingAppData, FOLDERID_Windows,
};

/// More files than this in one folder: sort what was read, the rest on the next run.
const MAX_FILES: usize = 5000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Downloads,
    Desktop,
    Documents,
    Other,
}

#[derive(Clone, Debug)]
pub enum Job {
    /// Ask for a folder in Windows' own dialog, then read it.
    Choose,
    Look(Place),
    Sort(String, Vec<Step>),
    Undo(Vec<Move>, Vec<String>),
}

/// Why a folder can't be sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Windows, a program folder or a whole drive.
    Protected,
    Unreadable,
}

#[derive(Clone, Debug)]
pub enum News {
    Looked(Place, String, Result<Vec<Entry>, Refused>),
    /// The dialog was closed without choosing.
    NotChosen,
    Done(Done),
}

/// `moves` and `made`: what an undo would still have to put back.
#[derive(Clone, Debug, Default)]
pub struct Done {
    pub report: Report,
    pub folders: usize,
    pub moves: Vec<Move>,
    pub made: Vec<String>,
    pub undone: bool,
}

fn known(id: &GUID) -> Option<String> {
    super::search::known_folder(id)
}

fn protected() -> Vec<String> {
    [
        FOLDERID_Windows,
        FOLDERID_ProgramFiles,
        FOLDERID_ProgramFilesX86,
        FOLDERID_ProgramData,
        FOLDERID_RoamingAppData,
        FOLDERID_LocalAppData,
    ]
    .iter()
    .filter_map(known)
    .collect()
}

/// Year and month in local time.
fn month(filetime: u64) -> Option<(i32, u8)> {
    let utc = FILETIME {
        dwLowDateTime: filetime as u32,
        dwHighDateTime: (filetime >> 32) as u32,
    };
    let (mut local, mut t) = (FILETIME::default(), SYSTEMTIME::default());
    unsafe {
        FileTimeToLocalFileTime(&utc, &mut local).ok()?;
        FileTimeToSystemTime(&local, &mut t).ok()?;
    }
    (t.wYear >= 1980).then_some((t.wYear as i32, t.wMonth as u8))
}

pub fn look(folder: &str) -> Result<Vec<Entry>, Refused> {
    const HIDDEN_OR_SYSTEM: u32 = 0x2 | 0x4;
    if !may_sort(folder, &protected()) {
        return Err(Refused::Protected);
    }
    let dir = std::fs::read_dir(folder).map_err(|_| Refused::Unreadable)?;
    let entry = |e: std::io::Result<std::fs::DirEntry>| {
        let e = e.ok()?;
        let meta = e.metadata().ok()?;
        // A name Windows allows but text can't hold would move to a different name.
        let name = e.file_name().into_string().ok()?;
        let plain = meta.is_file() && meta.file_attributes() & HIDDEN_OR_SYSTEM == 0;
        (plain && !stays(&name)).then(|| Entry {
            name,
            month: month(meta.last_write_time()),
        })
    };
    Ok(dir.filter_map(entry).take(MAX_FILES).collect())
}

fn mkdir(path: &str) -> Result<bool, Why> {
    match unsafe { CreateDirectoryW(&HSTRING::from(path), None) } {
        Ok(()) => Ok(true),
        Err(e) if e.code() == ERROR_ALREADY_EXISTS.to_hresult() => {
            // A file may have that name: nothing can go in there.
            std::path::Path::new(path).is_dir().then_some(false).ok_or(Why::Taken)
        }
        Err(e) => Err(Why::from_code(e.code().0 & 0xFFFF)),
    }
}

fn work(job: Job) -> News {
    match job {
        Job::Choose => match super::recorder::ask_folder(notchneik_core::t!("Choose a folder to sort", "Chọn thư mục cần sắp xếp"))
        {
            Some(path) => {
                let found = look(&path);
                News::Looked(Place::Other, path, found)
            }
            None => News::NotChosen,
        },
        Job::Look(place) => {
            let id = match place {
                Place::Desktop => FOLDERID_Desktop,
                Place::Documents => FOLDERID_Documents,
                _ => FOLDERID_Downloads,
            };
            let path = known(&id).unwrap_or_default();
            let found = if path.is_empty() { Err(Refused::Unreadable) } else { look(&path) };
            News::Looked(place, path, found)
        }
        Job::Sort(folder, steps) => {
            let done = run(&folder, &steps, &mut mkdir, &mut mv);
            let folders: std::collections::BTreeSet<_> = steps.iter().map(|s| &s.folder).collect();
            News::Done(Done {
                folders: folders.len(),
                moves: done.report.moves.clone(),
                made: done.made,
                report: done.report,
                undone: false,
            })
        }
        Job::Undo(moves, made) => {
            let report = undo(&moves, &mut mv);
            // Only empty folders can be removed this way.
            let gone = |p: &String| unsafe { RemoveDirectoryW(&HSTRING::from(p.as_str())) }.is_ok();
            let mut left: Vec<String> = made.into_iter().rev().filter(|p| !gone(p)).collect();
            left.reverse();
            let still = |m: &Move| std::path::Path::new(&m.1).exists();
            News::Done(Done {
                moves: moves.into_iter().filter(still).collect(),
                made: left,
                report,
                undone: true,
                folders: 0,
            })
        }
    }
}

/// `false`: no thread, nothing was changed.
pub fn start(job: Job, sink: EventSink) -> bool {
    std::thread::Builder::new()
        .name("namibar-sort".into())
        .spawn(move || sink.send(AppEvent::Sorting(work(job))))
        .inspect_err(|e| crate::pwarn!("sort: thread failed ({e})"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use notchneik_core::sorting::{plan, By};

    #[test]
    fn a_real_folder_is_sorted_and_put_back() {
        let _en = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::En);
        let dir = std::env::temp_dir().join(format!("namibar-sorting-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Documents")).unwrap();
        std::fs::create_dir_all(dir.join("Hồ sơ")).unwrap();
        for n in ["Báo giá.pdf", "ảnh.jpg", "Excel.lnk", "phim.mp4.part"] {
            std::fs::write(dir.join(n), n).unwrap();
        }
        std::fs::write(dir.join("Documents").join("Báo giá.pdf"), "old").unwrap();
        let folder = dir.to_string_lossy().into_owned();
        // The temp folder is inside AppData, which is refused on purpose.
        let files: Vec<Entry> = ["Báo giá.pdf", "ảnh.jpg"]
            .map(|n| Entry {
                name: n.into(),
                month: month(std::fs::metadata(dir.join(n)).unwrap().last_write_time()),
            })
            .into();
        assert!(files[0].month.is_some_and(|(y, m)| y > 2000 && (1..=12).contains(&m)));
        let News::Done(done) = work(Job::Sort(folder, plan(&files, By::Kind))) else {
            panic!()
        };
        assert_eq!((done.report.renamed, done.folders, done.made.len()), (2, 2, 1));
        let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
        assert_eq!(read("Documents/Báo giá.pdf"), "old");
        assert_eq!(read("Documents/Báo giá (2).pdf"), "Báo giá.pdf");
        assert_eq!(read("Pictures/ảnh.jpg"), "ảnh.jpg");
        let News::Done(back) = work(Job::Undo(done.moves, done.made)) else {
            panic!()
        };
        assert!(back.undone && back.moves.is_empty() && back.made.is_empty());
        assert_eq!((read("Báo giá.pdf"), read("ảnh.jpg")), ("Báo giá.pdf".into(), "ảnh.jpg".into()));
        assert!(!dir.join("Pictures").exists() && dir.join("Hồ sơ").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn windows_itself_is_refused() {
        let windows = known(&FOLDERID_Windows).unwrap();
        assert_eq!(look(&windows), Err(Refused::Protected));
        assert_eq!(look("C:\\"), Err(Refused::Protected));
        assert_eq!(look("C:\\no such folder here"), Err(Refused::Unreadable));
    }
}
