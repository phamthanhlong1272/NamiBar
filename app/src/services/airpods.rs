//! Nghe sóng Bluetooth LE của AirPods để báo mức pin khi mở hộp.
//! Windows lọc sẵn: chỉ gói tin của Apple đúng loại mới tới được đây.

use crate::events::{AppEvent, EventSink};
use notchneik_core::devices::airpods::{model_name, paired_model, CaseWatch, COMPANY, MESSAGE};
use std::sync::Mutex;
use windows::core::{Result, HSTRING, PWSTR};
use windows::Devices::Bluetooth::Advertisement::{
    BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher, BluetoothLEManufacturerData, BluetoothLEScanningMode,
};
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, DataWriter};
use windows::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ};

/// Đang nghe; giải phóng thì dừng.
pub struct AirPodsService(BluetoothLEAdvertisementWatcher);

/// Tên các khóa con trong `HKEY_LOCAL_MACHINE`; rỗng nếu không đọc được.
pub(super) fn subkeys(path: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut root = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(path), 0, KEY_READ, &mut root).is_err() {
            return found;
        }
        for i in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            if RegEnumKeyExW(root, i, PWSTR(name.as_mut_ptr()), &mut len, None, PWSTR::null(), None, None).is_err() {
                break;
            }
            found.push(String::from_utf16_lossy(&name[..len as usize]));
        }
        let _ = RegCloseKey(root);
    }
    found
}

/// Các dòng AirPods đã ghép với máy này. Tên khóa có sẵn mã nhà sản xuất và mã
/// dòng máy; không đọc địa chỉ hay tên riêng của thiết bị.
fn paired() -> Vec<u16> {
    let mut models: Vec<u16> = subkeys("SYSTEM\\CurrentControlSet\\Enum\\BTHENUM")
        .iter()
        .filter_map(|key| paired_model(key))
        .collect();
    models.sort_unstable();
    models.dedup();
    models
}

fn payloads(args: &BluetoothLEAdvertisementReceivedEventArgs) -> Result<Vec<Vec<u8>>> {
    let mut all = Vec::new();
    for data in args.Advertisement()?.GetManufacturerDataByCompanyId(COMPANY)? {
        let buffer = data.Data()?;
        let mut bytes = vec![0u8; buffer.Length()? as usize];
        DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
        all.push(bytes);
    }
    Ok(all)
}

impl AirPodsService {
    pub fn start(sink: EventSink) -> Result<Self> {
        let models = paired();
        crate::pinfo!("airpods: {} paired model(s)", models.len());
        let watcher = BluetoothLEAdvertisementWatcher::new()?;
        // Chỉ nghe, không hỏi lại thiết bị: tốn ít pin và sóng nhất.
        watcher.SetScanningMode(BluetoothLEScanningMode::Passive)?;
        let writer = DataWriter::new()?;
        writer.WriteByte(MESSAGE)?;
        let wanted = BluetoothLEManufacturerData::Create(COMPANY, &writer.DetachBuffer()?)?;
        watcher
            .AdvertisementFilter()?
            .Advertisement()?
            .ManufacturerData()?
            .Append(&wanted)?;
        let watch = Mutex::new(CaseWatch::new(models));
        watcher.Received(&TypedEventHandler::<
            BluetoothLEAdvertisementWatcher,
            BluetoothLEAdvertisementReceivedEventArgs,
        >::new(move |_, args| {
            let Some(args) = args.as_ref() else { return Ok(()) };
            let (from, rssi) = (args.BluetoothAddress()?, args.RawSignalStrengthInDBm()?);
            for bytes in payloads(args)? {
                let mut watch = watch.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(b) = watch.heard(from, rssi, &bytes, crate::clock::mono()) {
                    let name = model_name(b.model).unwrap_or("AirPods").to_string();
                    sink.send(AppEvent::AirPods { name, levels: b.summary() });
                }
            }
            Ok(())
        }))?;
        watcher.Start()?;
        Ok(Self(watcher))
    }
}

impl Drop for AirPodsService {
    fn drop(&mut self) {
        let _ = self.0.Stop();
    }
}
