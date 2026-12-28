//! Giữ kín một đoạn chữ bằng DPAPI của Windows: chỉ tài khoản Windows đã khóa nó,
//! trên chính máy đó, mới mở lại được. Dùng cho những thứ không nên nằm trần trong
//! `settings.json`, như liên kết riêng của lịch.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    }
}

/// Chép dữ liệu Windows trả về rồi giải phóng bản của nó.
fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if out.pbData.is_null() {
        return Vec::new();
    }
    unsafe {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out.pbData.cast()));
        v
    }
}

/// Khóa `text`, trả về dạng hex để ghi vào tệp cài đặt.
pub fn seal(text: &str) -> Option<String> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &blob(text.as_bytes()),
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    .ok()?;
    Some(take(out).iter().map(|b| format!("{b:02x}")).collect())
}

/// Mở đoạn đã khóa; `None` nếu nó hỏng hoặc của máy hay tài khoản khác.
pub fn open(sealed: &str) -> Option<String> {
    let bytes = (0..sealed.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(sealed.get(i..i + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptUnprotectData(&blob(&bytes), None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok()?;
    String::from_utf8(take(out)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sealed_opens_again_and_does_not_show() {
        let link = "https://calendar.google.com/calendar/ical/a/private-b/basic.ics";
        let sealed = seal(link).unwrap();
        assert!(sealed.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!sealed.contains(&link.bytes().map(|b| format!("{b:02x}")).collect::<String>()));
        assert_eq!(open(&sealed).as_deref(), Some(link));
        for bad in ["", "abc", "zz", "00ff"] {
            assert_eq!(open(bad), None, "{bad}");
        }
    }
}
