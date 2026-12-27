//! Đọc số tiền thành chữ tiếng Việt, như trên hóa đơn và giấy đề nghị thanh
//! toán: 1.250.000 là "Một triệu hai trăm năm mươi nghìn đồng".

/// Trên mức này `f64` không còn giữ đúng từng đồng.
const MAX: f64 = 1e15;

const DIGITS: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];

/// Đọc ba chữ số. `full`: phía trước còn nhóm khác nên phải đọc đủ hàng trăm.
fn group(n: u64, full: bool, out: &mut Vec<&'static str>) {
    let (a, b, c) = ((n / 100) as usize, (n / 10 % 10) as usize, (n % 10) as usize);
    let hundreds = a > 0 || full;
    if hundreds {
        out.extend([DIGITS[a], "trăm"]);
    }
    match b {
        0 if c > 0 && hundreds => out.push("linh"),
        0 => {}
        1 => out.push("mười"),
        _ => out.extend([DIGITS[b], "mươi"]),
    }
    match (b, c) {
        (_, 0) => {}
        (2.., 1) => out.push("mốt"),
        (2.., 4) => out.push("tư"),
        (1.., 5) => out.push("lăm"),
        _ => out.push(DIGITS[c]),
    }
}

fn read(n: u64, full: bool, out: &mut Vec<&'static str>) {
    const BILLION: u64 = 1_000_000_000;
    let mut full = full;
    if n >= BILLION {
        read(n / BILLION, full, out);
        out.push("tỷ");
        full = true;
    }
    for (size, name) in [(1_000_000, "triệu"), (1_000, "nghìn"), (1, "")] {
        let part = n % BILLION / size % 1000;
        if part > 0 {
            group(part, full, out);
            if !name.is_empty() {
                out.push(name);
            }
            full = true;
        }
    }
}

/// Số tiền (làm tròn tới đồng) bằng chữ, viết hoa chữ đầu; `None` nếu quá lớn.
pub fn dong(amount: f64) -> Option<String> {
    let rounded = amount.round();
    if !rounded.is_finite() || rounded.abs() > MAX {
        return None;
    }
    let mut words = Vec::new();
    if rounded < 0.0 {
        words.push("âm");
    }
    match rounded.abs() as u64 {
        0 => words.push(DIGITS[0]),
        n => read(n, false, &mut words),
    }
    words.push("đồng");
    let text = words.join(" ");
    let mut chars = text.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_read_as_people_write_them() {
        for (n, is) in [
            (0.0, "Không đồng"),
            (5.0, "Năm đồng"),
            (10.0, "Mười đồng"),
            (15.0, "Mười lăm đồng"),
            (11.0, "Mười một đồng"),
            (14.0, "Mười bốn đồng"),
            (21.0, "Hai mươi mốt đồng"),
            (24.0, "Hai mươi tư đồng"),
            (55.0, "Năm mươi lăm đồng"),
            (105.0, "Một trăm linh năm đồng"),
            (110.0, "Một trăm mười đồng"),
            (1_000.0, "Một nghìn đồng"),
            (1_005.0, "Một nghìn không trăm linh năm đồng"),
            (1_250_000.0, "Một triệu hai trăm năm mươi nghìn đồng"),
            (1_000_005.0, "Một triệu không trăm linh năm đồng"),
            (2_015_000.0, "Hai triệu không trăm mười lăm nghìn đồng"),
            (
                1_234_567_891.0,
                "Một tỷ hai trăm ba mươi tư triệu năm trăm sáu mươi bảy nghìn tám trăm chín mươi mốt đồng",
            ),
            (3_000_000_000.0, "Ba tỷ đồng"),
            (1_500_000_000_000.0, "Một nghìn năm trăm tỷ đồng"),
            (1_000_000_000_001.0, "Một nghìn tỷ không trăm linh một đồng"),
        ] {
            assert_eq!(dong(n).as_deref(), Some(is), "{n}");
        }
    }

    #[test]
    fn it_rounds_to_the_dong_and_refuses_what_it_cannot_hold() {
        assert_eq!(dong(999.5).as_deref(), Some("Một nghìn đồng"));
        assert_eq!(dong(-0.2).as_deref(), Some("Không đồng"));
        assert_eq!(dong(-20_000.0).as_deref(), Some("Âm hai mươi nghìn đồng"));
        assert_eq!(dong(1e16), None);
        assert_eq!(dong(f64::NAN), None);
    }
}
