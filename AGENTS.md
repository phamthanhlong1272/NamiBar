# NamiBar: hướng dẫn cho Codex và các trợ lý lập trình

NamiBar là thanh công cụ nổi cho Windows 10/11 x64, viết bằng Rust, vẽ bằng Direct2D và DirectComposition. Dự án phát triển từ [NotchNeik v2.2.3](https://github.com/toolbykien/NotchNeik) (MIT) nên nhiều tên trong mã vẫn là `notchneik`.

Đọc [docs/namibar/HANDOFF.md](docs/namibar/HANDOFF.md) trước khi bắt đầu: tình trạng hiện tại, việc chưa kiểm tra, lỗi đã biết, ý tưởng tiếp theo.

## Làm việc với chủ dự án

- Trả lời bằng tiếng Việt đơn giản. Chủ dự án (Nami) là dân văn phòng, không biết lập trình. Tự chạy lệnh, đừng đưa lệnh cho họ gõ.
- Được giao việc thì làm đến khi xong trong phạm vi đã nêu, không hỏi từng bước nhỏ.
- Hỏi và chờ đồng ý trước khi: xóa hoặc ghi đè dữ liệu không khôi phục được, làm phát sinh chi phí, đăng bản phát hành hoặc gửi ra ngoài, mở rộng đáng kể phạm vi.
- Không bịa số liệu. Nói rõ phần nào đã chạy thử, phần nào chưa.
- **Không khuyên đăng xuất hoặc đăng nhập lại Codex.** Codex ở máy này chạy qua Cockpit Tools, làm vậy có thể hỏng thiết lập. Không quét thư mục dữ liệu của Cockpit Tools vì có khóa truy cập.
- Ưu tiên: nhẹ RAM/CPU, chuyển động mượt, dễ dùng cho người văn phòng, gom nhiều tiện ích vào một thanh.

## Biên dịch và kiểm tra

Cần Rust stable `x86_64-pc-windows-msvc` và Windows SDK. Lần biên dịch đầu cần mạng để tải thư viện, gồm `anything-core` từ GitHub. Chạy tại thư mục gốc:

```powershell
cargo fmt --check
cargo clippy --workspace --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked --bin namibar   # target\release\namibar.exe
./tools/package_namibar.ps1                    # gói ZIP trong dist\
```

- Bản release dùng LTO toàn phần nên chậm (43 phút trên máy GitHub). Khi đang sửa thì dùng `cargo check` và bản debug.
- Không thêm `--all-targets` cho Clippy: mã kiểm thử cũ còn cảnh báo.
- Các bài `--ignored` đọc thiết bị, Codex hoặc Claude Code thật. Đọc lý do ghi ở từng bài trước khi chạy.
- Xuất ảnh giao diện mẫu: đặt `NAMIBAR_PREVIEWS` thành một thư mục rồi chạy kiểm thử.

### Chạy thử mà không đụng dữ liệu thật

- Đặt `NAMIBAR_HOME` thành một thư mục tạm. Không đặt thì bản thử dùng chung hồ sơ thật ở `%APPDATA%\NamiBar`.
- Chỉ một NamiBar chạy được mỗi lúc (mutex `Local\NamiBar.Island`), kể cả khi đổi `NAMIBAR_HOME`. Hỏi Nami trước khi tắt bản đang dùng.
- `NOTCHNEIK_LOG=debug` ghi nhật ký chi tiết vào `namibar.log`. `NOTCHNEIK_RENDERER=software` ép vẽ bằng phần mềm. `NOTCHNEIK_SIMULATE=1` nhận sự kiện giả lập, xem `app/src/sim.rs`.

## Cấu trúc

| Nơi | Nội dung |
|---|---|
| `core/` | Logic thuần, không gọi Windows, có kiểm thử: `capture`, `devices`, `media`, `productivity`, `system`, `ui` |
| `app/src/app/` | Vòng đời, thông điệp cửa sổ, khung hình, vị trí, lệnh |
| `app/src/pages/` | Các trang khi thanh mở. `office.rs` là Trang chủ, `tools.rs` và `extras.rs` là Công cụ |
| `app/src/services/` | Phần nói chuyện với Windows, thiết bị, mạng và công cụ AI |
| `app/src/settings_window/` | Cửa sổ Cài đặt |
| `app/src/gfx/`, `glass.rs`, `island.rs` | Bộ vẽ, hiệu ứng kính, hình dạng và chuyển động của thanh |
| `app/src/strip.rs`, `twin.rs` | Dải thông tin trên taskbar; thanh nhỏ ở màn hình phụ |
| `app/src/platform/` | Cửa sổ, khay hệ thống, đường dẫn, DPAPI, nhật ký |

Một luồng giao diện giữ cửa sổ và trạng thái. Dịch vụ chạy trên luồng riêng và gửi `AppEvent`. Trang gửi lệnh (`commands.rs`), `app/commands.rs` thực hiện.

## Quy ước phải giữ

- Chữ trên giao diện phải có đủ tiếng Việt và tiếng Anh qua `t!`, `tf!` hoặc `Text::new`. `i18n_guard.rs` làm kiểm thử báo lỗi nếu sót.
- Đặt logic tính toán trong `core` kèm kiểm thử, phần gọi Windows trong `app`.
- Chỉ vẽ khi có thứ đang chuyển động. Không thêm bộ đếm giờ chạy nền khi thanh đóng nếu không thật cần.
- Giữ `panic = "unwind"` trong `Cargo.toml`: bộ máy tìm kiếm cần nó để bỏ qua tệp hỏng.
- `anything-core` ghim ở một commit. Đổi commit thì phải thử lại tìm kiếm trên Windows.
- Phép tính và đổi đơn vị chỉ có một nơi: `core/src/productivity/calc.rs`. Không viết bộ tính thứ hai.
- Cài đặt mới phải có giá trị mặc định để đọc được `settings.json` cũ. Không làm mất dữ liệu người dùng.
- `updater::ENABLED` đang là `false` để NamiBar không cài nhầm bản NotchNeik. Không bật khi chưa có kênh cập nhật riêng.
- Không ghi địa chỉ iCal của Google Calendar, khóa truy cập hay nội dung người dùng vào nhật ký, mã nguồn hoặc tài liệu.
- Tăng phiên bản: sửa `app/Cargo.toml` (`Cargo.lock` đổi theo), tiêu đề `README.md`, `NAMIBAR.md`, `docs/namibar/UI-UX.md`. Phiên bản 2.2.3 ở `Cargo.toml` gốc là của lõi NotchNeik.

## Giấy phép

NamiBar theo MIT. Chỉ sao chép mã từ dự án có giấy phép tương thích và ghi vào `THIRD-PARTY-NOTICES.txt`. Danh sách dự án được dùng mã và dự án chỉ được tham khảo ý tưởng nằm trong HANDOFF.md.

## Git

- Kho chính: `phamthanhlong1272/NamiBar`, nhánh `main`. Trên máy Nami, remote của kho này tên là `namibar`. `origin` trỏ về NotchNeik gốc, **không đẩy lên đó**.
- Lấy bản mới (`git pull`) trước khi bắt đầu vì Claude cũng làm trên kho này. Làm trên nhánh riêng rồi mở pull request.
- GitHub Actions đang không chạy, xem HANDOFF.md. Hãy chạy đủ bộ kiểm tra ở trên ngay trên máy trước khi gộp.
