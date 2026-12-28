//! Logic thuần của notch, không gọi hàm hệ thống.
//!
//! Tổ chức theo từng miền:
//! - [`ui`]: hình học, giao diện, ngoại hình, hoạt ảnh và bố cục.
//! - [`media`]: phát nhạc, dòng thời gian và lời bài hát.
//! - [`productivity`]: tác vụ, lịch, Pomodoro, uống nước, kệ và bảng nhớ tạm.
//! - [`system`]: cài đặt, lưu trữ, i18n, cảnh báo và tiện ích bổ sung.
//! - [`devices`]: pin của các thiết bị không dây.
//! - [`capture`]: chụp màn hình, chú thích, trạng thái trình chỉnh sửa và phím tắt toàn cục.

pub mod capture;
pub mod devices;
pub mod media;
pub mod productivity;
pub mod system;
pub mod ui;

// Tái xuất ở gốc crate để giữ tương thích và đường dẫn ngắn trong toàn workspace.
pub use media::{lrc, lrclib, lyrics_cache, lyrics_lookup, netease, nowplaying, recognize, shazam, sponsorblock, timeline, urlenc};
pub use productivity::{
    agents, assist, calc, cliphist, convert, datetime, finder, gcal, lunar, money_words, notes, paste_queue, pomodoro, recur, rename,
    sheets, shelf, snippets, sorting, text_tools, todo, units, water,
};
pub use system::{
    activity, addon, alerts, app_notify, i18n, memo, notify, search_roots, settings, shell_app, store, sysnews, telemetry, toast_reply,
    updater, weather,
};
pub use ui::{
    edge, equalizer, frametime, geom, glass, glass_prefs, hdr, hover, look, lyrics_layout, mascot, music_layout, planner_layout, qrcode,
    rusty_skin, settings_layout, settings_theme, shelf_layout, spring, svgpath, textedit,
};
