//! Đơn vị đo và tiền tệ cho sổ tính.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Length,
    Mass,
    Area,
    Volume,
    Time,
    Heat,
    Data,
    /// Đổi theo tỷ giá, không theo `factor`; `label` là mã tiền.
    Money,
}

/// Giá trị theo đơn vị gốc của `dim` là `n * factor + offset`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub dim: Dim,
    pub label: &'static str,
    label_en: &'static str,
    pub factor: f64,
    pub offset: f64,
    names: &'static [&'static str],
}

impl Unit {
    /// Số chữ số thập phân đáng hiển thị.
    pub fn places(&self) -> usize {
        match (self.dim, self.label) {
            (Dim::Money, "VND" | "JPY" | "KRW") => 0,
            (Dim::Money, _) => 2,
            _ => 4,
        }
    }

    pub fn shown(&self) -> &'static str {
        crate::i18n::tr(self.label_en, self.label)
    }
}

const fn u(dim: Dim, label: &'static str, factor: f64, names: &'static [&'static str]) -> Unit {
    named(dim, label, label, factor, names)
}

const fn named(dim: Dim, label_en: &'static str, label: &'static str, factor: f64, names: &'static [&'static str]) -> Unit {
    Unit {
        dim,
        label,
        label_en,
        factor,
        offset: 0.0,
        names,
    }
}

const fn heat(label: &'static str, factor: f64, offset: f64, names: &'static [&'static str]) -> Unit {
    Unit {
        offset,
        ..u(Dim::Heat, label, factor, names)
    }
}

const fn money(code: &'static str, names: &'static [&'static str]) -> Unit {
    u(Dim::Money, code, 1.0, names)
}

/// Tên viết thường. Ngày đứng đầu nhóm thời gian: xem [`day`].
const UNITS: &[Unit] = &[
    named(Dim::Time, "days", "ngày", 86_400.0, &["ngày", "day", "days"]),
    named(Dim::Time, "s", "giây", 1.0, &["s", "sec", "giây", "second", "seconds"]),
    named(Dim::Time, "min", "phút", 60.0, &["min", "mins", "phút", "minute", "minutes"]),
    named(Dim::Time, "h", "giờ", 3600.0, &["h", "hr", "giờ", "tiếng", "hour", "hours"]),
    named(Dim::Time, "weeks", "tuần", 604_800.0, &["tuần", "week", "weeks"]),
    u(Dim::Length, "mm", 0.001, &["mm", "milimét"]),
    u(Dim::Length, "cm", 0.01, &["cm", "xentimét"]),
    u(Dim::Length, "dm", 0.1, &["dm"]),
    u(Dim::Length, "m", 1.0, &["m", "mét", "meter", "meters"]),
    u(Dim::Length, "km", 1000.0, &["km", "kilômét", "cây số"]),
    u(Dim::Length, "inch", 0.0254, &["inch", "inches"]),
    u(Dim::Length, "ft", 0.3048, &["ft", "foot", "feet"]),
    u(Dim::Length, "yd", 0.9144, &["yd", "yard", "yards"]),
    u(Dim::Length, "mi", 1609.344, &["mi", "mile", "miles", "dặm"]),
    u(Dim::Mass, "mg", 1e-6, &["mg"]),
    u(Dim::Mass, "g", 0.001, &["g", "gam", "gram", "grams"]),
    named(Dim::Mass, "lạng", "lạng", 0.1, &["lạng"]),
    u(Dim::Mass, "kg", 1.0, &["kg", "ký", "cân"]),
    named(Dim::Mass, "yến", "yến", 10.0, &["yến"]),
    named(Dim::Mass, "tạ", "tạ", 100.0, &["tạ"]),
    named(Dim::Mass, "t", "tấn", 1000.0, &["tấn", "ton", "tons", "tonne", "tonnes"]),
    u(Dim::Mass, "oz", 0.028_349_523_125, &["oz", "ounce", "ounces"]),
    u(Dim::Mass, "lb", 0.453_592_37, &["lb", "lbs", "pound", "pounds"]),
    u(Dim::Area, "cm²", 1e-4, &["cm2", "cm²"]),
    u(Dim::Area, "m²", 1.0, &["m2", "m²", "mét vuông"]),
    u(Dim::Area, "ha", 10_000.0, &["ha", "hecta", "héc ta"]),
    u(Dim::Area, "km²", 1e6, &["km2", "km²"]),
    u(Dim::Area, "ft²", 0.092_903_04, &["ft2", "ft²", "sqft"]),
    u(Dim::Volume, "ml", 0.001, &["ml"]),
    named(Dim::Volume, "L", "lít", 1.0, &["l", "lít", "liter", "liters", "litre", "litres"]),
    u(Dim::Volume, "m³", 1000.0, &["m3", "m³", "khối", "mét khối"]),
    u(Dim::Volume, "gal", 3.785_411_784, &["gal", "gallon", "gallons"]),
    heat("°C", 1.0, 0.0, &["°c", "độ c", "c"]),
    heat("°F", 5.0 / 9.0, -160.0 / 9.0, &["°f", "độ f", "f"]),
    u(Dim::Data, "KB", 1.0, &["kb"]),
    u(Dim::Data, "MB", 1024.0, &["mb"]),
    u(Dim::Data, "GB", 1_048_576.0, &["gb"]),
    u(Dim::Data, "TB", 1_073_741_824.0, &["tb"]),
    money("VND", &["vnd", "vnđ", "đ", "₫", "đồng"]),
    money("USD", &["usd", "$", "đô", "đô la", "dollar", "dollars"]),
    money("EUR", &["eur", "€", "euro", "euros"]),
    money("GBP", &["gbp", "£", "bảng anh"]),
    money("JPY", &["jpy", "¥", "yên"]),
    money("CNY", &["cny", "rmb", "tệ", "nhân dân tệ"]),
    money("KRW", &["krw", "won"]),
    money("THB", &["thb", "baht", "bạt"]),
    money("SGD", &["sgd", "đô sing"]),
    money("TWD", &["twd", "đài tệ"]),
    money("AUD", &["aud", "đô úc"]),
    money("CAD", &["cad"]),
];

/// Mọi cách viết và đơn vị của nó.
pub fn names() -> impl Iterator<Item = (&'static str, &'static Unit)> {
    UNITS.iter().flat_map(|u| u.names.iter().map(move |n| (*n, u)))
}

pub fn find(name: &str) -> Option<&'static Unit> {
    names().find(|(n, _)| *n == name).map(|n| n.1)
}

pub fn day() -> &'static Unit {
    &UNITS[0]
}

/// Các mã tiền sổ tính biết, để chỉ giữ lại tỷ giá cần dùng.
pub fn currencies() -> impl Iterator<Item = &'static str> {
    UNITS.iter().filter(|u| u.dim == Dim::Money).map(|u| u.label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_to_write_a_unit_is_its_own() {
        let mut all: Vec<&str> = names().map(|n| n.0).collect();
        assert!(all.iter().all(|n| *n == n.to_lowercase()));
        all.sort();
        let count = all.len();
        all.dedup();
        assert_eq!(all.len(), count);
        assert_eq!(day().label_en, "days");
        assert!(currencies().any(|c| c == "VND"));
    }
}
