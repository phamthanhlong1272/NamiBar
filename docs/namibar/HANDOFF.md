# NamiBar 0.6.0 · Bàn giao

Cập nhật ngày 29/12/2026. Đọc [bàn giao kỹ thuật và kiểm thử Windows](CAP-NHAT-2026-12-29.md) trước khi tiếp tục. [Bảng đối chiếu Pilune](DOI-CHIEU-PILUNE.html) mở trực tiếp trên trình duyệt sau khi tải kho. [Hướng dẫn sử dụng](../../NAMIBAR.md) có các nút và tổ hợp phím.

Bản nền là 0.5.1 tại `f6b47e4`. PR #12 bổ sung tài liệu đã gộp tại `277b5b0`. [PR #13](https://github.com/phamthanhlong1272/NamiBar/pull/13) đã gộp tại `90af802`. Bản dựng đầu mang số 0.5.1. Bản 0.6.0 dùng cùng mã tính năng và có số phiên bản riêng trong giao diện, EXE và ZIP. Các mục bên dưới mô tả trạng thái bàn giao trước đợt sửa, trừ nơi ghi rõ cập nhật.

## Mục tiêu

Một thanh công cụ thay cho nhiều tiện ích rời, dành cho người làm văn phòng dùng Windows. Yêu cầu chính từ chủ dự án: sửa lỗi, chạy tốt trên nhiều cỡ màn hình, chuyển động mượt, dùng tốt khi đặt thanh ở mép dưới hoặc bên hông, nối việc hằng ngày với AI để đỡ nhập tay, tìm kiếm trên máy ngay từ thanh, ít tốn RAM và CPU.

## Đã có trong `main`

| Bản | Nội dung | PR |
|---|---|---|
| 0.3.0 | Sửa vị trí thanh và giảm việc chạy nền; bảng AI; Công cụ, dải trên taskbar, lệnh `NamiBar.exe notify`; ô tìm kiếm chung | 1 đến 5 |
| 0.4.0 | Google Calendar (chỉ đọc); tai nghe Sony; đổi tên hàng loạt, dán lần lượt, gõ tắt, lấy mã màu, đổi video và âm thanh; chữ to hơn, nhiều màn hình | 6, 7, 8 |
| 0.5.1 | Thanh tự né cửa sổ đang dùng, dựng dọc ở cạnh bên, thu gọn mượt hơn; hiện trên mọi màn hình; trả lời thông báo; xếp tệp có hoàn tác; chặn xao nhãng; hiện thanh trên ứng dụng toàn màn hình; Trang chủ gọn; hướng dẫn nối AI và lịch | 9, 10, 11 |
| 0.6.0 | Sửa phản hồi bảng, thêm lịch sử ảnh và xuất PNG/JPEG, chủ đề taskbar, lọc cửa sổ, công cụ Dev, Hỏi AI và bảo vệ chữ ghim | [13](https://github.com/phamthanhlong1272/NamiBar/pull/13) |

Cách dùng từng tính năng nằm trong [NAMIBAR.md](../../NAMIBAR.md), chi tiết giao diện trong [UI-UX.md](UI-UX.md). [AUDIT.md](AUDIT.md) là báo cáo của bản 0.2.1, chưa cập nhật cho các bản sau.

## Tình trạng kiểm tra

- 0.3.0 là bản cuối đã qua đủ bộ kiểm tra Windows trên GitHub.
- Từ 28/12/2026 GitHub Actions không khởi động được do hạn mức hoặc thanh toán của tài khoản. Dấu đỏ trên các commit gần đây đến từ việc này, không phải kết quả kiểm thử. Chủ dự án chọn chờ kỳ miễn phí tiếp theo, không trả thêm tiền.
- 0.4.0 đến 0.5.1 mới được kiểm trên Linux và Wine, biên dịch bằng GNU thay vì MSVC. Ở 0.5.1 (theo PR 9): lõi đạt 713, hỏng 5 bài `system::addon` vì cần đường dẫn Windows; ứng dụng đạt 389, hỏng 7 bài. Bảy bài này cũng hỏng dưới Wine trước thay đổi đó, và cần xác nhận lại trên Windows thật.

Đã chạy lại trên Windows x64 với Rust MSVC 1.97.1. Xem số liệu, ngoại lệ và cách kiểm tra trong [nhật ký ngày 29/12](CAP-NHAT-2026-12-29.md).

## Chưa thử trên máy thật

- Vị trí thanh ở các mép; nhiều màn hình có độ phóng to khác nhau; chuyển động khi dùng GPU; mức RAM và CPU.
- Dải thông tin trên taskbar Windows 11.
- Nút đăng nhập Claude Code và địa chỉ Google Calendar thật.
- Tai nghe Sony WF/WH-1000XM4 và XM5: pin và chống ồn. Mã viết theo tài liệu giao thức. AirPods cũng chưa thử.
- Đổi tệp Office, video và âm thanh; ghi âm; chuyển tệp với điện thoại.
- Dán lần lượt trong Excel; gõ tắt khi có Unikey hoặc EVKey.
- Trả lời thông báo của Teams và Zalo; hiện thanh trên video, PowerPoint và game toàn màn hình.
- Tìm kiếm: RAM và thời gian lập danh sách lần đầu, chi phí đọc nội dung tài liệu. Số đo trên máy GitHub: khoảng 20 MB RAM cho mỗi 100.000 tệp, không tốn CPU khi rảnh.

## Vấn đề đã biết

- Chưa có bản phát hành công khai; v0.2.1 chỉ là bản nháp. Liên kết tải trong README vì vậy chưa dùng được. Phát hành cần chủ dự án đồng ý.
- Tệp chạy chưa ký số nên Windows có thể cảnh báo. Đã gợi ý đưa lên Microsoft Store để được ký miễn phí, chưa có quyết định.
- `ttf-parser` là phụ thuộc gián tiếp đã ngừng bảo trì, xem AUDIT.md.
- Codex chưa công bố trạng thái "đang chờ người dùng", nên NamiBar chỉ báo được khi Codex xong. Phiên và hạn mức của Gemini chưa đọc được.
- Khi Codex chạy qua dịch vụ gom nhiều tài khoản, hạn mức hiện ra có lẽ là của tài khoản trả lời gần nhất. Đây là suy luận, chưa xác nhận.

## Quyết định cần biết

- **Việc cần làm với AI:** gọi Claude Code CLI đã đăng nhập trên máy, không dùng khóa API. Không gửi gì khi người dùng chưa bấm.
- **Phiên và hạn mức:** chỉ đọc tệp trạng thái mà Claude Code và Codex tự ghi. Không cài hook, không sửa cài đặt của chúng.
- **Claude Duet:** chưa tìm thấy API nhận nội dung, nên NamiBar chép việc rồi mở Duet để người dùng dán. Đã loại phương án máy chủ trung gian vì đưa dữ liệu ra ngoài.
- **Google Calendar:** đọc qua địa chỉ iCal bí mật, 10 phút một lần, khóa bằng DPAPI. Không gửi lịch hẹn cho Claude.
- **Tìm kiếm:** tìm tệp mặc định tắt. Chỉ đọc nội dung trong Desktop, Documents, Downloads; ổ khác chỉ tìm theo tên. Không cần quyền quản trị.
- **Dịch:** mở Google Dịch trong trình duyệt. Không dùng API MyMemory vì dịch vụ này lưu nội dung gửi lên.
- **Thông báo gần đây:** chỉ giữ trong bộ nhớ, tối đa 50 mục.

## Ý tưởng tiếp theo

Đối chiếu danh sách này với bản cập nhật ngày 29/12 trước khi chọn việc tiếp theo. Chủ dự án không sử dụng T3 Code và không muốn đưa hệ Widgets and plugins của Pilune vào NamiBar.

- Nếu thu gọn vẫn giật trên máy thật: để `Windows.UI.Composition` chạy lò xo; giải phóng bộ đệm Direct2D sau khi đóng. Đo bộ nhớ riêng (private), không đo working set.
- Đổi tên tệp ngay từ kết quả tìm kiếm; trả lời tin nhắn từ dải taskbar; danh sách thông báo bị lỡ.
- Chỉnh âm (EQ) tai nghe Sony; xóa nền ảnh.
- Tự cập nhật riêng của NamiBar; đưa lên Microsoft Store.
- Nhắc trước cuộc họp: đã đề xuất nhưng chủ dự án không chọn, đừng tự làm.
- Thay hẳn taskbar, Start hoặc Alt+Tab của Windows: không khuyến nghị.

## Dự án tham khảo và giấy phép

| Dự án | Giấy phép | Được dùng |
|---|---|---|
| NotchNeik, anything (`prash-p`), PixelPerch, QNotch, Venu, Earshot, SonyHeadphonesClient | MIT | Dùng được mã, giữ thông báo bản quyền |
| Pilune, FluentFlyout, NetSpeedTray, PairFree, BudsLink | GPL | Chỉ ý tưởng và thông tin, không chép mã |
| RinNotch | PolyForm Shield | Chỉ ý tưởng |
| TrafficMonitor | Anti 996 | Chỉ ý tưởng |
| MuBar | Không công bố mã | Chỉ ý tưởng |

Kiểm tra lại giấy phép tại kho gốc trước khi chép mã.
