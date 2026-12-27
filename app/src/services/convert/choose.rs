//! Files to convert, picked in Windows' own dialog or taken from the shelf.
//!
//! Adapted from PixelPerch (MIT, see LICENSE).

use super::{office, News, Picked};
use crate::events::{AppEvent, EventSink};
use crate::services::imaging::ComInit;
use notchneik_core::convert::{endings, together};
use notchneik_core::t;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::{Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH};

/// Every ending that can be converted: "*.docx;*.doc;…"
fn pattern() -> String {
    endings().map(|e| format!("*.{e}")).collect::<Vec<_>>().join(";")
}

fn pick() -> Result<Vec<String>> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM)?;
        dialog.SetTitle(&HSTRING::from(t!("Files to convert", "Chọn tệp để đổi định dạng")))?;
        let name = HSTRING::from(t!("Files that can be converted", "Tệp đổi được"));
        let pattern = HSTRING::from(pattern());
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: PCWSTR(name.as_ptr()),
            pszSpec: PCWSTR(pattern.as_ptr()),
        }])?;
        // Fails too when it is closed without a choice.
        dialog.Show(HWND::default())?;
        let items = dialog.GetResults()?;
        let path = |i| -> Result<String> {
            let p = items.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(s)
        };
        (0..items.GetCount()?).map(path).collect()
    }
}

/// Which of `files` go together, and whether Office can read them.
fn sort(files: Vec<String>) -> Option<Picked> {
    let all = files.len();
    let files: Vec<String> = files.into_iter().filter(|f| Path::new(f).is_file()).collect();
    let (kind, files) = together(&files)?;
    Some(Picked {
        kind,
        skipped: all - files.len(),
        files,
        office: office::can(kind),
    })
}

/// Does `find` on a thread of its own (a dialog waits, and so may a network
/// drive) and reports what to convert. One at a time.
fn ask(sink: EventSink, find: impl FnOnce() -> Option<Vec<String>> + Send + 'static) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let reply = sink.clone();
    let spawned = std::thread::Builder::new().name("namibar-choose".into()).spawn(move || {
        let _com = ComInit::new(COINIT_APARTMENTTHREADED);
        let news = match find() {
            Some(files) => sort(files).map_or(News::NoneFit, |p| News::Picked(Some(p))),
            None => News::Picked(None),
        };
        BUSY.store(false, Ordering::Release);
        reply.send(AppEvent::Convert(news));
    });
    if let Err(e) = spawned {
        BUSY.store(false, Ordering::Release);
        crate::pwarn!("convert: file dialog thread failed ({e})");
        sink.send(AppEvent::Convert(News::Picked(None)));
    }
}

/// Shows Windows' dialog.
pub fn choose(sink: EventSink) {
    ask(sink, || pick().ok());
}

/// Looks through files that are known already (the shelf).
pub fn survey(files: Vec<String>, sink: EventSink) {
    ask(sink, move || Some(files));
}

#[cfg(test)]
mod tests {
    use super::*;
    use notchneik_core::convert::{kind_of, Kind};

    #[test]
    fn the_dialog_lists_what_can_be_converted() {
        assert!(pattern().split(';').all(|e| kind_of(&e.replace('*', "a")).is_some()));
    }

    #[test]
    fn folders_and_missing_files_are_left_out() {
        let dir = std::env::temp_dir().join(format!("namibar-sort-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("folder.png")).unwrap();
        std::fs::write(dir.join("a.png"), b"x").unwrap();
        std::fs::write(dir.join("b.zip"), b"x").unwrap();
        let at = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let picked = sort(vec![at("folder.png"), at("gone.docx"), at("a.png"), at("b.zip")]).unwrap();
        assert_eq!((picked.kind, picked.files, picked.skipped), (Kind::Picture, vec![at("a.png")], 3));
        assert!(sort(vec![at("b.zip")]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
