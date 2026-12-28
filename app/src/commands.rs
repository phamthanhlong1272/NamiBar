//! Những yêu cầu mà các trang và menu gửi tới ứng dụng; `app.rs` sẽ thực thi chúng sau mỗi khung hình.

use crate::pages::PageKind;
use notchneik_core::agents::{AgentApp, ProcId};
use notchneik_core::datetime::Date;
use notchneik_core::pomodoro::Phase;
use notchneik_core::settings::AiTarget;
use notchneik_core::todo::{ListColor, Repeat};

/// Các lệnh gửi tới trình phát đang hoạt động.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MediaCmd {
    PlayPause,
    Next,
    Prev,
    /// Nhảy tới vị trí này, tính bằng giây.
    Seek(f64),
}

/// Các lệnh cho Pomodoro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PomodoroCmd {
    /// Bắt đầu hoặc tạm dừng.
    Toggle,
    /// Quay lại đầu pha hiện tại, ở trạng thái dừng.
    Reset,
    /// Chuyển sang pha này, ở trạng thái dừng.
    SetPhase(Phase),
    /// Điều chỉnh thời lượng pha hiện tại hoặc thời gian còn lại (tính bằng phút).
    Adjust(i32),
}

/// Các lệnh thao tác với tác vụ (`data.json`, `store.todo`).
#[derive(Clone, Debug, PartialEq)]
pub enum TodoCmd {
    /// Một tác vụ mới với tiêu đề này, trong ngày này hoặc ở mục "No date".
    Add {
        title: String,
        date: Option<Date>,
    },
    /// Đánh dấu hoàn thành (với tác vụ lặp: đánh dấu hôm nay và chuyển sang ngày kế tiếp).
    Check(u64),
    /// Mở lại; với tác vụ lặp, bỏ dấu hoàn thành của ngày đó (D68).
    Uncheck(u64, Date),
    SetTitle(u64, String),
    SetDate(u64, Option<Date>),
    /// Số phút tính từ nửa đêm, hoặc không có giờ.
    SetTime(u64, Option<u16>),
    SetNote(u64, String),
    SetRepeat(u64, Repeat),
    /// Báo lại ("Snooze") thông báo "Time's up": nhắc lại sau 10 phút.
    Snooze(u64),
    SetList(u64, u32),
    Delete(u64),
    /// Một danh sách mới với tên này cho tác vụ này; mở trình chỉnh sửa danh sách của nó.
    AddList {
        for_task: u64,
        name: String,
    },
    RenameList(u32, String),
    RecolorList(u32, ListColor),
    DeleteList(u32),
}

/// Gợi ý việc bằng Claude (`data.json`, `store.assist`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssistCmd {
    /// Hỏi hôm nay nên làm gì.
    Plan,
    /// Tách việc từ đoạn văn bản này.
    Split(String),
    Accept(u64),
    AcceptAll,
    Dismiss(u64),
    /// Tự hỏi mỗi sáng.
    SetDaily(bool),
    /// Cho đọc ghi chú đã lưu.
    SetNotes(bool),
    /// Chép tin nhắn này rồi mở Claude Duet.
    Duet(String),
}

/// Bảng AI: các phiên Claude Code và Codex trên máy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentCmd {
    Ask(crate::services::sessions::Provider, String),
    /// Bảng đang hiển thị: đọc dày hơn.
    Watching,
    /// Đọc lại hạn mức.
    Limits,
    /// Mở phần đăng nhập của Claude Code.
    SignIn,
    /// Mở trang tải ứng dụng Claude.
    GetClaude,
    /// Đưa cửa sổ của phiên này ra phía trước.
    Show(AgentApp, String),
    /// Dừng tiến trình này và các tiến trình con.
    Stop(ProcId),
    Open(AiTarget),
    SetWatch(bool),
    SetAlerts(bool),
    SetSound(bool),
}

/// Các lệnh thao tác với Shelf (`data.json`, `store.shelf`).
#[derive(Clone, Debug, PartialEq)]
pub enum ShelfCmd {
    /// Gỡ các thẻ này (không bao giờ đụng vào ổ đĩa).
    Remove(Vec<u64>),
    /// Làm trống Shelf.
    Clear,
    /// Mở tệp hoặc thư mục bằng ứng dụng mặc định của nó.
    Open(u64),
    /// Yêu cầu ảnh thu nhỏ của các đường dẫn này nếu chưa yêu cầu.
    WantThumbs(Vec<String>),
    /// Đổi định dạng các thẻ này ở bảng Công cụ.
    Convert(Vec<u64>),
    /// Nén các thẻ này thành một tệp ZIP.
    Zip(Vec<u64>),
    /// Mở bảng đổi tên cho các thẻ này.
    Rename(Vec<u64>),
    /// Kéo các thẻ này ra ngoài (thao tác kéo thả OLE dạng modal, D85).
    DragOut(Vec<u64>),
    /// Bật/tắt máy chủ LAN Drop và mã QR ngay trong Shelf.
    ToggleLanDrop,
    /// Sao chép địa chỉ URL LAN Drop vào bảng nhớ tạm.
    CopyLanUrl,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    SaveSettings,
    /// Câu trả lời cho "Khởi động NotchNeik cùng Windows?" (D148).
    AnswerAutostart(bool),
    /// Trang Clipboard (D142).
    Clip(ClipCmd),
    /// Ghi chú nhanh & Bookmarks.
    Note(NoteCmd),
    /// Yêu cầu một lượt đọc mức pin mới của các thiết bị.
    RefreshDevices,
    /// Đổi chế độ chống ồn của một tai nghe Sony.
    SonyNoise(notchneik_core::devices::DeviceId, notchneik_core::devices::sony::NoiseMode),
    /// Làm mới dữ liệu Thời tiết ngay lập tức.
    RefreshWeather,
    /// Tạm dừng / tiếp tục quay video màn hình.
    RecordTogglePause,
    /// Dừng quay video và lưu lên Kệ tệp.
    RecordStop,
    /// Hủy bản quay video đang chạy và xóa tệp tạm.
    RecordCancel,
    /// Bắt đầu thu 5s âm thanh hệ thống để nhận diện bài hát.
    RecognizeSong,
    /// Đóng thẻ kết quả nhận diện bài hát.
    DismissRecognizedSong,
    /// Sao chép một đoạn văn bản vào clipboard.
    CopyText(String),
    /// Mở đường dẫn URL bằng trình duyệt mặc định.
    OpenUrl(String),
    /// Gửi tới trình phát đang hoạt động.
    Media(MediaCmd),
    /// Đưa cửa sổ của ứng dụng đang phát nhạc ra phía trước (D159).
    ShowMediaWindow,
    /// Âm lượng chính, 0..=1.
    SetVolume(f32),
    /// Tắt tiếng (true) hoặc bỏ tắt tiếng âm lượng chính.
    SetMute(bool),
    /// Bật/tắt `settings.lyrics_mode` và lưu lại.
    ToggleLyricsMode,
    #[allow(dead_code)] // được sử dụng bởi To-do, Nước và Shelf
    SaveStore,
    SetAutostart(bool),
    SetPage(PageKind),
    /// Hide the bar before opening the region picker and its OCR tools.
    StartCapture,
    QuickTimer(Option<u32>),
    Mixer(crate::services::mixer::Action),
    DisplayLevel(Option<u8>),
    SettingsSection(crate::settings_window::Section),
    QuickOption(crate::pages::controls::OptionKey),
    ViewClip(u64),
    ExportShot(u64, bool, u32),
    OpenCapture,
    DismissCapture,
    ShowConfig,
    SystemSettings(crate::shell::WindowsSettings),
    LoadSessions(crate::services::sessions::Provider),
    SendNote(crate::services::sessions::Session, String),
    Pomodoro(PomodoroCmd),
    /// Ghi nhận một ngụm `settings.water.sip_ml` ngay bây giờ.
    Drink,
    /// Bớt tối đa `settings.water.sip_ml` khỏi nhật ký hôm nay (phòng trường hợp bấm nhầm).
    Undrink,
    /// Bật hoặc tắt lời nhắc uống nước và lưu cài đặt.
    SetWaterReminders(bool),
    Todo(TodoCmd),
    Assist(AssistCmd),
    /// Bảng AI.
    Agents(AgentCmd),
    Shelf(ShelfCmd),
    Search(SearchCmd),
    /// Mở trình lập kế hoạch, kèm tác vụ này trong trình chỉnh sửa nếu có.
    OpenPlanner(Option<u64>),
    /// Mở ngày này trong Google Calendar trên trình duyệt.
    OpenCalendarDay(notchneik_core::datetime::Date),
    /// Mở Cài đặt ở mục Google Calendar.
    SetUpCalendar,
    /// Mở cửa sổ cài đặt (nút bánh răng ở tiêu đề; D106).
    OpenSettings,
    /// Đóng trình lập kế hoạch và quay lại trang To-do.
    ClosePlanner,
    /// Ghim hoặc bỏ ghim notch để giữ luôn mở.
    TogglePin,
    /// Trả lời thông báo của chương trình khác.
    Notice(NoticeCmd),
    /// Bảng Công cụ trên Trang chủ.
    Tool(ToolCmd),
    Quit,
}

/// Các lệnh của trang Tìm kiếm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchCmd {
    SwitchWindow(isize, u32),
    /// Bật tìm kiếm và bắt đầu lập danh sách tệp.
    Enable,
    /// Tìm chữ này trong nhóm này.
    Query(crate::services::search::Query),
    /// Mở tệp, thư mục hoặc ứng dụng.
    Open {
        id: u64,
        path: String,
    },
    /// Mở thư mục chứa và chọn sẵn tệp.
    Reveal {
        id: u64,
        path: String,
    },
    /// Đưa tệp lên Kệ tệp.
    ToShelf(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoticeCmd {
    /// Bấm nút thứ mấy.
    Choose(usize),
    /// Bấm vào thân thông báo: mở liên kết nếu có, rồi đóng.
    Press,
    /// Mở danh sách thông báo tại mục này, con trỏ sẵn trong ô trả lời.
    Open(u64),
    /// Gửi câu trả lời cho ứng dụng đã gửi thông báo.
    Reply(u64, String),
    /// Mở ứng dụng đã gửi thông báo.
    Launch(u64),
    /// Bỏ một thông báo khỏi danh sách, hoặc bỏ hết.
    Forget(Option<u64>),
}

/// Các thao tác của bảng Công cụ.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolCmd {
    /// Chọn tệp để đổi bằng hộp thoại của Windows.
    Pick,
    /// Lấy các tệp đang ở trên Kệ.
    FromShelf,
    /// Đổi các tệp đã chọn sang định dạng này.
    Start(notchneik_core::convert::To),
    Stop,
    /// Mở tệp kết quả hoặc thư mục chứa nó.
    Open(String),
    Copy(String),
    CopyAnswer(notchneik_core::calc::Value),
    FetchRates,
    /// Mở Google Dịch với chữ này; `&str` là ngôn ngữ đích.
    Translate(String, &'static str),
    /// Ghi âm micro; `true`: cả tiếng phát trên máy.
    RecordVoice(bool),
    /// Giữ máy và màn hình không tự tắt cho tới khi bấm lại hoặc thoát.
    KeepAwake(bool),
    /// Đổi tên theo công thức đang nhập.
    Rename,
    /// Trả lại tên cũ của lượt đổi tên gần nhất.
    UndoRename,
    /// Bật hoặc tắt dán lần lượt.
    PasteQueue(bool),
    /// Bỏ mục sắp dán.
    SkipQueued,
    /// Bật hoặc tắt gõ tắt.
    Snippets(bool),
    /// Danh sách gõ tắt vừa thay đổi.
    SnippetsChanged,
    /// Lấy mã màu một điểm trên màn hình.
    PickColor,
    /// Mở bảng Công cụ ở trang này.
    Show(crate::pages::tools::Tab),
    /// Mở bảng điều khiển.
    ShowControls,
    /// Mở chỗ chọn số phút hẹn giờ trên Trang chủ.
    ShowTimer,
    /// Mở bảng Sắp xếp tệp.
    OpenSort,
    /// Đọc thư mục này để xem trước.
    LookIn(crate::services::sorting::Place),
    /// Xếp tệp như đang xem trước.
    Sort,
    UndoSort,
    /// Mở bảng Chặn xao nhãng.
    OpenFocus,
    /// Lưu danh sách ứng dụng bị thu nhỏ khi tập trung.
    SetFocus(notchneik_core::settings::PomodoroSettings),
}

/// Các thao tác cho Ghi chú nhanh & Bookmarks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteCmd {
    Add(String),
    TogglePin(u64),
    Remove(u64),
    OpenUrl(String),
    Copy(String),
    DragOut(String),
}

/// Các thao tác mà trang Clipboard yêu cầu (D142).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipCmd {
    /// Sao chép lại một mục.
    Copy(u64),
    CopyOneLine(u64),
    /// Ghim hoặc bỏ ghim mục đó.
    Pin(u64, bool),
    Remove(u64),
    /// Xóa các mục chưa được ghim.
    Clear,
    /// Kéo mục (văn bản hoặc ảnh) ra ngoài ứng dụng khác qua OLE.
    DragOut(u64),
}
