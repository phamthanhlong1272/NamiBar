//! Cảnh báo pin yếu (spec 6.4): báo một lần mỗi đợt tụt pin, nạp lại trạng thái
//! khi sạc vượt ngưỡng cộng thêm `REARM_MARGIN`.

use super::{Device, DeviceId, DeviceKind};
use std::collections::BTreeMap;

/// Số điểm phần trăm cần vượt trên ngưỡng để kích hoạt lại cảnh báo.
pub const REARM_MARGIN: u8 = 5;

/// Tai nghe được báo hai lần, vì hết pin giữa cuộc gọi phiền hơn chuột hết pin.
pub const HEADSET_LEVELS: [u8; 2] = [20, 10];

#[derive(Default)]
pub struct LowBatteryWatch {
    /// Mức thấp nhất đã báo của từng thiết bị.
    warned: BTreeMap<DeviceId, u8>,
}

impl LowBatteryWatch {
    /// `true` = phát cảnh báo ngay. `threshold`: ngưỡng của các thiết bị không
    /// phải tai nghe. `quiet`: khoảng lặng sau khi ngủ/tạm ngưng.
    pub fn observe(&mut self, d: &Device, threshold: u8, quiet: bool) -> bool {
        let Some(b) = d.battery else {
            return false;
        };
        let one = [threshold];
        let levels: &[u8] = if d.kind == DeviceKind::Headset { &HEADSET_LEVELS } else { &one };
        // Đã sạc qua một mức thì mức đó được báo lại ở lần tụt sau.
        if let Some(&told) = self.warned.get(&d.id) {
            if b.percent >= told.saturating_add(REARM_MARGIN) {
                match levels.iter().find(|l| **l > told && b.percent < l.saturating_add(REARM_MARGIN)) {
                    Some(above) => self.warned.insert(d.id.clone(), *above),
                    None => self.warned.remove(&d.id),
                };
            }
        }
        let Some(&level) = levels.iter().rev().find(|l| b.percent <= **l) else {
            return false;
        };
        if b.charging == Some(true) || d.asleep || quiet || self.warned.get(&d.id).is_some_and(|told| *told <= level) {
            return false;
        }
        self.warned.insert(d.id.clone(), level);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::{Battery, Source};

    fn dev(pct: u8, charging: Option<bool>, asleep: bool) -> Device {
        Device {
            id: DeviceId("ctr:g".into()),
            name: "Ratón".into(),
            kind: DeviceKind::Mouse,
            battery: Some(Battery { percent: pct, charging }),
            asleep,
            seen_s: 0.0,
            source: Source::Vendor,
        }
    }

    #[test]
    fn first_low_reading_alerts() {
        let mut w = LowBatteryWatch::default();
        assert!(w.observe(&dev(10, None, false), 15, false));
    }

    #[test]
    fn oscillation_alerts_once() {
        let mut w = LowBatteryWatch::default();
        let seq = [(15, true), (16, false), (15, false), (20, false), (15, true)];
        for (pct, want) in seq {
            assert_eq!(w.observe(&dev(pct, None, false), 15, false), want, "{pct}");
        }
    }

    #[test]
    fn a_headset_is_told_at_twenty_and_at_ten() {
        let mut w = LowBatteryWatch::default();
        let mut d = dev(100, None, false);
        d.kind = DeviceKind::Headset;
        let seq = [
            (30, false),
            (20, true),
            (15, false),
            (10, true),
            (5, false),
            // Sạc một chút: chỉ mức 10% được báo lại.
            (18, false),
            (9, true),
            // Sạc đầy: báo lại từ đầu, và tụt thẳng xuống dưới 10% chỉ báo một lần.
            (90, false),
            (8, true),
            (7, false),
        ];
        for (pct, want) in seq {
            d.battery = Some(Battery {
                percent: pct,
                charging: None,
            });
            assert_eq!(w.observe(&d, 15, false), want, "{pct}");
        }
    }

    #[test]
    fn charging_never_alerts() {
        let mut w = LowBatteryWatch::default();
        assert!(!w.observe(&dev(10, Some(true), false), 15, false));
        assert!(w.observe(&dev(10, Some(false), false), 15, false));
    }

    #[test]
    fn asleep_reading_never_alerts() {
        let mut w = LowBatteryWatch::default();
        assert!(!w.observe(&dev(10, None, true), 15, false));
        assert!(w.observe(&dev(10, None, false), 15, false));
    }

    #[test]
    fn quiet_defers() {
        let mut w = LowBatteryWatch::default();
        assert!(!w.observe(&dev(10, None, false), 15, true));
        assert!(w.observe(&dev(10, None, false), 15, false));
    }

    #[test]
    fn unknown_battery_never_alerts() {
        let mut w = LowBatteryWatch::default();
        let mut d = dev(10, None, false);
        d.battery = None;
        assert!(!w.observe(&d, 15, false));
    }
}
