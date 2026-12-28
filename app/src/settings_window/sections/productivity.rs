//! Các mục Nhạc, Pomodoro, Nước và Công việc.

use super::*;
use crate::settings_window::{CalendarPanel, SettingsAction};
use crate::state::CalStatus;
use crate::ui::PillStyle;
use notchneik_core::todo::fmt_time;

pub(super) fn music(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, s: &mut Settings) {
    let rows = p.card(ui, ctl, &[RowKind::TwoLine, RowKind::TwoLine, RowKind::TwoLine, RowKind::TwoLine]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.lyrics",
        None,
        t!("Lyrics", "Lời bài hát"),
        Some(t!(
            "Synced lyrics on the Music page",
            "Hiển thị lời bài hát đồng bộ trên trang Nhạc"
        )),
        &mut s.lyrics_mode,
    );
    switch_row(
        ui,
        ctl,
        rows[1],
        "set.lyrics_sb",
        None,
        t!(
            "YouTube MV auto-sync (SponsorBlock)",
            "Tự căn chỉnh intro MV YouTube (SponsorBlock)"
        ),
        Some(t!(
            "Shifts studio timestamps past MV intros and dialogue",
            "Dịch mốc lời bài hát qua đoạn mở đầu và hội thoại MV"
        )),
        &mut s.lyrics_sponsorblock,
    );
    switch_row(
        ui,
        ctl,
        rows[2],
        "set.lyrics_netease",
        None,
        t!("NetEase Cloud Music fallback", "Nguồn dự phòng NetEase Cloud Music"),
        Some(t!(
            "Word-timed YRC and CJK lyrics when LRCLIB misses",
            "Hỗ trợ YRC từng từ và nhạc CJK khi LRCLIB không có"
        )),
        &mut s.lyrics_netease,
    );
    switch_row(
        ui,
        ctl,
        rows[3],
        "set.lyrics_trans",
        None,
        t!("Show bilingual translation", "Hiển thị bản dịch song ngữ"),
        Some(t!(
            "Shows translated line beneath each synced lyric",
            "Hiện dòng dịch ngay dưới câu hát chính nếu có"
        )),
        &mut s.lyrics_translation,
    );
    p.note(
        ui,
        ctl,
        t!(
            "Lyrics lookup sends track metadata to LRCLIB, optional NetEase fallback, and a 4-hex SHA-256 prefix to SponsorBlock for YouTube MVs.",
            "Tìm lời gửi siêu dữ liệu bài hát tới LRCLIB, nguồn dự phòng NetEase tùy chọn, và tiền tố SHA-256 4 ký tự tới SponsorBlock cho MV YouTube."
        ),
    );
    // Khi không có cả trang lẫn bộ cân bằng âm thanh thì không ai xem thứ đang phát: ảnh thu nhỏ
    // không thể hiện ra, nên hàng của nó cũng ẩn (D161).
    let thumb = s.pages.music || s.equalizer || s.closed_song_title || s.closed_lyrics;
    let rows = p.card(ui, ctl, &[RowKind::Plain; 2][..if thumb { 2 } else { 1 }]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.equalizer",
        None,
        t!("Equalizer on the closed notch", "Bộ cân bằng âm thanh khi đóng"),
        None,
        &mut s.equalizer,
    );
    if thumb {
        switch_row(
            ui,
            ctl,
            rows[1],
            "set.video_thumb",
            None,
            t!("Video thumbnail on the closed notch", "Hình thu nhỏ video khi đóng"),
            None,
            &mut s.video_thumb,
        );
    }
    let rows = p.card(ui, ctl, &[RowKind::TwoLine, RowKind::TwoLine]);
    let prev_title = s.closed_song_title;
    let prev_lyrics = s.closed_lyrics;
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.closed_song_title",
        Some((Icon::Music, palette::AURORA_CYAN)),
        t!("Show song title while playing", "Hiển thị tên bài hát khi phát nhạc"),
        Some(t!(
            "Replaces date and clock on the closed notch",
            "Thay cho ngày tháng và đồng hồ trên notch đóng"
        )),
        &mut s.closed_song_title,
    );
    switch_row(
        ui,
        ctl,
        rows[1],
        "set.closed_lyrics",
        Some((Icon::Lyrics, palette::AURORA_VIOLET)),
        t!("Live lyrics on closed notch", "Lời bài hát trực tiếp trên notch đóng"),
        Some(t!(
            "Shows the current lyric line live while playing",
            "Hiển thị câu hát theo thời gian thực khi phát nhạc"
        )),
        &mut s.closed_lyrics,
    );
    if !prev_title && s.closed_song_title {
        s.closed_lyrics = false;
    } else if !prev_lyrics && s.closed_lyrics {
        s.closed_song_title = false;
    }
    let rows = p.card(ui, ctl, &[RowKind::TwoLine]);
    let border_sub = if s.music_border_width <= 0.05 {
        t!("Off", "Tắt").to_string()
    } else {
        format!("{:.1} dp", s.music_border_width)
    };
    let slot = row(
        ui,
        rows[0],
        None,
        t!("Music border width", "Độ dày viền khi phát nhạc"),
        Some(&border_sub),
        SLIDER_W,
        ctl.c(),
    );
    if let Some(v) = slider(
        ui,
        ctl,
        wid("set.music_border"),
        slot,
        s.music_border_width,
        (
            notchneik_core::settings::MUSIC_BORDER_MIN,
            notchneik_core::settings::MUSIC_BORDER_MAX,
            0.5,
        ),
    ) {
        s.music_border_width = (v * 10.0).round() / 10.0;
    }
    let rows = p.card(ui, ctl, &[RowKind::TwoLine]);
    let offset = s
        .lyrics_sync_offset
        .clamp(notchneik_core::settings::LYRICS_SYNC_MIN, notchneik_core::settings::LYRICS_SYNC_MAX);
    let sec_f64 = offset as f64 * notchneik_core::settings::LYRICS_SYNC_STEP_S;
    let sec_f32 = if offset == 0 { 0.0 } else { sec_f64 as f32 };
    let sync_sub = if offset == 0 {
        t!("0.0 s · Default (±5.0 s max)", "0.0 s · Mặc định (tối đa ±5.0 s)").to_string()
    } else if offset < 0 {
        notchneik_core::tf!("{:+.1} s · Lyrics will appear earlier", "{:+.1} s · Lời sẽ hiện sớm hơn", sec_f64)
    } else {
        notchneik_core::tf!("{:+.1} s · Lyrics will appear later", "{:+.1} s · Lời sẽ hiện muộn hơn", sec_f64)
    };
    let slot = row(
        ui,
        rows[0],
        None,
        t!("Lyrics sync offset", "Bù độ trễ lời bài hát"),
        Some(&sync_sub),
        SLIDER_W + 96.0,
        ctl.c(),
    );
    let step_btn_w = 36.0;
    let zero_btn_w = 24.0;
    let gap = 4.0;
    let slider_slot = Rect::new(
        slot.x,
        slot.y,
        (slot.w - (step_btn_w * 2.0 + zero_btn_w + gap * 3.0)).max(140.0),
        slot.h,
    );
    if let Some(v) = slider(ui, ctl, wid("set.lyrics_sync"), slider_slot, sec_f32, (-5.0, 5.0, 0.1)) {
        s.lyrics_sync_offset = ((v / notchneik_core::settings::LYRICS_SYNC_STEP_S as f32).round() as i32)
            .clamp(notchneik_core::settings::LYRICS_SYNC_MIN, notchneik_core::settings::LYRICS_SYNC_MAX);
    }
    let bx0 = slider_slot.right() + gap;
    let by = slot.center().y - 11.0;
    if ui
        .pill(
            wid("set.lyrics_sync.m"),
            Rect::new(bx0, by, step_btn_w, 22.0),
            "−0.1",
            None,
            PillStyle::Neutral,
        )
        .clicked
    {
        s.lyrics_sync_offset = (offset - 1).clamp(notchneik_core::settings::LYRICS_SYNC_MIN, notchneik_core::settings::LYRICS_SYNC_MAX);
    }
    if ui
        .pill(
            wid("set.lyrics_sync.z"),
            Rect::new(bx0 + step_btn_w + gap, by, zero_btn_w, 22.0),
            "0",
            None,
            PillStyle::Neutral,
        )
        .clicked
    {
        s.lyrics_sync_offset = 0;
    }
    if ui
        .pill(
            wid("set.lyrics_sync.p"),
            Rect::new(bx0 + step_btn_w + gap + zero_btn_w + gap, by, step_btn_w, 22.0),
            "+0.1",
            None,
            PillStyle::Neutral,
        )
        .clicked
    {
        s.lyrics_sync_offset = (offset + 1).clamp(notchneik_core::settings::LYRICS_SYNC_MIN, notchneik_core::settings::LYRICS_SYNC_MAX);
    }
    p.note(
        ui,
        ctl,
        t!(
            "Range −5.0 s to +5.0 s (step 0.1 s). Use − if lyrics lag behind the song, or + if lyrics appear too early.",
            "Phạm vi −5.0 s đến +5.0 s (bước 0.1 s). Chỉnh âm (−) nếu lời chạy chậm hơn nhạc, chỉnh dương (+) nếu lời hiện sớm hơn nhạc."
        ),
    );

    p.header(ui, ctl, t!("Song recognition", "Nhận diện bài hát"));
    let rows = p.card(ui, ctl, &[RowKind::TwoLine, RowKind::TwoLine]);
    let status_slot = row(
        ui,
        rows[0],
        Some((Icon::Search, palette::AURORA_CYAN)),
        t!("Primary source: Shazam", "Nguồn ưu tiên: Shazam"),
        Some(t!("Free, no API key needed", "Miễn phí, không cần khóa API")),
        84.0,
        ctl.c(),
    );
    ui.c.text(
        t!("Active", "Đang dùng"),
        status_slot,
        &TextStyle::footnote().weight(Weight::Semibold).color(ctl.c().selected).right(),
    );
    let slot = row(
        ui,
        rows[1],
        None,
        t!("AudD fallback API token", "Khóa API AudD (dự phòng)"),
        Some(t!(
            "Optional; only used when Shazam misses or fails",
            "Tùy chọn; chỉ dùng khi Shazam không tìm thấy hoặc lỗi"
        )),
        FIELD_W,
        ctl.c(),
    );
    let look = field_look(ctl);
    let field = Rect::new(slot.right() - FIELD_W, slot.center().y - 13.0, FIELD_W, 26.0);
    ui.text_field_with(
        wid("set.music.audd"),
        field,
        &mut s.audd_api_key,
        t!("Optional (fallback)", "Tùy chọn (dự phòng)"),
        128,
        &look,
    );
    p.note(
        ui,
        ctl,
        t!(
            "Captures 6 seconds of system audio via loopback only when you click Identify. Matches via Shazam acoustic fingerprint first (free, no key) and falls back to AudD only if Shazam finds no match or errors.",
            "Chỉ ghi 6 giây âm thanh hệ thống qua loopback khi bạn nhấn Nhận diện. Ứng dụng ưu tiên gửi dấu vân tay âm thanh tới Shazam trước (miễn phí, không cần khóa) và chỉ dự phòng sang AudD khi Shazam không khớp hoặc gặp lỗi."
        ),
    );
}

pub(super) fn pomodoro(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, s: &mut Settings) {
    // Cấu hình mẫu điền toàn bộ giá trị; chạm vào bất kỳ giá trị nào sẽ chuyển sang
    // "Personalizado" (D126).
    let rows = p.card(ui, ctl, &[RowKind::TwoLine]);
    let pm = &mut s.pomodoro;
    let slot = row(
        ui,
        rows[0],
        None,
        t!("Preset", "Cấu hình mẫu"),
        Some(t!("Sets everything at once", "Áp dụng nhanh tất cả thông số")),
        SEGMENTED_W,
        ctl.c(),
    );
    let mut labels: Vec<&str> = Preset::ALL.iter().map(|p| p.label()).collect();
    labels.push(t!("Custom", "Tùy chỉnh"));
    let at = Preset::of(pm).map_or(Preset::ALL.len(), |p| Preset::ALL.iter().position(|x| *x == p).unwrap_or(0));
    if let Some(i) = dropdown(ui, ctl, wid("set.pomo.preset"), slot, &labels, at) {
        if let Some(preset) = Preset::ALL.get(i) {
            preset.apply(pm);
        }
    }

    // Tên các pha; nếu để trống sẽ dùng tên mặc định.
    let rows = p.card(ui, ctl, &[RowKind::Plain; 3]);
    let look = field_look(ctl);
    for (r, key, title, buf, phase) in [
        (
            rows[0],
            "set.pomo.name.focus",
            t!("Focus name", "Tên phiên tập trung"),
            &mut pm.focus_name,
            Phase::Focus,
        ),
        (
            rows[1],
            "set.pomo.name.short",
            t!("Break name", "Tên giờ nghỉ ngắn"),
            &mut pm.short_name,
            Phase::ShortBreak,
        ),
        (
            rows[2],
            "set.pomo.name.long",
            t!("Long break name", "Tên giờ nghỉ dài"),
            &mut pm.long_name,
            Phase::LongBreak,
        ),
    ] {
        let slot = row(ui, r, None, title, None, FIELD_W, ctl.c());
        let field = Rect::new(slot.right() - FIELD_W, slot.center().y - 13.0, FIELD_W, 26.0);
        ui.text_field_with(wid(key), field, buf, phase.label(), PHASE_NAME_MAX, &look);
    }

    let rows = p.card(ui, ctl, &[RowKind::Plain; 4]);
    let m = pm.focus_min;
    let l = notchneik_core::tf!("{m} min", "{m} phút");
    let title = phase_name(pm, Phase::Focus).to_string();
    stepper_row(ui, ctl, rows[0], "set.pomo.focus", &title, &mut pm.focus_min, (1, 120, 5), &l);
    let m = pm.short_min;
    let l = notchneik_core::tf!("{m} min", "{m} phút");
    let title = phase_name(pm, Phase::ShortBreak).to_string();
    stepper_row(ui, ctl, rows[1], "set.pomo.short", &title, &mut pm.short_min, (1, 60, 1), &l);
    let m = pm.long_min;
    let l = notchneik_core::tf!("{m} min", "{m} phút");
    let title = phase_name(pm, Phase::LongBreak).to_string();
    stepper_row(ui, ctl, rows[2], "set.pomo.long", &title, &mut pm.long_min, (1, 60, 5), &l);
    let l = match pm.long_every {
        0 => t!("Never", "Không bao giờ").to_string(),
        1 => t!("Every time", "Mỗi lần").to_string(),
        n => notchneik_core::tf!("Every {n}", "Sau mỗi {n} phiên"),
    };
    stepper_row(
        ui,
        ctl,
        rows[3],
        "set.pomo.every",
        t!("Long break", "Nghỉ dài"),
        &mut pm.long_every,
        (0, 8, 1),
        &l,
    );

    let rows = p.card(ui, ctl, &[RowKind::Plain, RowKind::Plain, RowKind::TwoLine]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.pomo.auto",
        None,
        t!("Breaks start on their own", "Tự động bắt đầu giờ nghỉ"),
        None,
        &mut pm.auto_breaks,
    );
    switch_row(
        ui,
        ctl,
        rows[1],
        "set.pomo.autofocus",
        None,
        t!("Focus starts on its own", "Tự động bắt đầu tập trung"),
        None,
        &mut pm.auto_focus,
    );
    switch_row(
        ui,
        ctl,
        rows[2],
        "set.pomo.launch",
        None,
        t!("Start when NamiBar opens", "Bắt đầu khi mở NamiBar"),
        Some(t!(
            "Start a focus session when the app opens",
            "Bắt đầu một phiên tập trung khi mở ứng dụng"
        )),
        &mut pm.start_on_launch,
    );

    let rows = p.card(ui, ctl, &[RowKind::Plain; 2]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.pomo.open",
        None,
        t!("Open the notch when each phase ends", "Mở notch khi kết thúc mỗi phiên"),
        None,
        &mut pm.open_on_end,
    );
    switch_row(
        ui,
        ctl,
        rows[1],
        "set.pomo.sound",
        None,
        t!("Sound", "Âm thanh"),
        None,
        &mut pm.sound,
    );
}

/// Màu sắc của ô nhập văn bản trong Cài đặt theo chủ đề hiện tại (D126).
pub(super) fn water(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, s: &mut Settings) {
    let rows = p.card(ui, ctl, &[RowKind::Plain; 2]);
    let w = &mut s.water;
    let l = format!("{} ml", w.goal_ml);
    stepper_row(
        ui,
        ctl,
        rows[0],
        "set.water.goal",
        t!("Daily goal", "Mục tiêu hằng ngày"),
        &mut w.goal_ml,
        (250, 5000, 250),
        &l,
    );
    let l = format!("{} ml", w.sip_ml);
    stepper_row(
        ui,
        ctl,
        rows[1],
        "set.water.sip",
        t!("Sip size", "Lượng mỗi lần uống"),
        &mut w.sip_ml,
        (50, 1000, 50),
        &l,
    );
    let rows = p.card(ui, ctl, &[RowKind::Plain; 4]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.water.reminders",
        None,
        t!("Reminders", "Nhắc nhở"),
        None,
        &mut w.reminders,
    );
    // Mỗi mốc giờ dừng trước mốc kia: không bao giờ giao nhau (D108).
    let (from_range, to_range) = water_hour_ranges(w.from_hour, w.to_hour);
    let mut from = w.from_hour as u32;
    let l = format!("{from}:00");
    stepper_row(
        ui,
        ctl,
        rows[1],
        "set.water.from",
        t!("From", "Từ"),
        &mut from,
        (from_range.0, from_range.1, 1),
        &l,
    );
    w.from_hour = from as u8;
    let mut to = w.to_hour as u32;
    let l = format!("{to}:00");
    stepper_row(
        ui,
        ctl,
        rows[2],
        "set.water.to",
        t!("Until", "Đến"),
        &mut to,
        (to_range.0, to_range.1, 1),
        &l,
    );
    w.to_hour = to as u8;
    let m = w.every_min;
    let l = notchneik_core::tf!("{m} min", "{m} phút");
    stepper_row(
        ui,
        ctl,
        rows[3],
        "set.water.every",
        t!("Every", "Mỗi"),
        &mut w.every_min,
        (15, 240, 15),
        &l,
    );
}

/// Nối, xem tình trạng và ngắt Google Calendar. Liên kết được nhận ngay khi dán đúng và
/// không bao giờ hiện lại.
fn google_calendar(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, connected: bool, cal: &mut CalendarPanel) {
    p.header(ui, ctl, "Google Calendar");
    let rows = p.card(ui, ctl, &[RowKind::TwoLine; 2]);
    if connected {
        let sub = match cal.status {
            CalStatus::Off | CalStatus::Reading => t!("Reading your calendar…", "Đang đọc lịch…").to_string(),
            CalStatus::Read(at) => {
                let at = fmt_time(at.minute_of_day() as u16);
                notchneik_core::tf!("Updated at {at}, then every 10 minutes", "Đã đọc lúc {at}, 10 phút đọc lại một lần")
            }
            CalStatus::Offline => t!("Google can't be reached, trying again", "Chưa nối được với Google, sẽ thử lại").to_string(),
            CalStatus::Refused => t!(
                "Address expired: disconnect, then paste it again",
                "Địa chỉ hết hiệu lực, hãy ngắt rồi dán lại"
            )
            .to_string(),
        };
        let bad = cal.status == CalStatus::Refused;
        let mark = if bad {
            (Icon::Close, palette::RED)
        } else {
            (Icon::Calendar, palette::AURORA_SKY)
        };
        let title = if bad {
            t!("Not connected", "Chưa nối được")
        } else {
            t!("Connected", "Đã kết nối")
        };
        let slot = row(ui, rows[0], Some(mark), title, Some(&sub), 110.0, ctl.c());
        if link_button(ui, ctl, wid("set.gcal.refresh"), slot, t!("Read now", "Đọc lại")) {
            ctl.action = Some(SettingsAction::RefreshCalendar);
        }
        let slot = row(
            ui,
            rows[1],
            None,
            t!("Disconnect", "Ngắt kết nối"),
            Some(t!(
                "Forgets the address and hides the events",
                "Quên địa chỉ và ẩn lịch hẹn khỏi thanh"
            )),
            110.0,
            ctl.c(),
        );
        if link_button(ui, ctl, wid("set.gcal.off"), slot, t!("Disconnect", "Ngắt")) {
            ctl.action = Some(SettingsAction::DisconnectCalendar);
        }
        return;
    }
    let slot = row(
        ui,
        rows[0],
        Some((Icon::Calendar, palette::AURORA_SKY)),
        t!("1. Open Google Calendar", "1. Mở Google Calendar"),
        Some(t!("Then follow the steps below", "Rồi làm theo các bước ghi bên dưới")),
        110.0,
        ctl.c(),
    );
    if link_button(ui, ctl, wid("set.gcal.get"), slot, t!("Open", "Mở trang")) {
        cal.wrong = false;
        ctl.action = Some(SettingsAction::OpenCalendarSettings);
    }
    let sub = if cal.wrong {
        t!(
            "What you copied is not the secret address",
            "Đoạn vừa chép chưa phải địa chỉ bí mật"
        )
    } else {
        t!("Usually connects by itself once copied", "Thường tự nối ngay khi bạn chép xong")
    };
    let slot = row(
        ui,
        rows[1],
        None,
        t!("2. Copy the address, then come back", "2. Chép địa chỉ rồi quay lại"),
        Some(sub),
        110.0,
        ctl.c(),
    );
    if link_button(ui, ctl, wid("set.gcal.paste"), slot, t!("Paste", "Dán")) {
        ctl.action = Some(SettingsAction::PasteCalendar);
    }
    for step in [
        t!(
            "On the page: 1) under \"Settings for my calendars\" on the left, click your calendar; 2) click \"Integrate calendar\"; 3) copy \"Secret address in iCal format\".",
            "Trên trang đó: 1) cột trái, dưới \"Chế độ cài đặt cho lịch của tôi\", bấm tên lịch của bạn; 2) bấm \"Tích hợp lịch\"; 3) chép mục \"Địa chỉ bí mật ở định dạng iCal\"."
        ),
        t!(
            "NamiBar only reads the calendar. Anyone with this address can see it, so do not share it. No such address on a work account? Your administrator may have turned sharing off.",
            "NamiBar chỉ đọc lịch. Ai có địa chỉ này đều xem được lịch, nên đừng gửi cho người khác. Tài khoản công ty không thấy mục này thì có thể quản trị viên đã tắt chia sẻ lịch."
        ),
    ] {
        p.note(ui, ctl, step);
    }
}

pub(super) fn todo(ui: &mut Ui, ctl: &mut Ctl, p: &mut Panel, s: &mut Settings, recording: &mut Option<u8>, calendar: &mut CalendarPanel) {
    let rows = p.card(ui, ctl, &[RowKind::TwoLine, RowKind::Plain]);
    let t = &mut s.todo;
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.todo.alerts",
        None,
        t!("\"It's time\" alerts", "Thông báo \"Đến giờ\""),
        Some(t!("An alert when a task's time comes", "Nhắc khi đến giờ thực hiện một công việc")),
        &mut t.alerts,
    );
    let m = t.snooze_min;
    let l = notchneik_core::tf!("{m} min", "{m} phút");
    stepper_row(
        ui,
        ctl,
        rows[1],
        "set.todo.snooze",
        t!("Snooze", "Báo lại"),
        &mut t.snooze_min,
        (1, 60, 5),
        &l,
    );

    google_calendar(ui, ctl, p, !s.google_calendar.is_empty(), calendar);

    p.header(ui, ctl, t!("Claude Code and Codex", "Claude Code và Codex"));
    let ai = &mut s.ai;
    let rows = p.card(ui, ctl, &[RowKind::TwoLine; 3][..if ai.watch { 3 } else { 1 }]);
    switch_row(
        ui,
        ctl,
        rows[0],
        "set.ai.watch",
        None,
        t!("Follow AI sessions", "Theo dõi các phiên AI"),
        Some(t!(
            "Sessions, plan limits and servers they left running",
            "Các phiên, hạn mức của gói và máy chủ chúng để chạy"
        )),
        &mut ai.watch,
    );
    if rows.len() == 3 {
        switch_row(
            ui,
            ctl,
            rows[1],
            "set.ai.alerts",
            None,
            t!("Alerts", "Thông báo"),
            Some(t!(
                "When one needs you or finishes, or a limit is near",
                "Khi một phiên cần bạn, làm xong hoặc sắp hết hạn mức"
            )),
            &mut ai.alerts,
        );
        switch_row(
            ui,
            ctl,
            rows[2],
            "set.ai.sound",
            None,
            t!("Sound", "Âm thanh"),
            Some(t!("A chime with each alert", "Kêu nhẹ mỗi khi có thông báo")),
            &mut ai.sound,
        );
    }
    let rows = p.card(ui, ctl, &[RowKind::TwoLine, RowKind::Plain]);
    super::capture::hotkey_row(
        ui,
        ctl,
        rows[0],
        (2, crate::services::hotkey::HotkeySlot::Ai),
        Icon::Sparkles,
        (
            t!("AI hotkey", "Phím tắt AI"),
            t!("Works from any app", "Dùng được khi đang ở ứng dụng khác"),
        ),
        (&mut ai.hotkey, notchneik_core::settings::DEFAULT_HOTKEY_AI),
        recording,
    );
    use notchneik_core::settings::AiTarget;
    const TARGETS: [AiTarget; 6] = [
        AiTarget::Panel,
        AiTarget::Claude,
        AiTarget::Duet,
        AiTarget::ChatGpt,
        AiTarget::Codex,
        AiTarget::Gemini,
    ];
    let slot = row(ui, rows[1], None, t!("It opens", "Phím này mở"), None, 190.0, ctl.c());
    let labels = [t!("AI panel", "Bảng AI"), "Claude", "Claude Duet", "ChatGPT", "Codex", "Gemini"];
    let now = TARGETS.iter().position(|x| *x == ai.hotkey_opens).unwrap_or(0);
    if let Some(i) = segmented(ui, ctl, wid("set.ai.opens"), slot, &labels, now) {
        ai.hotkey_opens = TARGETS[i];
    }
}
