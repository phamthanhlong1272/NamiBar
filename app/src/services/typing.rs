//! Theo dõi phím cho hai tính năng người dùng tự bật: gõ tắt, và dán lần lượt.
//!
//! Hook bàn phím chỉ tồn tại khi một trong hai đang bật. Phần gõ tắt chỉ nhớ chữ
//! đang gõ dở (tối đa vài ký tự, xem `snippets::Watcher`); không có gì được ghi
//! ra đĩa hay log. Mọi việc chậm chạy ở luồng thứ hai, để hook trả lời ngay.

use crate::events::{AppEvent, EventSink};
use notchneik_core::snippets::{Key, Snippet, Watcher};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, SendInput, ToUnicodeEx, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_LBUTTON, VK_LCONTROL, VK_LMENU,
    VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetClassNameW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, PeekMessageW, PostThreadMessageW,
    SendMessageTimeoutW, SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PM_NOREMOVE,
    SMTO_ABORTIFHUNG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_NULL, WM_QUIT, WM_SYSKEYDOWN,
};

/// Dấu trên các phím do chính phần này gõ ra.
const OURS: usize = 0x4E41_4D49;
/// Chờ ứng dụng đọc xong bảng nhớ tạm rồi mới đưa mục kế tiếp vào.
const SETTLE: Duration = Duration::from_millis(180);
const SLOW_APP_MS: u32 = 2000;
/// App không trả lời lâu hơn mức này thì thôi chặn Ctrl+V.
const GIVE_UP: Duration = Duration::from_secs(5);

enum Work {
    Pasted(isize),
    Expand { erase: usize, text: String },
}

/// Trạng thái của hook, chỉ dùng trên luồng của nó.
struct Hook {
    tx: Sender<Work>,
    watcher: Watcher,
    window: isize,
    /// V đang được giữ: các lần lặp phím bị chặn.
    v_down: bool,
    /// Lần nhấn này đã tới ứng dụng: lần nhả cũng phải tới, nếu không V sẽ kẹt.
    v_passed: bool,
    space_blocked: bool,
    waiting_since: Option<Instant>,
}

thread_local!(static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) });

static SNIPPETS: Mutex<Vec<Snippet>> = Mutex::new(Vec::new());
static QUEUE: AtomicBool = AtomicBool::new(false);
/// Mục kế tiếp đã nằm trong bảng nhớ tạm.
static READY: AtomicBool = AtomicBool::new(true);

fn snippets() -> MutexGuard<'static, Vec<Snippet>> {
    SNIPPETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Đang chạy: thả ra thì gỡ hook và dừng cả hai luồng.
pub struct Typing {
    thread: u32,
}

impl Drop for Typing {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

/// Bật, tắt hoặc cập nhật theo nhu cầu. Không còn gì cần theo dõi thì gỡ hook.
pub fn sync(running: &mut Option<Typing>, active: Vec<Snippet>, queue: bool, sink: &EventSink) {
    let want = !active.is_empty() || queue;
    *snippets() = active;
    if QUEUE.swap(queue, Ordering::SeqCst) != queue {
        READY.store(true, Ordering::SeqCst);
    }
    if !want {
        *running = None;
    } else if running.is_none() {
        *running = start(sink.clone());
    }
}

/// Mục kế tiếp đã sẵn sàng để dán.
pub fn queue_ready() {
    READY.store(true, Ordering::SeqCst);
}

fn start(sink: EventSink) -> Option<Typing> {
    let (tx, rx) = mpsc::channel();
    let (told, tell) = mpsc::channel();
    let hook = std::thread::Builder::new()
        .name("namibar-typing".into())
        .spawn(move || listen(tx, told));
    if let Err(e) = hook {
        crate::pwarn!("typing: thread failed ({e})");
        return None;
    }
    let thread = tell.recv_timeout(Duration::from_secs(2)).ok()??;
    let worker = std::thread::Builder::new()
        .name("namibar-typer".into())
        .spawn(move || work(rx, sink));
    if let Err(e) = worker {
        crate::pwarn!("typing: worker failed ({e})");
    }
    Some(Typing { thread })
}

fn listen(tx: Sender<Work>, told: Sender<Option<u32>>) {
    unsafe {
        let mut msg = MSG::default();
        // Tạo hàng đợi thông điệp trước khi báo id của luồng.
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        HOOK.set(Some(Hook {
            tx,
            watcher: Watcher::default(),
            window: 0,
            v_down: false,
            v_passed: false,
            space_blocked: false,
            waiting_since: None,
        }));
        let module = GetModuleHandleW(None).unwrap_or_default();
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), module, 0) {
            Ok(h) => h,
            Err(e) => {
                crate::pwarn!("typing: keyboard hook refused ({e})");
                let _ = told.send(None);
                return;
            }
        };
        let _ = told.send(Some(GetCurrentThreadId()));
        crate::pinfo!("typing: on");
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(hook);
        // Thả `tx` thì luồng gõ cũng kết thúc.
        HOOK.set(None);
        crate::pinfo!("typing: off");
    }
}

fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(vk.0)) < 0 }
}

fn is_modifier(vk: VIRTUAL_KEY) -> bool {
    [
        VK_SHIFT,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
        VK_MENU,
        VK_LMENU,
        VK_RMENU,
        VK_LWIN,
        VK_RWIN,
        VK_CAPITAL,
    ]
    .contains(&vk)
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lp.0 as *const KBDLLHOOKSTRUCT);
        let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let block = HOOK.with(|h| match h.try_borrow_mut() {
            Ok(mut h) => h.as_mut().is_some_and(|h| h.key(info, down)),
            Err(_) => false,
        });
        if block {
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

impl Hook {
    /// `true`: phím này không được tới ứng dụng.
    fn key(&mut self, info: &KBDLLHOOKSTRUCT, down: bool) -> bool {
        if info.dwExtraInfo == OURS {
            return false;
        }
        let vk = VIRTUAL_KEY(info.vkCode as u16);
        let ctrl = is_down(VK_CONTROL);
        let other = is_down(VK_MENU) || is_down(VK_LWIN) || is_down(VK_RWIN);
        if vk == VK_V && (QUEUE.load(Ordering::SeqCst) || self.v_down) {
            return self.paste_key(down, ctrl && !other && !is_down(VK_SHIFT));
        }
        if vk == VK_SPACE && !down && std::mem::take(&mut self.space_blocked) {
            return true;
        }
        // Bộ gõ tiếng Việt cũng gõ thay người dùng: chỉ xét phím bấm thật.
        if !down || info.flags.contains(LLKHF_INJECTED) || is_modifier(vk) {
            return false;
        }
        self.watch(vk, info, ctrl || other)
    }

    fn paste_key(&mut self, down: bool, paste: bool) -> bool {
        if !down {
            let blocked = self.v_down && !self.v_passed;
            self.v_down = false;
            self.v_passed = false;
            return blocked;
        }
        if !paste {
            return false;
        }
        let ready = READY.load(Ordering::SeqCst) || self.waiting_since.is_some_and(|t| t.elapsed() > GIVE_UP);
        // Giữ phím hoặc bấm quá nhanh sẽ dán lại mục cũ: chặn cho tới khi có mục mới.
        if self.v_down || !ready {
            self.v_down = true;
            return true;
        }
        self.v_down = true;
        self.v_passed = true;
        READY.store(false, Ordering::SeqCst);
        self.waiting_since = Some(Instant::now());
        let _ = self.tx.send(Work::Pasted(unsafe { GetForegroundWindow() }.0 as isize));
        false
    }

    fn watch(&mut self, vk: VIRTUAL_KEY, info: &KBDLLHOOKSTRUCT, command: bool) -> bool {
        let all = snippets();
        if all.is_empty() {
            return false;
        }
        let window = unsafe { GetForegroundWindow() };
        // Bấm chuột hoặc đổi cửa sổ: con trỏ đã ở chỗ khác. (Bit thấp: đã bấm từ lần hỏi trước.)
        let clicked = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) } != 0;
        if clicked || window.0 as isize != self.window {
            self.window = window.0 as isize;
            self.watcher.press(Key::Other, &all);
        }
        let key = match vk {
            _ if command => Key::Other,
            VK_SPACE => Key::Space,
            VK_BACK => Key::Back,
            _ => typed(vk, info.scanCode, window).map_or(Key::Other, Key::Char),
        };
        let Some(s) = self.watcher.press(key, &all).map(|i| all[i].clone()) else {
            return false;
        };
        if ours(window) {
            return false;
        }
        self.space_blocked = true;
        let erase = s.key.chars().count();
        let _ = self.tx.send(Work::Expand { erase, text: s.text });
        true
    }
}

fn ours(window: HWND) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut pid));
        pid == GetCurrentProcessId()
    }
}

/// Ký tự mà phím này gõ ra, theo bố cục bàn phím của cửa sổ đang dùng.
fn typed(vk: VIRTUAL_KEY, scan: u32, window: HWND) -> Option<char> {
    let mut keys = [0u8; 256];
    if is_down(VK_SHIFT) {
        keys[VK_SHIFT.0 as usize] = 0x80;
    }
    let mut out = [0u16; 4];
    let n = unsafe {
        if GetKeyState(i32::from(VK_CAPITAL.0)) & 1 != 0 {
            keys[VK_CAPITAL.0 as usize] = 1;
        }
        let layout = GetKeyboardLayout(GetWindowThreadProcessId(window, None));
        // 4: không làm đổi trạng thái phím chết của hệ thống.
        ToUnicodeEx(u32::from(vk.0), scan, &keys, &mut out, 4, layout)
    };
    (n == 1)
        .then(|| char::from_u32(u32::from(out[0])))
        .flatten()
        .filter(|c| !c.is_control())
}

// ---------------------------------------------------------------- luồng gõ

fn work(rx: Receiver<Work>, sink: EventSink) {
    while let Ok(w) = rx.recv() {
        match w {
            Work::Pasted(window) => {
                std::thread::sleep(SETTLE);
                // Ứng dụng còn bận dán thì chưa trả lời được: chờ nó.
                unsafe {
                    SendMessageTimeoutW(
                        HWND(window as _),
                        WM_NULL,
                        WPARAM(0),
                        LPARAM(0),
                        SMTO_ABORTIFHUNG,
                        SLOW_APP_MS,
                        None,
                    );
                }
                sink.send(AppEvent::QueuePasted);
            }
            Work::Expand { erase, text } => {
                let excel = class_of(unsafe { GetForegroundWindow() }) == "XLMAIN";
                // Từng đợt nhỏ, để ứng dụng chậm không bị tràn hàng đợi phím.
                for part in strokes(erase, &text, excel).chunks(64) {
                    let part: Vec<INPUT> = part.iter().map(Stroke::input).collect();
                    unsafe { SendInput(&part, std::mem::size_of::<INPUT>() as i32) };
                    std::thread::sleep(Duration::from_millis(4));
                }
            }
        }
    }
}

fn class_of(window: HWND) -> String {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..n])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stroke {
    Key(VIRTUAL_KEY, bool),
    Unit(u16, bool),
}

impl Stroke {
    fn input(&self) -> INPUT {
        let (vk, scan, mut flags, down) = match *self {
            Stroke::Key(vk, down) => (vk, 0, KEYBD_EVENT_FLAGS(0), down),
            Stroke::Unit(u, down) => (VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE, down),
        };
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: OURS,
                },
            },
        }
    }
}

/// Xóa chữ tắt rồi gõ đoạn mẫu. Xuống dòng bằng Shift+Enter để ứng dụng chat
/// không gửi tin; Excel dùng Alt+Enter.
fn strokes(erase: usize, text: &str, excel: bool) -> Vec<Stroke> {
    let tap = |vk| [Stroke::Key(vk, true), Stroke::Key(vk, false)];
    let mut out: Vec<Stroke> = (0..erase).flat_map(|_| tap(VK_BACK)).collect();
    let hold = if excel { VK_LMENU } else { VK_LSHIFT };
    let mut units = [0u16; 2];
    for c in text.chars() {
        match c {
            '\r' => {}
            '\n' => {
                out.push(Stroke::Key(hold, true));
                out.extend(tap(VK_RETURN));
                out.push(Stroke::Key(hold, false));
            }
            c => {
                for u in c.encode_utf16(&mut units) {
                    out.extend([Stroke::Unit(*u, true), Stroke::Unit(*u, false)]);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_replaces_its_key_without_a_bare_enter() {
        let s = strokes(3, "Số\r\n1😀", false);
        let back = s.iter().filter(|s| **s == Stroke::Key(VK_BACK, true)).count();
        assert_eq!(back, 3);
        assert_eq!(&s[..2], [Stroke::Key(VK_BACK, true), Stroke::Key(VK_BACK, false)]);
        let enter = s.iter().position(|s| *s == Stroke::Key(VK_RETURN, true)).unwrap();
        assert_eq!(s[enter - 1], Stroke::Key(VK_LSHIFT, true));
        assert_eq!(s[enter + 2], Stroke::Key(VK_LSHIFT, false));
        let units: Vec<u16> = s
            .iter()
            .filter_map(|s| match s {
                Stroke::Unit(u, true) => Some(*u),
                _ => None,
            })
            .collect();
        assert_eq!(String::from_utf16(&units).unwrap(), "Số1😀");
        assert!(strokes(0, "a\nb", true).contains(&Stroke::Key(VK_LMENU, true)));
    }

    #[test]
    fn one_press_pastes_one_item() {
        let (tx, rx) = mpsc::channel();
        let mut h = Hook {
            tx,
            watcher: Watcher::default(),
            window: 0,
            v_down: false,
            v_passed: false,
            space_blocked: false,
            waiting_since: None,
        };
        queue_ready();
        assert!(!h.paste_key(true, false), "a plain v is typed");
        assert!(!h.paste_key(true, true));
        assert!(h.paste_key(true, true), "held down");
        assert!(!h.paste_key(false, true), "the app saw it go down, so it sees it come up");
        assert!(h.paste_key(true, true), "too soon: the next item is not there yet");
        assert!(h.paste_key(false, true));
        queue_ready();
        assert!(!h.paste_key(true, true));
        assert_eq!(rx.try_iter().count(), 2);
        queue_ready();
    }
}
