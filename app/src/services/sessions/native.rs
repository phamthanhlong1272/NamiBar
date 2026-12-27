//! Processes and windows behind an agent session: creation times, listening ports, the window to
//! bring back, and ending a job. A pid is trusted only together with its creation time.
use notchneik_core::agents::{ProcId, Procs};
use std::collections::HashMap;
use std::ffi::c_void;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, BOOL, FILETIME, HANDLE, HWND, LPARAM, TRUE, UNICODE_STRING};
use windows::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, TCP_TABLE_OWNER_PID_LISTENER};
use windows::Win32::System::Console::{AttachConsole, FreeConsole, GetConsoleWindow, SetConsoleCtrlHandler};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, TerminateProcess, PROCESS_ACCESS_RIGHTS, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, SetForegroundWindow, ShowWindow, GA_ROOTOWNER, GWL_EXSTYLE, GW_OWNER, SW_RESTORE, WS_EX_TOOLWINDOW,
};

struct Process(HANDLE);
impl Process {
    fn open(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<Self> {
        unsafe { OpenProcess(access, false, pid) }.ok().map(Self)
    }
    fn created(&self) -> u64 {
        let mut at = FILETIME::default();
        let (mut a, mut b, mut c) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        match unsafe { GetProcessTimes(self.0, &mut at, &mut a, &mut b, &mut c) } {
            Ok(()) => (u64::from(at.dwHighDateTime) << 32) | u64::from(at.dwLowDateTime),
            Err(_) => 0,
        }
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Creation time in FILETIME units; 0 when the process ended or is out of reach.
pub fn created(pid: u32) -> u64 {
    Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION).map_or(0, |p| p.created())
}

pub fn processes() -> Procs {
    let mut all = Procs::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return all;
        };
        let snap = Process(snap);
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snap.0, &mut e);
        while more.is_ok() {
            let len = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let exe = String::from_utf16_lossy(&e.szExeFile[..len]).to_ascii_lowercase();
            all.insert(e.th32ProcessID, (e.th32ParentProcessID, exe));
            more = Process32NextW(snap.0, &mut e);
        }
    }
    all
}

/// TCP ports each process listens on, IPv4 and IPv6.
pub fn listening_ports() -> HashMap<u32, Vec<u16>> {
    let mut out: HashMap<u32, Vec<u16>> = HashMap::new();
    // Address family, row size, offsets of the port and of the pid (MIB_TCPROW_OWNER_PID, MIB_TCP6ROW_OWNER_PID).
    for (family, row, port_at, pid_at) in [(2u32, 24usize, 8usize, 20usize), (23, 56, 20, 52)] {
        let mut size = 0u32;
        unsafe { GetExtendedTcpTable(None, &mut size, false, family, TCP_TABLE_OWNER_PID_LISTENER, 0) };
        if size == 0 {
            continue;
        }
        size += 4096; // room for listeners opened since
        let mut buf = vec![0u32; size as usize / 4 + 1];
        let table = buf.as_mut_ptr().cast::<c_void>();
        if unsafe { GetExtendedTcpTable(Some(table), &mut size, false, family, TCP_TABLE_OWNER_PID_LISTENER, 0) } != 0 {
            continue;
        }
        for r in buf[1..].chunks_exact(row / 4).take(buf[0] as usize) {
            let ports = out.entry(r[pid_at / 4]).or_default();
            let port = u16::from_be(r[port_at / 4] as u16);
            if !ports.contains(&port) {
                ports.push(port);
            }
        }
    }
    out
}

#[link(name = "ntdll")]
extern "system" {
    fn NtQueryInformationProcess(process: HANDLE, class: i32, info: *mut c_void, size: u32, needed: *mut u32) -> i32;
}

pub fn command_line(pid: u32) -> String {
    const COMMAND_LINE: i32 = 60;
    let Some(p) = Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION) else {
        return String::new();
    };
    let mut size = 4096u32;
    for _ in 0..2 {
        // u64 keeps the UNICODE_STRING at the start aligned.
        let mut buf = vec![0u64; size as usize / 8 + 1];
        let mut needed = 0;
        let bytes = (buf.len() * 8) as u32;
        let status = unsafe { NtQueryInformationProcess(p.0, COMMAND_LINE, buf.as_mut_ptr().cast(), bytes, &mut needed) };
        if status == 0 {
            // The text lies in the same buffer, right after the struct.
            let s = unsafe { &*buf.as_ptr().cast::<UNICODE_STRING>() };
            if s.Buffer == PWSTR::null() {
                return String::new();
            }
            let text = unsafe { std::slice::from_raw_parts(s.Buffer.0, usize::from(s.Length) / 2) };
            return String::from_utf16_lossy(text);
        }
        size = needed.clamp(size, 256 * 1024);
    }
    String::new()
}

/// Ends each process only while its pid still names the one we saw. True if the first (top) one is gone.
pub fn end(members: &[ProcId]) -> bool {
    for (pid, at) in members {
        if let Some(p) = Process::open(*pid, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) {
            if p.created() == *at {
                let _ = unsafe { TerminateProcess(p.0, 1) };
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(150));
    let all = processes();
    members
        .first()
        .is_some_and(|(pid, at)| !all.contains_key(pid) || created(*pid) != *at)
}

fn usable(h: HWND) -> bool {
    unsafe {
        IsWindowVisible(h).as_bool()
            && GetWindowTextLengthW(h) > 0
            && GetWindow(h, GW_OWNER).map_or(true, |o| o.is_invalid())
            && GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as isize == 0
    }
}

/// The front-most normal window of a process.
fn main_window(pid: u32) -> Option<HWND> {
    struct Find(u32, Option<HWND>);
    unsafe extern "system" fn each(h: HWND, p: LPARAM) -> BOOL {
        let find = &mut *(p.0 as *mut Find);
        let mut owner = 0;
        GetWindowThreadProcessId(h, Some(&mut owner));
        if owner == find.0 && usable(h) {
            find.1 = Some(h);
            return BOOL(0);
        }
        TRUE
    }
    let mut find = Find(pid, None);
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut find as *mut Find as isize)) };
    find.1
}

/// Windows Terminal owns the hidden console window of each of its tabs. This tells two terminal
/// windows of one process apart, and works when the shell was not started by the terminal.
fn console_window(pid: u32) -> Option<HWND> {
    unsafe {
        // Ctrl+C typed there while we are attached must not end NamiBar.
        let _ = SetConsoleCtrlHandler(None, true);
        let found = AttachConsole(pid).is_ok().then(|| {
            let root = GetAncestor(GetConsoleWindow(), GA_ROOTOWNER);
            let _ = FreeConsole();
            root
        });
        let _ = SetConsoleCtrlHandler(None, false);
        found.filter(|h| !h.is_invalid() && usable(*h))
    }
}

/// The terminal, editor or app window a session runs in.
pub fn window_of(pid: u32, procs: &Procs) -> Option<HWND> {
    if let Some(h) = console_window(pid) {
        return Some(h);
    }
    let mut at = pid;
    let mut born = created(pid);
    for _ in 0..10 {
        // Above these there is no app that hosts the session, only the desktop itself.
        let (parent, exe) = procs.get(&at)?;
        if matches!(
            exe.as_str(),
            "explorer.exe" | "svchost.exe" | "services.exe" | "winlogon.exe" | "sihost.exe"
        ) {
            return None;
        }
        if let Some(h) = main_window(at) {
            return Some(h);
        }
        let up = created(*parent);
        // A parent younger than its child is another process that got the same pid.
        if up == 0 || up > born {
            return None;
        }
        (at, born) = (*parent, up);
    }
    None
}

pub fn is_foreground(h: HWND) -> bool {
    unsafe { GetForegroundWindow() == h }
}

/// Windows allows this to the process that got the last click, which is ours.
pub fn bring_back(h: HWND) -> bool {
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        SetForegroundWindow(h).as_bool()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_is_seen_with_its_name_ports_and_command_line() {
        let me = std::process::id();
        let at = created(me);
        assert!(at > 0);
        let all = processes();
        assert!(all[&me].1.ends_with(".exe"));
        let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        assert!(listening_ports()[&me].contains(&port));
        assert!(command_line(me).to_lowercase().contains("notchneik"));
    }

    #[test]
    fn only_the_very_process_we_saw_is_ended() {
        let mut child = std::process::Command::new("cmd.exe")
            .args(["/c", "pause"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let (pid, at) = (child.id(), created(child.id()));
        assert!(!end(&[(pid, at + 1)]) || child.try_wait().unwrap().is_none());
        assert!(child.try_wait().unwrap().is_none(), "still running");
        assert!(end(&[(pid, at)]));
        assert!(child.wait().is_ok());
    }
}
