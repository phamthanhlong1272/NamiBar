//! Chọn thư mục cho trang Tìm kiếm: thư mục nào đọc cả nội dung tệp, thư mục
//! nào chỉ tìm theo tên.
//!
//! Bộ máy tìm kiếm không nhận hai thư mục lồng nhau. Vì vậy khi một ổ đĩa chứa
//! thư mục cần đọc nội dung (ổ C: chứa Documents), ổ đó được thay bằng các thư
//! mục con của nó, lặp lại cho tới khi không còn lồng nhau.

/// Một thư mục được đưa vào danh sách tìm kiếm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub path: String,
    /// Đọc cả chữ bên trong tệp; nếu không thì chỉ tìm theo tên.
    pub contents: bool,
}

/// Thư mục hệ thống nằm ngay dưới gốc ổ đĩa: không có tệp của người dùng.
const SYSTEM_DIRS: [&str; 8] = [
    "windows",
    "windows.old",
    "program files",
    "program files (x86)",
    "programdata",
    "perflogs",
    "recovery",
    "msocache",
];

/// Thư mục con `name` có bị bỏ qua khi thay một ổ đĩa bằng các thư mục con không.
pub fn skipped(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with(['.', '$']) || n == "system volume information" || SYSTEM_DIRS.contains(&n.as_str())
}

fn key(path: &str) -> String {
    path.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

/// `path` là `ancestor` hoặc nằm trong đó (không phân biệt hoa thường như Windows).
fn within(path: &str, ancestor: &str) -> bool {
    let (p, a) = (key(path), key(ancestor));
    p.strip_prefix(&a).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
}

/// Danh sách thư mục không lồng nhau: `contents` đọc cả nội dung, `names` chỉ
/// tìm theo tên. `children` trả về các thư mục con (đường dẫn đầy đủ).
pub fn plan(contents: &[String], names: &[String], children: &dyn Fn(&str) -> Vec<String>) -> Vec<Root> {
    let mut out: Vec<Root> = Vec::new();
    for path in contents {
        let nested = contents.iter().any(|o| key(o) != key(path) && within(path, o));
        if !nested && !out.iter().any(|r| key(&r.path) == key(path)) {
            out.push(Root {
                path: path.clone(),
                contents: true,
            });
        }
    }
    let mut todo: Vec<String> = names.iter().rev().cloned().collect();
    while let Some(path) = todo.pop() {
        if out.iter().any(|r| within(&path, &r.path)) {
            continue;
        }
        if out.iter().any(|r| within(&r.path, &path)) {
            // Con luôn dài hơn cha, nên vòng lặp chắc chắn kết thúc.
            todo.extend(children(&path).into_iter().filter(|c| key(c) != key(&path) && within(c, &path)));
        } else {
            out.push(Root { path, contents: false });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn tree(path: &str) -> Vec<String> {
        match path {
            r"C:\" => s(&[r"C:\Users", r"C:\Work"]),
            r"C:\Users" => s(&[r"C:\Users\Nami", r"C:\Users\Public"]),
            r"C:\Users\Nami" => s(&[r"C:\Users\Nami\Documents", r"C:\Users\Nami\Videos"]),
            _ => Vec::new(),
        }
    }

    #[test]
    fn a_drive_around_the_documents_is_replaced_by_its_folders() {
        let got = plan(&s(&[r"C:\Users\nami\documents"]), &s(&[r"C:\", r"D:\"]), &tree);
        let contents: Vec<&str> = got.iter().filter(|r| r.contents).map(|r| r.path.as_str()).collect();
        let mut names: Vec<&str> = got.iter().filter(|r| !r.contents).map(|r| r.path.as_str()).collect();
        names.sort();
        assert_eq!(contents, [r"C:\Users\nami\documents"]);
        assert_eq!(names, [r"C:\Users\Nami\Videos", r"C:\Users\Public", r"C:\Work", r"D:\"]);
    }

    #[test]
    fn no_root_lies_inside_another() {
        let got = plan(
            &s(&[r"C:\Users\Nami\Documents", r"C:\Users\Nami\Documents\Desktop"]),
            &s(&[r"C:\Users\Nami", r"C:\"]),
            &tree,
        );
        for a in &got {
            for b in &got {
                assert!(a == b || !within(&a.path, &b.path), "{a:?} trong {b:?}");
            }
        }
    }

    #[test]
    fn a_similar_name_is_not_a_parent() {
        assert!(!within(r"C:\Data2", r"C:\Data"));
        assert!(within(r"d:\x", r"D:\"));
    }

    #[test]
    fn system_folders_are_skipped() {
        for n in ["Windows", "Program Files (x86)", "$Recycle.Bin", ".cargo"] {
            assert!(skipped(n), "{n}");
        }
        assert!(!skipped("Công việc"));
    }
}
