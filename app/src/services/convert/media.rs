//! Video and sound into other formats, with the encoders Windows already has
//! (they use the graphics card when it can). Nothing is shipped or downloaded.

use super::{cannot, place_part, Unfinished};
use notchneik_core::convert::{video_target, Kind, To};
use notchneik_core::t;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use windows::core::{Error, Result, HSTRING};
use windows::Foundation::{AsyncActionProgressHandler, AsyncStatus};
use windows::Media::MediaProperties::{AudioEncodingQuality, MediaEncodingProfile, VideoEncodingQuality};
use windows::Media::Transcoding::{MediaTranscoder, TranscodeFailureReason};
use windows::Storage::StorageFile;
use windows::Win32::Foundation::E_FAIL;

fn unreadable() -> &'static str {
    t!(
        "Windows can’t read that video or sound",
        "Windows không đọc được video hoặc âm thanh này"
    )
}

fn file(path: &Path) -> Result<StorageFile> {
    StorageFile::GetFileFromPathAsync(&HSTRING::from(path))?.get()
}

/// What the new file should be like, going by what the old one is like.
fn profile(source: &StorageFile, to: To) -> Result<MediaEncodingProfile> {
    match to {
        To::Mp3 => return MediaEncodingProfile::CreateMp3(AudioEncodingQuality::High),
        To::M4a => return MediaEncodingProfile::CreateM4a(AudioEncodingQuality::High),
        To::LightSound => return MediaEncodingProfile::CreateM4a(AudioEncodingQuality::Low),
        To::Wav => return MediaEncodingProfile::CreateWav(AudioEncodingQuality::High),
        _ => {}
    }
    let small = to == To::LightVideo;
    let quality = if small {
        VideoEncodingQuality::HD720p
    } else {
        VideoEncodingQuality::HD1080p
    };
    let new = MediaEncodingProfile::CreateMp4(quality)?;
    let old = MediaEncodingProfile::CreateFromFileAsync(source)?.get()?;
    let (from, video) = (old.Video()?, new.Video()?);
    let rate = from.FrameRate()?;
    let (top, bottom) = (rate.Numerator()?, rate.Denominator()?);
    let fps = if top > 0 && bottom > 0 { top as f32 / bottom as f32 } else { 30.0 };
    let (w, h, bits) = video_target((from.Width()?, from.Height()?), fps, small).ok_or_else(|| Error::from(E_FAIL))?;
    video.SetWidth(w)?;
    video.SetHeight(h)?;
    video.SetBitrate(bits)?;
    if top > 0 && bottom > 0 {
        video.FrameRate()?.SetNumerator(top)?;
        video.FrameRate()?.SetDenominator(bottom)?;
    }
    // A silent video has no sound to encode.
    if old.Audio().is_err() {
        new.SetAudio(None)?;
    }
    Ok(new)
}

/// `Ok(false)`: stopped.
fn transcode(from: &Path, into: &Path, to: To, stop: &AtomicBool, progress: &dyn Fn(f32)) -> Result<std::result::Result<bool, String>> {
    let source = file(from)?;
    let wanted = profile(&source, to)?;
    let ready = MediaTranscoder::new()?
        .PrepareFileTranscodeAsync(&source, &file(into)?, &wanted)?
        .get()?;
    if !ready.CanTranscode()? {
        let why = match ready.FailureReason()? {
            TranscodeFailureReason::CodecNotFound => t!(
                "This Windows has no codec for that file",
                "Windows trên máy này thiếu bộ giải mã cho tệp này"
            ),
            _ => unreadable(),
        };
        return Ok(Err(why.to_string()));
    }
    let work = ready.TranscodeAsync()?;
    let percent = Arc::new(AtomicU32::new(0));
    let seen = percent.clone();
    work.SetProgress(&AsyncActionProgressHandler::new(move |_, p: &f64| {
        seen.store(*p as u32, Ordering::Relaxed);
        Ok(())
    }))?;
    let mut stopped = false;
    while work.Status()? == AsyncStatus::Started {
        if stop.load(Ordering::Relaxed) && !stopped {
            stopped = true;
            work.Cancel()?;
        }
        progress(percent.load(Ordering::Relaxed) as f32 / 100.0);
        std::thread::sleep(Duration::from_millis(100));
    }
    if stopped {
        return Ok(Ok(false));
    }
    work.GetResults()?;
    Ok(Ok(true))
}

pub fn make(from: &Path, kind: Kind, to: To, stop: &AtomicBool, progress: &dyn Fn(f32)) -> std::result::Result<String, String> {
    debug_assert!(matches!(kind, Kind::Video | Kind::Sound));
    let (dir, stem) = from.parent().zip(from.file_stem()).ok_or(unreadable())?;
    let stem = stem.to_string_lossy();
    let part = Unfinished::begin(dir, &format!("{stem}.{}", to.ending())).map_err(|e| cannot(super::no_room(), e))?;
    match transcode(from, &part.0, to, stop, progress) {
        Err(e) => return Err(cannot(unreadable(), e)),
        Ok(Err(why)) => return Err(why),
        // An empty reason: stopped.
        Ok(Ok(false)) => return Err(String::new()),
        Ok(Ok(true)) => {}
    }
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let made = size(&part.0);
    if made == 0 {
        return Err(super::nothing().into());
    }
    // "Smaller" has to be: otherwise the original is the better file to send.
    if matches!(to, To::LightVideo | To::LightSound) && made >= size(from) {
        return Err(t!("Already as small as it gets", "Tệp này đã gọn, nén thêm không nhẹ hơn").into());
    }
    place_part(part, dir, &stem, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::imaging::ComInit;
    use windows::Win32::System::Com::COINIT_MULTITHREADED;

    /// One second of a tone, as a 16-bit mono WAV.
    fn tone() -> Vec<u8> {
        let rate = 44100u32;
        let mut out = b"RIFF".to_vec();
        out.extend((36 + rate * 2).to_le_bytes());
        out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        out.extend(rate.to_le_bytes());
        out.extend((rate * 2).to_le_bytes());
        out.extend(b"\x02\0\x10\0data");
        out.extend((rate * 2).to_le_bytes());
        for i in 0..rate {
            let v = (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 9000.0;
            out.extend((v as i16).to_le_bytes());
        }
        out
    }

    #[test]
    fn sound_becomes_mp3_and_a_bad_file_leaves_nothing_behind() {
        let _com = ComInit::new(COINIT_MULTITHREADED);
        // Some editions of Windows (N, Server Core, Wine) have no encoders.
        if MediaTranscoder::new().is_err() || MediaEncodingProfile::CreateMp3(AudioEncodingQuality::High).is_err() {
            eprintln!("no media encoders here");
            return;
        }
        let dir = std::env::temp_dir().join(format!("namibar-media-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (good, bad) = (dir.join("Họp.wav"), dir.join("bad.mp4"));
        std::fs::write(&good, tone()).unwrap();
        std::fs::write(&bad, b"not a video").unwrap();
        let go = AtomicBool::new(false);
        let made = make(&good, Kind::Sound, To::Mp3, &go, &|_| {}).unwrap();
        assert!(made.ends_with("Họp.mp3") && std::fs::metadata(&made).unwrap().len() > 1000);
        assert!(make(&bad, Kind::Video, To::LightVideo, &go, &|_| {}).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3, "no .part file stays");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
