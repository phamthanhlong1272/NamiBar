//! Tai nghe Sony: đọc pin từng phần và đổi chế độ chống ồn.
//!
//! Hai đời giao thức "MDR", chọn theo dịch vụ Bluetooth mà tai nghe công bố:
//! đời 2 (WF-1000XM4, WF-1000XM5, WH-1000XM5 và mới hơn), đời 1 (WH-1000XM4 và cũ hơn).
//! Bố cục thông điệp theo Earshot và SonyHeadphonesClient (đều MIT).
//!
//! Ở đây chỉ dựng được bốn loại lệnh hỏi và một lệnh đặt chống ồn; không có
//! đường nào gửi lệnh cập nhật phần mềm, khôi phục gốc hay hủy ghép đôi.

use super::airpods::Part;
use super::Battery;
use std::io;
use std::time::Duration;

const START: u8 = 0x3E;
const END: u8 = 0x3C;
const ESCAPE: u8 = 0x3D;
const ACK: u8 = 0x01;
const DATA: u8 = 0x0C;
/// Khung dài hơn mức này là rác.
const MAX_FRAME: usize = 4096;

/// Đời giao thức.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generation {
    V1,
    V2,
}

impl Generation {
    /// Mã dịch vụ Bluetooth (RFCOMM).
    pub const fn service(self) -> u128 {
        match self {
            Generation::V1 => 0x96CC203E_5068_46AD_B32D_E316F5E069BA,
            Generation::V2 => 0x956C7B26_D49A_4BA8_B03F_B17D393CB6E2,
        }
    }
}

/// Đọc một mục trong `Enum\BTHENUM` của Windows: khóa `{dịch vụ}_VID&…` và
/// khóa con `7&…&0&F84E17AABBCC_C00000000` cho biết đời giao thức và địa chỉ.
pub fn paired_service(key: &str, instance: &str) -> Option<(Generation, u64)> {
    let uuid = key.strip_prefix('{')?.split_once('}')?.0.replace('-', "");
    let uuid = u128::from_str_radix(&uuid, 16).ok()?;
    let generation = [Generation::V2, Generation::V1].into_iter().find(|g| g.service() == uuid)?;
    let address = instance.rsplit('&').next()?.split('_').next()?;
    if address.len() != 12 {
        return None;
    }
    u64::from_str_radix(address, 16).ok().filter(|a| *a != 0).map(|a| (generation, a))
}

/// Địa chỉ thiết bị ở cuối ID của Windows: `Bluetooth#Bluetooth<máy>-f8:4e:17:aa:bb:cc`.
pub fn address_of(endpoint: &str) -> Option<u64> {
    let tail = endpoint.rsplit('-').next()?;
    let hex: String = tail.split(':').collect();
    (tail.len() == 17 && hex.len() == 12).then(|| u64::from_str_radix(&hex, 16).ok())?
}

// ---------------------------------------------------------------------------
// Khung truyền.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: u8,
    pub seq: u8,
    pub payload: Vec<u8>,
}

pub fn encode(kind: u8, seq: u8, payload: &[u8]) -> Vec<u8> {
    let mut body = vec![kind, seq];
    body.extend((payload.len() as u32).to_be_bytes());
    body.extend(payload);
    body.push(body.iter().fold(0u8, |s, b| s.wrapping_add(*b)));
    let mut out = vec![START];
    for b in body {
        match b {
            START | END | ESCAPE => out.extend([ESCAPE, b & !0x10]),
            _ => out.push(b),
        }
    }
    out.push(END);
    out
}

/// Ghép các mẩu nhận được thành khung; khung hỏng bị bỏ.
#[derive(Default)]
pub struct Decoder {
    buf: Option<Vec<u8>>,
}

impl Decoder {
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Frame> {
        let mut out = Vec::new();
        for &b in bytes {
            match b {
                START => self.buf = Some(Vec::new()),
                END => out.extend(self.buf.take().and_then(|raw| Self::open(&raw))),
                _ => {
                    if let Some(buf) = &mut self.buf {
                        buf.push(b);
                        if buf.len() > MAX_FRAME {
                            self.buf = None;
                        }
                    }
                }
            }
        }
        out
    }

    fn open(raw: &[u8]) -> Option<Frame> {
        let mut body = Vec::with_capacity(raw.len());
        let mut it = raw.iter();
        while let Some(&b) = it.next() {
            body.push(if b == ESCAPE { *it.next()? | 0x10 } else { b });
        }
        let sum = body.pop()?;
        if body.len() < 6 || body.iter().fold(0u8, |s, b| s.wrapping_add(*b)) != sum {
            return None;
        }
        let len = u32::from_be_bytes([body[2], body[3], body[4], body[5]]) as usize;
        (body.len() - 6 == len).then(|| Frame {
            kind: body[0],
            seq: body[1],
            payload: body[6..].to_vec(),
        })
    }
}

// ---------------------------------------------------------------------------
// Chống ồn.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseMode {
    /// Chống ồn.
    Cancelling,
    /// Xuyên âm: nghe được tiếng xung quanh.
    Ambient,
    Off,
}

/// Vị trí các trường trong thông điệp chống ồn đời 2, tính từ byte lệnh.
struct Layout {
    len: usize,
    /// 0 chống ồn, 1 xuyên âm.
    mode: Option<usize>,
    /// Chống ồn bật/tắt; `true` nếu là mức (tắt 0, hai mic 2).
    nc: Option<(usize, bool)>,
    asm: Option<usize>,
    level: Option<usize>,
}

fn layout(kind: u8) -> Option<Layout> {
    let l = |len, mode, nc, asm, level| Some(Layout { len, mode, nc, asm, level });
    match kind {
        0x01 => l(5, None, Some((4, false)), None, None),
        0x11 => l(7, None, Some((4, false)), Some(6), None),
        0x12 => l(7, None, Some((4, true)), Some(6), None),
        0x13 => l(7, None, Some((4, false)), None, Some(6)),
        0x14 => l(7, None, Some((4, true)), None, Some(6)),
        0x15 | 0x16 => l(8, Some(4), Some((5, true)), None, Some(7)),
        0x17 | 0x18 => l(7, Some(4), None, None, Some(6)),
        0x19 => l(9, Some(4), None, None, Some(6)),
        0x21 => l(6, None, None, Some(5), None),
        0x22 => l(6, None, None, None, Some(5)),
        _ => None,
    }
}

/// Loại thông điệp chống ồn ứng với chức năng mà tai nghe công bố (đời 2).
fn noise_type_v2(functions: &[u8]) -> Option<u8> {
    const MAP: [(u8, u8); 12] = [
        (0x6D, 0x19),
        (0x6C, 0x18),
        (0x6B, 0x17),
        (0x6A, 0x16),
        (0x68, 0x15),
        (0x67, 0x22),
        (0x66, 0x21),
        (0x65, 0x14),
        (0x64, 0x13),
        (0x63, 0x12),
        (0x62, 0x11),
        (0x61, 0x01),
    ];
    MAP.iter().find(|(f, _)| functions.contains(f)).map(|(_, t)| *t)
}

/// Mức xuyên âm khi tai nghe chưa từng báo mức nào.
const AMBIENT_LEVEL: u8 = 19;
const NC_DUAL: u8 = 2;

/// Thiết lập chống ồn đúng như tai nghe gửi, để khi đổi chế độ giữ nguyên các mục còn lại.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noise {
    generation: Generation,
    raw: Vec<u8>,
}

impl Noise {
    fn parse(generation: Generation, p: &[u8]) -> Option<Noise> {
        if !matches!(p.first(), Some(0x67 | 0x69)) {
            return None;
        }
        let len = match generation {
            Generation::V1 => (p.get(1) == Some(&0x02)).then_some(8)?,
            Generation::V2 => layout(*p.get(1)?)?.len,
        };
        (p.len() >= len).then(|| Noise {
            generation,
            raw: p[..len].to_vec(),
        })
    }

    pub fn can(&self, mode: NoiseMode) -> bool {
        match (self.generation, mode) {
            (Generation::V1, _) | (_, NoiseMode::Off) => true,
            (Generation::V2, NoiseMode::Cancelling) => layout(self.raw[1]).is_some_and(|l| l.mode.is_some() || l.nc.is_some()),
            (Generation::V2, NoiseMode::Ambient) => {
                layout(self.raw[1]).is_some_and(|l| l.mode.is_some() || l.asm.is_some() || l.level.is_some())
            }
        }
    }

    pub fn mode(&self) -> NoiseMode {
        let r = &self.raw;
        let nc_or_ambient = |nc: bool| if nc { NoiseMode::Cancelling } else { NoiseMode::Ambient };
        match self.generation {
            Generation::V1 if r[2] == 0 => NoiseMode::Off,
            Generation::V1 => nc_or_ambient(r[4] != 0),
            Generation::V2 => {
                let Some(l) = layout(r[1]) else { return NoiseMode::Off };
                if r[3] == 0 {
                    NoiseMode::Off
                } else if let Some(m) = l.mode {
                    nc_or_ambient(r[m] == 0)
                } else if l.nc.is_some_and(|(i, _)| r[i] != 0) {
                    NoiseMode::Cancelling
                } else if l.asm.map_or(l.level.is_some(), |i| r[i] != 0) {
                    NoiseMode::Ambient
                } else {
                    NoiseMode::Off
                }
            }
        }
    }

    /// Lệnh chuyển sang `mode`; `level` là mức xuyên âm gần nhất đã thấy.
    fn switch(&self, mode: NoiseMode, level: Option<u8>) -> Option<Vec<u8>> {
        if !self.can(mode) {
            return None;
        }
        let mut r = self.raw.clone();
        let level = level.filter(|l| *l > 0).unwrap_or(AMBIENT_LEVEL);
        r[0] = 0x68;
        match self.generation {
            Generation::V1 => {
                // 0x11: đã chỉnh xong (0x10 là đang kéo).
                r[2] = if mode == NoiseMode::Off { 0 } else { 0x11 };
                if mode != NoiseMode::Off {
                    let nc = mode == NoiseMode::Cancelling;
                    r[4] = match (nc, r[3]) {
                        (false, _) => 0,
                        (true, 2) => NC_DUAL,
                        (true, _) => 1,
                    };
                    r[7] = if nc { 0 } else { level };
                }
                r[5] = 1;
            }
            Generation::V2 => {
                let l = layout(r[1])?;
                r[2] = 1;
                r[3] = (mode != NoiseMode::Off) as u8;
                let nc = mode == NoiseMode::Cancelling;
                let ambient = mode == NoiseMode::Ambient;
                if mode != NoiseMode::Off {
                    if let Some(i) = l.mode {
                        r[i] = ambient as u8;
                    }
                }
                match l.nc {
                    Some((i, true)) if nc && r[i] == 0 => r[i] = NC_DUAL,
                    // Các loại có trường chế độ giữ nguyên mức chống ồn đã chọn.
                    Some((i, true)) if !nc && l.mode.is_none() => r[i] = 0,
                    Some((i, false)) => r[i] = nc as u8,
                    _ => {}
                }
                if let Some(i) = l.asm {
                    r[i] = ambient as u8;
                }
                if let (true, Some(i)) = (ambient, l.level) {
                    r[i] = level;
                }
            }
        }
        Some(r)
    }

    fn level(&self) -> Option<u8> {
        let at = match self.generation {
            Generation::V1 => 7,
            Generation::V2 => layout(self.raw[1])?.level?,
        };
        self.raw.get(at).copied()
    }
}

// ---------------------------------------------------------------------------
// Trạng thái tai nghe.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Tai chụp: một mức pin chung.
    pub single: Option<Part>,
    pub left: Option<Part>,
    pub right: Option<Part>,
    pub case: Option<Part>,
    /// `None`: tai nghe không có hoặc chưa đọc được.
    pub noise: Option<Noise>,
}

impl Status {
    /// "Trái 80% · Phải 70% · Hộp 40%"; rỗng với tai chụp.
    pub fn summary(&self) -> String {
        let part = |p: Option<Part>| p.unwrap_or_default();
        super::airpods::parts_text(part(self.left), part(self.right), part(self.case))
    }

    /// Mức dùng cho vòng tròn pin và cảnh báo: tai chụp, hoặc bên thấp hơn đang
    /// được đeo. Hộp sạc không tính.
    pub fn battery(&self) -> Option<Battery> {
        let known = |p: Option<Part>| p.and_then(|p| p.level.map(|l| (p.charging, l)));
        let (charging, percent) = known(self.single).or_else(|| [known(self.left), known(self.right)].into_iter().flatten().min())?;
        Some(Battery {
            percent,
            charging: Some(charging),
        })
    }

    /// Mẫu để vẽ thử giao diện: WF-1000XM5, đang tắt chống ồn.
    pub fn sample_earbuds() -> Status {
        let mut s = Status {
            noise: Noise::parse(Generation::V2, &[0x67, 0x17, 1, 0, 1, 0, 20]),
            ..Status::default()
        };
        s.take_battery(0x09, &[0x23, 0x09, 78, 0, 70, 0, 100, 100]);
        s.take_battery(0x0A, &[0x23, 0x0A, 53, 0, 30]);
        s
    }

    /// Mẫu để vẽ thử giao diện: WH-1000XM4, đang chống ồn.
    pub fn sample_headphones() -> Status {
        let mut s = Status {
            noise: Noise::parse(Generation::V1, &[0x67, 2, 1, 2, 2, 1, 0, 0]),
            ..Status::default()
        };
        s.take_battery(0x00, &[0x11, 0, 90, 0]);
        s
    }

    fn take_battery(&mut self, kind: u8, p: &[u8]) {
        // 0 % nghĩa là bên đó không được nối (nằm trong hộp đóng), không phải cạn pin.
        let part = |at: usize| {
            let (level, charging) = (*p.get(at)?, *p.get(at + 1)?);
            Some(Part {
                level: (1..=100).contains(&level).then_some(level),
                charging: charging == 1,
            })
        };
        match kind {
            0x00 | 0x08 => self.single = part(2).or(self.single),
            0x01 | 0x09 => {
                self.left = part(2).or(self.left);
                self.right = part(4).or(self.right);
            }
            0x02 | 0x0A => self.case = part(2).or(self.case),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Phiên nói chuyện.

/// Đường truyền tới tai nghe.
pub trait Wire {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// Chờ tối đa `wait`; mảng rỗng khi hết giờ, lỗi khi mất kết nối.
    fn recv(&mut self, wait: Duration) -> io::Result<Vec<u8>>;
}

const ACK_WAIT: Duration = Duration::from_millis(750);
const REPLY_WAIT: Duration = Duration::from_millis(1500);
const TRIES: usize = 3;
/// Số lần nhận tối đa cho một câu hỏi, phòng khi tai nghe gửi liên tục.
const MAX_READS: usize = 64;

pub struct Session<W: Wire> {
    wire: W,
    decoder: Decoder,
    generation: Generation,
    seq: u8,
    last_seen: Option<u8>,
    functions: Vec<u8>,
    ambient_level: Option<u8>,
    status: Status,
}

impl<W: Wire> Session<W> {
    /// Chào hỏi và đọc danh sách chức năng. Đời giao thức lấy theo câu trả lời.
    pub fn open(wire: W) -> io::Result<Self> {
        let mut s = Session {
            wire,
            decoder: Decoder::default(),
            generation: Generation::V2,
            seq: 0,
            last_seen: None,
            functions: Vec::new(),
            ambient_level: None,
            status: Status::default(),
        };
        let hello = s.ask(&[0x00, 0x00])?;
        s.generation = if hello.len() >= 8 { Generation::V2 } else { Generation::V1 };
        let list = s.ask(&[0x06, 0x00])?;
        let step = if s.generation == Generation::V2 { 2 } else { 1 };
        let count = list.get(2).copied().unwrap_or(0) as usize;
        s.functions = list.iter().skip(3).step_by(step).take(count).copied().collect();
        Ok(s)
    }

    pub fn generation(&self) -> Generation {
        self.generation
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    fn has(&self, f: u8) -> bool {
        self.functions.contains(&f)
    }

    /// Đọc lại pin và chế độ chống ồn. Một mục không trả lời thì giữ giá trị cũ.
    pub fn refresh(&mut self) -> io::Result<()> {
        let battery: Vec<[u8; 2]> = match self.generation {
            Generation::V1 => vec![[0x10, 0x00]],
            Generation::V2 => [(0x20, 0x28, 0x00u8), (0x21, 0x29, 0x01), (0x22, 0x2A, 0x02)]
                .into_iter()
                .filter_map(|(plain, threshold, kind)| {
                    if self.has(plain) {
                        Some([0x22, kind])
                    } else {
                        self.has(threshold).then_some([0x22, kind | 0x08])
                    }
                })
                .collect(),
        };
        for q in battery {
            self.optional(&q)?;
        }
        if let Some(kind) = self.noise_type() {
            self.optional(&[0x66, kind])?;
        }
        Ok(())
    }

    fn noise_type(&self) -> Option<u8> {
        match self.generation {
            Generation::V1 => self.has(0x62).then_some(0x02),
            Generation::V2 => noise_type_v2(&self.functions),
        }
    }

    /// Đổi chế độ rồi đọc lại từ tai nghe, nên trạng thái luôn là thật.
    pub fn set_noise(&mut self, mode: NoiseMode) -> io::Result<()> {
        let unsupported = || io::Error::new(io::ErrorKind::Unsupported, "noise mode not supported");
        let noise = self.status.noise.as_ref().ok_or_else(unsupported)?;
        let kind = noise.raw[1];
        let command = noise.switch(mode, self.ambient_level).ok_or_else(unsupported)?;
        self.deliver(&command, None)?;
        self.ask(&[0x66, kind]).map(|_| ())
    }

    /// Nhận những gì tai nghe tự báo (bấm nút trên tai, pin đổi). `true` nếu trạng thái đổi.
    pub fn listen(&mut self, wait: Duration) -> io::Result<bool> {
        let before = self.status.clone();
        self.pump(wait)?;
        Ok(self.status != before)
    }

    fn optional(&mut self, q: &[u8]) -> io::Result<()> {
        match self.ask(q) {
            Err(e) if e.kind() != io::ErrorKind::TimedOut => Err(e),
            _ => Ok(()),
        }
    }

    /// Hỏi và chờ câu trả lời (mã lệnh kế tiếp, cùng loại).
    fn ask(&mut self, q: &[u8]) -> io::Result<Vec<u8>> {
        self.deliver(q, Some((q[0] + 1, q[1])))?
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no reply"))
    }

    /// Gửi một thông điệp, gửi lại nếu không được xác nhận; `reply`: chờ thêm câu trả lời.
    fn deliver(&mut self, payload: &[u8], reply: Option<(u8, u8)>) -> io::Result<Option<Vec<u8>>> {
        let sent = self.seq;
        let is_reply = |f: &Frame| reply.is_some_and(|(c, t)| f.payload.first() == Some(&c) && f.payload.get(1) == Some(&t));
        for _ in 0..TRIES {
            self.wire.send(&encode(DATA, sent, payload))?;
            let mut acked = false;
            for _ in 0..MAX_READS {
                let frames = self.pump(if acked { REPLY_WAIT } else { ACK_WAIT })?;
                if frames.is_empty() {
                    break;
                }
                for f in &frames {
                    if f.kind == ACK && f.seq != sent {
                        self.seq = f.seq & 1;
                        acked = true;
                    }
                }
                if let Some(f) = frames.into_iter().find(is_reply) {
                    // Trả lời đến mà lời xác nhận bị mất: coi như đã nhận.
                    self.seq = 1 - sent;
                    return Ok(Some(f.payload));
                }
                if acked && reply.is_none() {
                    return Ok(None);
                }
            }
            if acked {
                break;
            }
        }
        if reply.is_none() && self.seq != sent {
            return Ok(None);
        }
        Err(io::Error::new(io::ErrorKind::TimedOut, "headphones did not answer"))
    }

    /// Nhận một lượt, xác nhận từng thông điệp và cập nhật trạng thái.
    /// Rỗng: hết giờ mà chưa đủ một khung.
    fn pump(&mut self, wait: Duration) -> io::Result<Vec<Frame>> {
        let mut out = Vec::new();
        for _ in 0..MAX_READS {
            let bytes = self.wire.recv(wait)?;
            if bytes.is_empty() {
                break;
            }
            out = self.decoder.feed(&bytes);
            if !out.is_empty() {
                break;
            }
        }
        for f in &out {
            // Loại có bit 0x10 không cần xác nhận.
            if f.kind == ACK || f.kind & 0x10 != 0 {
                continue;
            }
            self.wire.send(&encode(ACK, 1 - (f.seq & 1), &[]))?;
            let resent = self.last_seen.replace(f.seq) == Some(f.seq);
            if f.kind == DATA && !resent {
                self.take(&f.payload);
            }
        }
        Ok(out)
    }

    fn take(&mut self, p: &[u8]) {
        let (Some(&command), Some(&kind)) = (p.first(), p.get(1)) else {
            return;
        };
        match (self.generation, command) {
            (Generation::V1, 0x11 | 0x13) | (Generation::V2, 0x23 | 0x25) => self.status.take_battery(kind, p),
            (_, 0x67 | 0x69) if Some(kind) == self.noise_type() => {
                if let Some(n) = Noise::parse(self.generation, p) {
                    if n.mode() == NoiseMode::Ambient {
                        self.ambient_level = n.level();
                    }
                    self.status.noise = Some(n);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    /// Khung thật ghi từ WF-1000XM5 6.1.0 (SonyHeadphonesClient, MIT).
    #[test]
    fn real_frames_are_read_even_in_pieces() {
        let hello = hex("3e 0c 01 00 00 00 08 01 00 03 00 30 18 00 00 61 3c");
        let mut d = Decoder::default();
        assert!(d.feed(&hello[..5]).is_empty());
        let f = d.feed(&hello[5..]).pop().unwrap();
        assert_eq!((f.kind, f.seq, f.payload.len()), (DATA, 1, 8));
        assert_eq!(encode(f.kind, f.seq, &f.payload), hello);
        // Sai tổng kiểm tra thì bỏ, khung sau vẫn đọc được.
        let mut bad = hello.clone();
        bad[7] ^= 1;
        bad.extend(&hello);
        assert_eq!(d.feed(&bad).len(), 1);
        // Byte đặc biệt trong nội dung.
        let all = [0x3C, 0x3D, 0x3E, 0x2C];
        assert_eq!(d.feed(&encode(DATA, 0, &all))[0].payload, all);
        assert_eq!(encode(ACK, 1, &[]), hex("3e 01 01 00 00 00 00 02 3c"));
    }

    #[test]
    fn windows_ids_give_the_service_and_the_address() {
        let key = "{956c7b26-d49a-4ba8-b03f-b17d393cb6e2}_VID&0001054c_PID&0df0";
        assert_eq!(
            paired_service(key, "7&2f1a&0&F84E17AABBCC_C00000000"),
            Some((Generation::V2, 0xF84E17AABBCC))
        );
        let old = "{96CC203E-5068-46AD-B32D-E316F5E069BA}_LOCALMFG&0002";
        assert_eq!(paired_service(old, "7&2f1a&0&0123456789AB_C0").unwrap().0, Generation::V1);
        assert_eq!(
            paired_service("{0000110b-0000-1000-8000-00805f9b34fb}_VID&0001054c", "7&1&0&F84E17AABBCC_C0"),
            None
        );
        assert_eq!(paired_service(key, "7&2f1a&0&000000000000_C0"), None);
        assert_eq!(
            address_of("Bluetooth#Bluetooth00:1a:7d:da:71:13-f8:4e:17:aa:bb:cc"),
            Some(0xF84E17AABBCC)
        );
        assert_eq!(address_of("Bluetooth#nothing"), None);
    }

    #[test]
    fn earbuds_and_case_levels() {
        let _vi = crate::i18n::scoped(crate::i18n::Lang::Vi);
        let mut s = Status::default();
        s.take_battery(0x09, &hex("23 09 4e 00 46 01 64 64"));
        s.take_battery(0x0A, &hex("23 0a 35 00 1e"));
        assert_eq!(s.summary(), "Trái 78% · Phải ⚡70% · Hộp 53%");
        // Bên phải đang sạc trong hộp: tính theo bên đang đeo.
        assert_eq!(s.battery().map(|b| (b.percent, b.charging)), Some((78, Some(false))));
        // Bản ghi thật: trái 0 % là chưa nối, không phải cạn pin.
        s.take_battery(0x09, &hex("23 09 00 00 64 00 64 64"));
        assert_eq!(s.summary(), "Phải 100% · Hộp 53%");
        assert_eq!(s.battery().unwrap().percent, 100);
        // Thông điệp cụt không làm mất số đang có.
        s.take_battery(0x09, &hex("23 09"));
        assert_eq!(s.battery().unwrap().percent, 100);
    }

    #[test]
    fn noise_switches_keep_the_other_settings() {
        // Thật, WF-1000XM5: đang tắt, xuyên âm mức 20.
        let n = Noise::parse(Generation::V2, &hex("67 17 01 00 01 00 14")).unwrap();
        assert_eq!(n.mode(), NoiseMode::Off);
        assert_eq!(n.switch(NoiseMode::Cancelling, None).unwrap(), hex("68 17 01 01 00 00 14"));
        assert_eq!(n.switch(NoiseMode::Ambient, Some(20)).unwrap(), hex("68 17 01 01 01 00 14"));
        assert_eq!(n.switch(NoiseMode::Off, None).unwrap(), hex("68 17 01 00 01 00 14"));
        // Thật, WH-1000XM4 3.0.1: đang chống ồn hai mic.
        let n = Noise::parse(Generation::V1, &hex("67 02 01 02 02 01 00 00")).unwrap();
        assert_eq!(n.mode(), NoiseMode::Cancelling);
        assert_eq!(n.switch(NoiseMode::Ambient, None).unwrap(), hex("68 02 11 02 00 01 00 13"));
        assert_eq!(n.switch(NoiseMode::Cancelling, None).unwrap(), hex("68 02 11 02 02 01 00 00"));
        assert_eq!(n.switch(NoiseMode::Off, None).unwrap(), hex("68 02 00 02 02 01 00 00"));
        // Chế độ thử của nhà máy không bao giờ được coi là thiết lập.
        assert_eq!(Noise::parse(Generation::V2, &hex("67 40 00 01 00 00 00")), None);
        assert_eq!(Noise::parse(Generation::V2, &hex("67 17 01 00")), None);
    }

    #[test]
    fn every_layout_switches_to_what_it_says() {
        for raw in [
            "67 01 01 01 01",
            "67 11 01 01 00 00 01",
            "67 12 01 01 02 00 00",
            "67 13 01 01 00 01 0f",
            "67 14 01 01 01 00 0f",
            "67 15 01 01 01 03 00 0f",
            "67 16 01 00 00 02 00 0f",
            "67 17 01 01 00 00 0f",
            "67 18 01 01 00 00 0f",
            "67 19 01 01 01 01 0f 01 02",
            "67 21 01 01 00 01",
            "67 22 01 00 00 0f",
        ] {
            let n = Noise::parse(Generation::V2, &hex(raw)).unwrap();
            for mode in [NoiseMode::Cancelling, NoiseMode::Ambient, NoiseMode::Off] {
                let Some(mut set) = n.switch(mode, None) else {
                    assert!(!n.can(mode), "{raw}");
                    continue;
                };
                assert_eq!(set[0], 0x68);
                set[0] = 0x69;
                assert_eq!(Noise::parse(Generation::V2, &set).unwrap().mode(), mode, "{raw}");
            }
        }
    }

    /// Tai nghe giả: trả lời theo bảng, giữ số thứ tự như thật.
    struct Fake {
        replies: Vec<(Vec<u8>, Vec<u8>)>,
        out: VecDeque<Vec<u8>>,
        seq: u8,
        asked: Vec<Vec<u8>>,
        acks: usize,
        /// Bỏ qua bấy nhiêu lần gửi đầu, như khi sóng yếu.
        deaf: usize,
        noise: Vec<u8>,
        inbox: Decoder,
    }

    impl Wire for Fake {
        fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
            for f in self.inbox.feed(bytes) {
                if f.kind == ACK {
                    self.acks += 1;
                    continue;
                }
                if self.deaf > 0 {
                    self.deaf -= 1;
                    continue;
                }
                self.out.push_back(encode(ACK, 1 - f.seq, &[]));
                self.asked.push(f.payload.clone());
                let reply = match f.payload[0] {
                    0x68 => {
                        self.noise = f.payload.clone();
                        None
                    }
                    0x66 => {
                        let mut r = self.noise.clone();
                        r[0] = 0x67;
                        Some(r)
                    }
                    _ => self.replies.iter().find(|(q, _)| *q == f.payload).map(|(_, r)| r.clone()),
                };
                if let Some(r) = reply {
                    self.seq ^= 1;
                    self.out.push_back(encode(DATA, self.seq, &r));
                }
            }
            Ok(())
        }

        fn recv(&mut self, _: Duration) -> io::Result<Vec<u8>> {
            Ok(self.out.pop_front().unwrap_or_default())
        }
    }

    fn fake(replies: &[(&str, &str)], noise: &str) -> Fake {
        Fake {
            replies: replies.iter().map(|(q, r)| (hex(q), hex(r))).collect(),
            out: VecDeque::new(),
            seq: 0,
            asked: Vec::new(),
            acks: 0,
            deaf: 0,
            noise: hex(noise),
            inbox: Decoder::default(),
        }
    }

    #[test]
    fn a_wf_session_reads_and_switches() {
        let mut wire = fake(
            &[
                ("00 00", "01 00 03 00 30 18 00 00"),
                ("06 00", "07 00 04 29 ff 2a ff 6b 08 50 11"),
                ("22 09", "23 09 4e 00 46 00 64 64"),
                ("22 0a", "23 0a 35 00 1e"),
            ],
            "67 17 01 00 01 00 14",
        );
        wire.deaf = 1;
        let mut s = Session::open(wire).unwrap();
        assert_eq!(s.generation(), Generation::V2);
        s.refresh().unwrap();
        assert_eq!(s.status().battery().unwrap().percent, 70);
        assert_eq!(s.status().case.unwrap().level, Some(53));
        s.set_noise(NoiseMode::Cancelling).unwrap();
        assert_eq!(s.status().noise.as_ref().unwrap().mode(), NoiseMode::Cancelling);
        // Mỗi câu trả lời đều được xác nhận.
        assert_eq!(s.wire.acks, 6);
        // Bấm nút trên tai: tai nghe tự báo.
        s.wire.seq ^= 1;
        let push = encode(DATA, s.wire.seq, &hex("69 17 01 01 01 00 05"));
        s.wire.out.push_back(push);
        assert!(s.listen(Duration::ZERO).unwrap());
        assert_eq!(s.status().noise.as_ref().unwrap().mode(), NoiseMode::Ambient);
        // Sang chống ồn rồi quay lại: giữ mức xuyên âm người dùng đã chọn.
        s.set_noise(NoiseMode::Cancelling).unwrap();
        s.set_noise(NoiseMode::Ambient).unwrap();
        assert_eq!(s.wire.noise, hex("68 17 01 01 01 00 05"));
    }

    /// Các câu trả lời thật của WH-1000XM4 3.0.1 (PairFree, chỉ lấy số liệu).
    #[test]
    fn a_wh_xm4_session_uses_the_older_messages() {
        let wire = fake(
            &[
                ("00 00", "01 00 70 00"),
                (
                    "06 00",
                    "07 00 17 71 38 62 f5 81 51 a1 e1 e2 d2 f6 d1 f4 f3 39 12 13 11 30 c1 14 22 21",
                ),
                ("10 00", "11 00 5a 00"),
            ],
            "67 02 01 02 02 01 00 00",
        );
        let mut s = Session::open(wire).unwrap();
        assert_eq!(s.generation(), Generation::V1);
        s.refresh().unwrap();
        assert_eq!(s.status().battery().unwrap().percent, 90);
        assert_eq!(s.status().summary(), "");
        assert_eq!(s.status().noise.as_ref().unwrap().mode(), NoiseMode::Cancelling);
        s.set_noise(NoiseMode::Off).unwrap();
        assert_eq!(s.status().noise.as_ref().unwrap().mode(), NoiseMode::Off);
    }

    #[test]
    fn silent_headphones_time_out() {
        let mut wire = fake(&[], "67 17 01 00 01 00 14");
        wire.deaf = 99;
        let e = Session::open(wire).err().unwrap();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
    }

    /// Không có lệnh nào ngoài danh sách: cập nhật phần mềm, khôi phục gốc, hủy ghép.
    #[test]
    fn only_known_commands_are_sent() {
        let all: Vec<String> = (0u8..=0xFF).map(|f| format!("{f:02x} ff")).collect();
        let list = format!("07 00 ff {}", all.join(" "));
        let wire = fake(
            &[("00 00", "01 00 03 00 30 18 00 00"), ("06 00", &list)],
            "67 19 01 01 01 01 0f 01 02",
        );
        let mut s = Session::open(wire).unwrap();
        s.refresh().unwrap();
        s.set_noise(NoiseMode::Off).unwrap();
        assert!(s.wire.asked.iter().all(|p| matches!(p[0], 0x00 | 0x06 | 0x22 | 0x66 | 0x68)));
    }
}
