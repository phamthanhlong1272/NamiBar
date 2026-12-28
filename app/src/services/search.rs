//! Tìm tệp trên máy bằng bộ máy của dự án Anything (`anything-core`, MIT).
//!
//! Một luồng sở hữu [`Engine`]: lập danh sách tệp, theo dõi thay đổi và trả lời
//! các lượt tìm. Trang chỉ gửi [`Req`] và nhận [`Update`], không bao giờ chờ.
//! Tài liệu (PDF, Word, Excel…) được đọc trong tiến trình phụ: chính tệp chạy
//! này với tham số riêng (xem [`run_if_worker`]), nên một tệp hỏng không làm
//! tắt thanh. Không có dữ liệu nào rời khỏi máy.

use crate::events::{AppEvent, EventSink};
use anything_core::config::{normalize_root, DataPaths};
use anything_core::engine::{Engine, EngineOptions, FileTables, OnlineFiles, Recognition};
use anything_core::filetypes::Category;
use anything_core::query::SearchOptions;
use anything_core::search::SearchRequest;
use notchneik_core::search_roots;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::core::{GUID, HSTRING};
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS};
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Programs, SHGetKnownFolderPath,
    KF_FLAG_DEFAULT,
};

/// Số kết quả gửi về trang; tổng số vẫn được báo riêng.
const MAX_ROWS: usize = 60;
/// Độ dài đoạn trích (byte) quanh chữ tìm thấy trong tài liệu.
const SNIPPET_BYTES: usize = 160;
/// Nhịp cập nhật trạng thái và kết quả khi trang đang mở.
const REFRESH: Duration = Duration::from_millis(700);
/// Thời gian tối đa chờ bộ máy ghi xong khi thoát.
const STOP_WAIT: Duration = Duration::from_secs(3);
/// `DRIVE_FIXED` của Windows: ổ gắn trong máy.
const DRIVE_FIXED: u32 = 3;

/// Mỗi lúc chỉ một luồng được giữ thư mục dữ liệu: tắt rồi bật lại ngay thì
/// luồng mới chờ luồng cũ ghi (hoặc xóa) xong.
static ONE: Mutex<()> = Mutex::new(());

/// Nhóm tệp để thu hẹp kết quả.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    All,
    Folders,
    Documents,
    Images,
    Videos,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::All, Kind::Folders, Kind::Documents, Kind::Images, Kind::Videos];

    fn filter(self) -> &'static str {
        match self {
            Kind::All => "",
            Kind::Folders => "folder:",
            Kind::Documents => "type:document",
            Kind::Images => "type:image",
            Kind::Videos => "type:video",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub kind: Kind,
}

/// Hình dạng của một kết quả, để chọn biểu tượng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Folder,
    App,
    Image,
    Media,
    File,
}

/// Một dòng kết quả.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: u64,
    pub name: String,
    pub dir: String,
    pub path: String,
    pub shape: Shape,
    /// Đoạn chữ tìm thấy bên trong tài liệu (khi tên tệp không khớp).
    pub snippet: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// Đang lập danh sách hoặc đọc tài liệu.
    pub busy: bool,
    pub entries: usize,
    /// Số tài liệu còn chờ đọc nội dung.
    pub pending: usize,
}

#[derive(Clone, Debug)]
pub enum Update {
    Status(Status),
    Results {
        query: Query,
        rows: Vec<Row>,
        total: usize,
        /// Chữ đã được sửa chính tả: `(đã gõ, đã dùng)` không có thì để trống.
        corrected: bool,
    },
    /// Bộ máy không mở được.
    Failed,
}

#[derive(Debug)]
pub enum Req {
    Query(Query),
    /// Trang đã đóng: ngừng cập nhật kết quả.
    Rest,
    /// Người dùng đã mở kết quả này: lần sau xếp lên trước.
    Used(u64),
    Contents(bool),
    /// Xóa danh sách đã lập khi dừng.
    Forget,
    Stop,
}

pub struct SearchService {
    tx: Sender<Req>,
    done: Receiver<()>,
    /// Cờ hủy của lượt tìm gần nhất.
    cancel: Mutex<Arc<AtomicBool>>,
    shared: Arc<Mutex<Arc<AtomicBool>>>,
}

impl SearchService {
    pub fn start(sink: EventSink, contents: bool) -> std::io::Result<Self> {
        let (tx, rx) = channel();
        let (done_tx, done) = channel();
        let first = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(first.clone()));
        let current = shared.clone();
        std::thread::Builder::new().name("notchneik-search".into()).spawn(move || {
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&rx, &sink, contents, &current)));
            if ran.is_err() {
                sink.send(AppEvent::Search(Update::Failed));
            }
            let _ = done_tx.send(());
        })?;
        Ok(Self {
            tx,
            done,
            cancel: Mutex::new(first),
            shared,
        })
    }

    pub fn send(&self, req: Req) {
        if matches!(req, Req::Query(_) | Req::Rest) {
            self.interrupt();
        }
        let _ = self.tx.send(req);
    }

    pub fn set_contents(&self, on: bool) {
        self.send(Req::Contents(on));
    }

    /// Dừng lượt tìm đang chạy: đã có yêu cầu mới hơn.
    fn interrupt(&self) {
        let fresh = Arc::new(AtomicBool::new(false));
        let mut cancel = self.cancel.lock().unwrap_or_else(|e| e.into_inner());
        cancel.store(true, Ordering::Relaxed);
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = fresh.clone();
        *cancel = fresh;
    }
}

impl Drop for SearchService {
    fn drop(&mut self) {
        self.interrupt();
        let _ = self.tx.send(Req::Stop);
        if let Err(RecvTimeoutError::Timeout) = self.done.recv_timeout(STOP_WAIT) {
            crate::pwarn!("search: still writing after {} s", STOP_WAIT.as_secs());
        }
    }
}

/// Nếu tiến trình này được mở để đọc tài liệu thì làm việc đó rồi thoát.
pub fn run_if_worker() {
    if std::env::args().nth(1).as_deref() != Some(anything_core::worker::WORKER_ARG) {
        return;
    }
    // Đọc tài liệu là việc nền: nhường CPU cho ứng dụng đang dùng.
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
    }
    anything_core::worker::run_if_worker();
}

fn run(rx: &Receiver<Req>, sink: &EventSink, mut contents: bool, cancel: &Mutex<Arc<AtomicBool>>) {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = crate::paths::search_dir();
    let engine = match open(DataPaths::in_dir(&dir)) {
        Ok(e) => e,
        Err(e) => {
            crate::pwarn!("search: index not opened ({e})");
            sink.send(AppEvent::Search(Update::Failed));
            return;
        }
    };
    configure(&engine, contents, places());
    let mut query: Option<Query> = None;
    let mut last_status = Status::default();
    let mut last_change = 0;
    let mut forget = false;
    'serve: loop {
        let first = if query.is_some() {
            match rx.recv_timeout(REFRESH) {
                Ok(r) => Some(r),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(r) => Some(r),
                Err(_) => break,
            }
        };
        let mut fresh = false;
        for req in first.into_iter().chain(rx.try_iter()) {
            match req {
                Req::Query(q) => {
                    query = Some(q);
                    fresh = true;
                }
                Req::Rest => query = None,
                Req::Used(id) => {
                    if let Err(e) = engine.record_use(&[id]) {
                        crate::pwarn!("search: usage not saved ({e})");
                    }
                }
                Req::Contents(on) if on != contents => {
                    contents = on;
                    configure(&engine, contents, places());
                }
                Req::Contents(_) => {}
                Req::Forget => forget = true,
                Req::Stop => break 'serve,
            }
        }
        let Some(q) = &query else { continue };
        let status = status_of(&engine);
        if fresh || status != last_status {
            sink.send(AppEvent::Search(Update::Status(status.clone())));
            last_status = status;
        }
        let change = engine.change_count();
        if !q.text.trim().is_empty() && (fresh || change != last_change) {
            last_change = change;
            let flag = cancel.lock().unwrap_or_else(|e| e.into_inner()).clone();
            if let Some(update) = find(&engine, q, &flag) {
                sink.send(AppEvent::Search(update));
            }
        }
    }
    drop(engine);
    if forget {
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => crate::pinfo!("search: index removed"),
            Err(e) => crate::pwarn!("search: index not removed ({e})"),
        }
    }
}

fn open(paths: DataPaths) -> Result<Engine, anything_core::engine::EngineError> {
    Engine::open(EngineOptions {
        paths,
        read_only: false,
        worker_exe: std::env::current_exe().ok(),
        live: true,
        check_now: false,
        recognition: Recognition::Off,
        // Đọc bảng tệp của ổ đĩa cần quyền quản trị: không bao giờ hỏi.
        file_tables: FileTables::Off,
        online_files: OnlineFiles::System,
    })
}

/// Các thư mục cần đọc nội dung và các nơi chỉ tìm theo tên.
struct Places {
    documents: Vec<String>,
    names: Vec<String>,
}

fn places() -> Places {
    let folders = |ids: &[GUID]| ids.iter().filter_map(known_folder).collect::<Vec<_>>();
    let mut names = folders(&[FOLDERID_Programs, FOLDERID_CommonPrograms]);
    names.extend(fixed_drives());
    Places {
        documents: folders(&[FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads]),
        names,
    }
}

pub(super) fn known_folder(id: &GUID) -> Option<String> {
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        path.filter(|p| std::path::Path::new(p).is_dir())
    }
}

fn fixed_drives() -> Vec<String> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| format!("{}:\\", (b'A' + i) as char))
        .filter(|d| unsafe { GetDriveTypeW(&HSTRING::from(d.as_str())) } == DRIVE_FIXED)
        .collect()
}

/// Thư mục con thấy được của `path`, trừ thư mục hệ thống và lối tắt thư mục.
fn subfolders(path: &str) -> Vec<String> {
    use std::os::windows::fs::MetadataExt;
    let Ok(dir) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    dir.flatten()
        .filter(|e| {
            let hidden = FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0;
            e.file_type().is_ok_and(|t| t.is_dir())
                && e.metadata().is_ok_and(|m| m.file_attributes() & hidden == 0)
                && !search_roots::skipped(&e.file_name().to_string_lossy())
        })
        .filter_map(|e| e.path().to_str().map(str::to_string))
        .collect()
}

fn configure(engine: &Engine, contents: bool, places: Places) {
    let normal = |v: Vec<String>| v.iter().filter_map(|p| normalize_root(p).ok()).collect::<Vec<_>>();
    let plan = search_roots::plan(&normal(places.documents), &normal(places.names), &subfolders);
    let old = engine.config();
    let mut new = old.clone();
    new.names_only = plan.iter().filter(|r| !r.contents).map(|r| r.path.clone()).collect();
    new.roots = plan.into_iter().map(|r| r.path).collect();
    new.index_contents = contents;
    new.content_threads = 2;
    new.max_file_size_mb = 64;
    // Đọc chữ trong ảnh và tải tệp trên mây tốn máy và mạng: không làm.
    new.ocr = false;
    new.ocr_images = false;
    new.cloud_read = false;
    new.normalize();
    if new == old {
        return;
    }
    crate::pinfo!(
        "search: {} folders, contents {}",
        new.roots.len(),
        if contents { "on" } else { "off" }
    );
    if let Err(e) = engine.set_config(new) {
        crate::pwarn!("search: settings not applied ({e})");
    }
}

fn status_of(engine: &Engine) -> Status {
    let s = engine.status();
    Status {
        busy: s.busy,
        entries: s.entries,
        pending: s.content_pending,
    }
}

/// `None` khi lượt tìm bị hủy vì đã có yêu cầu mới hơn.
fn find(engine: &Engine, q: &Query, cancel: &AtomicBool) -> Option<Update> {
    let request = SearchRequest {
        text: q.text.trim().to_string(),
        filter: q.kind.filter().to_string(),
        options: SearchOptions {
            favor_used: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let found = match engine.search(&request, cancel) {
        Ok(f) => f,
        Err(anything_core::search::SearchError::Cancelled) => return None,
        Err(e) => {
            crate::pwarn!("search: failed ({e})");
            Default::default()
        }
    };
    let top = &found.hits[..found.hits.len().min(MAX_ROWS)];
    let ids: Vec<u64> = top.iter().map(|h| h.id).collect();
    let mut rows = Vec::with_capacity(top.len());
    for (hit, entry) in top.iter().zip(engine.entries(&ids)) {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let Some(e) = entry else { continue };
        let snippet = (hit.content_match() && !hit.name_match())
            .then(|| engine.snippet(&found.plan, hit.id, SNIPPET_BYTES))
            .flatten()
            .map(|s| s.text.split_whitespace().collect::<Vec<_>>().join(" "));
        let path = e.path();
        let (name, shape) = describe(e.name, e.category);
        rows.push(Row {
            id: e.id,
            name,
            dir: e.dir,
            path,
            shape,
            snippet,
        });
    }
    Some(Update::Results {
        query: q.clone(),
        rows,
        total: found.hits.len(),
        corrected: !found.corrections.is_empty(),
    })
}

/// Tên hiển thị và hình dạng: lối tắt ứng dụng hiện không có đuôi `.lnk`.
fn describe(name: String, category: Category) -> (String, Shape) {
    let ext = PathBuf::from(&name).extension().map(|e| e.to_string_lossy().to_lowercase());
    if category != Category::Folder && matches!(ext.as_deref(), Some("lnk" | "exe" | "appref-ms" | "url")) {
        let short = if ext.as_deref() == Some("exe") {
            name
        } else {
            name[..name.rfind('.').unwrap_or(name.len())].to_string()
        };
        return (short, Shape::App);
    }
    let shape = match category {
        Category::Folder => Shape::Folder,
        Category::Image => Shape::Image,
        Category::Audio | Category::Video => Shape::Media,
        _ => Shape::File,
    };
    (name, shape)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_shows_as_an_app() {
        assert_eq!(describe("Word.lnk".into(), Category::Other), ("Word".into(), Shape::App));
        assert_eq!(describe("ảnh.png".into(), Category::Image), ("ảnh.png".into(), Shape::Image));
        assert_eq!(describe("a.lnk".into(), Category::Folder).1, Shape::Folder);
    }

    /// Đo khi cần: `cargo test --release search_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "đo RAM và CPU, mất vài phút"]
    fn search_cost_at_rest() {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
        use windows::Win32::System::Threading::GetProcessTimes;
        const FILES: usize = 100_000;
        let ram_mb = || unsafe {
            let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
            let size = std::mem::size_of_val(&m) as u32;
            GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size).unwrap();
            m.PrivateUsage as f64 / 1_048_576.0
        };
        let cpu_ms = || unsafe {
            let [mut a, mut b, mut kernel, mut user] = [FILETIME::default(); 4];
            GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user).unwrap();
            let ms = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) / 10_000;
            ms(kernel) + ms(user)
        };
        let base = std::env::temp_dir().join(format!("namibar-cost-{}", std::process::id()));
        let names = base.join("names");
        for d in 0..FILES / 200 {
            let dir = names.join(format!("Dự án {d}"));
            std::fs::create_dir_all(&dir).unwrap();
            for f in 0..200 {
                std::fs::write(dir.join(format!("Báo giá khách hàng {d}-{f}.xlsx")), "").unwrap();
            }
        }
        let before = ram_mb();
        let started = std::time::Instant::now();
        let engine = open(DataPaths::in_dir(&base.join("index"))).unwrap();
        let place = names.to_str().unwrap().to_string();
        configure(
            &engine,
            true,
            Places {
                documents: Vec::new(),
                names: vec![place],
            },
        );
        assert!(engine.wait_idle(Some(Duration::from_secs(300))));
        let listed = started.elapsed();
        std::thread::sleep(Duration::from_secs(5));
        let (ram, cpu) = (ram_mb(), cpu_ms());
        std::thread::sleep(Duration::from_secs(30));
        let idle_cpu = cpu_ms() - cpu;
        let q = Query {
            text: "bao gia 499-19".into(),
            kind: Kind::All,
        };
        let asked = std::time::Instant::now();
        let hit = find(&engine, &q, &AtomicBool::new(false)).is_some();
        println!(
            "COST files={} listed={listed:?} ram_before={before:.1}MB ram_rest={ram:.1}MB idle_cpu_30s={idle_cpu}ms query={:?} found={hit}",
            engine.status().entries,
            asked.elapsed()
        );
        drop(engine);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Bộ máy thật trên một thư mục tạm: tìm không dấu theo tên, tìm chữ bên
    /// trong tệp, và thư mục chỉ tìm theo tên thì không đọc nội dung.
    #[test]
    fn finds_names_without_accents_and_words_inside_documents() {
        let base = std::env::temp_dir().join(format!("namibar-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (docs, other) = (base.join("docs"), base.join("other"));
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(docs.join("Báo giá quý IV.txt"), "Đơn giá gạch ốp lát").unwrap();
        std::fs::write(docs.join("ghi chú.txt"), "Hợp đồng với công ty Bình Minh").unwrap();
        std::fs::write(other.join("phim.txt"), "Bình Minh trên biển").unwrap();
        let mut options = EngineOptions::for_app();
        options.paths = DataPaths::in_dir(&base.join("index"));
        options.worker_exe = None;
        options.recognition = Recognition::Off;
        options.file_tables = FileTables::Off;
        options.live = false;
        let engine = Engine::open(options).unwrap();
        let text = |p: &std::path::Path| p.to_str().unwrap().to_string();
        configure(
            &engine,
            true,
            Places {
                documents: vec![text(&docs)],
                names: vec![text(&other)],
            },
        );
        assert!(engine.wait_idle(Some(Duration::from_secs(60))));
        let ask = |t: &str, kind: Kind| {
            let q = Query { text: t.into(), kind };
            match find(&engine, &q, &AtomicBool::new(false)) {
                Some(Update::Results { rows, .. }) => rows,
                other => panic!("{other:?}"),
            }
        };
        let by_name = ask("bao gia", Kind::All);
        assert_eq!(by_name.len(), 1, "{by_name:?}");
        assert_eq!(by_name[0].name, "Báo giá quý IV.txt");
        assert!(by_name[0].snippet.is_none());
        let inside = ask("binh minh", Kind::All);
        assert_eq!(inside.len(), 1, "chỉ tệp trong thư mục được đọc nội dung: {inside:?}");
        assert!(inside[0].snippet.as_deref().is_some_and(|s| s.contains("Bình Minh")), "{inside:?}");
        assert_eq!(ask("phim", Kind::All).len(), 1);
        assert!(ask("phim", Kind::Images).is_empty());
        drop(engine);
        let _ = std::fs::remove_dir_all(&base);
    }
}
