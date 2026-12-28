//! Files into other formats, next to the originals, which stay as they are.
//!
//! Adapted from PixelPerch (MIT, see LICENSE). Nothing runs until the user
//! asks for a conversion, and nothing stays in memory after it.

mod archive;
mod choose;
mod documents;
mod media;
mod office;
mod pages;
mod pictures;

pub use choose::{choose, survey};

use crate::events::{AppEvent, EventSink};
use crate::services::imaging::{wic_factory, ComInit};
use documents::WorkDir;
use notchneik_core::convert::{cleaned, pdf_of, Kind, Page, To, SMALL_SIDE};
use notchneik_core::t;
use office::Made;
use std::cell::Cell;
use std::fs::OpenOptions;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Graphics::Imaging::IWICImagingFactory;
use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVE_FILE_FLAGS};
use windows::Win32::System::Com::COINIT_MULTITHREADED;

/// What a job or the file dialog has to say.
#[derive(Clone, Debug)]
pub enum News {
    /// Files to convert were chosen; `None`: the dialog was closed.
    Picked(Option<Picked>),
    /// None of the chosen files can be converted.
    NoneFit,
    Progress {
        job: u64,
        part: f32,
    },
    Done {
        job: u64,
        outcome: Outcome,
    },
}

/// Files of one kind, to be converted together.
#[derive(Clone, Debug, PartialEq)]
pub struct Picked {
    pub kind: Kind,
    pub files: Vec<String>,
    /// How many others were left out: another kind, folders, gone.
    pub skipped: usize,
    /// Microsoft Office on this PC can read this kind.
    pub office: bool,
}

/// The error with the plain Windows number, which `ErrorKind` goes by.
fn win_io(e: windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(e.code().0 & 0xFFFF)
}

/// A name in `dir` nothing has yet: "a.png", "a (2).png", …
pub fn free_name(dir: &Path, stem: &str, ending: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let first = dir.join(format!("{stem}.{ending}"));
    if !taken(&first) {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}).{ending}")))
        .find(|p| !taken(p))
        .unwrap_or(first)
}

/// Goes on with the next free name while others take them in between.
fn until_free<T>(dir: &Path, stem: &str, ending: &str, make: impl Fn(&Path) -> io::Result<T>) -> io::Result<(PathBuf, T)> {
    const TRIES: usize = 50;
    let mut last = io::Error::from(ErrorKind::AlreadyExists);
    for _ in 0..TRIES {
        let path = free_name(dir, stem, ending, Path::exists);
        match make(&path) {
            Ok(t) => return Ok((path, t)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

/// Writes `bytes` to a file that wasn't there before.
pub fn write_new(dir: &Path, stem: &str, ending: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let (path, mut file) = until_free(dir, stem, ending, |p| OpenOptions::new().write(true).create_new(true).open(p))?;
    file.write_all(bytes).inspect_err(|_| {
        let _ = std::fs::remove_file(&path);
    })?;
    Ok(path)
}

/// A file being made, under a name that says so; it goes away unless it is
/// finished.
struct Unfinished(PathBuf);

impl Unfinished {
    fn begin(dir: &Path, name: &str) -> io::Result<Unfinished> {
        write_new(dir, name, "part", &[]).map(Unfinished)
    }

    /// Gives it its name; a file that has it already stays as it is.
    fn finish(self, dir: &Path, stem: &str, ending: &str) -> io::Result<PathBuf> {
        let from = HSTRING::from(self.0.as_path());
        let moved = |to: &Path| unsafe { MoveFileExW(&from, &HSTRING::from(to), MOVE_FILE_FLAGS(0)) }.map_err(win_io);
        until_free(dir, stem, ending, moved).map(|(path, _)| path)
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        // Finished, it is no longer under this name.
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Logs why; gives `what`, for the user.
pub(super) fn cannot(what: &str, e: impl std::fmt::Display) -> String {
    crate::pdebug!("convert: {e}");
    what.to_string()
}

fn nothing() -> &'static str {
    t!("Nothing came out of that file", "Tệp này không cho ra kết quả nào")
}

fn unreadable() -> &'static str {
    t!("Windows can’t read that picture", "Windows không đọc được ảnh này")
}

fn no_room() -> &'static str {
    t!("That folder can’t be written to", "Không ghi được vào thư mục chứa tệp gốc")
}

/// The picture upright, no side longer than `side`.
fn read(wic: &IWICImagingFactory, file: &str, side: u32) -> Result<(u32, u32, Vec<u8>), String> {
    pictures::open(wic, Path::new(file))
        .and_then(|p| pictures::pixels(wic, &p, side))
        .map_err(|e| cannot(unreadable(), e))
}

/// A picture file's new bytes.
fn picture_bytes(files: &[String], to: To, stop: &AtomicBool, progress: &dyn Fn(f32)) -> Result<Vec<u8>, String> {
    let wic = wic_factory().map_err(|e| cannot(unreadable(), e))?;
    let (format, side) = match to {
        To::Png => (pictures::Format::Png, u32::MAX),
        To::Small => (pictures::Format::Light, SMALL_SIDE),
        _ => (pictures::Format::Jpeg, u32::MAX),
    };
    let encode = |file: &String| -> Result<Page, String> {
        let (w, h, px) = read(&wic, file, side)?;
        let jpeg = pictures::encode(&wic, w, h, &px, format)
            .map_err(|e| cannot(t!("That picture couldn’t be written", "Không ghi được ảnh này"), e))?;
        Ok(Page { jpeg, size: (w, h) })
    };
    if to != To::Pdf {
        return files
            .first()
            .ok_or_else(|| unreadable().to_string())
            .and_then(encode)
            .map(|p| p.jpeg);
    }
    let mut pages = Vec::new();
    for (i, f) in files.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            return Err(String::new());
        }
        // Which one it is matters among many.
        let named = |why: String| format!("{why}: {}", Path::new(f).file_name().unwrap_or_default().to_string_lossy());
        pages.push(encode(f).map_err(|e| if files.len() > 1 { named(e) } else { e })?);
        progress((i + 1) as f32 / files.len() as f32);
    }
    Ok(pdf_of(&pages))
}

/// A folder called `name` that wasn't there before.
fn new_folder(dir: &Path, name: &str) -> io::Result<PathBuf> {
    free_folder(dir, name, |p| std::fs::create_dir(p))
}

/// Does `make` with the first free name for a folder: "a", "a (2)", …
fn free_folder(dir: &Path, name: &str, make: impl Fn(&Path) -> io::Result<()>) -> io::Result<PathBuf> {
    let names = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name} ({n})")));
    for path in names.map(|n| dir.join(n)).take(1000) {
        match make(&path) {
            // (Moving onto a folder is "access denied".)
            Err(_) if path.exists() => {}
            done => return done.map(|()| path),
        }
    }
    Err(io::Error::from(ErrorKind::AlreadyExists))
}

/// Puts what was made next to the original: one file, or a folder of them
/// ("report 01.png", "prices - May.csv").
fn place(made: &[Made], dir: &Path, stem: &str, ending: &str, stop: &AtomicBool) -> io::Result<PathBuf> {
    if let [(one, _)] = made {
        let part = Unfinished::begin(dir, &format!("{stem}.{ending}"))?;
        std::fs::copy(one, &part.0)?;
        return part.finish(dir, stem, ending);
    }
    // Under a name that says it isn't finished, until it is.
    let folder = new_folder(dir, &format!("{stem}.part"))?;
    let digits = made.len().to_string().len();
    let fill = || {
        for (i, (file, name)) in made.iter().enumerate() {
            if stop.load(Ordering::Relaxed) {
                return Err(io::Error::from(ErrorKind::Interrupted));
            }
            let own = if name.is_empty() {
                format!("{stem} {:0digits$}", i + 1)
            } else {
                format!("{stem} - {}", cleaned(name))
            };
            std::fs::copy(file, free_name(&folder, &own, ending, Path::exists))?;
        }
        let from = HSTRING::from(folder.as_path());
        free_folder(dir, stem, |to| {
            unsafe { MoveFileExW(&from, &HSTRING::from(to), MOVE_FILE_FLAGS(0)) }.map_err(win_io)
        })
    };
    fill().inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&folder);
    })
}

fn unpackable() -> &'static str {
    t!(
        "Some files couldn’t be read",
        "Có tệp không đọc được, có thể đang mở ở ứng dụng khác"
    )
}

/// All of `files` in one ZIP next to the first.
fn make_zip(files: &[String], stop: &AtomicBool, progress: &dyn Fn(f32)) -> Result<String, String> {
    let first = Path::new(&files[0]);
    let dir = first.parent().ok_or(nothing())?;
    let name = if first.is_dir() { first.file_name() } else { first.file_stem() };
    let stem = name.ok_or(nothing())?.to_string_lossy();
    let part = Unfinished::begin(dir, &format!("{stem}.zip")).map_err(|e| cannot(no_room(), e))?;
    let out = OpenOptions::new().write(true).open(&part.0).map_err(|e| cannot(no_room(), e))?;
    archive::pack(files, out, stop, progress).map_err(|e| {
        if e.kind() == ErrorKind::Interrupted {
            String::new()
        } else {
            cannot(unpackable(), e)
        }
    })?;
    let done = part.finish(dir, &stem, "zip").map_err(|e| cannot(no_room(), e))?;
    Ok(done.to_string_lossy().into_owned())
}

/// One new file from `files` (several pictures become one PDF).
fn make(files: &[String], kind: Kind, to: To, stop: &AtomicBool, progress: &dyn Fn(f32)) -> Result<String, String> {
    if to == To::Zip {
        return make_zip(files, stop, progress);
    }
    let first = Path::new(&files[0]);
    if matches!(kind, Kind::Video | Kind::Sound) {
        return media::make(first, kind, to, stop, progress);
    }
    let (dir, stem) = first.parent().zip(first.file_stem()).ok_or(nothing())?;
    let stem = stem.to_string_lossy();
    if kind != Kind::Picture {
        let work = WorkDir::new().map_err(|e| cannot(t!("There is no room to work in", "Ổ đĩa không đủ chỗ để xử lý"), e))?;
        let made = documents::make(first, kind, to, &work, stop, progress)?;
        if stop.load(Ordering::Relaxed) || made.is_empty() {
            return Err(if made.is_empty() { nothing().into() } else { String::new() });
        }
        let placed = place(&made, dir, &stem, to.ending(), stop).map(|p| p.to_string_lossy().into_owned());
        return placed.map_err(|e| {
            if e.kind() == ErrorKind::Interrupted {
                String::new()
            } else {
                cannot(no_room(), e)
            }
        });
    }
    let part = Unfinished::begin(dir, &format!("{stem}.{}", to.ending())).map_err(|e| cannot(no_room(), e))?;
    std::fs::write(&part.0, picture_bytes(files, to, stop, progress)?).map_err(|e| cannot(no_room(), e))?;
    place_part(part, dir, &stem, to)
}

fn place_part(part: Unfinished, dir: &Path, stem: &str, to: To) -> Result<String, String> {
    let done = part.finish(dir, stem, to.ending()).map_err(|e| cannot(no_room(), e))?;
    Ok(done.to_string_lossy().into_owned())
}

/// How a job went.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub made: Vec<String>,
    /// The files that couldn't be converted, and why the first one couldn't.
    pub failed: Vec<String>,
    pub why: String,
    pub stopped: bool,
}

/// Converts `files` one after another (pictures into one PDF together). One
/// that can't be converted doesn't keep the others from it.
pub fn convert(files: &[String], kind: Kind, to: To, stop: &AtomicBool, progress: &dyn Fn(f32)) -> Outcome {
    let jobs: Vec<&[String]> = if to == To::Zip || (to == To::Pdf && kind == Kind::Picture) {
        vec![files]
    } else {
        files.chunks(1).collect()
    };
    let mut out = Outcome::default();
    for (i, job) in jobs.iter().enumerate() {
        let part = |p: f32| progress((i as f32 + p) / jobs.len() as f32);
        let done = if stop.load(Ordering::Relaxed) {
            Err(String::new())
        } else {
            make(job, kind, to, stop, &part)
        };
        match done {
            Ok(file) => out.made.push(file),
            // Stopped.
            Err(why) if why.is_empty() => {
                out.stopped = true;
                break;
            }
            Err(why) => {
                if out.failed.is_empty() {
                    out.why = why;
                }
                out.failed.push(job[0].clone());
            }
        }
        part(1.0);
    }
    out
}

/// The job going on, to stop it when the app ends.
static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

fn running() -> std::sync::MutexGuard<'static, Option<Arc<AtomicBool>>> {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Stops what is running and waits (not for long) until its unfinished file
/// is gone.
pub fn end() {
    const WAIT: Duration = Duration::from_secs(3);
    let since = Instant::now();
    if let Some(stop) = running().as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
    while running().is_some() && since.elapsed() < WAIT {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Runs a job in the background, telling `sink` how it goes. The flag stops it.
pub fn start(job: u64, files: Vec<String>, kind: Kind, to: To, sink: EventSink) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    *running() = Some(stop.clone());
    let tell = sink.clone();
    let spawned = std::thread::Builder::new().name("namibar-convert".into()).spawn(move || {
        let _com = ComInit::new(COINIT_MULTITHREADED);
        let told = Cell::new(0.0f32);
        let progress = |part: f32| {
            // A hundred steps are plenty.
            if part - told.get() >= 0.01 {
                told.set(part);
                tell.send(AppEvent::Convert(News::Progress { job, part }));
            }
        };
        let outcome = convert(&files, kind, to, &flag, &progress);
        *running() = None;
        tell.send(AppEvent::Convert(News::Done { job, outcome }));
    });
    if let Err(e) = spawned {
        *running() = None;
        let outcome = Outcome {
            why: cannot(nothing(), e),
            ..Default::default()
        };
        sink.send(AppEvent::Convert(News::Done { job, outcome }));
    }
    stop
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn several_results_get_a_folder_of_their_own() {
        let dir = std::env::temp_dir().join(format!("np-place-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("in")).unwrap();
        let go = AtomicBool::new(false);
        let made = |names: &[&str]| -> Vec<Made> {
            let file = |(i, n): (usize, &&str)| {
                let p = dir.join("in").join(format!("{i}"));
                std::fs::write(&p, [i as u8]).unwrap();
                (p, n.to_string())
            };
            names.iter().enumerate().map(file).collect()
        };
        assert_eq!(place(&made(&["Only"]), &dir, "a", "csv", &go).unwrap(), dir.join("a.csv"));
        let pages = place(&made(&[""; 10]), &dir, "a", "png", &go).unwrap();
        assert!(pages == dir.join("a") && pages.join("a 01.png").exists() && pages.join("a 10.png").exists());
        // Names files can't have, and two that end up the same.
        let sheets = place(&made(&["In|Out", "In\"Out"]), &dir, "a", "csv", &go).unwrap();
        assert_eq!(sheets, dir.join("a (2)"));
        assert!(sheets.join("a - In_Out.csv").exists() && sheets.join("a - In_Out (2).csv").exists());
        // Stopped: no half-filled folder stays.
        go.store(true, Ordering::Relaxed);
        assert!(place(&made(&["", ""]), &dir, "b", "png", &go).is_err());
        assert!(std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .all(|f| !f.file_name().to_string_lossy().starts_with('b')));
        assert!(std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .all(|f| !f.file_name().to_string_lossy().contains(".part")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_is_ever_written_over() {
        let d = Path::new("D:\\x");
        assert_eq!(free_name(d, "a", "png", |_| false), d.join("a.png"));
        let taken = [d.join("a.png"), d.join("a (2).png")];
        assert_eq!(free_name(d, "a", "png", |p| taken.contains(&p.to_path_buf())), d.join("a (3).png"));
    }

    #[test]
    fn a_name_taken_meanwhile_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("np-taken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let part = Unfinished::begin(&dir, "a.png").unwrap();
        std::fs::write(&part.0, b"new").unwrap();
        // Someone else saves under the name while it is being made.
        let taken = dir.join("a.png");
        let raced = std::cell::Cell::new(false);
        let (path, ()) = until_free(&dir, "a", "png", |p| {
            if !raced.replace(true) {
                std::fs::write(&taken, b"theirs").unwrap();
            }
            unsafe { MoveFileExW(&HSTRING::from(part.0.as_path()), &HSTRING::from(p), MOVE_FILE_FLAGS(0)) }.map_err(win_io)
        })
        .unwrap();
        assert_eq!(
            (std::fs::read(&taken).unwrap(), std::fs::read(&path).unwrap()),
            (b"theirs".to_vec(), b"new".to_vec())
        );
        let again = Unfinished::begin(&dir, "a.png").unwrap().finish(&dir, "a", "png").unwrap();
        assert!(again.ends_with("a (3).png"));
        // Never finished: gone.
        let p = Unfinished::begin(&dir, "b.png").unwrap();
        let name = p.0.clone();
        drop(p);
        assert!(!name.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pictures_are_converted_beside_the_originals() {
        let _com = ComInit::new(COINIT_MULTITHREADED);
        let dir = std::env::temp_dir().join(format!("np-convert-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wic = wic_factory().unwrap();
        let files: Vec<String> = ["a.png", "b.png"]
            .map(|n| {
                let p = dir.join(n);
                std::fs::write(
                    &p,
                    pictures::encode(&wic, 2, 1, &[9, 9, 9, 255, 0, 0, 0, 0], pictures::Format::Png).unwrap(),
                )
                .unwrap();
                p.to_string_lossy().into_owned()
            })
            .to_vec();
        let go = AtomicBool::new(false);
        let made = convert(&files, Kind::Picture, To::Jpg, &go, &|_| {}).made;
        assert_eq!(made.len(), 2);
        assert!(std::fs::read(&made[0]).unwrap().starts_with(&[0xFF, 0xD8]));
        let one = convert(&files, Kind::Picture, To::Pdf, &go, &|_| {}).made;
        assert_eq!(one.len(), 1);
        assert!(std::fs::read(&one[0]).unwrap().windows(8).any(|w| w == b"/Count 2"));
        // Stopped: nothing new, and no message.
        // A bad one in the middle: the others are made, and it is named.
        let bad = dir.join("bad.png");
        std::fs::write(&bad, b"no picture").unwrap();
        let mixed = [files[0].clone(), bad.to_string_lossy().into_owned(), files[1].clone()];
        let o = convert(&mixed, Kind::Picture, To::Jpg, &go, &|_| {});
        assert_eq!((o.made.len(), o.failed.as_slice(), o.why.as_str()), (2, &mixed[1..2], unreadable()));
        let o = convert(&mixed, Kind::Picture, To::Pdf, &go, &|_| {});
        assert!(o.made.is_empty() && o.why.ends_with("bad.png"));
        go.store(true, Ordering::Relaxed);
        assert_eq!(
            convert(&files, Kind::Picture, To::Jpg, &go, &|_| {}),
            Outcome {
                stopped: true,
                ..Default::default()
            }
        );
        assert!(files.iter().all(|f| Path::new(f).exists()));
        let left = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|f| f.path().extension().is_some_and(|e| e == "part"));
        assert!(!left, "an unfinished file stayed");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
