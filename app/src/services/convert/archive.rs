//! Nén tệp và thư mục thành một tệp ZIP mà Windows mở được.

use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Đã nén sẵn: nén lần nữa chỉ tốn CPU.
const PACKED: &[&str] = &[
    "zip", "7z", "rar", "gz", "jpg", "jpeg", "png", "webp", "heic", "gif", "mp3", "m4a", "mp4", "mov", "mkv", "docx", "xlsx", "pptx",
];
/// Từ cỡ này trở lên phải dùng ZIP64.
const LARGE: u64 = 0xFFFF_FFFF;

struct Entry {
    from: PathBuf,
    name: String,
    size: u64,
    folder: bool,
}

/// Thêm `path` và mọi thứ bên trong. Liên kết thư mục bị bỏ qua: đi theo nó có
/// thể vòng lại chính chỗ cũ.
fn gather(path: &Path, name: String, stop: &AtomicBool, out: &mut Vec<Entry>) -> io::Result<()> {
    if stop.load(Ordering::Relaxed) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let about = std::fs::metadata(path)?;
    out.push(Entry {
        from: path.to_path_buf(),
        name: name.clone(),
        size: if about.is_dir() { 0 } else { about.len() },
        folder: about.is_dir(),
    });
    if about.is_dir() {
        for inside in std::fs::read_dir(path)? {
            let inside = inside?;
            if !inside.file_type()?.is_symlink() {
                gather(
                    &inside.path(),
                    format!("{name}/{}", inside.file_name().to_string_lossy()),
                    stop,
                    out,
                )?;
            }
        }
    }
    Ok(())
}

/// "a.txt", rồi "a (2).txt" cho tệp cùng tên từ thư mục khác.
fn own_name(path: &Path, taken: &[String]) -> String {
    let full = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (stem, ending) = match full.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && !path.is_dir() => (s.to_string(), format!(".{e}")),
        _ => (full.clone(), String::new()),
    };
    let free = |n: &String| !taken.iter().any(|t| t.to_lowercase() == n.to_lowercase());
    std::iter::once(full)
        .chain((2..).map(|n| format!("{stem} ({n}){ending}")))
        .find(free)
        .unwrap_or_default()
}

pub fn pack(files: &[String], out: impl Write + Seek, stop: &AtomicBool, progress: &dyn Fn(f32)) -> io::Result<()> {
    let mut all = Vec::new();
    let mut top: Vec<String> = Vec::new();
    for f in files {
        let name = own_name(Path::new(f), &top);
        top.push(name.clone());
        gather(Path::new(f), name, stop, &mut all)?;
    }
    let total = all.iter().map(|e| e.size).sum::<u64>().max(1);
    let mut zip = ZipWriter::new(BufWriter::new(out));
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    for e in all {
        if e.folder {
            zip.add_directory(e.name, SimpleFileOptions::default())?;
            continue;
        }
        let packed = PACKED.contains(&notchneik_core::convert::ending_of(&e.name).as_str());
        let how = if packed {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        let options = SimpleFileOptions::default().compression_method(how).large_file(e.size >= LARGE);
        zip.start_file(e.name, options)?;
        let mut file = File::open(&e.from)?;
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let n = file.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            zip.write_all(&buffer[..n])?;
            done += n as u64;
            progress((done as f64 / total as f64).min(1.0) as f32);
        }
    }
    zip.finish()?.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn files_and_folders_come_back_as_they_were() {
        let dir = std::env::temp_dir().join(format!("namibar-zip-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Hồ sơ/trống")).unwrap();
        std::fs::create_dir_all(dir.join("khác")).unwrap();
        std::fs::write(dir.join("Hồ sơ/quý 4.txt"), "số liệu ".repeat(500)).unwrap();
        std::fs::write(dir.join("a.txt"), "một").unwrap();
        std::fs::write(dir.join("khác/A.txt"), "hai").unwrap();
        let at = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let mut out = Cursor::new(Vec::new());
        let go = AtomicBool::new(false);
        pack(&[at("Hồ sơ"), at("a.txt"), at("khác/A.txt")], &mut out, &go, &|_| {}).unwrap();
        assert!(out.get_ref().len() < 1500, "deflated");
        let mut back = zip::ZipArchive::new(out).unwrap();
        let mut read = |n: &str| {
            let mut s = String::new();
            back.by_name(n).unwrap().read_to_string(&mut s).unwrap();
            s
        };
        assert_eq!(read("Hồ sơ/quý 4.txt"), "số liệu ".repeat(500));
        assert_eq!((read("a.txt"), read("A (2).txt")), ("một".into(), "hai".into()));
        assert!(back.by_name("Hồ sơ/trống/").unwrap().is_dir());

        let stopped = pack(&[at("a.txt")], Cursor::new(Vec::new()), &AtomicBool::new(true), &|_| {});
        assert_eq!(stopped.unwrap_err().kind(), io::ErrorKind::Interrupted);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
