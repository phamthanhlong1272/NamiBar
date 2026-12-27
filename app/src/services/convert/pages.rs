//! A PDF's pages as pictures, drawn by Windows itself.
//!
//! Adapted from PixelPerch (MIT, see LICENSE).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{Error, Result, HSTRING};
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::StorageFile;
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Win32::Foundation::ERROR_WRONG_PASSWORD;
use windows::Win32::Graphics::Imaging::{CLSID_WICJpegEncoder, CLSID_WICPngEncoder};

use notchneik_core::convert::To;
use notchneik_core::t;

/// A page is measured at 96 dots per inch and drawn at 200.
const SCALE: f32 = 200.0 / 96.0;
/// The longest side of a picture: posters would fill the memory.
const LONGEST: f32 = 6000.0;

pub fn locked() -> &'static str {
    t!("That file has a password", "Tệp này có mật khẩu")
}

fn why(e: &Error) -> String {
    crate::pdebug!("pdf: {e}");
    if e.code() == ERROR_WRONG_PASSWORD.to_hresult() {
        locked().into()
    } else {
        t!("That PDF can’t be read", "Không đọc được tệp PDF này").into()
    }
}

fn open(file: &Path) -> std::result::Result<PdfDocument, String> {
    let load = || PdfDocument::LoadFromFileAsync(&StorageFile::GetFileFromPathAsync(&HSTRING::from(file))?.get()?)?.get();
    load().map_err(|e| why(&e))
}

/// Says why `file` can't be opened, if it can't.
pub fn check(file: &Path) -> std::result::Result<(), String> {
    open(file).map(|_| ())
}

/// The picture's size for a page of `w` × `h`.
fn size(w: f32, h: f32) -> (u32, u32) {
    let k = SCALE.min(LONGEST / w.max(h).max(1.0));
    let px = |v: f32| (v * k).round().max(1.0) as u32;
    (px(w), px(h))
}

fn page(pdf: &PdfDocument, i: u32, to: To) -> Result<Vec<u8>> {
    let page = pdf.GetPage(i)?;
    let s = page.Size()?;
    let (w, h) = size(s.Width, s.Height);
    let how = PdfPageRenderOptions::new()?;
    how.SetDestinationWidth(w)?;
    how.SetDestinationHeight(h)?;
    how.SetBitmapEncoderId(if to == To::Jpg { CLSID_WICJpegEncoder } else { CLSID_WICPngEncoder })?;
    let stream = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&stream, &how)?.get()?;
    let len = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    reader.LoadAsync(len)?.get()?;
    let mut out = vec![0u8; len as usize];
    reader.ReadBytes(&mut out)?;
    Ok(out)
}

/// Draws every page of `file` into the folder `out`. An empty error means it
/// was stopped.
pub fn draw(file: &Path, to: To, out: &Path, stop: &AtomicBool, progress: &dyn Fn(f32)) -> std::result::Result<Vec<PathBuf>, String> {
    let pdf = open(file)?;
    let n = pdf.PageCount().map_err(|e| why(&e))?;
    (0..n)
        .map(|i| {
            if stop.load(Ordering::Relaxed) {
                return Err(String::new());
            }
            let path = out.join(format!("page{i}.{}", to.ending()));
            let bytes = page(&pdf, i, to).map_err(|e| why(&e))?;
            std::fs::write(&path, bytes).map_err(|e| {
                crate::pdebug!("pdf page: {e}");
                t!("There is no room for the pictures", "Ổ đĩa không đủ chỗ cho ảnh").to_string()
            })?;
            progress((i + 1) as f32 / n as f32);
            Ok(path)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_drawn_sharp_but_posters_stay_within_bounds() {
        // A4 at 96 dots per inch.
        assert_eq!(size(793.7, 1122.5), (1654, 2339));
        let (w, h) = size(10_000.0, 5_000.0);
        assert_eq!((w, h), (6000, 3000));
        assert_eq!(size(0.0, 0.0), (1, 1));
    }
}
