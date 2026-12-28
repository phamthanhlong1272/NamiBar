use super::*;
use notchneik_core::settings::{SCALE_MAX, SCALE_MIN};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKey {
    Anchor(notchneik_core::settings::NotchAnchor),
    Offset(i32),
    /// Bước 5% của kích thước notch.
    Size(i32),
    Title,
    Disc,
    Tint,
    ClosedLyrics,
    Online,
    Notices,
    App,
    Message,
    Copied,
    Volume,
    Headphones,
    Network,
    Power,
    Ram,
    AppOpen,
    Mic,
    FullScreen,
    /// Trang chủ đầy đủ hoặc gọn.
    HomeFull,
    Capture,
}

impl OptionKey {
    pub fn apply(self, s: &mut Settings) {
        match self {
            Self::Anchor(anchor) => {
                s.anchor = anchor;
                s.offset_x = 0;
                s.offset_y = 0;
                if anchor.row() != 0 {
                    s.shape = notchneik_core::settings::NotchShape::Floating;
                }
            }
            Self::Offset(diff) => s.lyrics_sync_offset = (s.lyrics_sync_offset + diff).clamp(-50, 50),
            Self::Size(step) => {
                let pct = (s.scale * 100.0).round() + step as f32 * 5.0;
                s.scale = (pct / 100.0).clamp(SCALE_MIN, SCALE_MAX);
            }
            Self::Title => {
                s.closed_song_title = !s.closed_song_title;
                if s.closed_song_title {
                    s.disc_only = false;
                    s.closed_lyrics = false;
                }
            }
            Self::Disc => {
                s.disc_only = !s.disc_only;
                if s.disc_only {
                    s.closed_song_title = false;
                    s.closed_lyrics = false;
                }
            }
            Self::Tint => s.cover_tint = !s.cover_tint,
            Self::ClosedLyrics => {
                s.closed_lyrics = !s.closed_lyrics;
                if s.closed_lyrics {
                    s.closed_song_title = false;
                    s.disc_only = false;
                }
            }
            Self::Online => s.lyrics_online = !s.lyrics_online,
            Self::Notices => s.notices.app_notifications = !s.notices.app_notifications,
            Self::App => s.notices.show_app = !s.notices.show_app,
            Self::Message => s.notices.show_message = !s.notices.show_message,
            Self::Copied => s.huds.copied = !s.huds.copied,
            Self::Volume => s.huds.volume = !s.huds.volume,
            Self::Headphones => s.notices.headphones = !s.notices.headphones,
            Self::Network => s.notices.network = !s.notices.network,
            Self::AppOpen => s.notices.app_open = !s.notices.app_open,
            Self::Ram => s.notices.ram = !s.notices.ram,
            Self::Mic => s.notices.mic = !s.notices.mic,
            Self::Power => s.notices.charger = !s.notices.charger,
            Self::FullScreen => s.hide_fullscreen = !s.hide_fullscreen,
            Self::Capture => s.hide_in_capture = !s.hide_in_capture,
            Self::HomeFull => s.home_full = !s.home_full,
        }
    }
}

pub fn notice(s: &Settings, id: u64, n: notchneik_core::app_notify::AppNotice) -> PeekKind {
    let (app, title, body) = (n.app, n.title, n.body);
    let show = s.notices.show_message;
    PeekKind::AppNotice {
        app: if s.notices.show_app { app } else { String::new() },
        title: if show && !title.is_empty() {
            title
        } else {
            t!("New notification", "Có thông báo mới").into()
        },
        body: if show { body } else { String::new() },
        id,
        reply: n.reply.is_some(),
    }
}

fn goto(st: &mut AppState, section: Section, top: f32) {
    if st.ui.controls.go_to == Some(section) {
        st.ui.controls.scroll[1] = top;
        st.ui.controls.go_to = None;
    }
}

/// Một dòng có nút trừ và cộng quanh giá trị; trả về -1 hoặc 1 khi bấm.
fn stepper(ui: &mut Ui, key: &str, r: Rect, glyph: Icon, label: &str, value: &str) -> Option<i32> {
    icon(ui, glyph, r.x + 19.0, r.center().y, 16.0, blue(ui));
    ui.c.text(label, Rect::new(r.x + 37.0, r.y, r.w - 178.0, r.h), &TextStyle::new(13.3));
    let mut out = None;
    for (i, diff) in [-1, 1].into_iter().enumerate() {
        let b = Rect::new(r.right() - 134.0 + i as f32 * 95.0, r.y + 1.0, 34.0, 34.0);
        ui.c.fill_circle(b.center(), 15.0, Color::white(0.075));
        let glyph = if diff > 0 { Icon::Plus } else { Icon::Minus };
        if ui.icon_button(wid_n(key, i as u64), b, glyph, palette::TEXT, 15.0).clicked {
            out = Some(diff);
        }
    }
    ui.c.text(value, Rect::new(r.right() - 100.0, r.y, 61.0, r.h), &font(13.0).tabular().center());
    out
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, x: f32, mut y: f32, w: f32) -> f32 {
    let start = y;
    let row = |top: f32| Rect::new(x + 6.0, top, w - 12.0, 36.0);
    let group = |ui: &mut Ui, top: f32, n: usize, title: &str| {
        card(ui, Rect::new(x, top, w, 44.0 + n as f32 * 36.0));
        caption(ui, Rect::new(x + 17.0, top + 6.0, w - 34.0, 26.0), title);
    };
    group(ui, y, 6, t!("Bar position & size", "Vị trí và cỡ NamiBar"));
    let cell_w = (w - 32.0) / 3.0;
    for (i, anchor) in notchneik_core::settings::NotchAnchor::ALL.into_iter().enumerate() {
        let item = Rect::new(
            x + 10.0 + (i % 3) as f32 * (cell_w + 6.0),
            y + 35.0 + (i / 3) as f32 * 38.0,
            cell_w,
            33.0,
        );
        let a = blue(ui);
        let active = anchor == st.settings.anchor;
        if ui
            .pill_button(
                wid_n("prefs.anchor", i as u64),
                item,
                anchor.label(),
                None,
                if active { a.with_alpha(0.20) } else { Color::white(0.06) },
                if active { a } else { palette::TEXT },
            )
            .clicked
        {
            st.cmd(Command::QuickOption(OptionKey::Anchor(anchor)));
        }
        if active {
            ui.c.stroke_rrect(item.inset(0.5, 0.5), 16.0, a.with_alpha(0.55), 1.0);
        }
    }
    ui.c.text(
        t!("Drag the Home logo to fine-tune", "Kéo logo ở Trang chủ để đặt vị trí tùy ý"),
        Rect::new(x + 9.0, y + 148.0, w - 18.0, 31.0),
        &dim().center(),
    );
    let r = row(y + 182.0);
    let size = notchneik_core::i18n::percent((st.settings.scale * 100.0).round() as u32);
    if let Some(step) = stepper(ui, "prefs.size", r, Icon::Sliders, t!("Text & bar size", "Cỡ chữ và thanh"), &size) {
        st.cmd(Command::QuickOption(OptionKey::Size(step)));
    }
    if toggle(
        ui,
        "prefs.capture",
        row(y + 218.0),
        Icon::Monitor,
        t!("Show in screenshots & sharing", "Hiện khi chụp và chia sẻ màn hình"),
        !st.settings.hide_in_capture,
    ) {
        st.cmd(Command::QuickOption(OptionKey::Capture));
    }
    y += 270.0;
    goto(st, Section::Music, y - start);
    group(ui, y, 7, t!("Music & lyrics", "Nhạc và lời bài hát"));
    y += 35.0;
    let offset = format!("{:.1} s", st.settings.lyrics_sync_offset as f32 * 0.1);
    if let Some(step) = stepper(ui, "prefs.offset", row(y), Icon::Timer, t!("Lyrics offset", "Độ lệch lời"), &offset) {
        st.cmd(Command::QuickOption(OptionKey::Offset(step)));
    }
    y += 36.0;
    let s = &st.settings;
    for (key, glyph, label, on, cmd) in [
        (
            "prefs.title",
            Icon::Music,
            t!("Song title only", "Chỉ hiện tên bài"),
            s.closed_song_title,
            OptionKey::Title,
        ),
        (
            "prefs.disc",
            Icon::Circle,
            t!("Record only", "Chỉ hiện đĩa nhạc"),
            s.disc_only,
            OptionKey::Disc,
        ),
        (
            "prefs.tint",
            Icon::Palette,
            t!("Use cover colors", "Nền theo màu ảnh bìa"),
            s.cover_tint,
            OptionKey::Tint,
        ),
        (
            "prefs.lyrics",
            Icon::Lyrics,
            t!("Lyrics on compact bar", "Lời nhạc trên thanh thu gọn"),
            s.closed_lyrics,
            OptionKey::ClosedLyrics,
        ),
        (
            "prefs.online",
            Icon::Cloud,
            t!("Look up lyrics online", "Tra lời bài hát trực tuyến"),
            s.lyrics_online,
            OptionKey::Online,
        ),
    ] {
        if toggle(ui, key, row(y), glyph, label, on) {
            st.cmds.push(Command::QuickOption(cmd));
        }
        y += 36.0;
    }
    if link(
        ui,
        "prefs.mascot",
        row(y),
        Icon::Face,
        t!("Mascot & animation", "Linh vật và chuyển động"),
    ) {
        st.cmd(Command::SettingsSection(Section::Mascot));
    }
    y += 55.0;
    goto(st, Section::Notices, y - start);
    group(ui, y, 5, t!("Notifications", "Thông báo"));
    y += 35.0;
    let s = &st.settings;
    for (key, glyph, label, on, cmd) in [
        (
            "prefs.notices",
            Icon::Bell,
            t!("Mirror app notifications", "Hiện thông báo ứng dụng"),
            s.notices.app_notifications,
            OptionKey::Notices,
        ),
        (
            "prefs.app",
            Icon::Grid,
            t!("Show app name", "Hiện tên ứng dụng"),
            s.notices.show_app,
            OptionKey::App,
        ),
        (
            "prefs.message",
            Icon::Bubble,
            t!("Show message preview", "Hiện nội dung tin nhắn"),
            s.notices.show_message,
            OptionKey::Message,
        ),
        (
            "prefs.fullscreen",
            Icon::Expand,
            t!("Hide during full screen", "Ẩn khi trình chiếu toàn màn hình"),
            s.hide_fullscreen,
            OptionKey::FullScreen,
        ),
    ] {
        if toggle(ui, key, row(y), glyph, label, on) {
            st.cmds.push(Command::QuickOption(cmd));
        }
        y += 36.0;
    }
    if link(
        ui,
        "prefs.test",
        row(y),
        Icon::Play,
        t!("Preview notification", "Xem thử thông báo"),
    ) {
        st.ui.controls.sample = Some(notice(
            &st.settings,
            0,
            notchneik_core::app_notify::AppNotice {
                app: t!("Calendar", "Lịch").into(),
                title: t!("Team meeting", "Họp nhóm").into(),
                body: t!("Starts in 10 minutes", "Bắt đầu sau 10 phút").into(),
                ..Default::default()
            },
        ));
    }
    y += 55.0;
    goto(st, Section::Devices, y - start);
    group(ui, y, 11, t!("System & headphones", "Báo của máy và tai nghe"));
    y += 35.0;
    let s = &st.settings;
    for (key, glyph, label, on, cmd) in [
        (
            "prefs.launched",
            Icon::Grid,
            t!("New app opened", "Báo khi mở ứng dụng mới"),
            s.notices.app_open,
            OptionKey::AppOpen,
        ),
        (
            "prefs.ram",
            Icon::Activity,
            t!("High RAM use · 90%", "Cảnh báo RAM cao · 90%"),
            s.notices.ram,
            OptionKey::Ram,
        ),
        (
            "prefs.mic",
            Icon::Mic,
            t!("Mic mute status", "Báo khi bật hoặc tắt mic"),
            s.notices.mic,
            OptionKey::Mic,
        ),
        (
            "prefs.power",
            Icon::Battery,
            t!("Power & charging", "Pin và nguồn điện"),
            s.notices.charger,
            OptionKey::Power,
        ),
        (
            "prefs.net",
            Icon::Wifi,
            t!("Network status", "Trạng thái mạng"),
            s.notices.network,
            OptionKey::Network,
        ),
        (
            "prefs.volume",
            Icon::Volume,
            t!("Volume on bar", "Báo âm lượng trên thanh"),
            s.huds.volume,
            OptionKey::Volume,
        ),
        (
            "prefs.copy",
            Icon::Copy,
            t!("Copy & capture alerts", "Báo khi chép và chụp ảnh"),
            s.huds.copied,
            OptionKey::Copied,
        ),
        (
            "prefs.phones",
            Icon::Headphones,
            t!("Headphone connection", "Kết nối tai nghe"),
            s.notices.headphones,
            OptionKey::Headphones,
        ),
    ] {
        if toggle(ui, key, row(y), glyph, label, on) {
            st.cmds.push(Command::QuickOption(cmd));
        }
        y += 36.0;
    }
    if link(ui, "prefs.testram", row(y), Icon::Play, t!("Preview RAM alert", "Thử cảnh báo RAM")) {
        st.ui.controls.sample = Some(PeekKind::Memory {
            percent: 93,
            free_mb: 2240,
        });
    }
    y += 36.0;
    if link(
        ui,
        "prefs.testhead",
        row(y),
        Icon::Play,
        t!("Preview headphone popup", "Thử thông báo tai nghe"),
    ) {
        st.ui.controls.sample = Some(PeekKind::Headphones {
            name: t!("Demo headphones", "Tai nghe mẫu").into(),
            battery: Some(85),
            levels: String::new(),
        });
    }
    y += 36.0;
    if link(
        ui,
        "prefs.devices",
        row(y),
        Icon::Bluetooth,
        t!("Device battery settings", "Cài đặt pin thiết bị"),
    ) {
        st.cmd(Command::SettingsSection(Section::Devices));
    }
    y += 55.0;
    group(ui, y, 5, t!("More settings", "Cài đặt khác"));
    y += 35.0;
    for (i, (glyph, label, cmd)) in [
        (
            Icon::Timer,
            t!("Focus & breaks", "Tập trung và nghỉ"),
            Command::SettingsSection(Section::Pomodoro),
        ),
        (
            Icon::Camera,
            t!("Screen capture & OCR", "Chụp màn hình và OCR"),
            Command::SettingsSection(Section::Capture),
        ),
        (
            Icon::Bell,
            t!("Notifications and HUD", "Thông báo và HUD"),
            Command::SettingsSection(Section::Notices),
        ),
        (Icon::File, t!("Open settings file", "Mở tệp cài đặt"), Command::ShowConfig),
        (Icon::Gear, t!("All settings", "Tất cả cài đặt"), Command::OpenSettings),
    ]
    .into_iter()
    .enumerate()
    {
        if link(ui, &format!("prefs.other.{i}"), row(y), glyph, label) {
            st.cmd(cmd);
        }
        y += 36.0;
    }
    y + 9.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_redacts_title_body_and_source_before_display() {
        let mut s = crate::app::office_defaults();
        OptionKey::App.apply(&mut s);
        OptionKey::Message.apply(&mut s);
        let peek = notice(
            &s,
            1,
            notchneik_core::app_notify::AppNotice {
                app: "PrivateApp".into(),
                title: "PrivateName".into(),
                body: "PrivateBody".into(),
                ..Default::default()
            },
        );
        assert!(!format!("{peek:?}").contains("Private"));
        assert!(!s.notices.app_notifications);
    }
    #[test]
    fn modes_are_exclusive_and_timing_is_bounded() {
        use notchneik_core::settings::SCALE_DEFAULT;
        let mut s = crate::app::office_defaults();
        OptionKey::Disc.apply(&mut s);
        assert!(s.disc_only);
        OptionKey::Title.apply(&mut s);
        assert!(!s.disc_only && s.closed_song_title);
        OptionKey::ClosedLyrics.apply(&mut s);
        assert!(s.closed_lyrics && !s.closed_song_title);
        for _ in 0..60 {
            OptionKey::Offset(1).apply(&mut s);
        }
        assert_eq!(s.lyrics_sync_offset, 50);
        s.scale = SCALE_DEFAULT;
        OptionKey::Size(1).apply(&mut s);
        assert_eq!(s.scale, 1.15);
        for _ in 0..30 {
            OptionKey::Size(1).apply(&mut s);
        }
        assert_eq!(s.scale, SCALE_MAX);
        assert!(!s.lyrics_online);
    }
}
