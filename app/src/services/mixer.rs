//! Snapshot taken on demand on the existing Core Audio MTA. No COM pointer leaves that thread.
use crate::events::{AppEvent, EventSink};
use windows::core::{Interface, Result, GUID, HRESULT, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Devices::Properties::DEVPKEY_Device_FriendlyName;
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eMultimedia, eRender, AudioSessionStateExpired, ERole, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Refresh,
    SetLevel(String, f32),
    Mute(String, bool),
    Output(String),
    Mic(String, bool),
}

#[derive(Debug, Default, Clone)]
pub struct Snapshot {
    pub apps: Vec<Channel>,
    pub outputs: Vec<Output>,
    pub mic: Option<(String, bool)>,
    pub failed: bool,
}
#[derive(Debug, Clone)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub level: f32,
    pub muted: bool,
}
#[derive(Debug, Clone)]
pub struct Output {
    pub id: String,
    pub name: String,
    pub current: bool,
}

fn take_id(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    // Both Core Audio APIs return a uniquely owned, null-terminated COM allocation.
    unsafe {
        let value = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        value
    }
}

fn output_name(device: &IMMDevice) -> Option<String> {
    let k = DEVPKEY_Device_FriendlyName;
    let key = PROPERTYKEY {
        fmtid: k.fmtid,
        pid: k.pid,
    };
    let name = unsafe { device.OpenPropertyStore(STGM_READ).ok()?.GetValue(&key).ok()?.to_string() };
    (!name.trim().is_empty()).then_some(name)
}

// Windows has no documented setter for the default playback endpoint. Keep this
// optional COM interface isolated. On failure the panel offers Sound settings.
// IPolicyConfig derives from IUnknown; default endpoint is method 10 after IUnknown.
windows_core::imp::define_interface!(IPolicyConfig, PolicyVtable, 0xf8679f50_850a_41cf_9c72_430f290290c8);
#[repr(C)]
pub struct PolicyVtable {
    base: windows_core::IUnknown_Vtbl,
    reserved: [usize; 10],
    set_default: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT,
}
fn policy() -> Result<IPolicyConfig> {
    let clsid = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    unsafe { CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER) }
}
fn set_output(id: &str) -> Result<()> {
    let p = policy()?;
    let wide = HSTRING::from(id);
    // Keep the dedicated communications device chosen for meetings.
    for role in [eConsole, eMultimedia] {
        unsafe {
            (p.vtable().set_default)(p.as_raw(), PCWSTR(wide.as_ptr()), role).ok()?;
        }
    }
    Ok(())
}

fn devices(en: &IMMDeviceEnumerator) -> Result<Vec<Output>> {
    let mut rows = Vec::new();
    unsafe {
        let current = en
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .and_then(|d| d.GetId())
            .map(take_id)
            .unwrap_or_default();
        let all = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..all.GetCount()?.min(128) {
            let Ok(d) = all.Item(i) else { continue };
            let Ok(ptr) = d.GetId() else { continue };
            let id = take_id(ptr);
            if id.is_empty() {
                continue;
            }
            if let Some(name) = output_name(&d) {
                rows.push(Output {
                    current: id == current,
                    id,
                    name,
                });
            }
        }
    }
    Ok(rows)
}

fn sessions(en: &IMMDeviceEnumerator) -> Result<Vec<(Channel, ISimpleAudioVolume)>> {
    let mut rows = Vec::new();
    unsafe {
        let device = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let all = manager.GetSessionEnumerator()?;
        for i in 0..all.GetCount()?.min(256) {
            let Ok(ctl) = all.GetSession(i) else { continue };
            if ctl.GetState().is_ok_and(|s| s == AudioSessionStateExpired) {
                continue;
            }
            let Ok(detail) = ctl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(volume) = ctl.cast::<ISimpleAudioVolume>() else { continue };
            let Ok(ptr) = detail.GetSessionInstanceIdentifier() else { continue };
            let id = take_id(ptr);
            if id.is_empty() {
                continue;
            }
            let (Ok(level), Ok(muted)) = (volume.GetMasterVolume(), volume.GetMute()) else {
                continue;
            };
            let pid = detail.GetProcessId().unwrap_or(0);
            let name = if detail.IsSystemSoundsSession() == S_OK {
                String::new()
            } else {
                crate::shell::process_identity(pid)
                    .map(|v| v.0)
                    .unwrap_or_else(|| format!("PID {pid}"))
            };
            rows.push((
                Channel {
                    id,
                    name,
                    level: level.clamp(0.0, 1.0),
                    muted: muted.as_bool(),
                },
                volume,
            ));
        }
    }
    rows.sort_by(|a, b| a.0.name.cmp(&b.0.name).then_with(|| a.0.id.cmp(&b.0.id)));
    Ok(rows)
}

pub(super) fn mic(en: &IMMDeviceEnumerator) -> Result<(String, IAudioEndpointVolume)> {
    unsafe {
        let d = en.GetDefaultAudioEndpoint(eCapture, eCommunications)?;
        Ok((take_id(d.GetId()?), d.Activate(CLSCTX_ALL, None)?))
    }
}

fn apply(en: &IMMDeviceEnumerator, action: &Action) -> bool {
    match action {
        Action::Refresh => true,
        Action::Output(id) => devices(en).is_ok_and(|rows| rows.iter().any(|row| &row.id == id) && set_output(id).is_ok()),
        Action::Mic(id, muted) => {
            mic(en).is_ok_and(|(key, v)| !key.is_empty() && key == *id && unsafe { v.SetMute(*muted, std::ptr::null()).is_ok() })
        }
        Action::SetLevel(id, _) | Action::Mute(id, _) => {
            let Some((_, volume)) = sessions(en).ok().and_then(|rows| rows.into_iter().find(|(c, _)| c.id == *id)) else {
                return false;
            };
            unsafe {
                match action {
                    Action::Mute(_, on) => volume.SetMute(*on, std::ptr::null()).is_ok(),
                    Action::SetLevel(_, v) if v.is_finite() => {
                        volume.SetMasterVolume(v.clamp(0.0, 1.0), std::ptr::null()).is_ok()
                            && (*v <= 0.0 || volume.SetMute(false, std::ptr::null()).is_ok())
                    }
                    _ => false,
                }
            }
        }
    }
}

fn inspect(en: &IMMDeviceEnumerator, action: &Action) -> Snapshot {
    let ok = apply(en, action);
    let outputs = devices(en).unwrap_or_default();
    let selected = match action {
        Action::Output(id) => outputs.iter().any(|r| r.id == *id && r.current),
        _ => true,
    };
    Snapshot {
        failed: !ok || !selected,
        outputs,
        apps: sessions(en).unwrap_or_default().into_iter().map(|(c, _)| c).collect(),
        mic: mic(en)
            .ok()
            .and_then(|(id, v)| unsafe { v.GetMute().ok().map(|m| (id, m.as_bool())) }),
    }
}
pub(super) fn run(en: &IMMDeviceEnumerator, action: Action, sink: &EventSink) {
    sink.send(AppEvent::Mixer(inspect(en, &action)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "read-only Core Audio smoke test on the current desktop"]
    fn inspect_audio_without_changing_endpoints() {
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
            {
                let en: IMMDeviceEnumerator =
                    CoCreateInstance(&windows::Win32::Media::Audio::MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
                let view = inspect(&en, &Action::Refresh);
                println!(
                    "{} outputs, {} sessions, mic available = {}, policy available = {}",
                    view.outputs.len(),
                    view.apps.len(),
                    view.mic.is_some(),
                    policy().is_ok()
                );
                assert!(view.outputs.iter().any(|r| r.current));
                assert!(view.apps.iter().all(|r| (0.0..=1.0).contains(&r.level)));
                assert!(!apply(&en, &Action::Output("invalid".into())));
                assert!(!apply(&en, &Action::Mute("invalid".into(), true)));
            }
            CoUninitialize();
        }
    }
}
