//! Tỷ giá cho sổ tính, lấy từ ExchangeRate-API. Chỉ tải khi người dùng bấm
//! "Lấy tỷ giá"; yêu cầu gửi đi không kèm dữ liệu nào của người dùng.

use crate::events::{AppEvent, EventSink};
use crate::platform::paths;
use crate::services::http::{Client, MtaGuard};
use notchneik_core::calc::{parse_rates, Rates};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const URL: &str = "https://open.er-api.com/v6/latest/USD";
/// Nguồn yêu cầu hiện liên kết này ở nơi dùng tỷ giá.
pub const CREDIT_URL: &str = "https://www.exchangerate-api.com";
const USER_AGENT: &str = concat!("NamiBar/", env!("CARGO_PKG_VERSION"));
const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RatesInfo {
    pub rates: Rates,
    /// Nguồn có tỷ giá mới từ thời điểm này (giây Unix).
    pub next: i64,
}

fn cache() -> PathBuf {
    paths::cache_dir().join("rates.json")
}

fn info(json: &str) -> Option<RatesInfo> {
    parse_rates(json).map(|(rates, next)| RatesInfo { rates, next })
}

/// Tỷ giá đã tải lần trước, nếu còn.
pub fn cached() -> Option<RatesInfo> {
    info(&std::fs::read_to_string(cache()).ok()?)
}

fn fetch() -> Option<RatesInfo> {
    let _com = MtaGuard::new();
    let reply = Client::new(USER_AGENT).and_then(|c| c.get(URL, TIMEOUT));
    let reply = match reply {
        Ok(r) if r.status == 200 => r,
        Ok(r) => {
            crate::pwarn!("rates: HTTP {}", r.status);
            return None;
        }
        Err(e) => {
            crate::pwarn!("rates: {e}");
            return None;
        }
    };
    let found = info(&reply.body);
    if found.is_none() {
        crate::pwarn!("rates: the reply could not be read");
    } else if let Err(e) = std::fs::create_dir_all(paths::cache_dir()).and_then(|()| std::fs::write(cache(), &reply.body)) {
        crate::pwarn!("rates: not kept for later ({e})");
    }
    found
}

/// Tải tỷ giá mới trên luồng riêng, mỗi lần một yêu cầu.
pub fn refresh(sink: EventSink) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let reply = sink.clone();
    let spawned = std::thread::Builder::new().name("namibar-rates".into()).spawn(move || {
        let found = fetch();
        BUSY.store(false, Ordering::Release);
        reply.send(AppEvent::Rates(found));
    });
    if spawned.is_err() {
        BUSY.store(false, Ordering::Release);
        sink.send(AppEvent::Rates(None));
    }
}
