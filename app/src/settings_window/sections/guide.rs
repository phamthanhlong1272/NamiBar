//! Mục Bắt đầu: lời chào ở lần mở đầu tiên, vài lựa chọn nên quyết ngay và mẹo dùng.

use super::*;
use notchneik_core::capture::hotkey::format_combo_display;
use notchneik_core::tf;

/// Một mẹo: biểu tượng, việc làm được, cách làm.
type Tip<'a> = (Icon, &'a str, &'a str);

pub(super) fn guide(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, s: &mut Settings) {
    let r = p.free_card(ui, ctl, 74.0);
    let c = ctl.c();
    let line = Rect::new(r.x + 16.0, r.y + 13.0, r.w - 32.0, 22.0);
    ui.c.text(
        t!("Welcome to NamiBar", "Chào mừng đến với NamiBar"),
        line,
        &TextStyle::new(16.0).weight(Weight::Bold).color(c.text),
    );
    ui.c.text(
        t!(
            "Move the pointer to the bar to open it. Move away and it closes.",
            "Đưa chuột tới thanh để mở, đưa chuột ra ngoài thì thanh tự đóng."
        ),
        line.offset(0.0, 25.0),
        &TextStyle::new(12.5).color(c.text2),
    );

    p.header(ui, ctl, t!("Choose now, change any time", "Chọn trước, đổi lại lúc nào cũng được"));
    let rows = p.card(ui, ctl, &[RowKind::Plain, RowKind::TwoLine, RowKind::TwoLine]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "guide.autostart",
        Some((Icon::Bolt, palette::GREEN)),
        t!("Start with Windows", "Khởi động cùng Windows"),
        None,
        &mut s.autostart,
    );
    switch_row(
        ui,
        ctl,
        rows[1],
        "guide.clipboard",
        Some((Icon::Clipboard, palette::AURORA_SKY)),
        t!("Keep copied text after a restart", "Giữ lịch sử đã chép sau khi tắt máy"),
        Some(t!("Stored on this PC only", "Chỉ lưu trên máy này")),
        &mut s.keep_clipboard,
    );
    switch_row(
        ui,
        ctl,
        rows[2],
        "guide.fullscreen",
        Some((Icon::Monitor, palette::ORANGE)),
        t!("Hide in full screen", "Ẩn khi có ứng dụng toàn màn hình"),
        Some(t!("Games, videos and presentations", "Trò chơi, video và bản trình chiếu")),
        &mut s.hide_fullscreen,
    );

    let combo = &s.capture.hotkey_capture;
    let capture = if combo.is_empty() {
        t!("Camera button on Home", "Nút máy ảnh trên Trang chủ").to_string()
    } else {
        let keys = format_combo_display(combo);
        tf!(
            "Press {keys}, then drag over the part you need",
            "Nhấn {keys} rồi kéo chọn vùng cần chụp"
        )
    };
    let everyday: [Tip; 8] = [
        (
            Icon::Tray,
            t!("Hold files on the Shelf", "Gom tệp lên Kệ"),
            t!(
                "Drag files to the bar, then drag them out where you need them",
                "Kéo tệp thả vào thanh, cần ở đâu thì kéo ra đó"
            ),
        ),
        (
            Icon::File,
            t!("Convert or zip files", "Đổi định dạng hoặc nén tệp"),
            t!(
                "Shelf, Select, pick files, then Convert or ZIP. Video and sound too",
                "Vào Kệ, bấm Chọn, chọn tệp rồi bấm Đổi tệp hoặc ZIP. Cả video và âm thanh"
            ),
        ),
        (
            Icon::Type,
            t!("Rename many files at once", "Đổi tên nhiều tệp một lúc"),
            t!(
                "Shelf, Select, pick files or folders, then Rename. It can be undone",
                "Vào Kệ, bấm Chọn, chọn tệp hoặc thư mục rồi bấm Đổi tên. Hoàn tác được"
            ),
        ),
        (
            Icon::Folder,
            t!("Tidy up a folder", "Dọn thư mục Tải xuống"),
            t!(
                "Tools, More, Sort files. You see the result first and can undo it",
                "Vào Công cụ, Thêm, Sắp xếp tệp. Xem trước rồi mới xếp, hoàn tác được"
            ),
        ),
        (
            Icon::Timer,
            t!("Focus without distractions", "Tập trung, không bị làm phiền"),
            t!(
                "Tools, More, Block distractions: tick the apps to minimise",
                "Vào Công cụ, Thêm, Chặn xao nhãng rồi chọn ứng dụng cần thu nhỏ"
            ),
        ),
        (
            Icon::Clipboard,
            t!("Paste something copied earlier", "Dán lại thứ đã chép trước đó"),
            t!(
                "Open the Clipboard page and click it, then press Ctrl+V",
                "Mở trang Bộ nhớ tạm, bấm vào mục cần rồi nhấn Ctrl+V"
            ),
        ),
        (Icon::Camera, t!("Capture part of the screen", "Chụp một phần màn hình"), &capture),
        (
            Icon::Wifi,
            t!("Send files to a phone", "Gửi tệp sang điện thoại"),
            t!(
                "Shelf, LAN QR, scan the code on the same Wi-Fi. Phones can send back too",
                "Vào Kệ, bấm LAN QR rồi quét mã, hai máy cùng Wi-Fi. Gửi ngược lại cũng được"
            ),
        ),
    ];
    tips(ui, ctl, p, t!("Everyday use", "Dùng hằng ngày"), &everyday);
    let tools: [Tip; 7] = [
        (
            Icon::Hash,
            t!("Calculate as you type", "Tính ngay khi gõ"),
            t!(
                "Home, Tools, Calculate. Try: price = 250000, then price * 12",
                "Trang chủ, Công cụ, Sổ tính. Thử gõ: gia = 250000, dòng sau: gia * 12"
            ),
        ),
        (
            Icon::Type,
            t!("Fix or translate copied text", "Sửa hoặc dịch chữ vừa chép"),
            t!(
                "Press Ctrl+C, then Home, Tools, Text",
                "Nhấn Ctrl+C rồi vào Trang chủ, Công cụ, Sửa chữ"
            ),
        ),
        (
            Icon::Mic,
            t!("Record a meeting", "Ghi âm cuộc họp"),
            t!(
                "Home, Tools, More, Record sound. The red dot stays until you stop",
                "Trang chủ, Công cụ, Thêm, Ghi âm. Chấm đỏ còn hiện là còn đang ghi"
            ),
        ),
        (
            Icon::Coffee,
            t!("Keep the PC awake", "Giữ máy không tự ngủ"),
            t!("Home, Tools, More, Keep awake", "Trang chủ, Công cụ, Thêm, Giữ máy thức"),
        ),
        (
            Icon::Clipboard,
            t!("Copy many, paste in turn", "Chép nhiều mục, dán lần lượt"),
            t!(
                "Home, Tools, More. Copy each item, then press Ctrl+V once for each",
                "Trang chủ, Công cụ, Thêm. Chép từng mục, rồi mỗi lần Ctrl+V dán một mục"
            ),
        ),
        (
            Icon::Keyboard,
            t!("Type less with shortcuts", "Gõ tắt đoạn văn mẫu"),
            t!(
                "Home, Tools, More. For example ;tk and a space types your bank details",
                "Trang chủ, Công cụ, Thêm. Ví dụ gõ ;tk và dấu cách ra số tài khoản"
            ),
        ),
        (
            Icon::Palette,
            t!("Copy a colour from the screen", "Lấy mã màu trên màn hình"),
            t!(
                "Home, Tools, More, Pick. Click a point to copy its code",
                "Trang chủ, Công cụ, Thêm, Lấy màu. Bấm vào điểm cần lấy"
            ),
        ),
    ];
    tips(ui, ctl, p, t!("In Tools", "Trong bảng Công cụ"), &tools);
    let bar: [Tip; 3] = [
        (
            Icon::Pin,
            t!("Keep the bar open", "Giữ thanh luôn mở"),
            t!("Double-click an empty part of it", "Nhấp đúp vào chỗ trống trên thanh"),
        ),
        (
            Icon::Cursor,
            t!("Move the bar", "Dời thanh sang chỗ khác"),
            t!("Hold Alt and drag it", "Giữ phím Alt rồi kéo thanh"),
        ),
        (
            Icon::Search,
            t!("Find a setting", "Tìm một cài đặt"),
            t!("Press Ctrl+F in this window", "Nhấn Ctrl+F trong cửa sổ này"),
        ),
    ];
    tips(ui, ctl, p, t!("The bar", "Về thanh NamiBar"), &bar);
}

fn tips(ui: &mut Ui, ctl: &Ctl, p: &mut Panel, title: &str, all: &[Tip]) {
    p.header(ui, ctl, title);
    let rows = p.card(ui, ctl, &vec![RowKind::TwoLine; all.len()]);
    for (r, (icon, what, how)) in rows.into_iter().zip(all) {
        row(ui, r, Some((*icon, palette::AURORA_INDIGO)), what, Some(how), 0.0, ctl.c());
    }
}
