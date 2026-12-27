# NamiBar 0.2.1 · Báo cáo kiểm tra trước phát hành

Phạm vi gồm mã NamiBar cho Windows x64, các thay đổi trên nền [NotchNeik v2.2.3](https://github.com/toolbykien/NotchNeik/tree/5eb43684acf9869280ea91f9750ade8e3f0d323f), tệp phụ thuộc đã khóa và nội dung đóng gói. Đây là kiểm tra kỹ thuật của bản dựng, không phải chứng nhận bảo mật độc lập.

## Phát hiện và xử lý

| Mức ưu tiên | Phát hiện | Xử lý |
|---|---|---|
| Cao | RustSec báo ba vấn đề ở `serde_json` 1.0.154. | Nâng lên 1.0.157. Cập nhật `serde`, `serde_core` và `serde_derive` đã bị rút khỏi kho từ 1.0.229 lên 1.0.230. Quét lại còn 0 lỗ hổng đã biết và 0 gói bị rút. |
| Cao | Cửa sổ chụp có thể giữ trạng thái kéo khi cửa sổ khác lấy chuột hoặc Windows hủy thao tác. | Hủy trạng thái nhấn và vùng chọn tạm khi mất quyền nhận chuột. Giữ vùng đã chốt. Khi thả nhanh, áp dụng tọa độ cuối cho thao tác di chuyển và đổi kích thước. |
| Vừa | Mép chọn có hai ngưỡng khác nhau cho con trỏ và lúc bấm. Kích thước tính theo pixel gốc khiến thao tác khó trên màn DPI cao. | Dùng chung một ngưỡng theo DPI và chừa vùng giữa khi ảnh nhỏ. |
| Vừa | Vị trí neo theo khung vẽ trong suốt có thể lệch xa cạnh màn hình. | Tính theo thanh nhìn thấy. Kiểm tra bố cục đóng và mở, thanh điều hướng, tọa độ âm và thao tác kéo ở các mức DPI khác nhau. |
| Vừa | Luồng đóng gói cũ lấy phiên bản của dự án gốc và tên tệp NotchNeik. | Kiểm tra CI với `--locked`, chạy gói NamiBar trên Windows x64 bằng thao tác thủ công trong Actions. Giữ trang web gốc tách khỏi quy trình phát hành NamiBar. |
| Theo dõi | [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) đánh dấu `ttf-parser` 0.25.1 ngừng bảo trì. | Phụ thuộc gián tiếp từ `ab_glyph` qua `owned_ttf_parser`. Theo dõi bản thay thế và kiểm tra lại chất lượng chữ trước khi đổi. |

Ba khuyến cáo về JSON là [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) và [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html). Kết quả quét phản ánh cơ sở dữ liệu RustSec tại thời điểm kiểm tra.

## Xác minh

- Rustfmt và Clippy với cảnh báo được coi là lỗi đều đạt. 299 bài thử của ứng dụng và 615 bài thử thư viện lõi đạt.
- 7 bài tích hợp đạt, gồm OCR tiếng Việt trên ảnh mẫu, liệt kê HID, đọc trạng thái âm thanh và độ sáng, lấy danh sách Codex và Claude Code, cùng một lần ghi Codex trong thư mục thử riêng.
- Thử giao diện với dữ liệu mẫu bằng Direct2D ở nhiều mức DPI. Kiểm tra thao tác xác nhận gửi, giữ nháp khi lỗi, chặn phiên bận, nút hẹn giờ, chuyển động công tắc và giới hạn vùng nhận chuột khi cuộn.
- Gitleaks quét cây tệp Git chuẩn bị đăng với chế độ che dữ liệu phát hiện. Bộ đóng gói chỉ lấy tệp chạy, giấy phép, hướng dẫn và sáu hình minh họa. Không đưa hồ sơ, lịch sử sao chép, phiên AI, tệp mô hình, nhật ký, bản sao lưu hay bộ cài MuBar vào gói.
- Xem [hướng dẫn kiểm thử lại](UI-UX.md) và [cách dùng](../../NAMIBAR.md).

## Giới hạn kiểm tra

- Chưa gửi ghi chú vào phiên AI thật. Luồng Claude kiểm tra tham số khởi chạy, mã phiên và phản hồi mô phỏng. Codex đã ghi được ngữ cảnh thử riêng mà không khởi chạy lượt trả lời.
- Khi thử phần cứng, chỉ đọc trạng thái. Chưa thử chuyển loa mặc định, bật tắt mic hay ghi độ sáng trên thiết bị đang dùng. Chuyển đầu ra sử dụng giao diện Windows `IPolicyConfig` không được Microsoft công bố chính thức. Có lối tắt mở cài đặt âm thanh khi thao tác thất bại.
- Kiểm thử logic kéo vùng chụp không thể khẳng định nguyên nhân của mọi xung đột với lớp phủ bên thứ ba. Cần kiểm tra thao tác tay trong môi trường thực, đặc biệt ở cửa sổ có quyền quản trị hoặc nhiều màn hình.
- Bản Windows chưa ký số. Nên đối chiếu SHA-256 trong bản phát hành trước khi chạy.
