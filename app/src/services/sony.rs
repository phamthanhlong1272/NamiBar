//! Nói chuyện với tai nghe Sony qua Bluetooth: pin từng bên và chống ồn.
//!
//! Mỗi tai nghe Sony đang kết nối có một luồng, hầu hết thời gian ngủ. Luồng mở
//! đường truyền, đọc xong thì đóng lại, vì tai nghe thường chỉ cho một nơi điều
//! khiển: giữ mãi sẽ chặn app Sony trên điện thoại. Ngoài lúc người dùng vừa
//! bấm, đường truyền chỉ mở vài giây mỗi 5 phút.

use crate::events::{AppEvent, EventSink};
use notchneik_core::devices::sony::{paired_service, Generation, NoiseMode, Session, Status, Wire};
use notchneik_core::devices::{schedule, DeviceId, DeviceKind, DeviceReading, Source};
use std::io;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::GUID;
use windows::Win32::Devices::Bluetooth::{AF_BTH, BTHPROTO_RFCOMM, SOCKADDR_BTH, SOL_RFCOMM, SO_BTH_AUTHENTICATE, SO_BTH_ENCRYPT};
use windows::Win32::Networking::WinSock::{
    closesocket, connect, ioctlsocket, recv, select, send, setsockopt, shutdown, socket, WSAGetLastError, WSAStartup, FD_SET, FIONBIO,
    SD_BOTH, SEND_RECV_FLAGS, SOCKADDR, SOCKET, SOCK_STREAM, TIMEVAL, WSADATA, WSAEWOULDBLOCK,
};

/// Tai nghe vừa nối cần một nhịp trước khi nhận lệnh.
const FIRST_WAIT: Duration = Duration::from_millis(1500);
const RETRY: [Duration; 2] = [Duration::from_secs(5), Duration::from_secs(20)];
const CONNECT_WAIT: Duration = Duration::from_secs(8);
/// Sau khi mở đường truyền; gửi ngay thì một số máy không trả lời.
const SETTLE: Duration = Duration::from_millis(500);
/// Giữ đường truyền thêm từng này sau một lần bấm, để lần bấm tiếp theo có tác dụng ngay.
const LINGER: Duration = Duration::from_secs(20);
const LISTEN: Duration = Duration::from_millis(200);

/// Kết quả một lượt đọc.
#[derive(Clone, Debug)]
pub struct News {
    pub id: DeviceId,
    pub name: String,
    /// `None`: không mở được đường điều khiển.
    pub status: Option<Status>,
    /// Lần đọc đầu tiên sau khi tai nghe vừa kết nối.
    pub just_connected: bool,
}

pub struct Target {
    pub id: DeviceId,
    pub name: String,
    pub address: u64,
    pub generation: Option<Generation>,
    pub just_connected: bool,
}

enum Msg {
    Noise(NoiseMode),
    Refresh,
}

/// Luồng của một tai nghe; giải phóng thì dừng và không báo gì thêm.
pub struct Link {
    tx: Sender<Msg>,
    sink: Arc<Mutex<Option<EventSink>>>,
    id: DeviceId,
}

impl Link {
    pub fn start(target: Target, sink: EventSink) -> io::Result<Link> {
        let (tx, rx) = mpsc::channel();
        let sink = Arc::new(Mutex::new(Some(sink)));
        let link = Link {
            tx,
            sink: sink.clone(),
            id: target.id.clone(),
        };
        std::thread::Builder::new().name("namibar-sony".into()).spawn(move || {
            super::background_thread();
            Worker {
                target,
                sink,
                session: None,
                known: None,
            }
            .run(&rx)
        })?;
        Ok(link)
    }

    pub fn id(&self) -> &DeviceId {
        &self.id
    }

    pub fn set_noise(&self, mode: NoiseMode) {
        let _ = self.tx.send(Msg::Noise(mode));
    }

    pub fn refresh(&self) {
        let _ = self.tx.send(Msg::Refresh);
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        // Luồng có thể đang chờ kết nối: không đợi nó, chỉ cắt đường báo tin,
        // để không có tin nào đến sau `DeviceGone`.
        if let Some(sink) = self.sink.lock().unwrap_or_else(|e| e.into_inner()).take() {
            sink.send(AppEvent::DeviceGone {
                id: self.id.clone(),
                source: Source::Vendor,
            });
        }
    }
}

struct Worker {
    target: Target,
    sink: Arc<Mutex<Option<EventSink>>>,
    session: Option<Session<Rfcomm>>,
    /// Đời giao thức đã nối được.
    known: Option<Generation>,
}

impl Worker {
    fn run(mut self, rx: &Receiver<Msg>) {
        let mut due = Instant::now() + FIRST_WAIT;
        let mut linger: Option<Instant> = None;
        let mut failures = 0;
        loop {
            let now = Instant::now();
            // Đang giữ đường truyền: nghe tai nghe tự báo, xen kẽ với lệnh mới.
            let msg = if let Some(until) = linger.filter(|_| self.session.is_some()) {
                if now >= until {
                    self.session = None;
                    linger = None;
                    continue;
                }
                match rx.try_recv() {
                    Ok(m) => Some(m),
                    Err(mpsc::TryRecvError::Disconnected) => return,
                    Err(mpsc::TryRecvError::Empty) => {
                        match self.session.as_mut().map(|s| s.listen(LISTEN)) {
                            Some(Ok(true)) => self.report(true),
                            Some(Err(_)) => self.session = None,
                            _ => {}
                        }
                        continue;
                    }
                }
            } else {
                match rx.recv_timeout(due.saturating_duration_since(now)) {
                    Ok(m) => Some(m),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            };
            let mode = match msg {
                Some(Msg::Noise(m)) => Some(m),
                _ => None,
            };
            let result = self.round(mode);
            match &result {
                Ok(()) => failures = 0,
                Err(e) => {
                    crate::pwarn!("sony: {e}");
                    self.session = None;
                }
            }
            let retry = RETRY.get(failures).filter(|_| result.is_err());
            // Lần đầu trục trặc thường do tai nghe chưa sẵn sàng: thử lại trước khi báo.
            if result.is_ok() || retry.is_none() || mode.is_some() {
                self.report(result.is_ok());
            }
            if result.is_err() {
                failures += 1;
            }
            due = Instant::now() + retry.copied().unwrap_or(Duration::from_secs_f64(schedule::POLL_EVERY_S));
            if result.is_ok() && (mode.is_some() || linger.is_some()) {
                linger = Some(Instant::now() + LINGER);
            } else {
                self.session = None;
                linger = None;
            }
        }
    }

    fn round(&mut self, mode: Option<NoiseMode>) -> io::Result<()> {
        // Đường truyền đang giữ có thể vừa bị đóng: thử lại một lần với đường mới.
        let reused = self.session.is_some();
        match self.attempt(mode) {
            Err(_) if reused => {
                self.session = None;
                self.attempt(mode)
            }
            r => r,
        }
    }

    fn attempt(&mut self, mode: Option<NoiseMode>) -> io::Result<()> {
        let reused = self.session.take();
        let read = reused.is_none() || mode.is_none();
        let mut session = reused.map_or_else(|| self.open(), Ok)?;
        if read {
            session.refresh()?;
        }
        if let Some(m) = mode {
            session.set_noise(m)?;
        }
        self.session = Some(session);
        Ok(())
    }

    fn open(&mut self) -> io::Result<Session<Rfcomm>> {
        let both = [Generation::V2, Generation::V1];
        let one = self.known.or(self.target.generation).map(|g| [g]);
        let mut last = io::Error::from(io::ErrorKind::NotConnected);
        for g in one.as_ref().map_or(&both[..], |o| &o[..]) {
            match Rfcomm::connect(self.target.address, *g).and_then(|w| {
                std::thread::sleep(SETTLE);
                Session::open(w)
            }) {
                Ok(s) => {
                    if self.known.is_none() {
                        crate::pinfo!("sony: connected ({:?})", s.generation());
                    }
                    self.known = Some(*g);
                    return Ok(s);
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn report(&mut self, ok: bool) {
        let status = self.session.as_ref().filter(|_| ok).map(|s| s.status().clone());
        let sink = self.sink.lock().unwrap_or_else(|e| e.into_inner());
        let Some(sink) = sink.as_ref() else { return };
        let battery = status.as_ref().and_then(Status::battery);
        sink.send(AppEvent::Sony(News {
            id: self.target.id.clone(),
            name: self.target.name.clone(),
            just_connected: status.is_some() && std::mem::take(&mut self.target.just_connected),
            status,
        }));
        if let Some(battery) = battery {
            sink.send(AppEvent::Device(DeviceReading {
                id: self.target.id.clone(),
                source: Source::Vendor,
                name: self.target.name.clone(),
                kind: DeviceKind::Headset,
                battery: Some(battery),
                asleep: false,
            }));
        }
    }
}

/// Tai nghe Sony đã ghép với máy này: địa chỉ và đời giao thức, đọc từ danh sách
/// dịch vụ mà Windows lưu lúc ghép đôi. Không gửi gì qua sóng.
pub fn paired() -> Vec<(u64, Generation)> {
    const ROOT: &str = "SYSTEM\\CurrentControlSet\\Enum\\BTHENUM";
    let mut found: Vec<(u64, Generation)> = Vec::new();
    for key in super::airpods::subkeys(ROOT) {
        // Bỏ qua nhanh các dịch vụ khác, khỏi phải mở từng khóa.
        if paired_service(&key, "&000000000001_").is_none() {
            continue;
        }
        for instance in super::airpods::subkeys(&format!("{ROOT}\\{key}")) {
            let Some((g, address)) = paired_service(&key, &instance) else {
                continue;
            };
            match found.iter_mut().find(|(a, _)| *a == address) {
                // Có cả hai dịch vụ: dùng đời mới.
                Some(f) if g == Generation::V2 => f.1 = g,
                Some(_) => {}
                None => found.push((address, g)),
            }
        }
    }
    found
}

/// Dự phòng khi Windows không lưu dịch vụ: tên máy theo cách đặt của Sony.
pub fn sony_name(name: &str) -> bool {
    let n = name.trim().to_uppercase();
    let n = n.strip_prefix("LE_").unwrap_or(&n);
    ["WF-1000X", "WH-1000X", "WF-C", "WH-CH", "WF-L", "WH-ULT", "LINKBUDS", "ULT WEAR"]
        .iter()
        .any(|p| n.starts_with(p))
}

// ---------------------------------------------------------------------------
// Đường truyền RFCOMM.

struct Rfcomm(SOCKET);

fn last_error() -> io::Error {
    io::Error::from_raw_os_error(unsafe { WSAGetLastError() }.0)
}

impl Rfcomm {
    /// Chỉ nối theo mã dịch vụ, không dò số kênh: nhiều tai Sony còn mở kênh gỡ lỗi của chip.
    fn connect(address: u64, generation: Generation) -> io::Result<Rfcomm> {
        unsafe {
            let mut data = WSADATA::default();
            // Gọi nhiều lần chỉ tăng bộ đếm; thư viện chuẩn cũng giữ Winsock mở suốt đời app.
            static START: std::sync::Once = std::sync::Once::new();
            START.call_once(|| {
                WSAStartup(0x0202, &mut data);
            });
            let s = Rfcomm(socket(AF_BTH as i32, SOCK_STREAM, BTHPROTO_RFCOMM as i32).map_err(|_| last_error())?);
            let on = 1u32.to_ne_bytes();
            setsockopt(s.0, SOL_RFCOMM as i32, SO_BTH_AUTHENTICATE as i32, Some(&on));
            setsockopt(s.0, SOL_RFCOMM as i32, SO_BTH_ENCRYPT as i32, Some(&on));
            let mut nonblocking = 1u32;
            if ioctlsocket(s.0, FIONBIO, &mut nonblocking) != 0 {
                return Err(last_error());
            }
            let to = SOCKADDR_BTH {
                addressFamily: AF_BTH,
                btAddr: address,
                serviceClassId: GUID::from_u128(generation.service()),
                port: 0,
            };
            if connect(s.0, std::ptr::from_ref(&to).cast::<SOCKADDR>(), std::mem::size_of_val(&to) as i32) != 0 {
                let e = last_error();
                if e.raw_os_error() != Some(WSAEWOULDBLOCK.0) {
                    return Err(e);
                }
                if !s.ready(CONNECT_WAIT, true)? {
                    return Err(io::ErrorKind::TimedOut.into());
                }
            }
            Ok(s)
        }
    }

    /// Chờ đọc được (hoặc ghi được). `false` khi hết giờ.
    fn ready(&self, wait: Duration, write: bool) -> io::Result<bool> {
        let set = || {
            let mut s = FD_SET {
                fd_count: 1,
                ..Default::default()
            };
            s.fd_array[0] = self.0;
            s
        };
        let (mut io_set, mut failed) = (set(), set());
        let time = TIMEVAL {
            tv_sec: wait.as_secs() as i32,
            tv_usec: wait.subsec_micros() as i32,
        };
        let (r, w) = if write {
            (None, Some(&mut io_set as *mut _))
        } else {
            (Some(&mut io_set as *mut _), None)
        };
        match unsafe { select(0, r, w, Some(&mut failed), Some(&time)) } {
            0 => Ok(false),
            n if n < 0 => Err(last_error()),
            _ if failed.fd_count > 0 => Err(io::ErrorKind::ConnectionRefused.into()),
            _ => Ok(true),
        }
    }
}

impl Wire for Rfcomm {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut rest = bytes;
        while !rest.is_empty() {
            if !self.ready(Duration::from_secs(2), true)? {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "headphones stopped reading"));
            }
            match unsafe { send(self.0, rest, SEND_RECV_FLAGS(0)) } {
                n if n > 0 => rest = &rest[n as usize..],
                _ => return Err(last_error()),
            }
        }
        Ok(())
    }

    fn recv(&mut self, wait: Duration) -> io::Result<Vec<u8>> {
        if !self.ready(wait, false)? {
            return Ok(Vec::new());
        }
        let mut buf = [0u8; 2048];
        match unsafe { recv(self.0, &mut buf, SEND_RECV_FLAGS(0)) } {
            n if n > 0 => Ok(buf[..n as usize].to_vec()),
            0 => Err(io::ErrorKind::ConnectionAborted.into()),
            _ => Err(last_error()),
        }
    }
}

impl Drop for Rfcomm {
    fn drop(&mut self) {
        unsafe {
            shutdown(self.0, SD_BOTH);
            closesocket(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sony_names() {
        for n in [
            "WF-1000XM4",
            "WF-1000XM5",
            "WH-1000XM4",
            "WH-1000XM5",
            "LE_WF-1000XM5",
            "LinkBuds S",
        ] {
            assert!(sony_name(n), "{n}");
        }
        for n in ["AirPods Pro", "Galaxy Buds3", "WH-200 Speaker", "Tai nghe của Nam", ""] {
            assert!(!sony_name(n), "{n}");
        }
    }

    /// Không có Bluetooth hoặc tai nghe ở xa: báo lỗi trong thời gian chờ, không treo.
    #[test]
    fn sony_unreachable_headphones_fail_cleanly() {
        let start = Instant::now();
        assert!(Rfcomm::connect(0x0000_0000_0001, Generation::V2).is_err());
        assert!(start.elapsed() < CONNECT_WAIT + Duration::from_secs(4));
    }

    /// Tháo tai nghe: đúng một tin `DeviceGone`, không có gì theo sau.
    #[test]
    fn sony_link_goes_quiet_when_dropped() {
        let (tx, rx) = mpsc::channel();
        let sink = EventSink::new(tx, crate::events::SendHwnd(0));
        let id = DeviceId("ctr:test".into());
        let target = Target {
            id: id.clone(),
            name: "WF-1000XM5".into(),
            address: 1,
            generation: Some(Generation::V2),
            just_connected: true,
        };
        let link = Link::start(target, sink).unwrap();
        assert_eq!(link.id(), &id);
        drop(link);
        assert!(matches!(
            rx.recv().unwrap(),
            AppEvent::DeviceGone {
                source: Source::Vendor,
                ..
            }
        ));
        assert!(rx.recv_timeout(FIRST_WAIT + Duration::from_secs(1)).is_err());
    }
}
