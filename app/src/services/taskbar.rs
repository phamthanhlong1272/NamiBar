//! Đo chỗ trống trên taskbar cho dải thông tin (`strip.rs`).
//!
//! Vị trí các nút của taskbar Windows 11 chỉ đọc được qua UI Automation, mỗi
//! lần mất vài chục ms, nên việc đo chạy trên một luồng riêng. Luồng này ngủ
//! cho tới khi có yêu cầu và gộp các yêu cầu dồn dập lại làm một.

use crate::events::{AppEvent, EventSink};
use notchneik_core::ui::strip_layout::{room, Button, Room};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use windows::core::{w, Interface, Result, VARIANT};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomation2, TreeScope_Descendants, UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId,
    UIA_ClassNamePropertyId, UIA_ControlTypePropertyId,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowRect, IsWindowVisible};

/// Taskbar cần chút thời gian để xếp lại nút sau khi một cửa sổ mở ra.
const SETTLE: Duration = Duration::from_millis(500);
/// Explorer bị treo thì không chờ lâu hơn mức này.
const UIA_TIMEOUT_MS: u32 = 1_500;

/// Đang theo dõi; giải phóng thì luồng tự kết thúc.
pub struct TaskbarRoom(Sender<()>);

impl TaskbarRoom {
    pub fn start(sink: EventSink) -> std::io::Result<Self> {
        let (tx, rx) = channel::<()>();
        std::thread::Builder::new().name("taskbar".into()).spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            let uia = unsafe { CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER) };
            if let Ok(two) = uia.as_ref().map_err(Clone::clone).and_then(|u| u.cast::<IUIAutomation2>()) {
                unsafe {
                    let _ = two.SetConnectionTimeout(UIA_TIMEOUT_MS);
                    let _ = two.SetTransactionTimeout(UIA_TIMEOUT_MS);
                }
            }
            let mut last = None;
            let mut wait = Duration::ZERO;
            while rx.recv().is_ok() {
                std::thread::sleep(std::mem::replace(&mut wait, SETTLE));
                while rx.try_recv().is_ok() {}
                let now = measure(uia.as_ref().ok());
                if last != Some(now) {
                    last = Some(now);
                    sink.send(AppEvent::TaskbarRoom(now));
                }
            }
        })?;
        let me = Self(tx);
        me.measure();
        Ok(me)
    }

    pub fn measure(&self) {
        let _ = self.0.send(());
    }
}

fn rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok().map(|_| r)
}

/// Chương trình thay giao diện Windows có thể để lại một taskbar gốc đang ẩn.
unsafe fn visible_taskbar() -> Option<HWND> {
    let mut last = HWND::default();
    loop {
        last = FindWindowExW(None, last, w!("Shell_TrayWnd"), None)
            .ok()
            .filter(|h| !h.is_invalid())?;
        if IsWindowVisible(last).as_bool() {
            return Some(last);
        }
    }
}

/// `None`: không có taskbar ngang đang hiện, hoặc trên đó đã hết chỗ.
fn measure(uia: Option<&IUIAutomation>) -> Option<Room> {
    unsafe {
        let bar = visible_taskbar()?;
        // Taskbar tự ẩn trượt ra vào liên tục: dải không đi theo được.
        let mut data = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        let hides = SHAppBarMessage(ABM_GETSTATE, &mut data) as u32 & ABS_AUTOHIDE != 0;
        // Wine luôn báo tự ẩn; bản gỡ lỗi có thể bỏ qua để chạy thử ở đó.
        if hides && !(cfg!(debug_assertions) && std::env::var_os("NAMIBAR_STRIP_TEST").is_some()) {
            return None;
        }
        let r = rect(bar)?;
        let tray = FindWindowExW(bar, None, w!("TrayNotifyWnd"), None).ok().and_then(rect);
        let tray = tray.filter(|t| t.right > t.left).map(|t| t.left);
        let found = uia.and_then(|u| buttons(u, bar, tray).ok()).filter(|b| !b.is_empty());
        room(
            (r.left, r.top, r.right, r.bottom),
            tray,
            found.as_deref(),
            GetDpiForWindow(bar).max(96),
        )
    }
}

unsafe fn buttons(uia: &IUIAutomation, bar: HWND, tray: Option<i32>) -> Result<Vec<Button>> {
    let cache = uia.CreateCacheRequest()?;
    cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
    cache.AddProperty(UIA_ClassNamePropertyId)?;
    let is_button = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?;
    let all = uia
        .ElementFromHandle(bar)?
        .FindAllBuildCache(TreeScope_Descendants, &is_button, &cache)?;
    let mut found = Vec::new();
    for i in 0..all.Length()? {
        let b = all.GetElement(i)?;
        let r = b.CachedBoundingRectangle()?;
        let class = b.CachedClassName().unwrap_or_default().to_string();
        found.push(Button {
            left: r.left,
            right: r.right,
            tray: class.starts_with("SystemTray") || tray.is_some_and(|t| r.left >= t),
        });
    }
    Ok(found)
}
