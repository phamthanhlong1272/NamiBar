//! NamiBar: Thanh notch sống động cho Windows 10/11.
//!
//! Kiến trúc (docs/superpowers/specs/2026-10-27-notch-app-design.md):
//! - Một luồng UI sở hữu cửa sổ phân lớp luôn nổi trên cùng, trình kết xuất
//!   Direct2D và trạng thái. Chỉ vẽ khi có thứ gì đó đang chuyển động.
//! - Các dịch vụ (đa phương tiện, nguồn điện, Bluetooth…) chạy trên luồng riêng
//!   và giao tiếp với UI thông qua [`events::EventSink`].

#[macro_use]
mod platform;
pub(crate) use platform::{addon, autostart, clock, dragdrop, language, paths, plog, saver, shell, tray, window, winfmt};

mod activities;
mod app;
mod capture_window;
mod commands;
mod events;
mod gfx;
mod glass;
#[cfg(test)]
mod i18n_guard;
mod icons;
mod island;
mod mascot;
mod pages;
mod services;
mod settings_window;
mod sim;
mod state;
mod strip;
mod twin;
mod ui;

use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

pub fn entry() -> i32 {
    // Tiến trình phụ đọc tài liệu cho trang Tìm kiếm: phải đứng trước mọi thứ khác.
    services::search::run_if_worker();
    // Group Settings and the notification icon independently of the launcher.
    unsafe {
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(w!("NamiBar.Desktop"));
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if services::capture_helper::is_helper_cli(&args) {
        plog::init(paths::cache_dir().join("capture_helper.log"));
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        return services::capture_helper::run_cli(&args);
    }
    // Lệnh gửi thông báo từ chương trình khác: không mở thanh, không ghi nhật ký.
    if args.first().is_some_and(|a| a == "notify") {
        return services::notify::run_cli(&args[1..]);
    }
    plog::init(paths::log_path());
    if services::updater::ENABLED {
        services::updater::cleanup_old_exe();
    }
    pinfo!("NamiBar {} starting (args: {:?})", env!("CARGO_PKG_VERSION"), args);
    addon::remember_launch(&args);
    std::panic::set_hook(Box::new(|info| {
        perror!("panic: {info}");
        // Bản phát hành phải bung lỗi được để bộ máy tìm kiếm bỏ qua tệp hỏng.
        // Lỗi ở luồng của chính thanh thì vẫn dừng hẳn như trước, không để lại
        // một thanh đứng hình.
        let thread = std::thread::current();
        if !cfg!(debug_assertions) && panic_is_fatal(thread.name()) {
            std::process::abort();
        }
    }));

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Trước khi Rusty Files xóa thư mục (D151).
    if notchneik_core::addon::Remote::from_args(&args) == notchneik_core::addon::Remote::Uninstall {
        return addon::uninstall();
    }
    // Trình khởi chạy của Rusty Files chỉ khởi chạy phiên bản đã cài đặt (D141).
    if let Some(code) = addon::delegate_if_launcher(&args) {
        return code;
    }
    // Thể hiện duy nhất: mutex tồn tại suốt vòng đời tiến trình. Nếu đã có một
    // bản đang chạy, gửi lệnh từ tham số cho nó (Open sẽ mở Cài đặt; phiên
    // bản mới hơn sẽ thay thế bản cũ; D141).
    let mutex = unsafe { CreateMutexW(None, true, w!("Local\\NamiBar.Island")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let remote = notchneik_core::addon::Remote::from_args(&args);
        let leaving = addon::signal_running(remote);
        let takes_over = leaving == Some(true) && remote != notchneik_core::addon::Remote::Quit;
        let ours = takes_over && mutex.as_ref().is_ok_and(|m| addon::wait_for_mutex(*m, 8000));
        if !ours {
            pinfo!("another instance is running ({remote:?}, leaving: {leaving:?}); exiting");
            return 0;
        }
        pinfo!("took over from an older version");
    } else if notchneik_core::addon::Remote::from_args(&args) == notchneik_core::addon::Remote::Quit {
        pinfo!("--quit with nothing running; exiting");
        return 0;
    }
    let _mutex = mutex;
    if let Err(e) = unsafe { OleInitialize(None) } {
        perror!("OleInitialize failed: {e}");
        return 2;
    }
    let code = app::main_entry();
    unsafe { OleUninitialize() };
    pinfo!("NamiBar exiting with code {code}");
    code
}

/// Lỗi ở luồng này có làm dừng cả ứng dụng không: mọi luồng của thanh, trừ
/// luồng tìm kiếm. Các luồng còn lại là của bộ máy tìm kiếm.
fn panic_is_fatal(thread: Option<&str>) -> bool {
    thread.is_some_and(|n| n == "main" || ((n.starts_with("notchneik-") || n.starts_with("namibar-")) && n != "notchneik-search"))
}

#[cfg(test)]
mod tests {
    use super::panic_is_fatal;

    #[test]
    fn only_the_search_engine_may_fail_without_ending_the_app() {
        for fatal in ["main", "notchneik-gpu", "namibar-note"] {
            assert!(panic_is_fatal(Some(fatal)), "{fatal}");
        }
        for contained in ["notchneik-search", "coordinator", "extract-0", "walk-1"] {
            assert!(!panic_is_fatal(Some(contained)), "{contained}");
        }
        assert!(!panic_is_fatal(None));
    }
}
