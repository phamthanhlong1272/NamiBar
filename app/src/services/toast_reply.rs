//! Sends an answer typed in NamiBar to the app that raised a toast, the way Windows itself does:
//! through the COM class the app registered for its toasts (INotificationActivationCallback).
//!
//! An answer is sent at most once. When it is unclear whether the app got it, that is reported and
//! left to the user. Nothing about the message or the answer is logged.

use crate::events::{AppEvent, EventSink};
use crate::platform::shell;
use crate::services::imaging::ComInit;
use notchneik_core::shell_app::APPS_FOLDER;
use notchneik_core::toast_reply::manifest_activator;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use windows::core::{Result, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::{
    CLSIDFromString, CoAllowSetForegroundWindow, CoCreateInstance, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::UI::Notifications::{INotificationActivationCallback, NOTIFICATION_USER_INPUT_DATA};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};

/// An app that is not running has to start before it can answer.
const TIMEOUT: Duration = Duration::from_secs(12);
/// Calls that may hang on apps at the same time.
const MAX_CALLS: usize = 4;
/// PKEY_AppUserModel_ToastActivatorCLSID.
const ACTIVATOR: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 26,
};

static CALLS: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The app took it.
    Taken,
    /// The app has no way in; nothing was sent.
    NoWay,
    /// It was handed over, but the app reported an error or did not come back.
    Unsure,
}

/// Balloons of tray icons get a made-up id that opens nothing.
pub fn can_open(aumid: &str) -> bool {
    !aumid.is_empty() && !aumid.to_ascii_lowercase().starts_with("notifyicongeneratedaumid_")
}

/// Hands `text` to the app and reports with [`AppEvent::Replied`].
pub fn answer(id: u64, aumid: String, input: String, args: String, text: String, sink: EventSink) {
    let back = sink.clone();
    let run = move || back.send(AppEvent::Replied(id, call(aumid, args, Some((input, text)))));
    if std::thread::Builder::new().name("namibar-reply".into()).spawn(run).is_err() {
        sink.send(AppEvent::Replied(id, Outcome::NoWay));
    }
}

/// Opens the app where the toast points, or just opens it.
pub fn open(aumid: String, launch: Option<String>) {
    let app = format!("{APPS_FOLDER}{aumid}");
    let Some(args) = launch else { return shell::open(&app) };
    let run = move || {
        if call(aumid, args, None) == Outcome::NoWay {
            shell::open(&app);
        }
    };
    if let Err(e) = std::thread::Builder::new().name("namibar-open-toast".into()).spawn(run) {
        crate::pwarn!("toast: thread failed ({e})");
    }
}

/// Runs the call on a thread of its own, since the app at the other end may never return.
fn call(aumid: String, args: String, input: Option<(String, String)>) -> Outcome {
    if CALLS.fetch_add(1, Ordering::AcqRel) >= MAX_CALLS {
        CALLS.fetch_sub(1, Ordering::AcqRel);
        return Outcome::NoWay;
    }
    let (tx, rx) = mpsc::channel();
    let run = move || {
        let outcome = {
            let _com = ComInit::new(COINIT_MULTITHREADED);
            activate(&aumid, &args, input.as_ref())
        };
        CALLS.fetch_sub(1, Ordering::AcqRel);
        let _ = tx.send(outcome);
    };
    if std::thread::Builder::new().name("namibar-toast".into()).spawn(run).is_err() {
        CALLS.fetch_sub(1, Ordering::AcqRel);
        return Outcome::NoWay;
    }
    let outcome = rx.recv_timeout(TIMEOUT).unwrap_or(Outcome::Unsure);
    crate::pinfo!("toast: {outcome:?}");
    outcome
}

fn activate(aumid: &str, args: &str, input: Option<&(String, String)>) -> Outcome {
    let Some(class) = activator(aumid) else { return Outcome::NoWay };
    unsafe {
        let app: INotificationActivationCallback = match CoCreateInstance(&class, None, CLSCTX_LOCAL_SERVER) {
            Ok(app) => app,
            Err(e) => {
                crate::pwarn!("toast: the app's class did not start ({:?})", e.code());
                return Outcome::NoWay;
            }
        };
        let _ = CoAllowSetForegroundWindow(&app, None);
        let words = input.map(|(k, v)| (HSTRING::from(k), HSTRING::from(v)));
        let data: Vec<_> = words
            .iter()
            .map(|(k, v)| NOTIFICATION_USER_INPUT_DATA {
                Key: PCWSTR(k.as_ptr()),
                Value: PCWSTR(v.as_ptr()),
            })
            .collect();
        match app.Activate(&HSTRING::from(aumid), &HSTRING::from(args), &data) {
            Ok(()) => Outcome::Taken,
            Err(_) => Outcome::Unsure,
        }
    }
}

/// The class that takes the toast clicks of `aumid`: from the registry, the Start menu shortcut or
/// the package manifest, the three places an app can name it.
fn activator(aumid: &str) -> Option<GUID> {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .find_map(|root| class_id(&registered(root, aumid)?))
        .or_else(|| from_shortcut(aumid).ok().filter(|c| *c != GUID::zeroed()))
        .or_else(|| {
            let (family, app) = aumid.split_once('!')?;
            let manifest = std::fs::read_to_string(shell::package_folder(family)?.join("AppxManifest.xml")).ok()?;
            class_id(&manifest_activator(&manifest, app)?)
        })
}

fn class_id(text: &str) -> Option<GUID> {
    let bare = text.trim().trim_start_matches('{').trim_end_matches('}');
    unsafe { CLSIDFromString(&HSTRING::from(format!("{{{bare}}}"))) }.ok()
}

fn registered(root: HKEY, aumid: &str) -> Option<String> {
    let key = HSTRING::from(format!(r"Software\Classes\AppUserModelId\{aumid}"));
    let name = HSTRING::from("CustomActivator");
    let mut buf = [0u16; 64];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let read = unsafe {
        RegGetValueW(
            root,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    (read == ERROR_SUCCESS).then(|| {
        let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    })
}

fn from_shortcut(aumid: &str) -> Result<GUID> {
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(format!("{APPS_FOLDER}{aumid}")), None)?;
        item.GetCLSID(&ACTIVATOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_ids_are_read_with_and_without_braces() {
        let id = GUID::from_u128(0x1a2b3c4d_0000_1111_2222_333344445555);
        assert_eq!(class_id("{1A2B3C4D-0000-1111-2222-333344445555}"), Some(id));
        assert_eq!(class_id("1a2b3c4d-0000-1111-2222-333344445555"), Some(id));
        assert_eq!(class_id("not a class"), None);
    }

    #[test]
    fn an_unknown_app_gets_nothing() {
        assert_eq!(call("NamiBar.Test.Missing".into(), "a".into(), None), Outcome::NoWay);
        assert!(!can_open("NotifyIconGeneratedAumid_123"));
        assert!(can_open("MSTeams_8wekyb3d8bbwe!MSTeams"));
    }
}
