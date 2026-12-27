//! Dịch vụ giám sát hệ thống nền (CPU, RAM, GPU VRAM, tốc độ mạng).
//! Chỉ chạy khi bật cả công tắc Telemetry và trang Dashboard; khi thanh đóng thì
//! chỉ đọc RAM, 5 giây một lần, và không vẽ lại gì.

use crate::events::{AppEvent, EventSink};
use crate::pages::dashboard::ALERT_RESET_PCT;
use notchneik_core::telemetry::{cpu_percent, TelemetrySnapshot};
use std::cell::Cell;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

/// Nhịp lấy mẫu đầy đủ khi bảng đang mở.
const OPEN_EVERY: Duration = Duration::from_secs(2);
/// Nhịp khi thanh đóng: chỉ đọc RAM cho cảnh báo sắp đầy bộ nhớ (cảnh báo cần
/// các mẫu cách nhau không quá 6 s, xem `MemoryAlert`).
const CLOSED_EVERY: Duration = Duration::from_secs(5);
/// Khoảng đo đầu tiên sau khi mở, đủ để tính % CPU và tốc độ mạng.
const FIRST_SAMPLE: Duration = Duration::from_millis(500);

#[derive(Default)]
struct Control {
    stop: bool,
    open: bool,
}

#[derive(Default)]
struct Shared {
    control: Mutex<Control>,
    changed: Condvar,
}

impl Shared {
    fn update(&self, f: impl FnOnce(&mut Control)) {
        f(&mut self.control.lock().unwrap_or_else(|p| p.into_inner()));
        self.changed.notify_all();
    }

    /// Ngủ tối đa `dur`; dậy sớm khi dừng hoặc khi `open` khác `was_open`.
    /// Trả về None nếu phải dừng, ngược lại là trạng thái mở hiện tại.
    fn wait(&self, dur: Duration, was_open: bool) -> Option<bool> {
        let guard = self.control.lock().unwrap_or_else(|p| p.into_inner());
        let (c, _) = self
            .changed
            .wait_timeout_while(guard, dur, |c| !c.stop && c.open == was_open)
            .unwrap_or_else(|p| p.into_inner());
        (!c.stop).then_some(c.open)
    }
}

pub struct TelemetryService {
    shared: Arc<Shared>,
    open: Cell<bool>,
    thread: Option<JoinHandle<()>>,
}

impl TelemetryService {
    pub fn start(sink: EventSink) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let s = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("notchneik-telemetry".into())
            .spawn(move || worker_main(sink, s))?;
        Ok(Self {
            shared,
            open: Cell::new(false),
            thread: Some(thread),
        })
    }

    /// Báo bảng đang mở hay đóng. Gọi mỗi khung hình được: chỉ đánh thức luồng
    /// khi có thay đổi.
    pub fn set_open(&self, open: bool) {
        if self.open.replace(open) != open {
            self.shared.update(|c| c.open = open);
        }
    }
}

impl Drop for TelemetryService {
    fn drop(&mut self) {
        self.shared.update(|c| c.stop = true);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn filetime_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn sample_cpu() -> Option<(u64, u64, u64)> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
    }
    Some((filetime_u64(idle), filetime_u64(kernel), filetime_u64(user)))
}

fn sample_ram() -> (f32, f32, f32) {
    let mut ms = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut ms) }.is_err() {
        return (0.0, 0.0, 0.0);
    }
    let total = ms.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
    let avail = ms.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0);
    let used = (total - avail).max(0.0);
    (ms.dwMemoryLoad as f32, used as f32, total as f32)
}

/// Tổng byte nhận và gửi của các card mạng thật. Bảng của Windows liệt kê thêm
/// các lớp lọc và card ảo mang cùng số byte; cộng cả chúng thì tốc độ bị nhân lên.
fn sample_net_bytes() -> Option<(u64, u64)> {
    const HARDWARE_INTERFACE: u8 = 1;
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return None;
    }
    let total = unsafe {
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let total = rows
            .iter()
            .filter(|r| r.InterfaceAndOperStatusFlags._bitfield & HARDWARE_INTERFACE != 0)
            .fold((0u64, 0u64), |(rx, tx), r| {
                (rx.saturating_add(r.InOctets), tx.saturating_add(r.OutOctets))
            });
        FreeMibTable(table as *const std::ffi::c_void);
        total
    };
    Some(total)
}

/// Bộ nhớ GPU của card đầu tiên. Giữ lại factory giữa các lần đọc và chỉ tạo
/// lại khi Windows báo danh sách card đã đổi.
#[derive(Default)]
struct GpuMemory {
    source: Option<(IDXGIFactory1, IDXGIAdapter3)>,
}

impl GpuMemory {
    fn percent(&mut self) -> Option<f32> {
        if !self.source.as_ref().is_some_and(|(f, _)| unsafe { f.IsCurrent() }.as_bool()) {
            self.source = Self::open();
        }
        let (_, adapter) = self.source.as_ref()?;
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        unsafe { adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) }.ok()?;
        if info.Budget == 0 {
            return None;
        }
        Some(((info.CurrentUsage as f64 / info.Budget as f64) * 100.0).clamp(0.0, 100.0) as f32)
    }

    fn open() -> Option<(IDXGIFactory1, IDXGIAdapter3)> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
        let adapter = unsafe { factory.EnumAdapters1(0) }.ok()?.cast().ok()?;
        Some((factory, adapter))
    }
}

fn worker_main(sink: EventSink, shared: Arc<Shared>) {
    crate::services::background_thread();
    let mut gpu = GpuMemory::default();
    let mut last = TelemetrySnapshot::default();
    let mut open = false;
    let mut told_high = false;
    loop {
        if !open {
            // Đóng: không ai xem số liệu. Chỉ báo về luồng UI khi RAM cao, và
            // thêm một lần khi RAM hạ xuống để cảnh báo được đặt lại.
            gpu = GpuMemory::default();
            (last.ram_pct, last.ram_used_gb, last.ram_total_gb) = sample_ram();
            let high = last.ram_pct > ALERT_RESET_PCT;
            if high || told_high {
                sink.send(AppEvent::Telemetry(last));
            }
            told_high = high;
            match shared.wait(CLOSED_EVERY, false) {
                Some(o) => open = o,
                None => return,
            }
            continue;
        }
        let mut prev_cpu = sample_cpu();
        let mut prev_net = sample_net_bytes();
        let mut prev_t = Instant::now();
        let mut pause = FIRST_SAMPLE;
        loop {
            match shared.wait(pause, true) {
                Some(true) => {}
                Some(false) => {
                    open = false;
                    break;
                }
                None => return,
            }
            pause = OPEN_EVERY;
            let dt = prev_t.elapsed().as_secs_f32().max(0.1);
            prev_t = Instant::now();

            let cur_cpu = sample_cpu();
            if let (Some((pi, pk, pu)), Some((i, k, u))) = (prev_cpu, cur_cpu) {
                last.cpu_pct = cpu_percent(pi, pk, pu, i, k, u);
            }
            prev_cpu = cur_cpu;

            (last.ram_pct, last.ram_used_gb, last.ram_total_gb) = sample_ram();

            let cur_net = sample_net_bytes();
            (last.net_down_kbps, last.net_up_kbps) = match (prev_net, cur_net) {
                (Some((pr, pt)), Some((r, t))) => (r.saturating_sub(pr) as f32 / 1024.0 / dt, t.saturating_sub(pt) as f32 / 1024.0 / dt),
                _ => (0.0, 0.0),
            };
            prev_net = cur_net;

            last.gpu_vram_pct = gpu.percent();
            told_high = last.ram_pct > ALERT_RESET_PCT;
            sink.send(AppEvent::Telemetry(last));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_wakes_the_sampler_and_stopping_ends_it() {
        let shared = Arc::new(Shared::default());
        assert_eq!(shared.wait(Duration::from_millis(1), false), Some(false));
        let s = Arc::clone(&shared);
        let t = std::thread::spawn(move || (s.wait(Duration::from_secs(60), false), s.wait(Duration::from_secs(60), true)));
        shared.update(|c| c.open = true);
        std::thread::sleep(Duration::from_millis(20));
        shared.update(|c| c.stop = true);
        let (first, second) = t.join().unwrap();
        // Tín hiệu dừng có thể tới trước khi luồng kịp dậy lần đầu.
        assert!(matches!(first, Some(true) | None));
        assert_eq!(second, None);
    }

    #[test]
    fn network_and_memory_can_be_read() {
        let (a, b) = (sample_net_bytes(), sample_net_bytes());
        if let (Some(a), Some(b)) = (a, b) {
            assert!(b.0 >= a.0 && b.1 >= a.1, "bộ đếm 64 bit không lùi");
        }
        let (pct, used, total) = sample_ram();
        assert!(pct > 0.0 && used > 0.0 && total >= used);
    }
}
