//! `NamiBar.exe notify …`: gửi thông báo tới NamiBar đang chạy và, nếu cần, chờ
//! người dùng trả lời. Đi qua cửa sổ phụ bằng `WM_COPYDATA` nên không cần luồng,
//! cổng mạng hay bộ nhớ nào thường trực; chỉ chương trình của cùng người dùng gửi được.

use crate::platform::window::HELPER_CLASS;
use notchneik_core::notify::{exit, parse_args, Notice};
use notchneik_core::t;
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// "NOTI": thẻ nhận diện `COPYDATASTRUCT` của một thông báo.
pub const COPYDATA_TAG: usize = 0x4E4F_5449;
const ANSWER_CLASS: PCWSTR = w!("NamiBar.Answer");
const WM_ANSWER: u32 = WM_APP + 1;

/// Câu trả lời gửi về cho lệnh đang chờ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Action(usize),
    Dismissed,
    TimedOut,
}

const DISMISSED: usize = 1000;
const TIMED_OUT: usize = 1001;

impl Answer {
    fn code(self) -> usize {
        match self {
            Answer::Action(i) => i,
            Answer::Dismissed => DISMISSED,
            Answer::TimedOut => TIMED_OUT,
        }
    }
}

/// Lệnh đang chờ ở cửa sổ `to` còn đó không.
pub fn still_waiting(to: isize) -> bool {
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(HWND(to as *mut _), &mut name) };
    n > 0 && String::from_utf16_lossy(&name[..n as usize]) == unsafe { ANSWER_CLASS.to_string() }.unwrap_or_default()
}

pub fn answer(to: isize, a: Answer) {
    if still_waiting(to) {
        let _ = unsafe { PostMessageW(HWND(to as *mut _), WM_ANSWER, WPARAM(a.code()), LPARAM(0)) };
    }
}

/// Thông điệp này có phải do lệnh `notify` gửi không.
///
/// # Safety
/// `lp` phải là `LPARAM` của một `WM_COPYDATA` đang được xử lý.
pub unsafe fn is_ours(lp: LPARAM) -> bool {
    (lp.0 as *const COPYDATASTRUCT).as_ref().is_some_and(|d| d.dwData == COPYDATA_TAG)
}

/// Đọc một `WM_COPYDATA`: thông báo và cửa sổ chờ trả lời.
///
/// # Safety
/// `lp` phải là `LPARAM` của một `WM_COPYDATA` đang được xử lý.
pub unsafe fn read(wp: WPARAM, lp: LPARAM) -> Option<(Notice, Option<isize>)> {
    let cds = (lp.0 as *const COPYDATASTRUCT).as_ref()?;
    if cds.dwData != COPYDATA_TAG || cds.lpData.is_null() {
        return None;
    }
    let bytes = std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
    let notice = Notice::from_json(bytes)?;
    let reply = (notice.wait > 0).then_some(wp.0 as isize);
    Some((notice, reply))
}

thread_local! {
    static ANSWERED: Cell<Option<usize>> = const { Cell::new(None) };
}

unsafe extern "system" fn answer_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_ANSWER {
        ANSWERED.set(Some(wp.0));
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

fn answer_window() -> windows::core::Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer_proc),
            hInstance: instance.into(),
            lpszClassName: ANSWER_CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let none = WINDOW_EX_STYLE::default();
        let style = WINDOW_STYLE::default();
        CreateWindowExW(none, ANSWER_CLASS, None, style, 0, 0, 0, 0, HWND_MESSAGE, None, instance, None)
    }
}

/// Chờ câu trả lời tối đa `limit`.
fn wait_for_answer(hwnd: HWND, limit: Duration) -> Option<usize> {
    let until = Instant::now() + limit;
    unsafe {
        SetTimer(hwnd, 1, 500, None);
        let mut msg = MSG::default();
        while ANSWERED.get().is_none() && Instant::now() < until && GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    }
    ANSWERED.get()
}

fn help() -> &'static str {
    t!(
        "NamiBar.exe notify \"title\" [\"text\"] [--app name] [--level info|success|warning|error] [--url https://…] [--action id=Label] [--wait seconds]\n\nUp to two actions. With an action it waits and prints the id that was clicked.\nExit codes: 0 sent or answered, 1 dismissed, 2 timed out, 3 NamiBar is not running, 4 error.",
        "NamiBar.exe notify \"tiêu đề\" [\"nội dung\"] [--app tên] [--level info|success|warning|error] [--url https://…] [--action mã=Nhãn] [--wait số giây]\n\nTối đa hai nút. Khi có nút, lệnh sẽ chờ rồi in ra mã của nút được bấm.\nMã thoát: 0 đã gửi hoặc đã trả lời, 1 bị bỏ qua, 2 hết giờ, 3 NamiBar chưa chạy, 4 lỗi."
    )
}

/// Chạy lệnh với các tham số đứng sau `notify`; trả về mã thoát.
pub fn run_cli(args: &[String]) -> i32 {
    // Ứng dụng cửa sổ không có sẵn chỗ in chữ khi gọi từ cửa sổ dòng lệnh.
    let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", help());
        return exit::SENT;
    }
    let notice = match parse_args(args) {
        Ok(n) => n,
        Err(what) => {
            eprintln!("{}: {what}\n\n{}", t!("Not understood", "Không hiểu"), help());
            return exit::ERROR;
        }
    };
    let Ok(target) = (unsafe { FindWindowW(HELPER_CLASS, PCWSTR::null()) }) else {
        return exit::NOT_RUNNING;
    };
    let Ok(json) = serde_json::to_vec(&notice) else {
        return exit::ERROR;
    };
    let me = if notice.wait > 0 {
        match answer_window() {
            Ok(h) => h,
            Err(_) => return exit::ERROR,
        }
    } else {
        HWND::default()
    };
    let data = COPYDATASTRUCT {
        dwData: COPYDATA_TAG,
        cbData: json.len() as u32,
        lpData: json.as_ptr() as *mut _,
    };
    let mut taken = 0usize;
    // SAFETY: `data` và `json` sống tới khi lời gọi trả về.
    let sent = unsafe {
        SendMessageTimeoutW(
            target,
            WM_COPYDATA,
            WPARAM(me.0 as usize),
            LPARAM(&data as *const _ as isize),
            SMTO_ABORTIFHUNG,
            3000,
            Some(&mut taken),
        )
    };
    if sent.0 == 0 || taken != 1 {
        return exit::ERROR;
    }
    if notice.wait == 0 {
        return exit::SENT;
    }
    match wait_for_answer(me, Duration::from_secs(notice.wait as u64)) {
        Some(DISMISSED) => exit::DISMISSED,
        Some(i) if i < notice.actions.len() => {
            println!("{}", notice.actions[i].id);
            exit::SENT
        }
        _ => exit::TIMED_OUT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_reaches_the_waiting_window() {
        let hwnd = answer_window().unwrap();
        let to = hwnd.0 as isize;
        assert!(still_waiting(to) && !still_waiting(0));
        answer(to, Answer::Action(1));
        assert_eq!(wait_for_answer(hwnd, Duration::from_secs(5)), Some(1));
        let _ = unsafe { DestroyWindow(hwnd) };
        assert!(!still_waiting(to));
    }

    #[test]
    fn a_message_is_read_only_with_its_own_tag() {
        let json = br#"{"title":"Xong","wait":5}"#;
        let mut data = COPYDATASTRUCT {
            dwData: COPYDATA_TAG,
            cbData: json.len() as u32,
            lpData: json.as_ptr() as *mut _,
        };
        let go = |d: &COPYDATASTRUCT| unsafe { read(WPARAM(7), LPARAM(d as *const _ as isize)) };
        let (n, reply) = go(&data).unwrap();
        assert_eq!((&*n.title, reply), ("Xong", Some(7)));
        data.dwData = 1;
        assert!(go(&data).is_none());
    }
}
