//! Đổi định dạng tệp: loại tệp, những gì đổi được, và PDF ghép từ ảnh.
//!
//! Phỏng theo `src/tools/convert.rs` và `src/tools/pdf.rs` của PixelPerch (MIT,
//! xem LICENSE). Phần gọi Office và Windows nằm ở `app/src/services/convert`.

use crate::i18n::Text;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Picture,
    Document,
    Pdf,
    Sheet,
    Slides,
    Video,
    Sound,
    /// Bất cứ tệp hay thư mục nào: chỉ để nén ZIP.
    Any,
}

const PICTURE: &[&str] = &["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp", "heic"];
const DOCUMENT: &[&str] = &["docx", "doc", "docm", "rtf", "odt", "txt"];
const SHEET: &[&str] = &["xlsx", "xls", "xlsm", "xlsb", "ods", "csv"];
const SLIDES: &[&str] = &["pptx", "ppt", "pptm", "ppsx", "odp"];
const PDF: &[&str] = &["pdf"];
const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "wmv", "mkv", "3gp", "webm"];
const SOUND: &[&str] = &["mp3", "m4a", "wav", "wma", "aac", "flac", "ogg", "amr"];

const KINDS: [(Kind, &[&str]); 7] = [
    (Kind::Document, DOCUMENT),
    (Kind::Sheet, SHEET),
    (Kind::Slides, SLIDES),
    (Kind::Pdf, PDF),
    (Kind::Picture, PICTURE),
    (Kind::Video, VIDEO),
    (Kind::Sound, SOUND),
];

/// Mọi đuôi tệp nhận được, cho hộp thoại chọn tệp.
pub fn endings() -> impl Iterator<Item = &'static str> {
    KINDS.iter().flat_map(|(_, all)| all.iter().copied())
}

impl Kind {
    pub fn label(self) -> Text {
        match self {
            Kind::Picture => Text::new("picture", "ảnh"),
            Kind::Document => Text::new("document", "văn bản"),
            Kind::Pdf => Text::new("PDF", "PDF"),
            Kind::Sheet => Text::new("spreadsheet", "bảng tính"),
            Kind::Slides => Text::new("presentation", "trình chiếu"),
            Kind::Video => Text::new("video", "video"),
            Kind::Sound => Text::new("sound", "âm thanh"),
            Kind::Any => Text::new("any kind", "các loại"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum To {
    Pdf,
    Docx,
    Txt,
    Xlsx,
    /// Mỗi trang tính một tệp.
    Csv,
    Pptx,
    Jpg,
    Png,
    /// Ảnh JPG thu nhỏ để gửi đi.
    Small,
    Mp4,
    /// Video tối đa 720p để gửi đi.
    LightVideo,
    Mp3,
    M4a,
    Wav,
    /// Âm thanh nén mạnh, đủ rõ cho giọng nói.
    LightSound,
    /// Mọi tệp vào một tệp nén.
    Zip,
}

/// Cạnh dài nhất của ảnh thu nhỏ (điểm ảnh).
pub const SMALL_SIDE: u32 = 1920;

impl To {
    pub fn label(self) -> Text {
        match self {
            To::Pdf => Text::new("PDF", "PDF"),
            To::Docx => Text::new("Word", "Word"),
            To::Txt => Text::new("Text", "Văn bản"),
            To::Xlsx => Text::new("Excel", "Excel"),
            To::Csv => Text::new("CSV", "CSV"),
            To::Pptx => Text::new("PowerPoint", "PowerPoint"),
            To::Jpg => Text::new("JPG", "Ảnh JPG"),
            To::Png => Text::new("PNG", "Ảnh PNG"),
            To::Small => Text::new("Smaller", "Ảnh nhẹ"),
            To::Mp4 => Text::new("MP4", "MP4"),
            To::LightVideo => Text::new("Smaller", "Video nhẹ"),
            To::Mp3 => Text::new("MP3", "MP3"),
            To::M4a => Text::new("M4A", "M4A"),
            To::Wav => Text::new("WAV", "WAV"),
            To::LightSound => Text::new("Smaller", "Âm thanh nhẹ"),
            To::Zip => Text::new("ZIP", "ZIP"),
        }
    }

    pub fn ending(self) -> &'static str {
        match self {
            To::Pdf => "pdf",
            To::Docx => "docx",
            To::Txt => "txt",
            To::Xlsx => "xlsx",
            To::Csv => "csv",
            To::Pptx => "pptx",
            To::Jpg | To::Small => "jpg",
            To::Mp4 | To::LightVideo => "mp4",
            To::Mp3 => "mp3",
            To::M4a | To::LightSound => "m4a",
            To::Wav => "wav",
            To::Zip => "zip",
            To::Png => "png",
        }
    }
}

/// Đuôi tệp viết thường. Tách theo cả `\` để chạy đúng trên mọi hệ khi kiểm thử.
pub fn ending_of(path: &str) -> String {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

pub fn kind_of(path: &str) -> Option<Kind> {
    let ending = ending_of(path);
    KINDS.iter().find(|(_, all)| all.contains(&ending.as_str())).map(|k| k.0)
}

/// Các tệp cùng loại với tệp đổi được đầu tiên: chúng được đổi cùng nhau.
pub fn together(files: &[String]) -> Option<(Kind, Vec<String>)> {
    let kind = files.iter().find_map(|f| kind_of(f))?;
    Some((kind, files.iter().filter(|f| kind_of(f) == Some(kind)).cloned().collect()))
}

/// Các định dạng mời chọn, trừ định dạng mà mọi tệp đang có sẵn. `office`: máy
/// có chương trình Office đọc được loại tệp này.
pub fn offers(kind: Kind, files: &[String], office: bool) -> Vec<To> {
    let all: &[To] = match kind {
        Kind::Any => &[To::Zip],
        Kind::Picture => &[To::Pdf, To::Jpg, To::Png, To::Small],
        Kind::Video => &[To::Mp4, To::LightVideo, To::Mp3],
        Kind::Sound => &[To::Mp3, To::M4a, To::Wav, To::LightSound],
        Kind::Pdf if office => &[To::Docx, To::Txt, To::Jpg, To::Png],
        Kind::Pdf => &[To::Jpg, To::Png],
        _ if !office => &[],
        Kind::Document => &[To::Pdf, To::Docx, To::Txt, To::Jpg, To::Png],
        Kind::Sheet => &[To::Pdf, To::Xlsx, To::Csv],
        Kind::Slides => &[To::Pdf, To::Pptx, To::Jpg, To::Png],
    };
    let same = |to: To, file: &String| match ending_of(file).as_str() {
        _ if matches!(to, To::Small | To::LightVideo | To::LightSound) => false,
        "jpeg" => to == To::Jpg,
        e => e == to.ending(),
    };
    all.iter().copied().filter(|to| !files.iter().all(|f| same(*to, f))).collect()
}

/// Khung hình và số bit mỗi giây của video mới. Giữ tỷ lệ, không bao giờ phóng to;
/// `small`: cạnh ngắn tối đa 720. Bộ mã hóa cần cạnh chẵn.
pub fn video_target((w, h): (u32, u32), fps: f32, small: bool) -> Option<(u32, u32, u32)> {
    if w == 0 || h == 0 {
        return None;
    }
    let short = if small { 720.0 } else { 2160.0 };
    let k = (short / w.min(h) as f32).min(1.0);
    let even = |side: u32| ((side as f32 * k / 2.0).round() as u32 * 2).max(2);
    let (w, h) = (even(w), even(h));
    let per_dot = if small { 0.06 } else { 0.1 };
    let bits = w as f32 * h as f32 * fps.clamp(10.0, 60.0) * per_dot;
    Some((w, h, bits.clamp(300_000.0, 40_000_000.0) as u32))
}

/// Tên Windows chấp nhận: trang tính được đặt tên theo cách tệp không được.
pub fn cleaned(name: &str) -> String {
    let ok = |c: char| !c.is_control() && !"<>:\"/\\|?*".contains(c);
    let name: String = name.chars().map(|c| if ok(c) { c } else { '_' }).collect();
    name.trim().trim_end_matches('.').to_string()
}

/// Ảnh JPEG và kích thước điểm ảnh của nó.
pub struct Page {
    pub jpeg: Vec<u8>,
    pub size: (u32, u32),
}

/// Cạnh dài của khổ A4 (point), để in ra đúng cỡ thường dùng.
const LONG_SIDE: f32 = 842.0;

fn page_size((w, h): (u32, u32)) -> (f32, f32) {
    let k = LONG_SIDE / w.max(h).max(1) as f32;
    (w.max(1) as f32 * k, h.max(1) as f32 * k)
}

/// Tệp PDF mà mỗi trang là một ảnh phủ kín. Đối tượng 1 là mục lục, 2 là danh
/// sách trang, rồi mỗi trang ba đối tượng: trang, lệnh vẽ, ảnh.
pub fn pdf_of(pages: &[Page]) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut starts = Vec::new();
    let mut object = |out: &mut Vec<u8>, body: &[&[u8]]| {
        starts.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", starts.len()).as_bytes());
        body.iter().for_each(|b| out.extend_from_slice(b));
        out.extend_from_slice(b"\nendobj\n");
    };
    object(&mut out, &[b"<< /Type /Catalog /Pages 2 0 R >>"]);
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
    let list = format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), kids.join(" "));
    object(&mut out, &[list.as_bytes()]);
    for (i, p) in pages.iter().enumerate() {
        let (w, h) = page_size(p.size);
        let (drawn, picture) = (4 + i * 3, 5 + i * 3);
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Contents {drawn} 0 R \
             /Resources << /XObject << /P {picture} 0 R >> >> >>"
        );
        object(&mut out, &[page.as_bytes()]);
        let draw = format!("q {w:.2} 0 0 {h:.2} 0 0 cm /P Do Q");
        object(
            &mut out,
            &[format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()).as_bytes()],
        );
        let head = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 \
             /Filter /DCTDecode /Length {} >>\nstream\n",
            p.size.0,
            p.size.1,
            p.jpeg.len()
        );
        object(&mut out, &[head.as_bytes(), &p.jpeg, b"\nendstream"]);
    }
    let table = out.len();
    let count = starts.len() + 1;
    out.extend_from_slice(format!("xref\n0 {count}\n0000000000 65535 f \n").as_bytes());
    for s in &starts {
        out.extend_from_slice(format!("{s:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n").as_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(all: &[&str]) -> Vec<String> {
        all.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_first_file_that_can_be_converted_decides() {
        let files = names(&[r"D:\a.zip", r"D:\Báo cáo.v2\Quý 4.DOCX", r"D:\b.xlsx", r"D:\c.doc"]);
        let (kind, same) = together(&files).unwrap();
        assert_eq!(kind, Kind::Document);
        assert_eq!(same, names(&[r"D:\Báo cáo.v2\Quý 4.DOCX", r"D:\c.doc"]));
        assert!(together(&names(&[r"D:\thư.mục\tệp", "x.exe"])).is_none());
        assert!(endings().all(|e| kind_of(&format!("a.{e}")).is_some()));
    }

    #[test]
    fn what_is_offered_depends_on_office_and_skips_the_same_format() {
        assert_eq!(
            offers(Kind::Document, &names(&["a.docx"]), true),
            [To::Pdf, To::Txt, To::Jpg, To::Png]
        );
        assert_eq!(offers(Kind::Sheet, &names(&["a.csv"]), true), [To::Pdf, To::Xlsx]);
        assert!(offers(Kind::Slides, &names(&["a.pptx"]), false).is_empty());
        assert_eq!(offers(Kind::Pdf, &names(&["a.pdf"]), false), [To::Jpg, To::Png]);
        assert_eq!(offers(Kind::Picture, &names(&["a.jpeg"]), false), [To::Pdf, To::Png, To::Small]);
        assert_eq!(
            offers(Kind::Picture, &names(&["a.jpg", "b.png"]), false),
            [To::Pdf, To::Jpg, To::Png, To::Small]
        );
    }

    #[test]
    fn video_and_sound_have_their_own_formats() {
        assert_eq!(offers(Kind::Video, &names(&["a.MP4"]), false), [To::LightVideo, To::Mp3]);
        assert_eq!(offers(Kind::Video, &names(&["a.mov"]), false), [To::Mp4, To::LightVideo, To::Mp3]);
        assert_eq!(offers(Kind::Sound, &names(&["a.m4a"]), false), [To::Mp3, To::Wav, To::LightSound]);
        // Quay dọc vẫn dọc, video nhỏ không bị phóng to.
        assert_eq!(video_target((1080, 1920), 30.0, true).map(|t| (t.0, t.1)), Some((720, 1280)));
        assert_eq!(video_target((641, 360), 30.0, true).map(|t| (t.0, t.1)), Some((642, 360)));
        let (full, small) = (
            video_target((1920, 1080), 30.0, false).unwrap(),
            video_target((1920, 1080), 30.0, true).unwrap(),
        );
        assert!(full.2 > small.2 * 3 && small.2 > 1_000_000);
        assert_eq!(video_target((0, 1080), 30.0, true), None);
    }

    #[test]
    fn sheet_names_become_file_names() {
        assert_eq!(cleaned("Thu/chi: T12?"), "Thu_chi_ T12_");
        assert_eq!(cleaned(" kho. "), "kho");
    }

    #[test]
    fn the_pdf_table_points_at_every_object() {
        let page = |n: u8| Page {
            jpeg: vec![0xFF, 0xD8, n, 0xFF, 0xD9],
            size: (40, 20),
        };
        let pdf = pdf_of(&[page(1), page(2)]);
        let find = |needle: &[u8]| pdf.windows(needle.len()).position(|w| w == needle).expect("found");
        assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
        let table = find(b"xref\n0 9\n");
        let at = find(b"startxref\n") + 10;
        assert_eq!(&pdf[at..][..table.to_string().len()], table.to_string().as_bytes());
        // Bỏ dòng tiêu đề và mục trống; mỗi mục 20 byte.
        let entries = &pdf[table + 9 + 20..];
        for i in 0..8 {
            let at: usize = std::str::from_utf8(&entries[i * 20..i * 20 + 10]).unwrap().parse().unwrap();
            assert!(pdf[at..].starts_with(format!("{} 0 obj", i + 1).as_bytes()), "object {}", i + 1);
        }
        assert_eq!(page_size((4000, 2000)), (842.0, 421.0));
    }
}
