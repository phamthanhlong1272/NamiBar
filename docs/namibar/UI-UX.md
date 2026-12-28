# NamiBar 0.6.0 · Kiểm tra giao diện văn phòng

Xem [các thay đổi về thao tác, chụp ảnh, chủ đề và công cụ](CAP-NHAT-2026-12-29.md) cùng ảnh kiểm thử Windows.

## 1. Khi người dùng chỉ có vài giây

[NotchNeik v2.2.3](https://github.com/toolbykien/NotchNeik/tree/v2.2.3) đặt hai tiện ích ở trang Tổng quan. Theo [mã thanh điều hướng](../../app/src/pages/header.rs), bản gốc yêu cầu đưa chuột xuống mép dưới trước khi các tab xuất hiện. Trong bản NamiBar, người dùng có thể nhìn thấy các công cụ ngay khi mở thanh.

| Trang Tổng quan gốc | Trang chủ NamiBar |
|---|---|
| ![Bản gốc trong môi trường mẫu](upstream.png) | ![Bản NamiBar](office.png) |

Trang chủ mở rộng dùng vùng nội dung 460 × 336 đơn vị độc lập với độ phân giải. Bảng điều khiển dùng tối đa 760 × 646 và chuyển thành hai thẻ khi thiếu chiều ngang. Ở trên là việc cần làm tiếp theo và đồng hồ tập trung. Ở dưới là bốn thao tác. Từ bản 0.5.1, Trang chủ mở ra ở dạng gọn (cao 227). **Xem thêm** hiện lại thông số máy, âm lượng, hẹn giờ, Bảng điều khiển và nút **Tiện ích** (cao 336), lựa chọn được nhớ trong `home_full`. Dạng gọn vẫn hiện nhạc, hẹn giờ và chế độ yên tĩnh khi đang chạy. Công cụ ít dùng nằm ở **Công cụ → Thêm** và tìm được bằng ô tìm kiếm. Nếu tắt trang trong cài đặt, lối tắt tương ứng sẽ biến mất và các nút còn lại tự dàn đều.

Bảng điều khiển tham khảo ảnh menu được cung cấp, [trang giới thiệu MuBar](https://codekhoqua.github.io/mubar/) và cấu hình của bản 2.6.0. Phần xử lý và hiển thị được viết bằng Rust và Direct2D trong NamiBar. Kho công khai MuBar chỉ công bố trang giới thiệu khi kiểm tra. Khi sao chép, thông báo chỉ cho biết loại dữ liệu. Khi đang mở bảng, toàn màn hình hoặc có lời nhắc ưu tiên, thông báo sao chép nhường chỗ.

![Trạng thái thu gọn và báo chép văn bản](compact.png)

## 2. Khi chuyển dữ liệu giữa tài liệu và bảng tính

Cùng một đoạn nhiều dòng có thể cần giữ nguyên hàng cột, hoặc cần ghép thành một dòng để điền biểu mẫu. Dựa trên cách [PowerToys Advanced Paste](https://learn.microsoft.com/en-us/windows/powertoys/advanced-paste) tách thao tác chuyển đổi, NamiBar giữ thao tác bấm dòng như cũ và đưa lệnh **1 dòng** ra nút riêng.

| Lịch sử đầy đủ | Khi đang lọc |
|---|---|
| ![Lịch sử](clipboard.png) | ![Tìm theo nội dung trong một ô](filtered.png) |

- Khi lọc, ẩn lệnh xóa hàng loạt để tránh tác động nhầm các mục ngoài kết quả.
- Tìm kiếm xét toàn bộ phần văn bản đã lưu, kể cả phần vượt quá dòng xem trước. Ảnh không tham gia tìm văn bản.
- Nút **1 dòng** giữ nguyên vị trí khi rê chuột. Việc xuất hiện nút xóa không làm đổi vùng bấm.
- Báo thành công sau khi Windows chấp nhận dữ liệu. Nếu clipboard đang bận và thao tác ghi thất bại, giao diện báo lỗi.

## 3. Độ tương phản và thao tác trên Windows

| Nền sáng sau khi tăng tương phản | Tiện ích gốc |
|---|---|
| ![Nền sáng](light.png) | ![Lịch và hệ thống](widgets.png) |

- Chữ và biểu tượng màu bạc hà, tím, cam và xanh lam chuyển sang tông đậm trên nền sáng. NamiBar dùng Direct2D, DirectComposition và shader HLSL có sẵn trong NotchNeik. [Liquid Glass Android](https://github.com/QWEA0/Liquid-Glass-Android) là tài liệu tham khảo về hiệu ứng. Bản Windows không đóng gói mã Android.
- Ảnh được vẽ từ các hàm của chương trình với dữ liệu mẫu, dùng nền cố định và bộ vẽ phần mềm. Các số liệu trong ảnh không phải thống kê máy thật. Hiệu ứng khúc xạ trên nền màn hình thật cần đánh giá bằng bản chạy.
- Thử bản Windows đã phát hiện xung đột cả hai phím chụp mặc định. Hồ sơ mới kiểm tra từng phím, thử thêm Shift nếu cần và để trống nếu vẫn xung đột. Ứng dụng chỉ thực hiện bước này ở lần tạo hồ sơ.
- Chọn kiểu Liquid chưa đủ để bật khúc xạ. Mã nền còn kiểm tra cờ ẩn thanh khỏi ảnh chụp để tránh tự phản chiếu. Hồ sơ mới đặt cả hai tùy chọn. Khi kiểm thử, kiểm tra đồng thời `glass: screen copy on` và `glass: shader ready` trong nhật ký, đồng thời kiểm tra có thông báo chuyển về kiểu khói hay không.
- Bản thử dùng hồ sơ độc lập. Không di chuyển cấu hình NotchNeik, không tự cài bản phát hành từ dự án gốc, không bật chạy cùng Windows.

## 4. Bảng điều khiển và các vị trí neo

| Trên màn hình rộng | Trên màn hình hẹp |
|---|---|
| ![Thiết lập 3 × 3 và âm lượng](controls-light.png) | ![Hai thẻ riêng](controls-narrow.png) |

- Nút tròn điều hướng đến nhóm tương ứng. Mỗi cột cuộn độc lập. Vùng bấm ngoài khung nội dung được cắt theo cùng hình chữ nhật với phần vẽ.
- Lò xo của thanh được dùng cho chuyển động cuộn, công tắc và mức âm lượng. Ảnh bìa xoay theo vị trí phát. [Video minh họa dữ liệu mẫu](popups.mp4) dùng bộ vẽ Direct2D, 480 khung hình và không có âm thanh.
- Màn hình chụp hủy trạng thái giữ chuột khi Windows thu hồi quyền kéo. Vùng bắt tay cầm tính theo DPI màn hình, đồng thời để trống tâm ảnh nhỏ để di chuyển vùng chọn.
- Khi đổi trang ở mép dưới hoặc giữa màn hình, hàng tab giữ nguyên vị trí dưới con trỏ. Thanh chỉ về chỗ cũ sau khi đóng.
- Vùng nhận bấm của hàng tab chỉ rộng bằng chính nó. Biểu tượng nằm hai bên vẫn bấm được.
- Ở giữa cạnh trái hoặc phải, thanh thu gọn chuyển sang dạng dựng dọc 38 × 88.
- Nếu thanh tác vụ đang tự ẩn, thanh chừa sẵn dải mà thanh tác vụ sẽ hiện ra.
- Trên màn hình thấp hoặc phóng to nhiều, cỡ thanh tự giảm để trang và hàng tab nằm trọn trong màn hình.
- **Tự né cửa sổ đang dùng** (mặc định bật): thanh thu gọn nằm trên cửa sổ đang dùng thì co thành vạch sáng ở mép. Chạm vạch thì thanh nhỏ hiện ra, giữ thêm 0,35 giây hoặc bấm mới mở bảng. **Tối giản** dùng cùng vạch này nhưng luôn bật.
- Thanh ở cạnh trái, phải luôn là viên nhỏ dựng dọc, kể cả khi phát nhạc hoặc ghi màn hình. Thả thanh gần cạnh thì nó tự áp vào cạnh.
- Mở ra: chiều ngang đi trước, nảy rất nhẹ. Thu lại: mọi chiều chung một nhịp, không nảy; bảng và hàng tab cùng mờ dần. Vùng nhận chuột không gửi lại theo từng khung hình lúc đang chuyển động.
- Cỡ mặc định là 110%, nên chữ phụ 11 hiện ở khoảng 12. Bản cũ để nguyên 100% hoặc 115% mặc định được đổi một lần; cỡ người dùng tự chọn khác 100% thì giữ nguyên. Chỉnh từng bước 5% ở Thiết lập nhanh.
- Kéo thanh qua cạnh màn hình thì thanh sang màn hình đó, nhận độ phóng to của nó và giữ nguyên điểm đang nắm. Lựa chọn màn hình được lưu lại.
- Tùy chọn "Hiện trên mọi màn hình" (mặc định tắt): các màn hình khác có thanh nhỏ kèm giờ. Chỉ vào thanh nào thì thanh thật chuyển tới đó rồi mở. Chỉ có một thanh thật nên dịch vụ nền không bị nhân đôi. Ý tưởng tham khảo từ [Pilune](https://github.com/JunnDung/pilune), mã tự viết.
- Tùy chọn "Theo màn hình đang dùng" (mặc định tắt) chuyển thanh theo cửa sổ đang làm việc khi thanh đang đóng. Thanh không chen vào màn hình có ứng dụng toàn màn hình. Tự kéo thanh sang màn hình khác sẽ tắt tùy chọn này.

## 5. Ghi chú theo phiên

| Chọn phiên | Xác nhận |
|---|---|
| ![Bộ chọn phiên](sessions.png) | ![Kiểm tra đích và nội dung trước khi ghi](review.png) |

Ghi chú dùng tối đa 300 ký tự. Nhấn Enter hoặc chọn phiên đều chưa gửi. Nút xác nhận tạo đúng một lệnh cho phiên đã chọn. Nếu không xác nhận được kết quả, ứng dụng giữ nháp và không tự gửi lại.

## 6. Mức dùng máy khi thanh đóng

- Khi thanh đóng, phần theo dõi hệ thống chỉ đọc RAM 5 giây một lần và không vẽ lại. Số đo CPU, mạng và GPU chỉ chạy khi bảng đang mở.
- Tốc độ mạng chỉ tính card mạng thật, dùng bộ đếm 64 bit.
- Sau 5 phút không mở, ứng dụng trả bộ nhớ không dùng cho Windows. Dòng `memory: working set` trong nhật ký ghi mức trước và sau.

## Kiểm tra lại từ thư mục mã nguồn

```powershell
$env:NAMIBAR_PREVIEWS = Join-Path (Get-Location) 'target\office-previews'
cargo fmt --check
cargo clippy --workspace --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked -- --ignored --test-threads=1
cargo build --release --locked --bin namibar
```

Lệnh kiểm thử tùy chọn cần có gói OCR Việt / Anh / Latin, ảnh do lượt kiểm thử chính xuất ra, thiết bị âm thanh, Codex và Claude Code. Phần kiểm tra phiên thực chỉ đếm danh sách. Bài thử ghi dùng hồ sơ Codex tạm riêng. Nó nhận dạng hai địa danh trong ảnh mẫu và chạy bài kiểm tra bộ nhớ khi liệt kê thiết bị HID. Không đọc tài liệu hoặc clipboard thật để tạo dữ liệu thử.

## Những việc còn cần quan sát khi dùng hằng ngày

- Dán dữ liệu trực tiếp giữa các phiên bản Word, Excel và ứng dụng nguồn có định dạng phức tạp.
- Đánh giá hiệu ứng kính với màn hình phụ dùng DPI khác, trình chiếu toàn màn hình và ứng dụng họp đang chia sẻ màn hình.
- Nếu MuBar cũng bật báo sao chép, một lần sao chép có thể hiện hai thông báo. Có thể tắt riêng một bên trong phần cài đặt.
