# NamiBar 0.5.1 cho Windows x64

Mở **NamiBar.exe**, rồi đưa chuột lên thanh nổi. Hồ sơ mới đặt thanh ở giữa cạnh trên. Nút ghim bên phải giữ bảng mở trong lúc bạn làm việc. Bấm biểu tượng lưới trên thanh điều hướng để về **Trang chủ**.

![Trang chủ với dữ liệu mẫu](docs/namibar/office.png)

## Bản chỉnh sửa ngày 29/12/2026

- **Chụp màn hình**. Vào Thiết lập nhanh và bật **Hiện khi chụp và chia sẻ màn hình** nếu muốn người khác thấy thanh. Nút **Chụp ảnh** trong Bảng điều khiển vẫn chủ động ẩn thanh. Xem hai tổ hợp thực tế ở **Cài đặt → Quay/Chụp màn hình**. Bấm **A** để vẽ mũi tên, **N** để đánh số, **H** để tô sáng, **B** để làm mờ và **T** để thêm chữ. **Enter** sao chép, **Ctrl+S** lưu và **Esc** hủy.
- **Bảng điều khiển → Ảnh chụp gần đây** xuất hiện sau khi chép, lưu hoặc đưa ảnh chụp lên kệ. Dùng hai mũi tên hoặc con lăn để xem lại. Bấm phần trăm để đổi giữa 100%, 75%, 50% và 25%, rồi chọn PNG hoặc JPEG. Giữ tối đa 20 ảnh trong RAM, với tổng dữ liệu PNG tối đa 48 MB. Ảnh lớn hơn giới hạn không được thêm. **Xóa danh sách** cần xác nhận trong ba giây, không đụng tệp đã lưu hoặc bộ nhớ tạm.
- **Nhớ tạm**. Lọc bằng `#ảnh`, `#chữ`, `#ghim`, `#link` hoặc `#màu`. Rê lên dòng chữ rồi chọn **Sửa** để chuyển nội dung sang bộ công cụ Dev khi trang Tìm kiếm được bật. Giữ được 50 mục ghim. Khi bật lưu lịch sử, văn bản ghim được mã hóa theo tài khoản Windows. Bản cũ không đọc được phần mã hóa này. Ảnh, chữ chưa ghim và bản sao lưu trước nâng cấp không được bảo vệ theo cách đó.
- **Ctrl+Alt+F → Cửa sổ**. Gõ một phần tiêu đề, chọn bằng mũi tên lên xuống và Enter. Bấm biểu tượng làm mới để đọc lại cửa sổ đang mở. **Alt+Tab** vẫn thuộc Windows.
- **Ctrl+Alt+F → Dev**. Dán dữ liệu rồi chọn thao tác JSON, Base64, URL hoặc chỉnh dòng. Dán nhiều dòng thay toàn bộ ô. **Chép kết quả** lấy toàn bộ kết quả, kể cả phần nằm ngoài khung xem trước. JSON được phân tích và xuất lại nên thứ tự khóa và định dạng số có thể thay đổi. Giữ bản gốc khi xử lý dữ liệu quan trọng.
- **Bảng AI → Hỏi AI**. Chọn Claude hoặc Codex đã đăng nhập, nhập tối đa 1.000 ký tự rồi bấm **Gửi**. Từng câu hỏi độc lập, có dùng hạn mức. NamiBar không tự đính kèm lịch, clipboard, tệp hay hội thoại cũ. Lăn chuột để xem trả lời dài, bấm **Chép trả lời** hoặc **Xóa**. Nếu CLI chưa sẵn sàng, kiểm tra cài đặt và đăng nhập. Thời gian đợi tối đa 90 giây.
- **Lời nhạc**. Lăn chuột để xem câu khác rồi bấm **Theo bài hát** để trở về câu đang phát. Bấm dòng có mốc thời gian để tua nếu trình phát hỗ trợ.
- **Thông báo**. Rê vào dòng có thể trả lời, bấm **Trả lời**, nhập chữ và bấm **Gửi** hoặc Enter. Tùy ứng dụng, có thông báo chỉ xem được.
- **Cài đặt → Giao diện → Màn hình và vị trí**. Chọn màn hình bên trái và một trong chín điểm bên phải. Ô tìm cài đặt nhận tiếng Việt không dấu, ví dụ `an thanh` và `chu de taskbar`.
- **Công cụ Windows**. Tìm `Quản lý tác vụ`, `Dọn dẹp ổ đĩa` hoặc `Ứng dụng khởi động` bằng Ctrl+Alt+F. NamiBar mở trang Windows tương ứng, không tự dọn máy.

## Tránh che tab Chrome

Mở **Thiết lập nhanh → Vị trí NamiBar**. Bảng 3 × 3 có chín điểm neo. **Giữa trái** hoặc **Giữa phải** giúp chừa hàng tab cho trình duyệt. Vị trí giữa và dưới dùng kiểu nổi. Chọn kiểu cổ điển sẽ đưa thanh về cạnh trên.

Muốn chỉnh tự do, kéo logo hoặc sáu chấm cạnh tên NamiBar trên Trang chủ. Cũng có thể giữ **Alt** rồi kéo thanh. Thả chuột để lưu. Trong **Cài đặt → Giao diện**, chọn màn hình và bấm **Đặt lại** để xóa phần dịch chuyển so với vị trí neo.

Có nhiều màn hình thì kéo thanh thẳng sang màn hình khác. Muốn thanh tự đi theo cửa sổ đang làm việc, bật **Theo màn hình đang dùng** trong **Cài đặt → Giao diện**. Chữ quá nhỏ hoặc quá to thì bấm dấu trừ, cộng ở **Thiết lập nhanh → Cỡ chữ và thanh**.

## Thao tác hằng ngày

| Bạn muốn làm gì? | Cách thực hiện |
|---|---|
| Thêm việc | Chọn **Hôm nay**, nhập việc rồi nhấn Enter. Mở **Lịch** để đổi ngày hoặc đặt giờ. Trang chủ ưu tiên việc quá hạn, tiếp theo đến việc có giờ sớm nhất. |
| Để Claude gợi ý việc | Trong **Hôm nay**, bấm **AI** rồi **Gợi ý hôm nay**. Bấm dấu cộng để nhận từng việc hoặc **Thêm cả** để nhận hết. |
| Tách việc từ email, tin nhắn | Chép đoạn chữ, bấm **AI** rồi **Từ đoạn vừa chép**, xem lại và bấm **Gửi Claude tách việc**. |
| Giao việc hôm nay cho Claude Duet | Bấm **AI** rồi **Giao Duet**, xem lại và bấm **Chép và mở Duet**. Trong Duet, bấm Ctrl+V rồi gửi. |
| Xem phiên AI và hạn mức | Bấm ô **AI** trên Trang chủ hoặc phím Ctrl+Alt+I. |
| Xem lịch hẹn Google Calendar | Vào **Cài đặt → Công việc & AI → Google Calendar**, bấm **Mở trang** rồi chép địa chỉ iCal bí mật. NamiBar tự nối khi bạn vừa chép. Lịch hẹn hiện cạnh việc trong **Hôm nay** và **Lịch**. |
| Bắt đầu phiên tập trung | Bấm nút phát trên thẻ **Tập trung**. Bấm lần nữa để tạm dừng. Bấm vào số phút để mở trang Pomodoro. |
| Tìm lại đoạn đã chép | Chọn **Nhớ tạm** và gõ một phần nội dung. Tìm kiếm phân biệt dấu tiếng Việt, bỏ qua hoa thường và tìm cả phần nằm ngoài dòng xem trước. |
| Chuyển bảng sang Excel | Chọn chính dòng văn bản để chép lại các dấu tab và xuống dòng, rồi nhấn Ctrl+V trong Excel. NamiBar lưu văn bản thuần, không giữ định dạng, công thức hay kiểu ô của bảng gốc. |
| Đưa địa chỉ hoặc đoạn PDF vào một ô | Chọn **1 dòng** bên cạnh nội dung có tab hoặc xuống dòng. NamiBar thay các cụm khoảng trắng bằng một dấu cách, giữ mục gốc trong lịch sử. |
| Ghi chú | Bấm ô **AI**, chọn **Ghi chú** rồi nhập nội dung. Bấm **Lưu máy** để lưu riêng. Bấm **Đã lưu** để mở danh sách và chọn **AI** cạnh một ghi chú cũ. |
| Tìm mọi thứ bằng một ô | Bấm kính lúp trên Trang chủ, hoặc nhấn **Ctrl+Alt+F** ở bất cứ đâu, rồi gõ. Gõ không dấu vẫn tìm được. Dùng mũi tên và Enter để mở. Rê chuột vào một dòng để mở thư mục chứa, chép đường dẫn hoặc đưa lên Kệ tệp. |
| Giữ tệp tạm | Kéo tệp vào thanh. Mở **Kệ tệp** để kéo tiếp sang ứng dụng khác. Gỡ thẻ khỏi kệ vẫn giữ nguyên tệp gốc. |
| Đọc chữ trong ảnh | Bấm **Chụp OCR**, khoanh vùng, chọn **Đọc chữ**, soát kết quả rồi sao chép. |
| Hiện đủ mục trên Trang chủ | Trang chủ mở ra ở dạng gọn. Bấm **Xem thêm** để hiện thông số máy, âm lượng, **Hẹn giờ**, **Yên tĩnh** và **Bảng điều khiển**. Bấm mũi tên lên ở góc dưới để thu gọn. NamiBar nhớ lựa chọn này. Nhạc đang mở, hẹn giờ và chế độ yên tĩnh đang bật vẫn hiện ở dạng gọn. |
| Tiện ích | Bấm **Xem thêm**, rồi bấm **Tiện ích** để xem lịch, hệ thống và các tiện ích cũ. Bấm hai mũi tên trên từng ô để đổi nội dung. |
| Thoát | Nhấp phải biểu tượng NamiBar ở khay hệ thống rồi chọn **Thoát**. |

![Lịch sử và lệnh sao chép một dòng](docs/namibar/clipboard.png)

## Bảng điều khiển

Bấm **Chụp ảnh** cạnh **Tai nghe** để khoanh vùng và chỉnh sửa. Nút này ẩn thanh khi chụp. Để chụp cả thanh, xem phím **Chụp kèm notch** trong **Cài đặt → Quay/Chụp màn hình**.

Trên Trang chủ, bấm **Xem thêm** rồi **Bảng điều khiển**. Cuộn chuột trong từng cột hoặc kéo thanh cuộn dọc. Màn hình hẹp dùng hai thẻ **Điều khiển** và **Thiết lập**. Nút **Tất cả cài đặt** và bánh răng trên thanh điều hướng mở cửa sổ đầy đủ.

![Các điều khiển và thiết lập nhanh](docs/namibar/controls.png)

- **Âm thanh** cho phép kéo âm lượng tổng, bấm biểu tượng loa để tắt tiếng và kéo thanh của từng ứng dụng. Nhả chuột để áp dụng mức riêng. Bấm tên ứng dụng để tắt hoặc bật lại tiếng của riêng ứng dụng đó. Nhấn **Mic bật** để tắt mic liên lạc mặc định của Windows. Ứng dụng họp dùng mic khác có thể vẫn thu tiếng.
- **Thiết bị phát** cho phép chọn thiết bị mặc định cho nhạc và âm thanh hệ thống. NamiBar giữ nguyên thiết bị liên lạc dành cho cuộc gọi. Bấm tiêu đề nhóm để mở cài đặt âm thanh của Windows hoặc **Ghép tai nghe, loa mới** để mở Bluetooth. Nhấn nút làm mới cạnh tiêu đề bảng sau khi cắm thiết bị.
- **Độ sáng** dùng DDC/CI khi màn hình của NamiBar hỗ trợ. Nếu không, bấm lối tắt đến cài đặt màn hình Windows.
- Ba nút tròn **Lời nhạc**, **Thông báo**, **Tai nghe** đưa đến nhóm thiết lập tương ứng. Có thể chọn tên bài, đĩa nhạc, lời đồng bộ, chỉnh độ lệch theo bước 0,1 giây và lấy màu nền từ ảnh bìa. Tra lời trực tuyến là tùy chọn riêng, mặc định tắt.
- **Bộ nhớ tạm gần đây** hiển thị ba mục. Bấm ảnh để xem lớn hoặc biểu tượng sao chép để lấy lại ảnh gốc. Sau khi chụp bằng NamiBar, bấm **Đã chụp màn hình** để xem ảnh vừa chép hoặc mở tệp PNG đã lưu. Thông báo không hiện hình thu nhỏ của tài liệu.
- **Im lặng** tạm dừng thông báo thường của NamiBar trong lần chạy này. Thông báo của Windows, nhắc việc, uống nước và Pomodoro vẫn hoạt động. **Hẹn giờ** trên Trang chủ có các mức 5, 15, 30 và 60 phút. Bấm lại để hủy. Khi im lặng, bộ đếm vẫn báo hết giờ bằng hình ảnh.
- **Báo của máy và tai nghe** có các công tắc riêng cho mở ứng dụng, mic, âm lượng, RAM, mạng và ảnh chụp. Báo mở ứng dụng chỉ xét tiến trình mới ra trước trong 15 giây đầu, bỏ qua các lần chuyển cửa sổ lặp lại. Cảnh báo RAM xuất hiện sau 10 giây liên tục từ 90%, chờ RAM giảm xuống 85% và cách lần trước ít nhất 5 phút để báo tiếp. Bấm cảnh báo để xem hệ thống. Dùng **Thử cảnh báo RAM** để xem mẫu mà không cần làm đầy RAM.
- **Hiện thông báo ứng dụng** mặc định tắt. Nếu bật, có thể ẩn riêng tên ứng dụng hoặc cả tiêu đề và nội dung tin nhắn. Xem thử sử dụng dữ liệu mẫu. NamiBar không thay đổi cài đặt thông báo Windows.

![Thiết bị phát, clipboard và tùy chọn hệ thống](docs/namibar/controls-bottom.png)

## Tìm trên máy

Ô tìm kiếm dùng được ngay cho những gì có trong NamiBar: bộ nhớ tạm, ghi chú, công việc, Kệ tệp, thông báo Windows vừa đến, các trang và mục cài đặt. Bấm vào chữ để chép, bấm vào mục khác để mở. Ở nhãn **Tất cả**, hai mục đúng nhất của NamiBar đứng trên các tệp; nhãn **NamiBar** hiện đầy đủ. NamiBar nhớ 50 thông báo gần nhất, không ghi ra đĩa, thoát là mất.

Gõ phép tính cũng có kết quả: `250 km in miles`, `5 triệu / 3`, `31/12/2026 - hôm nay`. Đổi tiền như `100 usd in vnd` cần bấm **Lấy tỷ giá** trước. Bấm vào kết quả để chép.

Muốn tìm cả tệp trên máy, bấm **Bật tìm tệp**. NamiBar lập danh sách tệp trong nền, sau đó tự cập nhật khi tệp thay đổi. Có thể tìm ngay trong lúc danh sách đang được lập.

- Tìm theo tên trên mọi ổ gắn trong máy và trong menu Start. Bỏ qua thư mục của Windows, thư mục chứa chương trình, thư mục ẩn, và các tệp nằm lẻ ngay ngoài gốc ổ C:.
- Tìm cả chữ bên trong tài liệu (PDF, Word, Excel, PowerPoint, văn bản) ở **Màn hình nền**, **Tài liệu** và **Tải xuống**. Tệp lớn hơn 64 MB, ảnh và tệp chỉ có trên mây chỉ tìm theo tên.
- Danh sách nằm trong `%LOCALAPPDATA%\NamiBar\search`, không gửi đi đâu. Khi tắt tìm tệp trong **Cài đặt → Chung**, danh sách này bị xóa.
- Bộ máy tìm kiếm lấy từ dự án mã nguồn mở [Anything](https://github.com/prash-p/anything) (giấy phép MIT).

## Claude gợi ý việc

NamiBar hỏi [Claude Code](https://code.claude.com/docs/en/cli-reference) đã cài và đăng nhập trên máy, kể cả bản đi kèm ứng dụng Claude. Mỗi lần hỏi dùng hạn mức của gói Claude, không dùng khóa API trong biến môi trường.

- **Gợi ý hôm nay** gửi các việc đang mở, tên việc xong trong 3 ngày qua, tên các gợi ý đã bỏ, cùng dự án, tên phiên và yêu cầu cuối của tối đa 8 phiên Claude Code trong 3 ngày qua. Ghi chú chỉ được gửi khi bật **Đọc cả ghi chú**.
- **Từ đoạn vừa chép** gửi đoạn chữ mới nhất trong Nhớ tạm (tối đa 6.000 ký tự) và các việc đang mở. NamiBar cho xem đoạn chữ trước khi gửi.
- **Tự gợi ý mỗi sáng** hỏi một lần mỗi ngày, từ 5 giờ, khi NamiBar đang chạy. Nếu lỗi, thử tối đa ba lần. Mặc định tắt.
- Gợi ý chỉ thành công việc khi bạn chọn. Claude không được dùng công cụ nào và cuộc hỏi không lưu thành phiên.

## Bảng AI

- **Phiên AI** liệt kê các phiên Claude Code và Codex đang mở, kèm trạng thái đang làm, chờ bạn hoặc đã xong. Bấm một dòng để đưa cửa sổ của phiên đó ra trước. Phiên Codex không cho biết cửa sổ của mình nên có thể chỉ mở được ứng dụng Codex.
- Thanh báo khi một phiên Claude Code cần bạn, khi một phiên làm xong sau ít nhất 10 giây và khi hạn mức qua 80% hoặc 95%. Codex không công bố lúc cần bạn nên chỉ có báo làm xong.
- Hạn mức hiện theo cửa sổ 5 giờ và 7 ngày. NamiBar hỏi chính công cụ đã cài trên máy, không đọc mã đăng nhập.
- Codex chạy qua khóa API hoặc dịch vụ riêng (như Cockpit Tools): phiên và báo làm xong vẫn hiện bình thường. Hạn mức lấy từ số Codex ghi lại sau lượt chạy gần nhất. Nếu dịch vụ đó dùng chung nhiều tài khoản, đây là số của tài khoản vừa trả lời, không phải tổng. NamiBar chỉ đọc tên dịch vụ trong `config.toml`, không đọc khóa.
- Máy chủ thử và trình chạy kiểm thử do phiên AI mở nằm cuối danh sách, kể cả khi phiên đã đóng. Bấm **Dừng** hai lần để tắt. Mục này chỉ thấy những gì được mở khi NamiBar đang chạy.
- Khi chưa có phiên nào mở, bảng cho biết từng công cụ còn thiếu gì và nút để làm tiếp. **Đăng nhập** của Claude mở một cửa sổ đen và trình duyệt: bấm đồng ý trên trình duyệt là xong. Bản Claude Code đi kèm ứng dụng Claude cần đăng nhập riêng một lần.
- Không đọc được trò chuyện trên web claude.ai, ChatGPT, Gemini. Phiên và hạn mức của Gemini cũng chưa đọc được.
- Các nút **Claude**, **Duet**, **ChatGPT**, **Codex** mở ứng dụng đã cài, nếu chưa có thì mở trang web. Duet trên Windows chỉ có bản web.
- Đổi phím tắt, thứ phím tắt mở ra và tắt theo dõi trong **Cài đặt → Công việc & AI**.

## Google Calendar

- Bấm **Nối Google Calendar** ở đầu trang **Lịch**, rồi bấm **Mở trang**. Trên trang của Google: bấm tên lịch dưới **Chế độ cài đặt cho lịch của tôi**, bấm **Tích hợp lịch**, chép **Địa chỉ bí mật ở định dạng iCal**.
- Trong 10 phút sau khi bấm **Mở trang**, địa chỉ vừa chép được nối ngay. Quá thời gian đó thì bấm **Dán**.
- Tài khoản công ty hoặc trường học không thấy địa chỉ này thì có thể quản trị viên đã tắt chia sẻ lịch.
- Ai có địa chỉ này đều xem được lịch, nên chỉ dán vào NamiBar. NamiBar khóa địa chỉ bằng tài khoản Windows trước khi lưu, không hiện lại và không đưa vào mục **Nhớ tạm**. Nếu lỡ để lộ, bấm **Đặt lại** cạnh địa chỉ trong Google Calendar rồi dán địa chỉ mới.
- NamiBar chỉ đọc lịch, không sửa hay xóa. Bấm vào một lịch hẹn để mở ngày đó trong Google Calendar.
- Lịch được đọc lại 10 phút một lần. Google có thể đưa lịch hẹn mới ra địa chỉ này chậm hơn.
- Lịch hẹn không có thông báo nhắc và không được gửi cho Claude khi gợi ý việc.

## Công cụ

Bấm **Công cụ** ở chân Trang chủ. Không mục nào chạy nền khi chưa dùng. Không nhớ công cụ nằm ở đâu thì gõ tên vào ô tìm kiếm.

- **Đổi tệp**: chọn tệp hoặc lấy từ **Kệ tệp**, rồi bấm định dạng muốn đổi sang. Hỗ trợ Word, Excel, PowerPoint, PDF, ảnh, video và âm thanh. Nhiều ảnh đổi sang PDF sẽ ghép thành một tệp. **Ảnh nhẹ** thu ảnh về cạnh dài tối đa 1.920 điểm ảnh để gửi mail. Kết quả nằm cạnh tệp gốc, tệp gốc giữ nguyên. Tệp Office, và việc đổi PDF sang Word hoặc văn bản, cần Microsoft Office cài trên máy. Tệp không được gửi lên mạng.
- **Sổ tính**: mỗi dòng một phép tính, kết quả hiện bên phải, bấm vào để chép. Đặt tên rồi dùng lại ở dòng sau, ví dụ `đơn giá = 250000` rồi `đơn giá * 12`. Đổi đơn vị bằng `250 km sang dặm`. Nút **Chép chữ** đọc số tiền thành chữ. Dấu cộng mở sổ mới, tối đa sáu sổ, mỗi sổ 40 dòng, được lưu trên máy. Tỷ giá chỉ tải từ [Exchange Rate API](https://www.exchangerate-api.com) khi bấm **Lấy tỷ giá mới** và chỉ để tham khảo.
- **Sửa chữ**: chép một đoạn bằng Ctrl+C rồi chọn cách sửa, như đổi hoa thường, bỏ dấu, gộp một dòng hoặc bỏ dòng trùng. Kết quả được chép sẵn để dán. Hai nút **Dịch** mở Google Dịch trên trình duyệt với đoạn chữ đó, nên đoạn chữ được gửi tới Google. Đoạn quá dài thì nhấn Ctrl+V vào trang vừa mở.
- **Thêm**: các công cụ ít dùng hơn dưới đây.
  - **Giữ máy thức**: màn hình và máy không tự tắt cho tới khi tắt mục này hoặc thoát NamiBar.
  - **Dán lần lượt**: bật lên, chép lần lượt từng ô hoặc đoạn chữ, rồi mỗi lần **Ctrl+V** sẽ dán một mục theo đúng thứ tự đã chép. Dán hết thì tự tắt. **Bỏ qua** bỏ mục sắp dán. Chỉ nhận chữ, tối đa 200 mục, không ghi ra đĩa. Dán bằng chuột phải thì hàng không chuyển sang mục kế.
  - **Gõ tắt**: gõ chữ tắt rồi dấu cách để ra cả đoạn văn mẫu, ví dụ `;tk`. Tối đa 50 mục, mỗi mục 1.000 ký tự. NamiBar từ chối chữ tắt mà bộ gõ Telex hoặc VNI sẽ biến đổi. Phím chỉ được theo dõi khi mục này đang bật, và không có gì đã gõ được lưu lại. Phần mềm diệt virus có thể hỏi về việc theo dõi phím.
  - **Ghi âm**: ghi micro ra tệp M4A trong thư mục lưu video quay. Bật **Thu cả tiếng trên máy** khi họp trực tuyến. Trong lúc ghi, chấm đỏ trên thanh dùng để tạm dừng, lưu hoặc hủy.
  - **Lấy mã màu**: bấm một điểm trên màn hình để chép mã `#RRGGBB`. Phím mũi tên nhích từng điểm ảnh, Esc để hủy.
  - **Sắp xếp tệp**: đưa các tệp lẻ trong Tải xuống, Màn hình nền, Tài liệu hoặc thư mục tự chọn vào thư mục con theo loại, theo tháng sửa cuối, hoặc cả hai. Xem trước rồi mới bấm. Thư mục con, lối tắt, tệp ẩn và tệp đang tải dở giữ nguyên. Tệp trùng tên được thêm số, không ghi đè. **Hoàn tác** trả lại lượt gần nhất, cho tới khi thoát NamiBar. Thư mục của Windows và phần mềm bị từ chối.
  - **Chặn xao nhãng**: trong pha tập trung của Pomodoro, ứng dụng đã chọn tự thu nhỏ khi mở lên, không bị đóng. Thông báo có nút **Dùng 5 phút**. Ứng dụng Store chạy trong khung chung của Windows và ứng dụng chạy bằng quyền quản trị viên không chặn được.

Dán lần lượt và Gõ tắt không hoạt động trong ứng dụng chạy bằng quyền quản trị viên, vì Windows chặn.

**Video và âm thanh** được đổi bằng bộ mã hóa có sẵn của Windows, không phải tải thêm gì. Video đổi sang MP4, **Video nhẹ** (cạnh ngắn tối đa 720 điểm ảnh) hoặc lấy tiếng ra MP3. Âm thanh đổi sang MP3, M4A, WAV hoặc **Âm thanh nhẹ**. Nếu bản nén không nhẹ hơn tệp gốc, NamiBar báo và không tạo tệp. Một số định dạng như MKV hoặc OGG đọc được hay không là tùy bộ giải mã trên máy.

Trên **Kệ tệp**, bấm **Chọn**, chọn thẻ rồi bấm **Đổi tệp** hoặc **ZIP**. Kết quả nằm cạnh tệp gốc và được đặt thêm lên Kệ. ZIP nhận cả thư mục.

**Đổi tên** trên Kệ nhận một hoặc nhiều tệp, thư mục: tìm và thay chữ, đặt tên chung, thêm chữ trước hoặc sau, đánh số, thêm ngày, bỏ dấu tiếng Việt. Tên mới hiện sẵn trước khi bấm. Đuôi tệp được giữ, tệp trùng tên không bị ghi đè, tệp đang mở thì được báo lại. **Hoàn tác** trả lại tên cũ của lượt gần nhất, cho tới khi thoát NamiBar.

Nút **LAN QR** trên Kệ gửi và nhận tệp với điện thoại hoặc máy khác cùng Wi-Fi, qua trình duyệt, mỗi tệp gửi về máy tối đa 4 GB. Địa chỉ có mã ngẫu nhiên, chỉ máy có mã QR hoặc địa chỉ đầy đủ mới mở được. Dữ liệu đi trong mạng nội bộ và không mã hóa, nên tránh dùng ở Wi-Fi công cộng.

## Pin tai nghe

Tai nghe Bluetooth được báo sắp hết pin ở mức 20% và 10%. Các thiết bị khác theo ngưỡng trong **Cài đặt**, mục **Thiết bị**. Cũng ở đó có **Hiện pin khi mở hộp AirPods**, mặc định tắt vì cần nghe Bluetooth liên tục.

### Tai nghe Sony

WF-1000XM4, WF-1000XM5, WH-1000XM4, WH-1000XM5 và các máy Sony cùng giao thức có thẻ riêng ở trang **Thiết bị**: pin tai trái, tai phải, hộp sạc (dòng WF) hoặc một mức pin chung (dòng WH), kèm ba nút **Chống ồn**, **Xuyên âm**, **Tắt**. Để thấy trang này, bật **Đọc mức pin của thiết bị không dây** và **Trang Thiết bị** trong **Cài đặt**, mục **Thiết bị**. Công tắc **Tai nghe Sony** ở cùng mục tắt riêng phần này.

NamiBar chỉ mở đường điều khiển trong chốc lát mỗi 5 phút, và giữ thêm 20 giây sau khi bấm nút. Nếu app Sony trên điện thoại đang giữ đường này, thẻ có thể báo chưa nối được; mức pin chung do Windows cung cấp (nếu có) vẫn hiện. Tai nối bằng LE Audio chưa được hỗ trợ.

## Nhận thông báo từ chương trình khác

**Chủ đề taskbar** nằm trong **Cài đặt → Thông báo và HUD**. Chọn **Theo mùa** để hiện bông tuyết trong tháng 12 và hoa mai từ 23 tháng Chạp đến hết mùng 7 tháng Giêng âm lịch. Chọn **Giáng sinh** hoặc **Tết** để giữ chủ đề quanh năm. **Không** là mặc định, giữ nền cũ. Chủ đề chỉ áp dụng cho dải NamiBar khi bật **Hiện trên taskbar**.

**Màu dải taskbar** có bốn lựa chọn. Mặc định dùng nền theo chủ đề, Nord xanh lạnh, Mocha tím hồng và Tokyo Night xanh tím. Chọn màu riêng vẫn giữ hoa mai hoặc bông tuyết của chủ đề đang bật.

**Dải trên taskbar** nằm ngay cạnh đồng hồ Windows, hiện thông báo vừa tới, bài hoặc câu hát đang phát, phiên tập trung và việc sắp tới. Bấm vào để mở đúng trang, bấm chuột phải để mở menu. Dải chỉ dùng phần taskbar còn trống nên không che biểu tượng nào; khi taskbar hết chỗ, đặt dọc hoặc tự ẩn thì dải cũng ẩn. Tắt ở **Cài đặt**, mục **Thông báo và HUD**, công tắc **Hiện trên taskbar**.

Lệnh `NamiBar.exe notify` hiện thông báo trên thanh, có thể kèm nút và chờ câu trả lời:

```
NamiBar.exe notify "Sao lưu xong" "Ổ D" --level success
NamiBar.exe notify "Gửi báo cáo?" --action yes=Có --action no=Không --wait 60
```

Mã thoát: 0 đã gửi hoặc đã chọn nút, 1 bấm vào thông báo hoặc bỏ qua, 2 hết giờ chờ, 3 NamiBar chưa chạy, 4 sai cú pháp. Lệnh chỉ hoạt động trong cùng tài khoản Windows, không mở cổng mạng. Tắt ở **Cài đặt**, mục **Thông báo và HUD**.

## Ghi chú vào phiên AI

1. Bấm ô **AI** trên Trang chủ rồi chọn **Ghi chú**. Nhập hoặc dán tối đa 300 ký tự. Có thể chọn lại ghi chú đã lưu bằng nút **AI** khi ô nháp trống.
2. Chọn **Codex** hoặc **Claude Code**, tìm theo tên, thư mục dự án hoặc mã phiên trong tối đa 100 phiên gần đây. Dùng nút làm mới nếu vừa tạo phiên.
3. Chọn dòng đích rồi bấm **Xem trước**. Đối chiếu tên, dự án và sáu ký tự cuối mã phiên. Dùng con lăn nếu ghi chú dài. Enter không gửi.
4. Chỉ bấm nút xác nhận khi muốn chuyển nội dung. Khi giao nhận chưa được xác nhận, hãy kiểm tra phiên trước khi thử lại. Bản nháp chưa lưu chỉ giữ trong lần chạy hiện tại.

![Bộ chọn phiên với dữ liệu mẫu](docs/namibar/sessions.png)

**Codex** dùng [App Server](https://learn.chatgpt.com/docs/app-server) để đưa ghi chú vào ngữ cảnh của phiên đã chọn. Không khởi chạy lượt trả lời và không hiện bong bóng chat. Nên chọn phiên đang nghỉ. Phiên đang mở trong cửa sổ khác có thể cần mở lại trước lượt tiếp theo để nạp dữ liệu mới.

**Claude Code** dùng [CLI](https://code.claude.com/docs/en/cli-reference) trên máy, tiếp tục đúng mã phiên và yêu cầu hồi đáp ngắn với công cụ bị tắt. **Gửi Claude · 1 lượt** dùng hạn mức của tài khoản và có thể gửi ngữ cảnh cho nhà cung cấp theo cấu hình Claude. NamiBar chặn phiên Claude được nhận diện là đang mở. Danh sách phiên phụ thuộc vào công cụ cài trên máy và hồ sơ Windows hiện hành.

## Cài đặt nên biết

- **Chung** cho phép chọn trang mặc định, sắp xếp hoặc tắt từng trang. Tên của Trang chủ trong danh sách cài đặt là **Tổng quan**.
- **Giao diện** cho phép đổi vị trí, kích cỡ và hiệu ứng. Hồ sơ mới dùng kính lỏng và thanh nổi. Tỷ lệ mặc định là 150% khi cạnh dài của màn hình từ 3.600 pixel, các màn hình còn lại dùng 110%. Để khúc xạ nền, ứng dụng lấy mẫu vùng màn hình sau thanh ngay trên máy và yêu cầu Windows ẩn thanh khi chụp hoặc chia sẻ màn hình. Để thanh xuất hiện trong ảnh, bật **Thiết lập nhanh → Hiện khi chụp và chia sẻ màn hình**. Đây là chiều ngược lại của công tắc **Ẩn khi chụp và chia sẻ màn hình** trong Giao diện. Nếu tắt công tắc ẩn hoặc phần cứng không hỗ trợ, ứng dụng dùng nền kính khói. Cách hiển thị khi chia sẻ còn phụ thuộc ứng dụng họp.
- **Thông báo và HUD** có công tắc **Báo sao chép, ẩn nội dung**. Khi thanh đóng, thông báo chỉ cho biết vừa chép văn bản hay hình ảnh. Ứng dụng tôn trọng cờ loại trừ của clipboard. Cần tránh sao chép bí mật từ ứng dụng không đặt cờ này.
- **Quay/Chụp màn hình** hiển thị hai phím đang dùng. Khi tạo hồ sơ mới, NamiBar thử Ctrl+Alt+A để chụp ẩn thanh và Ctrl+Alt+S để chụp kèm thanh. Nếu bị chiếm, ứng dụng thử thêm Shift. Nếu cả hai lựa chọn cho một thao tác đều bận, phím đó để trống. Nút chụp trên Trang chủ vẫn dùng được.
- **OCR trên máy mới** cần tải gói Việt / Anh / Latin trong Quay/Chụp màn hình. Gói này được lưu riêng trong hồ sơ người dùng. Sau khi tải, OCR xử lý ảnh cục bộ.

![Thanh thu gọn và thông báo sao chép](docs/namibar/compact.png)

## Dữ liệu và phiên bản

NamiBar lưu thiết lập, công việc và ghi chú trong `%APPDATA%\NamiBar`. Bộ nhớ đệm và nhật ký ở `%LOCALAPPDATA%\NamiBar`. Mặc định lịch sử sao chép chỉ nằm trong bộ nhớ trong lúc chạy. Dữ liệu văn bản trong lịch sử giới hạn 16.000 ký tự mỗi mục. Cài đặt thời tiết, lấy lời nhạc trực tuyến, phản chiếu thông báo ứng dụng, tự khởi động cùng Windows và lưu lịch sử xuống đĩa đều tắt khi tạo hồ sơ.

Nếu thấy hai thanh cùng hiện, hãy thoát thanh còn lại ở khay hệ thống. NamiBar không tự tắt MuBar hay NotchNeik. Bản này không lấy bản cập nhật từ kho gốc.

Mã nền là [NotchNeik v2.2.3](https://github.com/toolbykien/NotchNeik/tree/v2.2.3) phát hành theo [MIT](https://github.com/toolbykien/NotchNeik/blob/v2.2.3/LICENSE). NamiBar dùng bộ vẽ Windows của dự án, không cần trình giả lập Android. Phần đổi tệp và máy tính dựa trên [PixelPerch](https://github.com/Rover1218/PixelPerch) (MIT). Cú pháp lệnh `notify` và cách đọc pin AirPods theo [QNotch](https://github.com/Somafet/qnotch) (MIT). Giao thức tai nghe Sony theo [Earshot](https://github.com/HellzYeahh/earshot) và [SonyHeadphonesClient](https://github.com/mos9527/SonyHeadphonesClient) (đều MIT). Ảnh minh họa được kết xuất từ mã giao diện bằng Direct2D với dữ liệu mẫu và nền cố định.

## Thông báo và toàn màn hình

- **Trả lời trên thông báo**: nút chuông ở Trang chủ mở danh sách thông báo gần đây. Thông báo có kèm ô trả lời của Windows thì trả lời được ngay tại đó. Ứng dụng không cho trả lời từ bên ngoài sẽ được báo rõ và chữ vừa gõ vẫn còn. Danh sách chỉ nằm trong RAM, nội dung không ghi vào nhật ký.
- **Gọi ra từ mép màn hình**: khi thanh đang ẩn vì ứng dụng toàn màn hình, để chuột nằm yên 0,3 giây ở mép có thanh thì thanh hiện ra, rời chuột thì ẩn lại. Tắt ở Cài đặt, Giao diện, Ẩn notch. Trò chơi chiếm độc quyền màn hình thì không hiện được.
