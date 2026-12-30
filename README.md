# NamiBar

**A floating toolbar for everyday work on Windows.**

NamiBar brings quick controls, screenshots, notes, search and AI session tools together in one compact interface. Built in Rust with native Windows graphics. Available in English and Vietnamese.

[Download NamiBar 0.6.0](https://github.com/phamthanhlong1272/NamiBar/releases/latest) · [Vietnamese guide](NAMIBAR.md) · [What's new in 0.6.0](docs/namibar/CAP-NHAT-2026-12-29.md) · [License](LICENSE)

[Watch the 12-second introduction](docs/promo/NamiBar-introduction-en.mp4) (silent, with English captions and sample screenshots).

![NamiBar promotional image with its home panel](docs/promo/introduction.png)

![NamiBar control panel and quick settings, shown with sample data](docs/promo/quick-controls.png)

### What you can do

- **Control your workspace:** adjust volume, microphone, brightness and individual app audio from the control panel.
- **Capture and work with images:** take and annotate screenshots, use OCR, browse recent captures and export PNG or JPEG.
- **Keep work close:** use quick notes, tasks, a Pomodoro timer, clipboard history and a temporary file shelf.
- **Find and manage things:** search local files after opting in, perform calculations, find open windows and use text tools.
- **Connect your tools:** view supported Claude Code and Codex sessions and limits, and ask a question from the AI panel using an installed CLI.
- **Make it yours:** position the bar at a screen edge, adjust its size, choose a theme and optionally show it across monitors.

### Install

1. Download `NamiBar-0.6.0-x64.zip` from the [latest release](https://github.com/phamthanhlong1272/NamiBar/releases/latest).
2. Extract the archive and open `NamiBar.exe`.
3. If the bar covers browser tabs, open **Quick Settings** and choose a position on the left or right edge.

Requires Windows 10 or 11 on x64. The release is unsigned, so Windows may display a warning. Some features depend on Windows, connected devices, optional models or third-party services.

### Screenshots

| Home | AI sessions |
| --- | --- |
| ![Home panel with sample data](docs/namibar/office.png) | ![AI sessions panel with sample data](docs/namibar/sessions.png) |

The screenshots show sample data. Their labels are in Vietnamese; the application also supports English.

### Privacy and project status

Local file search is off by default. AI questions are sent only when you choose to send them and use the selected installed CLI. Some features can connect to external services when enabled; see the [user guide](NAMIBAR.md) for details. Hardware integrations and performance vary by device.

NamiBar is an independent project based on [NotchNeik](https://github.com/toolbykien/NotchNeik). It is distributed under the [MIT License](LICENSE); see [third-party notices](THIRD-PARTY-NOTICES.txt). Contributions and feedback are welcome through GitHub Issues and pull requests.

To build from source, use Rust stable for `x86_64-pc-windows-msvc` and the Windows SDK, then run `cargo build --release --locked --bin namibar`. See [AGENTS.md](AGENTS.md) for development and test instructions.

---

## Tiếng Việt · NamiBar 0.6.0

[Tải NamiBar cho Windows x64](https://github.com/phamthanhlong1272/NamiBar/releases/latest) · [Hướng dẫn sử dụng](NAMIBAR.md) · [Cập nhật và kiểm thử 0.6.0](docs/namibar/CAP-NHAT-2026-12-29.md)

Giải nén rồi mở **NamiBar.exe**. Nếu thanh che tab trình duyệt, chọn **Thiết lập nhanh → Giữa trái** hoặc **Giữa phải**. Kéo cụm logo và sáu chấm để đặt vị trí tùy ý.

Đây là nhánh độc lập phát triển từ NotchNeik v2.2.3 theo [giấy phép MIT](LICENSE). NamiBar dùng hồ sơ riêng và không cài bản cập nhật từ kho gốc.

Trên Trang chủ, bấm **Xem thêm** rồi **Bảng điều khiển** để điều chỉnh loa, mic, độ sáng, âm lượng từng ứng dụng và thông báo. Chọn **Ghi chú AI** để tìm phiên Codex hoặc Claude Code và xem trước ghi chú.

**Bản 0.6.0** cải thiện phản hồi của Bảng điều khiển và Thiết lập nhanh, sửa cửa sổ Cài đặt bị ẩn, thêm tùy chọn hiện khi chụp màn hình và lịch sử tối đa 20 ảnh. Bản này cũng thêm chủ đề taskbar, tìm cửa sổ, công cụ Dev, Hỏi AI và bảo vệ văn bản ghim bằng Windows DPAPI khi bật lưu lịch sử.

Bản 0.5.1 làm gọn Trang chủ: chỉ còn các mục hay dùng, bấm **Xem thêm** để hiện đủ.

Bản 0.5.0 thêm:

- **Hiện trên mọi màn hình** (tùy chọn): mỗi màn hình có một thanh nhỏ, đưa chuột vào là thanh mở tại đó.

Bản 0.4.1 sửa theo góp ý khi dùng thử:

- **Không che nội dung**: thanh tự thu thành vạch nhỏ ở mép khi nằm trên cửa sổ đang dùng, đưa chuột vào để hiện lại.
- **Thanh nhỏ ở cạnh trái, phải**: luôn dựng dọc, kể cả khi phát nhạc hoặc ghi màn hình.
- **Chuyển động thu gọn** mượt hơn; cỡ mặc định 110%.

Bản 0.4.0 thêm:

- **Google Calendar**: lịch hẹn hiện cạnh việc cần làm.
- **Tai nghe Sony**: mức pin và nút chống ồn.
- **Khay và Công cụ**: đổi tên hàng loạt, dán lần lượt, gõ tắt, lấy mã màu, đổi video và âm thanh.
- **Chữ to hơn và nhiều màn hình**: cỡ mặc định 115%, kéo thanh sang màn hình khác, hoặc để thanh đi theo màn hình đang dùng.

Bản 0.3.0 thêm bốn phần:

- **Tìm kiếm** (Ctrl+Alt+F): tệp trên máy, nội dung trong NamiBar và phép tính. Tìm tệp chỉ chạy sau khi bạn bật.
- **Bảng AI** (Ctrl+Alt+I): gợi ý việc hôm nay, theo dõi phiên và hạn mức Claude Code, Codex.
- **Công cụ**: đổi tệp, sổ tính, sửa chữ, giữ máy thức; kèm dải thông tin trên taskbar.
- **Vị trí thanh**: dùng ổn định ở mép dưới, bên hông và màn hình nhỏ; ít việc chạy nền hơn khi thanh đóng.

![Bảng điều khiển NamiBar với dữ liệu mẫu](docs/namibar/controls-light.png)

[Xem video minh họa popup âm lượng, RAM, mic và ảnh chụp](docs/namibar/popups.mp4)

[Các thay đổi giao diện, ảnh so sánh và cách kiểm thử](docs/namibar/UI-UX.md)

Biên dịch trên Windows x64 bằng Rust MSVC và Windows SDK với `cargo build --release --locked --bin namibar`. Tệp chạy nằm ở `target\release\namibar.exe`. Khi phân phối, đặt bản sao `LICENSE` tên `LICENSE.txt` cạnh tệp chạy.

Chạy `./tools/package_namibar.ps1` trong PowerShell để tạo gói ZIP kèm giấy phép và hướng dẫn tại `dist`. Gói không chứa hồ sơ cá nhân hay các mô hình OCR.

<details>
<summary>Tài liệu gốc của NotchNeik 2.2.3, gồm lệnh biên dịch và liên kết dành cho bản gốc</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/notchneik-wordmark-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/brand/notchneik-wordmark-light.svg">
    <img src="app/res/notchneik.svg" width="360" alt="NotchNeik">
  </picture>
</p>

<p align="center">
  <strong>Thanh Notch sống động, siêu nhẹ và đa năng cho Windows 10/11</strong>
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64%20%C2%B7%20ARM64)-0078D4?style=flat-square&logo=windows">
  <a href="https://github.com/toolbykien/NotchNeik/releases/latest"><img alt="Download Latest Release" src="https://img.shields.io/badge/download-Latest%20Release-10B981?style=flat-square&logo=github"></a>
  <img alt="Language" src="https://img.shields.io/badge/built%20with-Rust-CE422B?style=flat-square&logo=rust">
  <img alt="Version" src="https://img.shields.io/badge/version-v2.2.1-22D3EE?style=flat-square">
  <img alt="i18n" src="https://img.shields.io/badge/i18n-Ti%E1%BA%BFng%20Vi%E1%BB%87t%20%C2%B7%20English-818CF8?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-30D158?style=flat-square">
</p>

<p align="center">
  <a href="#tổng-quan">Tổng quan</a> ·
  <a href="#tính-năng-nổi-bật">Tính năng</a> ·
  <a href="#thao-tác-nhanh--phím-tắt">Thao tác &amp; Phím tắt</a> ·
  <a href="#cài-đặt--cập-nhật">Cài đặt &amp; Cập nhật</a> ·
  <a href="#cấu-trúc-mã-nguồn">Cấu trúc mã nguồn</a> ·
  <a href="#quyền-riêng-tư">Quyền riêng tư</a>
</p>

---

## Tổng quan

**NotchNeik** biến cạnh trên màn hình Windows thành một **thanh Notch thông minh** luôn sẵn sàng trong tầm tay. Được viết thuần bằng **Rust** trên nền đồ họa gốc của Windows, ứng dụng hoạt động mượt mà, ít tốn tài nguyên và hỗ trợ song ngữ (**Tiếng Việt**, **English**).

Khi thu gọn, Notch hiển thị gọn gàng đồng hồ, ngày dương/âm, mức pin, sóng nhạc, tên bài hát hoặc câu hát hiện tại. Khi rê chuột hoặc nhấp vào, thanh điều khiển mở ra với đầy đủ tiện ích hằng ngày và tự ẩn hoàn toàn khi bạn chơi game hay xem video toàn màn hình.

---

## Tính năng nổi bật

### 🎵 Nhạc, Video & Lời bài hát
- Điều khiển nhanh Spotify, YouTube, trình duyệt và mọi trình phát hỗ trợ Windows Media.
- Tự động tìm và đồng bộ **lời bài hát** (ưu tiên khớp từng từ kiểu karaoke), hỗ trợ bản dịch song ngữ và tự căn chỉnh intro MV YouTube qua SponsorBlock.
- Hiển thị **câu hát trực tiếp ngay trên Notch đóng**, kèm nút bật/tắt micro karaoke và thanh chỉnh **bù độ trễ ±5 giây** để khớp hoàn hảo với nhạc.
- **Nhận diện bài hát đang phát** chỉ bằng một nút bấm qua **Shazam** (miễn phí, không cần khóa API), hỗ trợ dự phòng bằng AudD.

### 🎬 Quay màn hình MP4, Chụp màn hình & OCR
- **Quay video màn hình MP4** không giới hạn thời lượng ở chất lượng **30 / 60 FPS**, hỗ trợ ghi âm thanh hệ thống và micro.
- Có khung đỏ chỉ báo vùng quay (tự ẩn khỏi video), tùy chọn quay con trỏ chuột, ẩn/hiện Notch khi quay và tự đưa video lên Kệ tệp.
- **Chụp màn hình & chú thích** với đầy đủ công cụ vẽ, chèn chữ tiếng Việt, làm mờ vùng nhạy cảm, kính lúp phóng đại, Hoàn tác/Làm lại và kéo chuột ngoài vùng chọn để chọn lại ngay lập tức.
- **Nhận dạng văn bản (OCR)** chạy hoàn toàn ngoại tuyến trên máy, cho phép chỉnh sửa và sao chép chữ ngay sau khi chụp.

### 🧩 Tổng quan (Dashboard), Lịch Âm & Hệ thống
- Lưới 2 cột **Tổng quan** xoay vòng 6 widget: *Thời tiết*, *Hệ thống*, *Pomodoro*, *Uống nước*, *Lịch* và *Thiết bị*.
- **Lịch Âm Việt Nam** với 3 công tắc bật/tắt riêng cho *Lịch biểu*, *Tổng quan* và *cạnh ngày ở Notch đóng*.
- Xem nhanh **thời tiết** theo vị trí tự động hoặc thành phố tùy chọn, cùng thông số **CPU / RAM / GPU / Mạng** theo thời gian thực.

### 📋 Bộ nhớ tạm, Ghi chú nhanh & Kệ tệp
- Lưu lịch sử sao chép cả **văn bản lẫn hình ảnh** (kèm ảnh xem trước nhỏ gọn), hỗ trợ kéo thả thẳng sang ứng dụng khác hoặc kéo ảnh thả vào **Kệ tệp**.
- Tích hợp tab **Ghi chú nhanh & đường dẫn**, cho phép ghim, sao chép hoặc mở nhanh liên kết.
- **Kệ tệp (Shelf)** giữ tạm tệp và thư mục tiện lợi (gỡ khỏi kệ không xóa tệp gốc) kèm tính năng **LAN Drop** chia sẻ qua Wi-Fi bằng mã QR với điện thoại.

### ⏱️ Năng suất, Thiết bị, Thông báo & Linh vật
- **Pomodoro** tập trung theo chu kỳ, **nhắc uống nước** kèm biểu đồ theo giờ và **Công việc & Lịch biểu** (xem theo tháng hoặc 7 ngày tới, hỗ trợ lặp lại và kéo đổi ngày).
- Theo dõi pin **tai nghe, chuột Bluetooth, tay cầm Xbox** và cảnh báo khi pin yếu.
- Hiển thị gọn **HUD & thông báo hệ thống Windows** (sạc, tai nghe, mạng, âm lượng, độ sáng, Caps Lock, bộ gõ, thông báo ứng dụng).
- **5 linh vật tương tác** (*Bolitas*, *Neko*, *Pixel*, *Kitsune*, *Mochi*) có thể vuốt ve, xem trước và tùy chọn luôn hiển thị khi rảnh.

### ✨ Giao diện & Tùy biến
- Chọn kiểu **Notch cổ điển** gắn mép màn hình hoặc **Viên thuốc nổi (Floating Pill)**.
- Nhiều phong cách nền: *Cổ điển*, *Khói*, *Kính mờ*, *Kính lỏng* và *Sáng*.
- Neo ở cạnh trên (**Trái / Giữa / Phải**) hoặc giữ **`Alt` + kéo chuột trái** để đặt tự do ở bất kỳ đâu trên màn hình.
- Hỗ trợ tìm kiếm nhanh **`Ctrl + F`** trong Cài đặt và tự động ẩn khi toàn màn hình.

---

## Thao tác nhanh & Phím tắt

| Thao tác | Kết quả |
| :--- | :--- |
| **Rê chuột / Nhấp vào Notch đóng** | Mở thanh điều khiển. |
| **Rê chuột cạnh dưới Notch mở** | Hiện thanh chuyển tab, nút Cài đặt và nút Ghim. |
| **Nhấp đơn / Nhấp đúp khoảng trống** | Đóng Notch / Ghim hoặc bỏ ghim giữ Notch luôn mở. |
| **Nút tròn nhấp nháy đỏ (khi đang quay)** | Điều khiển dừng/lưu video MP4 trong khi vẫn dùng được các tab khác. |
| **Nhấp chuột phải lên Notch** | Bật/tắt chế độ tối giản hoặc chuyển sang tab tiếp theo (tùy chọn). |
| **`Alt` + kéo chuột trái trên Notch** | Di chuyển tự do vị trí Notch. |
| **`Ctrl+Alt+A`** *(mặc định)* | Chụp màn hình (ẩn Notch). |
| **`Ctrl+Alt+S`** *(mặc định)* | Chụp màn hình (kèm Notch). |
| **`Ctrl+Alt+F`** | Tìm tệp, thư mục và ứng dụng trên máy. |
| **`Ctrl+F`** *(trong Cài đặt)* | Tìm kiếm nhanh tùy chọn cài đặt. |

---

## Cài đặt & Cập nhật

### 1. Tải bản dựng sẵn (GitHub Releases)
1. Tải phiên bản mới nhất tại **[Releases](https://github.com/toolbykien/NotchNeik/releases)**:
   - `notchneik-<ver>-x64.zip` cho Windows 64-bit (Intel/AMD).
   - `notchneik-<ver>-arm64.zip` cho Windows ARM64.
2. Giải nén và chạy `NotchNeik-<ver>.exe`.
3. Kiểm tra và tải bản cập nhật mới trực tiếp trong **Cài đặt → Giới thiệu**.

### 2. Biên dịch từ mã nguồn

**Yêu cầu:**
- Windows 10/11 (x64 hoặc ARM64).
- Toolchain [Rust](https://rustup.rs) (edition `2021`).

```powershell
# Kiểm tra định dạng & lint
cargo fmt --check
cargo clippy --workspace -- -D warnings

# Chạy toàn bộ unit test
cargo test --workspace --locked

# Biên dịch bản phát hành (release)
cargo build -p notchneik --release --locked
```

Tệp thực thi sau khi biên dịch nằm tại: `target\release\notchneik.exe`.

**Mở cửa sổ Cài đặt bằng cách:**
- Rê chuột vào cạnh dưới Notch đang mở và nhấn biểu tượng **bánh răng**.
- Nhấp chuột phải vào biểu tượng **NotchNeik** ở khay hệ thống (system tray).

---

## Cấu trúc mã nguồn

```text
NotchNeik/
├── core/                    # Thư viện lõi độc lập OS (notchneik-core)
│   ├── assets/fonts/        # Font BeVietnamPro cho chữ chú thích/OCR tiếng Việt
│   └── src/
│       ├── capture/         # State trình chỉnh sửa ảnh, rasterizer & phím tắt
│       ├── devices/         # Mô hình thiết bị & cảnh báo pin
│       ├── media/           # SMTC timeline, LRC/YRC parser, LRCLIB, NetEase, SponsorBlock, Shazam, cache
│       ├── productivity/    # Pomodoro, Nước, Công việc, Lịch Âm, Kệ tệp, Clipboard, Ghi chú
│       ├── system/          # Cài đặt, lưu trữ JSON, telemetry, thời tiết, updater & i18n (en/vi)
│       └── ui/              # Hình học, spring, kính, theme, linh vật, bố cục các trang & QR
├── app/                     # Ứng dụng Windows native (notchneik)
│   ├── res/                 # Biểu tượng (.svg, .ico), manifest & shader glass.hlsl
│   └── src/
│       ├── app/             # Vòng đời ứng dụng, thông điệp Win32, frame & lệnh
│       ├── capture_window/  # Overlay chụp màn hình, kính lúp & thanh công cụ chú thích
│       ├── gfx/             # Renderer Direct2D / DirectComposition, glass & DWM HostBackdrop
│       ├── pages/           # 8 trang Notch, Lịch biểu & điều khiển trình quay MP4
│       ├── platform/        # Win32: cửa sổ, affinity, kéo-thả OLE, khay hệ thống, đường dẫn
│       ├── services/        # Media/SMTC, lyrics, recognize, recorder (MP4+WASAPI), OCR ONNX,
│       │                    # notifications (UIA), weather, telemetry, LAN Drop, clipboard, updater
│       └── settings_window/ # Cửa sổ Cài đặt Dark Mode & tìm kiếm Ctrl+F
├── assets/brand/            # Bộ nhận diện thương hiệu (wordmark, icon, preview)
└── tools/                   # Script đóng gói release
```

---

## Quyền riêng tư

- **Hoạt động cục bộ mặc định:** công việc, nhật ký uống nước, kệ tệp, ghi chú nhanh và cài đặt chỉ lưu trên máy của bạn (`%APPDATA%\NotchNeik`, bộ nhớ đệm và nhật ký tại `%LOCALAPPDATA%\NotchNeik`).
- **Kết nối mạng tùy chọn & minh bạch:**
  - **Lời bài hát:** khi bật *Lời bài hát* hoặc *Lời bài hát trực tiếp trên notch đóng*, gửi siêu dữ liệu bài hát tới [LRCLIB](https://lrclib.net), nguồn dự phòng tùy chọn **NetEase Cloud Music** (mặc định tắt), và tiền tố SHA-256 4 ký tự hex tới **SponsorBlock** cho MV YouTube.
  - **Nhận diện bài hát:** chỉ thu 6 giây âm thanh loopback khi bạn bấm *Nhận diện*; mặc định gửi chữ ký âm thanh (fingerprint, không gửi file âm thanh gốc) tới **Shazam** (`amp.shazam.com`), và chỉ dự phòng sang `api.audd.io` khi có cấu hình / Shazam không tìm thấy.
  - **Thời tiết:** chỉ gọi `ipwho.is` (khi để trống tên thành phố) và `api.open-meteo.com` mỗi 30 phút khi bật cả Widget Thời tiết và trang Tổng quan.
  - **Cập nhật phiên bản:** kiểm tra bản phát hành mới từ GitHub Releases (1 lần/ngày hoặc khi kiểm tra thủ công).
  - **Gói ngôn ngữ OCR:** chỉ tải về khi bạn chủ động chọn tải gói mở rộng; nhận dạng văn bản chạy hoàn toàn ngoại tuyến.
  - **LAN Drop:** chỉ mở máy chủ tạm thời trong mạng Wi-Fi nội bộ khi bạn bật và tự dừng ngay khi tắt.
- **Không yêu cầu quyền quản trị (Administrator)** và **không ghi lại nội dung bạn gõ**.
- **Bảo vệ mật khẩu:** các mục được trình quản lý mật khẩu đánh dấu riêng tư (`ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, `CanIncludeInClipboardHistory = 0`) không bao giờ được lưu vào lịch sử bộ nhớ tạm.

---

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE).

</details>
