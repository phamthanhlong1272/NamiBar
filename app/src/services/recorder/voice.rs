//! Ghi âm ra tệp M4A: micro, và tiếng phát trên máy nếu người dùng chọn (họp
//! trực tuyến). Dùng chung phần thu, trộn và mã hóa AAC với quay màn hình.

use super::*;

/// Đọc tiếng mỗi 40 ms: bộ đệm của Windows giữ được một giây.
const EVERY: Duration = Duration::from_millis(40);
/// Khi không có micro làm nhịp, chừa lại chừng này cho tiếng tới trễ (100 ms).
const LATE: u64 = 4_800;

impl RecorderHandle {
    pub fn start_voice(out_path: PathBuf, computer: bool, sink: EventSink) -> std::io::Result<Self> {
        Self::spawn(move |f| record_voice(&out_path, computer, &sink, &f))
    }
}

/// Đường dẫn tệp ghi âm mới, cùng thư mục với video quay màn hình.
pub fn voice_path_for(custom_dir: &str) -> PathBuf {
    record_path_for(custom_dir).with_extension("m4a")
}

struct AudioWriter {
    writer: IMFSinkWriter,
    stream: u32,
    written: u64,
    _mf: MfGuard,
}

fn time_of(samples: u64) -> i64 {
    (u128::from(samples) * 10_000_000 / u128::from(AUDIO_SAMPLE_RATE)) as i64
}

impl AudioWriter {
    fn new(out: &Path) -> Result<Self> {
        let mf = MfGuard::start()?;
        let writer = unsafe { MFCreateSinkWriterFromURL(&HSTRING::from(out.as_os_str()), None, None)? };
        let stream = Mp4Writer::try_add_audio_stream(&writer)?;
        unsafe { writer.BeginWriting()? };
        Ok(Self {
            writer,
            stream,
            written: 0,
            _mf: mf,
        })
    }

    fn write(&mut self, pcm: &[u8]) -> Result<()> {
        let from = time_of(self.written);
        self.written += pcm.len() as u64 / u64::from(AUDIO_BLOCK_ALIGN);
        write_sample(&self.writer, self.stream, pcm, from, time_of(self.written) - from)
    }
}

/// Bao nhiêu mẫu được ghi lượt này. Micro giữ nhịp; không có micro thì theo
/// đồng hồ, chỗ máy im lặng thành khoảng lặng.
fn due(mic: Option<usize>, elapsed: Duration, written: u64) -> usize {
    mic.unwrap_or_else(|| {
        let now = (elapsed.as_nanos() * u128::from(AUDIO_SAMPLE_RATE) / 1_000_000_000) as u64;
        now.saturating_sub(LATE).saturating_sub(written) as usize
    })
}

fn record_voice(out: &Path, computer: bool, sink: &EventSink, f: &Flags) {
    let _com = ComGuard::enter();
    let fail = |why: String| {
        let _ = fs::remove_file(out);
        sink.send(AppEvent::RecordSaved(Err(why)));
    };
    let open = |loopback: bool| {
        WasapiStream::open(loopback)
            .map_err(|e| crate::pwarn!("voice: a source is unavailable (loopback {loopback}: {e})"))
            .ok()
    };
    let mut mic = open(false);
    let mut sys = if computer { open(true) } else { None };
    if mic.is_none() && sys.is_none() {
        return fail("no microphone".into());
    }
    let mut writer = match AudioWriter::new(out) {
        Ok(w) => w,
        Err(e) => return fail(format!("M4A encoder: {e}")),
    };
    let (mut mic_q, mut sys_q) = (VecDeque::new(), VecDeque::new());
    let mut pcm = Vec::new();
    let mut elapsed = Duration::ZERO;
    let mut last = Instant::now();
    let mut told = None;
    while !f.stop.load(Ordering::Relaxed) {
        std::thread::sleep(EVERY);
        let paused = f.paused.load(Ordering::Relaxed);
        let now = Instant::now();
        if !paused {
            elapsed += now - last;
        }
        last = now;
        for (source, queue) in [(&mut mic, &mut mic_q), (&mut sys, &mut sys_q)] {
            if source.as_mut().is_some_and(|s| s.drain_into(queue, paused).is_err()) {
                crate::pwarn!("voice: an audio device was disconnected");
                *source = None;
            }
        }
        if !paused {
            let n = due(mic.as_ref().map(|_| mic_q.len()), elapsed, writer.written);
            if n > 0 {
                let (from_sys, from_mic) = (sys_q.len().min(n), mic_q.len().min(n));
                mix_to_pcm16(&mut sys_q, &mut mic_q, from_sys, from_mic, n, &mut pcm);
                if let Err(e) = writer.write(&pcm) {
                    drop(writer);
                    return fail(format!("M4A write: {e}"));
                }
            }
            if sys_q.len() > AUDIO_MAX_QUEUE {
                sys_q.drain(..sys_q.len() - AUDIO_MAX_QUEUE);
            }
        }
        let tick = (elapsed.as_secs() as u32, paused);
        if told != Some(tick) {
            told = Some(tick);
            sink.send(AppEvent::RecordTick { elapsed_s: tick.0, paused });
        }
    }
    if f.discard.load(Ordering::Relaxed) || writer.written == 0 {
        drop(writer);
        let _ = fs::remove_file(out);
        sink.send(AppEvent::RecordCancelled);
        return;
    }
    let done = unsafe { writer.writer.Finalize() };
    drop(writer);
    match done {
        Ok(()) => sink.send(AppEvent::RecordSaved(Ok(out.to_string_lossy().into_owned()))),
        Err(e) => fail(format!("M4A finalize: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_microphone_sets_the_pace_and_the_clock_stands_in() {
        let s = Duration::from_secs(1);
        assert_eq!(due(Some(1920), s, 0), 1920);
        assert_eq!(due(Some(0), s, 0), 0);
        assert_eq!(due(None, s, 0), 43_200);
        assert_eq!(due(None, s, 43_200), 0);
        assert_eq!(due(None, s, 90_000), 0);
        assert_eq!(time_of(48_000), 10_000_000);
    }

    #[test]
    fn a_voice_file_is_an_mp4_container() {
        let _com = ComGuard::enter();
        let path = std::env::temp_dir().join(format!("namibar-voice-{}.m4a", std::process::id()));
        let mut w = AudioWriter::new(&path).expect("writer");
        for _ in 0..25 {
            w.write(&vec![0u8; 1920 * 4]).expect("write");
        }
        assert_eq!(w.written, 48_000);
        unsafe { w.writer.Finalize() }.expect("finalize");
        drop(w);
        let bytes = fs::read(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(&bytes[4..8], b"ftyp");
    }
}
