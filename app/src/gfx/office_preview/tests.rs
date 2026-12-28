//! Render the page functions into an off-screen Direct2D buffer using sample data only.
use super::*;
use crate::commands::{ClipCmd, Command, PomodoroCmd};
use crate::pages::{self, PageKind};
use crate::state::AppState;
use crate::ui::{wid, wid_n, Hit, Input, MouseButton, Ui};
use notchneik_core::agents::Agent;
use notchneik_core::datetime::{Date, LocalDateTime};

fn fixture() -> AppState {
    let mut st = AppState::new(crate::app::office_defaults(), Default::default());
    st.local = LocalDateTime {
        year: 2026,
        month: 12,
        day: 28,
        hour: 9,
        minute: 41,
        second: 0,
    };
    st.wall = 10000.0;
    st.now = 100.0;
    st.page = PageKind::Dashboard;
    st
}

fn render(st: &mut AppState, input: &mut Input, light: bool, scale: i32, name: &str) -> Vec<Hit> {
    let mut gfx = Gfx::software(96.0 * scale as f32, HWND::default()).unwrap();
    let height = pages::open_height(st.page, st);
    let width = if st.page == PageKind::Dashboard && st.ui.controls.open {
        st.ui.controls.width()
    } else {
        pages::PAGE_W
    };
    let (w, h) = ((width as i32 + 32) * scale, (height.ceil() as i32 + 70) * scale);
    gfx.set_surface(w, h).unwrap();
    let scheme = if light { &look::LIGHT } else { &look::SMOKE };
    gfx.set_look(scheme);
    let mut hits = Vec::new();
    let body = Rect::new(16.0, 12.0, width, height);
    let page = st.page;
    for n in 0..15 {
        {
            let mut c = gfx
                .begin(RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                })
                .unwrap();
            c.fill_rect(
                Rect::new(0.0, 0.0, width + 32.0, height + 70.0),
                Color::hex(if light { 0xdfe7ec } else { 0x132034 }),
            );
            c.notch(body, 32.0, 0.0, Color::black(1.0), Some(scheme.border));
            hits.clear();
            let mut ui = Ui::new(&mut c, input, &mut hits, 100.0 + n as f64 * 0.04);
            pages::draw_open(&mut ui, st, body, page);
            pages::header::draw_dock(&mut ui, st, body);
        }
        gfx.end().unwrap();
        input.end_frame();
    }
    if !name.is_empty() {
        export(&gfx, name);
    }
    hits
}

fn export(gfx: &Gfx, name: &str) {
    if let Some(dir) = std::env::var_os("NAMIBAR_PREVIEWS") {
        let (w, h) = (gfx.surf_w, gfx.surf_h);
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut img = image::RgbaImage::new(w as u32, h as u32);
        // The DIB has a padded stride. Read only the initialized test canvas.
        assert!(!gfx.soft.bits.is_null());
        assert!(w <= gfx.soft.cap_w && h <= gfx.soft.cap_h);
        for (y, row) in img.rows_mut().enumerate() {
            let pixels = unsafe { std::slice::from_raw_parts(gfx.soft.bits.add(y * gfx.soft.cap_w as usize * 4), w as usize * 4) };
            for (p, c) in row.zip(pixels.chunks_exact(4)) {
                let channel = |v: u8| (v as u32 * 255 / c[3].max(1) as u32).min(255) as u8;
                *p = image::Rgba([channel(c[2]), channel(c[1]), channel(c[0]), c[3]]);
            }
        }
        img.save(dir.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn office_preview_cases() {
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    render(&mut st, &mut input, false, 2, "empty");
    let today = Some(Date::of(&st.local));
    let t = st.store.todo.add("Gửi báo giá", today, st.local).unwrap();
    st.store.todo.set_time(t, Some(630));
    let d = st.store.todo.add("Đọc email", today, st.local).unwrap();
    st.store.todo.check(d, st.local);
    st.store.todo.add("Cập nhật dự toán", today, st.local);
    st.pomodoro.start(st.wall - 183.0);
    st.volume = crate::state::VolumeState {
        level: 0.46,
        muted: false,
        known: true,
    };
    st.telemetry.cpu_pct = 18.0;
    st.telemetry.ram_pct = 56.0;
    st.telemetry.ram_total_gb = 32.0;
    st.telemetry.net_down_kbps = 2475.0;
    st.telemetry.net_up_kbps = 96.0;
    render(&mut st, &mut input, false, 2, "home");
    st.settings.home_full = true;
    render(&mut st, &mut input, false, 2, "office");
    render(&mut st, &mut input, true, 2, "light");
    st.ui.dashboard.choosing_timer = true;
    render(&mut st, &mut input, false, 2, "timer");
    st.ui.dashboard.choosing_timer = false;
    if let Some(crate::events::AppEvent::Media(Some(mut m))) =
        crate::sim::parse(r#"{"media":{"title":"Bản tin sáng","artist":"Kênh văn phòng","playing":true,"art":"square"}}"#)
    {
        m.app_name = "Podcast".into();
        st.media = Some(m);
    }
    render(&mut st, &mut input, false, 2, "media");
    st.media = None;
    st.ui.dashboard.widgets = true;
    render(&mut st, &mut input, false, 2, "widgets");
    st.ui.dashboard.widgets = false;
    st.page = PageKind::Clipboard;
    st.clips.add("Bảng dự toán quý IV", 9700);
    st.clips.add("Hà Nội\tĐà Nẵng\tTP. Hồ Chí Minh", 9900);
    st.clips.add("Thông báo lịch họp\r\n    phòng Kinh doanh", 9990);
    render(&mut st, &mut input, false, 2, "clipboard");
    st.ui.clipboard.query = "Đà Nẵng".into();
    let found = render(&mut st, &mut input, false, 2, "filtered");
    assert!(!found.iter().any(|hit| hit.id == wid("clip.clear")));
    assert!(found.iter().any(|hit| hit.id == wid_n("clip.row", 2)));
    assert!(!found.iter().any(|hit| hit.id == wid_n("clip.row", 1)));
    st.ui.clipboard.reset_filter();
    st.ui.clipboard.tab = pages::clipboard::ClipTab::Notes;
    st.store.notes.add("Chốt lịch họp sáng thứ Hai".into(), 9000);
    render(&mut st, &mut input, false, 2, "notes");
}

#[test]
fn office_buttons_dispatch_one_action_and_respect_disabled_pages() {
    let mut st = fixture();
    st.settings.home_full = true;
    let mut input = Input::default();
    let hits = render(&mut st, &mut input, false, 1, "");
    for (key, cmd) in [
        ("office.today", Command::SetPage(PageKind::Todo)),
        ("office.toggle", Command::Pomodoro(PomodoroCmd::Toggle)),
        ("office.focus", Command::SetPage(PageKind::Pomodoro)),
        ("office.notes", Command::SetPage(PageKind::Clipboard)),
        ("office.history", Command::SetPage(PageKind::Clipboard)),
        ("office.shelf", Command::SetPage(PageKind::Shelf)),
        ("office.capture", Command::StartCapture),
        ("office.search", Command::SetPage(PageKind::Search)),
    ] {
        let id = wid(key);
        let p = hits.iter().find(|h| h.id == id).unwrap().rect.center();
        assert_eq!(hits.iter().rev().find(|h| h.rect.contains(p)).unwrap().id, id);
        input.mouse = Some(p);
        input.clicked = Some((id, MouseButton::Left));
        render(&mut st, &mut input, false, 1, "");
        assert_eq!(std::mem::take(&mut st.cmds), [cmd]);
        if key == "office.notes" {
            assert_eq!(st.ui.clipboard.tab, pages::clipboard::ClipTab::Agents);
        }
        if key == "office.history" {
            assert_eq!(st.ui.clipboard.tab, pages::clipboard::ClipTab::History);
        }
    }
    input.clicked = Some((wid("office.widgets"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert!(st.ui.dashboard.widgets);
    st.ui.dashboard.widgets = false;
    st.settings.pages.clipboard = false;
    st.settings.pages.shelf = false;
    st.settings.pages.todo = false;
    st.settings.pages.pomodoro = false;
    let hits = render(&mut st, &mut input, true, 1, "");
    for key in [
        "office.notes",
        "office.history",
        "office.today",
        "office.toggle",
        "office.focus",
        "office.shelf",
    ] {
        assert!(!hits.iter().any(|h| h.id == wid(key)));
    }
    assert!(hits.iter().any(|h| h.id == wid("office.capture")));
}

#[test]
fn clipboard_row_and_flatten_are_separate_and_do_not_move_on_hover() {
    let mut st = fixture();
    st.page = PageKind::Clipboard;
    let id = st.clips.add("Tên\tSố lượng\r\nBút\t3", 9000).unwrap();
    let mut input = Input::default();
    let flat = wid_n("clip.flat", id);
    let hits = render(&mut st, &mut input, false, 1, "");
    let r = hits.iter().find(|h| h.id == flat).unwrap().rect;
    input.mouse = Some(r.center());
    input.clicked = Some((flat, MouseButton::Left));
    let after = render(&mut st, &mut input, false, 1, "");
    assert_eq!(after.iter().find(|h| h.id == flat).unwrap().rect, r);
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Clip(ClipCmd::CopyOneLine(id))]);
    let row = wid_n("clip.row", id);
    input.mouse = Some(hits.iter().find(|h| h.id == row).unwrap().rect.center());
    input.clicked = Some((row, MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(st.cmds, [Command::Clip(ClipCmd::Copy(id))]);
}

#[test]
fn export_mark_and_collapsed_states() {
    if std::env::var_os("NAMIBAR_PREVIEWS").is_none() {
        return;
    }
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    let mut hits = Vec::new();
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
        gfx.set_surface(size, size).unwrap();
        {
            let mut canvas = gfx.begin(RECT::default()).unwrap();
            let mut ui = Ui::new(&mut canvas, &mut input, &mut hits, 100.0);
            crate::settings_window::draw_brand_emblem(&mut ui, Rect::new(0.0, 0.0, size as f32, size as f32));
        }
        gfx.end().unwrap();
        export(&gfx, &format!("mark-{size}"));
    }
    let mut gfx = Gfx::software(192.0, HWND::default()).unwrap();
    gfx.set_surface(984, 128).unwrap();
    {
        let mut c = gfx.begin(RECT::default()).unwrap();
        c.fill_rect(Rect::new(0.0, 0.0, 492.0, 64.0), Color::hex(0x132034));
        let closed = Rect::new(38.0, 17.0, 150.0, 30.0);
        let hud = Rect::new(232.0, 14.0, 220.0, 36.0);
        c.notch(closed, 15.0, 0.0, Color::hex(0x101723), Some(Color::white(0.28)));
        c.notch(hud, 18.0, 0.0, Color::hex(0x101723), Some(Color::white(0.28)));
        let mut ui = Ui::new(&mut c, &mut input, &mut hits, 100.0);
        crate::activities::update_closed_title(&mut st);
        crate::activities::draw_closed(&mut ui, &mut st, closed);
        crate::activities::draw_hud(&mut ui, hud, &crate::state::HudKind::Copied { image: false });
    }
    gfx.end().unwrap();
    export(&gfx, "compact");
}

fn demo_sessions(provider: crate::services::sessions::Provider) -> Vec<crate::services::sessions::Session> {
    use crate::services::sessions::{Provider, Session};
    [
        ("Dự toán quý I", "Tài chính", "102ac9"),
        ("Chốt lịch họp tuần tới", "Văn phòng", "48bdc2"),
        ("Báo cáo bán hàng tháng 12", "Kinh doanh", "e9c301"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (title, project, suffix))| Session {
        provider,
        id: format!("0188f111-abcd-1234-aabc-aabc00{suffix}"),
        title: title.into(),
        project: project.into(),
        busy: provider == Provider::Claude && i == 0,
    })
    .collect()
}

#[test]
fn session_picker_needs_confirmation_and_preserves_failed_drafts() {
    use crate::pages::clipboard::ClipTab;
    use crate::services::sessions::{Failure, Provider, Reply};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Clipboard;
    st.ui.clipboard.tab = ClipTab::Notes;
    let note = "Nhớ đối chiếu dự toán với bảng giá mới trước buổi họp thứ Hai.";
    let saved = st.store.notes.add(note.into(), 9000).unwrap();
    let mut input = Input::default();
    input.clicked = Some((wid_n("note.to_ai", saved), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(st.ui.clipboard.tab, ClipTab::Sessions);
    assert_eq!(st.ui.clipboard.note_draft, note);
    assert_eq!(std::mem::take(&mut st.cmds), [Command::LoadSessions(Provider::Codex)]);
    let rows = demo_sessions(Provider::Codex);
    st.ui
        .sessions
        .receive(Reply::List(Provider::Codex, Ok(rows.clone())), &mut st.ui.clipboard.note_draft);
    input.clicked = Some((wid_n("ai.row", 0), MouseButton::Left));
    let hits = render(&mut st, &mut input, false, 2, "sessions");
    assert!(hits.iter().any(|h| h.id == wid("ai.review") && h.rect.h >= 32.0));
    assert!(!hits.iter().any(|h| h.id == wid("ai.send")));
    input.clicked = Some((wid("ai.draft"), MouseButton::Left));
    input.just_pressed = true;
    input.keys.push(crate::ui::KeyInput::Enter);
    render(&mut st, &mut input, false, 1, "");
    assert!(st.cmds.is_empty());
    input.clicked = Some((wid("ai.review"), MouseButton::Left));
    let review = render(&mut st, &mut input, false, 2, "review");
    assert!(review.iter().any(|h| h.id == wid("ai.send")));
    assert!(st.cmds.is_empty());
    input.clicked = Some((wid("ai.send"), MouseButton::Left));
    let sending = render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::SendNote(rows[0].clone(), note.into())]);
    assert!(!sending.iter().any(|h| h.id == wid("ai.send")));
    st.ui
        .sessions
        .receive(Reply::Sent(Err(Failure::UnknownDelivery)), &mut st.ui.clipboard.note_draft);
    assert_eq!(st.ui.clipboard.note_draft, note);
    input.clicked = Some((wid("ai.claude"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::LoadSessions(Provider::Claude)]);
    let rows = demo_sessions(Provider::Claude);
    st.ui
        .sessions
        .receive(Reply::List(Provider::Claude, Ok(rows.clone())), &mut st.ui.clipboard.note_draft);
    for key in [wid_n("ai.row", 0), wid("ai.review")] {
        input.clicked = Some((key, MouseButton::Left));
        let hits = render(&mut st, &mut input, false, 1, "");
        assert!(!hits.iter().any(|h| h.id == wid("ai.send")));
    }
    input.clicked = Some((wid_n("ai.row", 1), MouseButton::Left));
    render(&mut st, &mut input, false, 2, "claude");
    input.clicked = Some((wid("ai.review"), MouseButton::Left));
    render(&mut st, &mut input, true, 2, "claude-review");
    assert!(st.cmds.is_empty());
    input.clicked = Some((wid("ai.send"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::SendNote(rows[1].clone(), note.into())]);
    st.ui.sessions.receive(Reply::Sent(Ok(())), &mut st.ui.clipboard.note_draft);
    assert!(st.ui.clipboard.note_draft.is_empty());
    assert_eq!(st.store.notes.items[0].text, note);
}

#[test]
fn short_home_hides_extras_but_not_what_is_running() {
    use crate::pages::controls::OptionKey;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.settings.notices.app_notifications = true;
    let mut input = Input::default();
    let has = |hits: &[Hit], id: &str| hits.iter().any(|h| h.id == wid(id));
    let hits = render(&mut st, &mut input, false, 2, "home-short");
    for id in [
        "office.today",
        "office.history",
        "office.shelf",
        "office.search",
        "tools.open",
        "home.more",
    ] {
        assert!(has(&hits, id), "{id}");
    }
    for id in ["office.widgets", "controls.open", "info.timer", "info.system"] {
        assert!(!has(&hits, id), "{id}");
    }
    let short = pages::open_height(PageKind::Dashboard, &st);
    // Đang chạy thì vẫn thấy để tắt được.
    st.ui.dashboard.timer_end = Some(st.wall + 900.0);
    let hits = render(&mut st, &mut input, false, 2, "home-timer");
    assert!(has(&hits, "info.timer") && !has(&hits, "info.system"));
    st.ui.dashboard.timer_end = None;
    if let Some(crate::events::AppEvent::Media(m)) = crate::sim::parse(r#"{"media":{"title":"Bản tin","artist":"Kênh A","playing":true}}"#)
    {
        st.media = m;
    }
    let hits = render(&mut st, &mut input, true, 2, "home-media-light");
    assert!(has(&hits, "info.play") && !has(&hits, "info.timer"));
    st.media = None;
    for (id, name) in [("home.more", "home-full"), ("home.less", "")] {
        click(&mut st, &mut input, wid(id));
        assert_eq!(std::mem::take(&mut st.cmds), [Command::QuickOption(OptionKey::HomeFull)]);
        OptionKey::HomeFull.apply(&mut st.settings);
        render(&mut st, &mut input, false, 2, name);
        let h = pages::open_height(PageKind::Dashboard, &st);
        assert_eq!(h, if st.settings.home_full { pages::OFFICE_H } else { short });
    }
    assert!(short < pages::OFFICE_H - 90.0);
}

#[test]
fn lower_panel_controls_timer_volume_and_quiet_independently() {
    let mut st = fixture();
    st.settings.home_full = true;
    let mut input = Input::default();
    st.volume.known = true;
    input.clicked = Some((wid("info.mute"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::SetMute(true)]);
    input.clicked = Some((wid("info.quiet"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert!(st.ui.dashboard.quiet);
    input.clicked = Some((wid("info.timer"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert!(st.ui.dashboard.choosing_timer);
    input.clicked = Some((wid_n("timer.m", 15), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::QuickTimer(Some(15))]);
    let d = &mut st.ui.dashboard;
    d.choosing_timer = false;
    d.timer_end = Some(st.wall + 900.0);
    assert!(!d.finish_timer(st.wall + 899.0));
    assert!(d.finish_timer(st.wall + 901.0));
    assert!(!d.finish_timer(st.wall + 902.0));
    assert!(d.timer_done && d.quiet);
    input.clicked = Some((wid("info.timer"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(st.cmds, [Command::QuickTimer(None)]);
}

#[test]
fn interactive_panel_routes_by_position() {
    for wide in [false, true] {
        let mut st = fixture();
        st.settings.home_full = true;
        st.ui.controls.wide = wide;
        let mut input = Input::default();
        for key in [
            "controls.open",
            "controls.back",
            "controls.prefs",
            "prefs.capture",
            "controls.back",
            "hdr.gear",
        ] {
            let hits = render(&mut st, &mut input, true, 1, "");
            let center = hits
                .iter()
                .find(|h| h.id == wid(key))
                .unwrap_or_else(|| panic!("missing {key}, wide={wide}"))
                .rect
                .center();
            let target = hits.iter().rev().find(|h| h.rect.contains(center)).unwrap();
            assert_eq!(target.id, wid(key), "{key}");
            st.cmds.clear();
            input.mouse = Some(center);
            input.clicked = Some((target.id, MouseButton::Left));
            render(&mut st, &mut input, true, 1, "");
            assert_eq!(st.cmds.contains(&Command::OpenSettings), key == "hdr.gear");
            match key {
                "controls.back" => assert!(!st.ui.controls.open),
                "controls.open" => assert!(st.ui.controls.open && !st.ui.controls.right),
                "controls.prefs" => assert!(st.ui.controls.open && st.ui.controls.right),
                "prefs.capture" => {
                    let [Command::QuickOption(option)] = st.cmds.as_slice() else {
                        panic!("expected one toggle")
                    };
                    let before = st.settings.hide_in_capture;
                    option.apply(&mut st.settings);
                    assert_ne!(before, st.settings.hide_in_capture);
                    option.apply(&mut st.settings);
                    assert_eq!(before, st.settings.hide_in_capture);
                }
                _ => {}
            }
        }
    }
}

#[test]
fn control_center_uses_real_commands_and_clips_offscreen_rows() {
    use crate::pages::controls::OptionKey;
    use crate::services::mixer::{Action, Channel, Output};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    st.ui.controls.open = true;
    st.volume.known = true;
    st.volume.level = 0.42;
    st.ui.controls.level = Some(85);
    st.ui.controls.reading = true;
    st.ui.controls.audio.mic = Some(("demo-mic".into(), false));
    for (name, level) in [("Chrome", 0.75), ("Teams", 0.95), ("Spotify", 0.42), ("", 0.63)] {
        st.ui.controls.audio.apps.push(Channel {
            id: format!("{name}-demo"),
            name: name.into(),
            level,
            muted: false,
        });
    }
    for (i, name) in [
        "Loa màn hình (Display Audio)",
        "Tai nghe (USB Audio)",
        "Loa ngoài (High Definition Audio)",
    ]
    .into_iter()
    .enumerate()
    {
        st.ui.controls.audio.outputs.push(Output {
            id: i.to_string(),
            name: name.into(),
            current: i == 1,
        });
    }
    if let Some(crate::events::AppEvent::Media(Some(mut m))) =
        crate::sim::parse(r#"{"media":{"title":"Bản tin thị trường buổi sáng","artist":"Kênh văn phòng","playing":true,"art":"square"}}"#)
    {
        m.app_name = "Podcast".into();
        m.can_play_pause = true;
        m.art_color = Some(Color::hex(0x219B87));
        let id = st.clips.add_image(840, 520, 564, 9940).unwrap();
        st.clip_images.insert(
            id,
            crate::state::ClipImageData {
                png: vec![],
                thumb: m.art.clone().unwrap(),
            },
        );
        st.media = Some(m);
    }
    st.clips.add("Kế hoạch tháng Một", 9970);
    st.clips.add("Gửi báo giá trước 10 giờ", 9990);
    let top = render(&mut st, &mut input, false, 2, "controls");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Mixer(Action::Refresh)]);
    assert!(top.iter().any(|h| h.id == wid("panel.mic")));
    let anchors = notchneik_core::settings::NotchAnchor::ALL;
    for (i, anchor) in anchors.into_iter().enumerate() {
        let id = wid_n("prefs.anchor", i as u64);
        assert!(top.iter().any(|h| h.id == id && h.rect.h >= 32.0));
        let mut s = st.settings.clone();
        s.offset_x = 20;
        s.offset_y = 50;
        OptionKey::Anchor(anchor).apply(&mut s);
        assert_eq!((s.anchor, s.offset_x, s.offset_y), (anchor, 0, 0));
        if i >= 3 {
            assert_eq!(s.shape, notchneik_core::settings::NotchShape::Floating);
        }
    }
    assert!(!top.iter().any(|h| h.id == wid("panel.auto")));
    for (key, cmd) in [
        ("panel.capture", Command::StartCapture),
        ("panel.mic", Command::Mixer(Action::Mic("demo-mic".into(), true))),
        ("prefs.title", Command::QuickOption(OptionKey::Title)),
        ("panel.focus", Command::Pomodoro(PomodoroCmd::Toggle)),
        ("panel.play", Command::Media(crate::commands::MediaCmd::PlayPause)),
    ] {
        let id = wid(key);
        let r = top.iter().find(|h| h.id == id).unwrap().rect;
        assert_eq!(top.iter().rev().find(|h| h.rect.contains(r.center())).unwrap().id, id);
        input.clicked = Some((id, MouseButton::Left));
        render(&mut st, &mut input, false, 1, "");
        assert_eq!(std::mem::take(&mut st.cmds), [cmd]);
    }
    render(&mut st, &mut input, true, 2, "controls-light");
    input.mouse = Some(Point::new(120.0, 240.0));
    input.wheel = -20.0;
    let lower = render(&mut st, &mut input, false, 1, "");
    assert!(!lower.iter().any(|h| h.id == wid("panel.mic")));
    assert!(lower.iter().any(|h| h.id == wid("panel.auto")));
    assert_eq!(st.ui.controls.scroll[1], 0.0);
    input.mouse = Some(Point::new(580.0, 288.0));
    input.wheel = -20.0;
    render(&mut st, &mut input, false, 2, "controls-bottom");
    assert!(st.ui.controls.scroll[1] > 0.0);
    st.ui.controls.fit(780.0, 592.0);
    assert!(!st.ui.controls.wide);
    st.ui.controls.scroll = [0.0; 2];
    let narrow = render(&mut st, &mut input, false, 2, "controls-narrow");
    assert!(narrow.iter().any(|h| h.id == wid_n("controls.tab", 1)));
    input.clicked = Some((wid_n("controls.tab", 1), MouseButton::Left));
    let settings = render(&mut st, &mut input, true, 2, "preferences");
    assert!(settings.iter().any(|h| h.id == wid("prefs.title")));
    assert!(!settings.iter().any(|h| h.id == wid("panel.mic")));
    assert!(st.cmds.is_empty());
}

#[test]
fn notification_motion_and_clicks() {
    use crate::activities::{draw_capture_peek, draw_hud, draw_system_peek};
    use crate::island::{Geom, Island};
    use crate::state::{HudKind, PeekKind};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    let mut hits = Vec::new();
    let movie = std::env::var_os("NAMIBAR_MOTION").is_some();
    let mut gfx = Gfx::software(240.0, HWND::default()).unwrap();
    gfx.set_surface(1000, 240).unwrap();
    gfx.set_look(&look::SMOKE);
    let compact = Geom::new(150.0, 30.0, 15.0);
    let mut island = Island::new(compact);
    island.snap_floating(true, 16.0);
    let mut previous = 0;
    let mut changing = false;
    for n in 0..500 {
        let now = n as f64 / 60.0;
        let phase = match n {
            24..=110 => 1,
            136..=236 => 2,
            264..=333 => 3,
            355..=449 => 4,
            _ => 0,
        };
        if phase != previous {
            let target = match phase {
                1 | 3 => Geom::new(220.0, 36.0, 18.0),
                2 | 4 => Geom::new(310.0, 60.0, 26.0),
                _ => compact,
            };
            island.set_target(target, now, true);
            previous = phase;
        }
        island.step(1.0 / 60.0, now);
        let body = island.body_rect_at(200.0);
        assert!(body.x >= 0.0 && body.right() <= 400.0 && body.bottom() <= 96.0);
        if !movie && !matches!(n,27..=92|140..=210|300|360..=438|499) {
            continue;
        }
        {
            let mut c = gfx
                .begin(RECT {
                    left: 0,
                    top: 0,
                    right: 1000,
                    bottom: 240,
                })
                .unwrap();
            c.fill_rect(Rect::new(0.0, 0.0, 400.0, 96.0), Color::hex(0x132034));
            let radius = island.current().r;
            c.notch(body, radius, 0.0, Color::black(1.0), Some(look::SMOKE.border));
            c.push_shape_mask(body, radius, 0.0);
            let k = island.content_alpha();
            let xf = crate::gfx::scale_about(body.center(), 0.94 + 0.06 * k)
                * windows::Foundation::Numerics::Matrix3x2::translation(0.0, -6.0 * (1.0 - k));
            c.layered(body, k, xf, |c| {
                hits.clear();
                if n == 428 {
                    input.clicked = Some((wid("capture.open"), MouseButton::Left));
                }
                if n == 429 {
                    input.clicked = Some((wid("capture.dismiss"), MouseButton::Left));
                }
                let mut ui = Ui::new(c, &mut input, &mut hits, now);
                match phase {
                    1 => {
                        let level = if n < 52 {
                            28
                        } else if n < 69 {
                            49
                        } else {
                            68
                        };
                        draw_hud(&mut ui, body, &HudKind::Volume { level, muted: false });
                        if (53..58).contains(&n) {
                            changing |= ui.anim_requested();
                        }
                    }
                    2 => draw_system_peek(
                        &mut ui,
                        body,
                        &PeekKind::Memory {
                            percent: 93,
                            free_mb: 2240,
                        },
                    ),
                    3 => draw_hud(&mut ui, body, &HudKind::Mic(true)),
                    4 => draw_capture_peek(&mut ui, &mut st, body),
                    _ => {
                        crate::activities::update_closed_title(&mut st);
                        crate::activities::draw_closed(&mut ui, &mut st, body);
                    }
                }
            });
            c.pop_shape_mask();
        }
        gfx.end().unwrap();
        input.end_frame();
        if n == 88 {
            export(&gfx, "volume");
        }
        if n == 185 {
            export(&gfx, "memory");
        }
        if n == 300 {
            export(&gfx, "mic");
        }
        if n == 400 {
            export(&gfx, "capture");
        }
        if movie {
            export(&gfx, &format!("frame-{n:04}"));
        }
    }
    assert!(changing && island.settled());
    assert_eq!(st.cmds, [Command::OpenCapture, Command::DismissCapture]);
}

#[test]
fn switch_animation_moves_in_the_middle_and_comes_to_rest() {
    let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
    gfx.set_surface(100, 100).unwrap();
    let mut input = Input::default();
    let mut hits = Vec::new();
    let mut intermediate = false;
    let id = wid("fixture.switch");
    for i in 0..65 {
        let mut c = gfx
            .begin(RECT {
                left: 0,
                top: 0,
                right: 100,
                bottom: 100,
            })
            .unwrap();
        let mut ui = Ui::new(&mut c, &mut input, &mut hits, i as f64 / 60.0);
        let n = ui.motion(id, if i == 0 { 0.0 } else { 1.0 }, 0.0, true);
        if i > 0 && (0.1..0.9).contains(&n) {
            intermediate = true;
        }
        if i == 64 {
            assert_eq!(n, 1.0);
            assert!(!ui.anim_requested());
        }
        gfx.end().unwrap();
    }
    assert!(intermediate);
}

#[test]
fn direct_reply_and_clipboard_edit_use_the_foremost_button() {
    let mut st = fixture();
    st.settings.notices.app_notifications = true;
    let mut input = Input::default();
    let id = st.keep_notice(chat_notice("Teams", "Demo", "Hello", true));
    st.ui.notices.show(None);
    let hits = render(&mut st, &mut input, true, 1, "");
    input.mouse = Some(hits.iter().find(|h| h.id == wid_n("notices.row", id)).unwrap().rect.center());
    click(&mut st, &mut input, wid_n("notices.quick", id));
    assert_eq!(input.focused, Some(wid("notices.reply")));
    assert!(st.cmds.is_empty());
    st.ui.notices.close();
    st.page = PageKind::Clipboard;
    input = Input::default();
    let clip = st.clips.add("item b\nitem a", 123).unwrap();
    let hits = render(&mut st, &mut input, true, 1, "");
    input.mouse = Some(hits.iter().find(|h| h.id == wid_n("clip.row", clip)).unwrap().rect.center());
    click(&mut st, &mut input, wid_n("clip.edit", clip));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::SetPage(PageKind::Search)]);
    st.page = PageKind::Search;
    click(&mut st, &mut input, wid_n("dev.op", 7));
    click(&mut st, &mut input, wid("dev.copy"));
    assert_eq!(st.cmds, [Command::CopyText("item a\nitem b".to_string())]);
}

#[test]
fn recent_screenshots_are_bounded_and_export_only_on_request() {
    use crate::services::screenshot::Shot;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    let rgba = image::RgbaImage::from_pixel(160, 90, image::Rgba([52, 93, 195, 255]));
    let mut shot = Shot {
        id: 1,
        png: crate::services::screenshot::encode_png(&rgba).unwrap().into(),
        width: 160,
        height: 90,
        preview: crate::services::clipboard::scaled_image(&rgba, 160, 90),
    };
    st.ui.controls.open = true;
    for n in (1..=23).rev() {
        shot.id = n;
        st.ui.controls.gallery.add(shot.clone());
    }
    assert_eq!(st.ui.controls.gallery.items.len(), 20);
    assert_eq!(st.ui.controls.gallery.items[0].id, 23);
    click(&mut st, &mut input, wid("panel.gallery"));
    assert!(st.ui.controls.gallery.open);
    st.cmds.clear();
    render(&mut st, &mut input, true, 1, "gallery");
    click(&mut st, &mut input, wid("gallery.next"));
    click(&mut st, &mut input, wid_n("gallery.action", 0));
    assert!(st.cmds.is_empty());
    click(&mut st, &mut input, wid_n("gallery.action", 2));
    assert_eq!(st.cmds, [Command::ExportShot(22, true, 75)]);
    click(&mut st, &mut input, wid_n("gallery.action", 3));
    assert_eq!(st.ui.controls.gallery.items.len(), 20);
    click(&mut st, &mut input, wid_n("gallery.action", 3));
    assert!(st.ui.controls.gallery.items.is_empty());
}

#[test]
fn new_workflows_have_separate_entry_points() {
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Search;
    let mut input = Input::default();
    let hits = render(&mut st, &mut input, true, 1, "search-actions");
    for key in ["search.windows", "search.dev"] {
        let p = hits.iter().find(|h| h.id == wid(key)).expect(key).rect.center();
        assert_eq!(hits.iter().rev().find(|h| h.rect.contains(p)).unwrap().id, wid(key));
    }
    click(&mut st, &mut input, wid("search.dev"));
    let hits = render(&mut st, &mut input, true, 1, "dev-panel");
    assert!(hits.iter().any(|h| h.id == wid("dev.input")));
    input.keys.push(crate::ui::KeyInput::Paste("z\na".into()));
    render(&mut st, &mut input, true, 1, "");
    click(&mut st, &mut input, wid_n("dev.op", 7));
    click(&mut st, &mut input, wid("dev.copy"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::CopyText("a\nz".into())]);
    click(&mut st, &mut input, wid("extra.back"));
    click(&mut st, &mut input, wid("search.windows"));
    let hits = render(&mut st, &mut input, true, 1, "window-panel");
    assert!(hits.iter().any(|h| h.id == wid("windows.input")));
    st.cmds.clear();
    click(&mut st, &mut input, wid_n("windows.item", 2));
    assert_eq!(st.cmds, [Command::Search(crate::commands::SearchCmd::SwitchWindow(2, 2))]);
    st.page = PageKind::Clipboard;
    st.ui.clipboard.tab = crate::pages::clipboard::ClipTab::Agents;
    click(&mut st, &mut input, wid("agents.ask"));
    st.cmds.clear();
    let hits = render(&mut st, &mut input, true, 1, "ask-panel");
    assert!(hits.iter().any(|h| h.id == wid("ask.input")));
    click(&mut st, &mut input, wid("ask.claude"));
    click(&mut st, &mut input, wid("ask.codex"));
    click(&mut st, &mut input, wid("ask.send"));
    assert!(st.cmds.is_empty());
    input.just_pressed = true;
    input.clicked = Some((wid("ask.input"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(input.focused, Some(wid("ask.input")));
    input.keys.push(crate::ui::KeyInput::Paste("Hello".into()));
    render(&mut st, &mut input, false, 1, "");
    assert!(st.cmds.is_empty());
    click(&mut st, &mut input, wid("ask.send"));
    click(&mut st, &mut input, wid("ask.send"));
    assert_eq!(
        st.cmds,
        [Command::Agents(crate::commands::AgentCmd::Ask(
            crate::services::sessions::Provider::Codex,
            "Hello".into()
        ))]
    );
}

#[test]
fn search_page_asks_first_then_finds_opens_and_reveals() {
    use crate::commands::SearchCmd;
    use crate::services::search::{Kind, Query, Row, Shape, Status, Update};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Search;
    let mut input = Input::default();
    let hits = render(&mut st, &mut input, false, 2, "search-welcome");
    assert!(hits.iter().any(|h| h.id == wid("search.field")));
    // Chưa bật tìm tệp: vẫn tìm được trong NamiBar, và không gửi gì cho bộ máy.
    let now = st.local;
    st.store.todo.add("Gửi báo giá cho khách", None, now);
    st.store.notes.add("Mẫu báo giá: cộng VAT 10%".into(), 9000);
    st.clips.add("Báo giá quý IV đã duyệt", 9400);
    st.ui.search.query = "bao gia".into();
    render(&mut st, &mut input, false, 2, "search-mine");
    assert!(st.cmds.is_empty());
    st.ui.search.query = "250 km in miles".into();
    render(&mut st, &mut input, false, 2, "search-answer");
    st.ui.search.query.clear();
    input.clicked = Some((wid("search.enable"), MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Search(SearchCmd::Enable)]);

    st.settings.search.enabled = true;
    st.ui.search.show_all();
    st.ui.search.focus = true;
    st.ui.search.receive(Update::Status(Status {
        busy: true,
        entries: 48213,
        pending: 0,
    }));
    render(&mut st, &mut input, false, 2, "search-empty");
    assert_eq!(input.focused, Some(wid("search.field")));
    st.cmds.clear();
    let ask = Query {
        text: "bao gia".into(),
        kind: Kind::All,
    };
    input.keys = "bao gia".chars().map(crate::ui::KeyInput::Char).collect();
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Search(SearchCmd::Query(ask.clone()))]);
    let row = |id: u64, name: &str, dir: &str, shape: Shape, snippet: Option<&str>| Row {
        id,
        name: name.into(),
        dir: dir.into(),
        path: format!(r"{dir}\{name}"),
        shape,
        snippet: snippet.map(str::to_string),
    };
    st.ui.search.receive(Update::Status(Status {
        busy: false,
        entries: 186420,
        pending: 0,
    }));
    st.ui.search.receive(Update::Results {
        query: ask,
        rows: vec![
            row(1, "Báo giá", r"D:\Công việc", Shape::Folder, None),
            row(2, "Báo giá quý IV.xlsx", r"D:\Công việc\Báo giá", Shape::File, None),
            row(3, "Bao gia van phong pham.png", r"C:\Users\Nami\Downloads", Shape::Image, None),
            row(4, "Báo Giá Nhanh", r"C:\ProgramData", Shape::App, None),
            row(
                5,
                "Biên bản họp 12-12.docx",
                r"C:\Users\Nami\Documents",
                Shape::File,
                Some("… thống nhất gửi báo giá cho khách trước thứ Sáu, kèm bảng khối lượng …"),
            ),
            row(6, "Mẫu báo giá cũ.docx", r"D:\Lưu trữ", Shape::File, None),
        ],
        total: 6,
        corrected: false,
    });
    let hits = render(&mut st, &mut input, false, 1, "");
    let second = hits.iter().find(|h| h.id == wid_n("search.row", 2)).unwrap().rect;
    input.mouse = Some(second.center());
    let hits = render(&mut st, &mut input, false, 2, "search-results");
    render(&mut st, &mut input, true, 2, "search-light");
    // Hai mục của NamiBar đứng trên, rồi tới tệp.
    let y = |id| hits.iter().find(|h| h.id == id).unwrap().rect.y;
    let mine: Vec<f32> = [3u64 << 56 | 1, 4 << 56 | 1, 5 << 56 | 1]
        .iter()
        .filter_map(|k| hits.iter().find(|h| h.id == wid_n("search.mine", *k)))
        .map(|h| h.rect.y)
        .collect();
    assert_eq!(mine.len(), 2);
    assert!(mine.iter().all(|m| *m < y(wid_n("search.row", 1))));
    assert!(st.cmds.is_empty());
    // Nút nằm trên dòng: bấm nút không được mở luôn tệp.
    let reveal = wid_n("search.reveal", 2);
    let p = hits.iter().find(|h| h.id == reveal).unwrap().rect.center();
    assert_eq!(hits.iter().rev().find(|h| h.rect.contains(p)).unwrap().id, reveal);
    input.clicked = Some((reveal, MouseButton::Left));
    render(&mut st, &mut input, false, 1, "");
    let path = r"D:\Công việc\Báo giá\Báo giá quý IV.xlsx".to_string();
    assert_eq!(
        std::mem::take(&mut st.cmds),
        [Command::Search(SearchCmd::Reveal { id: 2, path: path.clone() })]
    );
    // Hai mục của NamiBar, "Báo giá", rồi tới bảng tính.
    use crate::ui::KeyInput::{Down, Enter};
    input.keys = vec![Down, Down, Down, Enter];
    render(&mut st, &mut input, false, 1, "");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Search(SearchCmd::Open { id: 2, path })]);
}

#[test]
fn claude_panel_asks_before_sending_and_adds_only_picked_tasks() {
    use crate::commands::AssistCmd;
    use crate::pages::assist::AssistPhase;
    use crate::services::sessions::assist::AssistError;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Todo;
    let today = Date::of(&st.local);
    st.store.todo.add("Cập nhật dự toán", Some(today), st.local);
    let late = st.store.todo.add("Gửi báo giá", Some(today.add_days(-1)), st.local).unwrap();
    let mut input = Input::default();
    render(&mut st, &mut input, false, 2, "todo");
    assert_eq!(pages::open_height(st.page, &st), pages::PAGE_H);
    let click = |st: &mut AppState, input: &mut Input, id, name: &str| {
        input.clicked = Some((id, MouseButton::Left));
        let hits = render(st, input, false, 2, name);
        (hits, std::mem::take(&mut st.cmds))
    };
    let (_, cmds) = click(&mut st, &mut input, wid("todo.assist"), "");
    assert!(cmds.is_empty(), "opening the panel sends nothing");
    render(&mut st, &mut input, false, 2, "assist-intro");
    assert_eq!(pages::open_height(st.page, &st), pages::assist::OPEN_H);
    let (_, cmds) = click(&mut st, &mut input, wid("assist.plan"), "");
    assert_eq!(cmds, [Command::Assist(AssistCmd::Plan)]);
    let text = "Chào anh, nhờ anh gọi lại cho bên in lúc 3h chiều mai và gửi file logo trước thứ Sáu giúp em nhé.";
    st.clips.add(text, 9900);
    let (hits, cmds) = click(&mut st, &mut input, wid("assist.split"), "assist-preview");
    assert!(cmds.is_empty() && hits.iter().any(|h| h.id == wid("assist.send")));
    let (_, cmds) = click(&mut st, &mut input, wid("assist.send"), "");
    assert_eq!(cmds, [Command::Assist(AssistCmd::Split(text.into()))]);
    st.ui.assist.preview = Default::default();
    st.ui.assist.phase = AssistPhase::Running;
    let (_, cmds) = click(&mut st, &mut input, wid("assist.plan"), "assist-running");
    assert!(cmds.is_empty(), "one request at a time");
    st.ui.assist.phase = AssistPhase::Error(AssistError::SignedOut);
    render(&mut st, &mut input, false, 2, "assist-error");
    st.ui.assist.phase = AssistPhase::Idle;
    let reply = serde_json::json!({"tasks": [
        {"title": "", "task_id": late, "date": null, "time": "10:30", "reason": "Quá hạn từ hôm qua"},
        {"title": "Gọi lại cho bên in", "task_id": null, "date": "2026-12-29", "time": "15:00", "reason": "Khách nhắn nhờ gọi lại chiều mai"},
        {"title": "Soát bảng lương tháng 12", "task_id": null, "date": null, "time": null, "reason": "Phiên Claude Code Tài chính còn dở"},
        {"title": "Đặt phòng họp", "task_id": null, "date": null, "time": null, "reason": "Có trong ghi chú"}
    ]});
    assert_eq!(st.store.assist.receive(&reply, false, &st.store.todo, today), Some(4));
    let hits = render(&mut st, &mut input, false, 2, "assist");
    render(&mut st, &mut input, true, 2, "assist-light");
    let body = Rect::new(16.0, 12.0, pages::PAGE_W, pages::assist::OPEN_H);
    assert!(hits
        .iter()
        .filter(|h| h.id == wid("assist.all"))
        .all(|h| h.rect.bottom() <= body.bottom()));
    let second = st.store.assist.items[1].id;
    let (_, cmds) = click(&mut st, &mut input, wid_n("assist.add", second), "");
    assert_eq!(cmds, [Command::Assist(AssistCmd::Accept(second))]);
    let (_, cmds) = click(&mut st, &mut input, wid_n("assist.skip", second), "");
    assert_eq!(cmds, [Command::Assist(AssistCmd::Dismiss(second))]);
    let (_, cmds) = click(&mut st, &mut input, wid("assist.all"), "");
    assert_eq!(cmds, [Command::Assist(AssistCmd::AcceptAll)]);
    st.page = PageKind::Dashboard;
    render(&mut st, &mut input, false, 2, "assist-home");
}

fn demo_agent(app: notchneik_core::agents::AgentApp, id: &str, title: &str, state: notchneik_core::agents::AgentState) -> Agent {
    Agent {
        app,
        id: id.into(),
        title: title.into(),
        project: "Văn phòng".into(),
        state,
        since: 9_400_000,
        pid: Some(7),
    }
}

#[test]
fn ai_panel_shows_sessions_and_stops_only_on_a_second_click() {
    use crate::commands::AgentCmd;
    use crate::pages::agents::{LimitReading, Note};
    use crate::pages::clipboard::ClipTab;
    use crate::services::sessions::watch::JobRow;
    use notchneik_core::agents::{AgentApp, AgentState, Ask, Limit, Window};
    use notchneik_core::settings::AiTarget;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Clipboard;
    st.ui.clipboard.tab = ClipTab::Agents;
    let mut input = Input::default();
    render(&mut st, &mut input, false, 2, "ai-empty");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Agents(AgentCmd::Watching)]);
    st.agents.claude = LimitReading::SignedOut;
    st.agents.codex = LimitReading::OwnService;
    input.clicked = Some((wid_n("agents.setup", 0), MouseButton::Left));
    render(&mut st, &mut input, false, 2, "ai-setup");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Agents(AgentCmd::SignIn)]);
    let limit = |window, used, left: i64| Limit {
        window,
        used,
        resets_at: 10_000 + left,
    };
    st.agents.claude = LimitReading::Read(
        vec![limit(Window::FiveHours, 84.0, 5_400), limit(Window::Week, 37.0, 300_000)],
        9_900.0,
    );
    st.agents.codex = LimitReading::Missing;
    st.agents.now.agents = vec![
        demo_agent(AgentApp::Claude, "a", "Soạn báo giá tháng 1", AgentState::Waiting(Ask::Permission)),
        demo_agent(AgentApp::Claude, "b", "Dọn thư mục hợp đồng", AgentState::Busy),
        demo_agent(AgentApp::Codex, "c", "Trang giới thiệu", AgentState::Idle),
    ];
    st.agents.now.jobs = (0..2)
        .map(|i| JobRow {
            root: (40 + i, 1),
            label: "npm run dev".into(),
            project: "Trang giới thiệu".into(),
            ports: vec![5173 + i as u16],
            left_running: i == 0,
        })
        .collect();
    let click = |st: &mut AppState, input: &mut Input, id, name: &str| {
        input.clicked = Some((id, MouseButton::Left));
        render(st, input, false, 2, name);
        std::mem::take(&mut st.cmds)
    };
    let hits = render(&mut st, &mut input, false, 2, "ai-panel");
    render(&mut st, &mut input, true, 2, "ai-panel-light");
    let body = Rect::new(16.0, 12.0, pages::PAGE_W, pages::open_height(st.page, &st));
    for key in ["agents.claude", "agents.duet", "agents.chatgpt", "agents.codex", "agents.reload"] {
        let r = hits.iter().find(|h| h.id == wid(key)).unwrap().rect;
        assert!(r.right() <= body.right() && r.bottom() <= body.bottom(), "{key}");
        let top = hits.iter().rev().find(|h| h.rect.contains(r.center())).unwrap();
        assert_eq!(top.id, wid(key), "nothing covers {key}");
    }
    st.cmds.clear();
    assert_eq!(
        click(&mut st, &mut input, wid_n("agents.show", 0), ""),
        [Command::Agents(AgentCmd::Show(AgentApp::Claude, "a".into()))]
    );
    assert_eq!(
        click(&mut st, &mut input, wid("agents.duet"), ""),
        [Command::Agents(AgentCmd::Open(AiTarget::Duet))]
    );
    assert!(click(&mut st, &mut input, wid_n("agents.stop", 40), "ai-stop").is_empty());
    assert_eq!(
        click(&mut st, &mut input, wid_n("agents.stop", 40), ""),
        [Command::Agents(AgentCmd::Stop((40, 1)))]
    );
    st.ui.agents.tell(Note::Stopped, st.now);
    render(&mut st, &mut input, false, 2, "ai-stopped");
    st.settings.ai.watch = false;
    assert_eq!(
        click(&mut st, &mut input, wid("agents.on"), "ai-off"),
        [Command::Agents(AgentCmd::SetWatch(true))]
    );
    st.settings.ai.watch = true;
    st.page = PageKind::Dashboard;
    render(&mut st, &mut input, false, 2, "ai-home");
}

#[test]
fn todays_tasks_go_to_duet_only_after_they_were_shown() {
    use crate::commands::AssistCmd;
    use crate::pages::assist::Preview;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.page = PageKind::Todo;
    st.ui.assist.open = Some(true);
    let mut input = Input::default();
    let click = |st: &mut AppState, input: &mut Input, key: &str, name: &str| {
        input.clicked = Some((wid(key), MouseButton::Left));
        render(st, input, false, 2, name);
        std::mem::take(&mut st.cmds)
    };
    assert!(click(&mut st, &mut input, "assist.duet", "duet-none").is_empty());
    assert_eq!(st.ui.assist.preview, Preview::NoTasks);
    st.store.todo.add("Gửi báo giá", Some(Date::of(&st.local)), st.local).unwrap();
    assert!(click(&mut st, &mut input, "assist.duet", "duet").is_empty());
    let sent = click(&mut st, &mut input, "assist.duet_go", "");
    assert!(matches!(&sent[..], [Command::Assist(AssistCmd::Duet(text))] if text.contains("- Gửi báo giá")));
}

#[test]
fn agent_alerts_lead_to_the_session_and_settings_fit() {
    use crate::activities::draw_agent_peek;
    use crate::commands::AgentCmd;
    use crate::state::PeekKind;
    use notchneik_core::agents::{AgentApp, AgentState, Ask, Limit, News, Window};
    use notchneik_core::settings::AiTarget;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let ask = demo_agent(AgentApp::Claude, "a", "Soạn báo giá tháng 1", AgentState::Waiting(Ask::Input));
    let done = demo_agent(AgentApp::Codex, "c", "Trang giới thiệu công ty", AgentState::Idle);
    let limit = Limit {
        window: Window::FiveHours,
        used: 95.0,
        resets_at: 0,
    };
    for (name, kind, want) in [
        (
            "alert-ask",
            PeekKind::Agent(ask, News::NeedsYou(Ask::Input)),
            AgentCmd::Show(AgentApp::Claude, "a".into()),
        ),
        (
            "alert-done",
            PeekKind::Agent(done, News::Finished),
            AgentCmd::Show(AgentApp::Codex, "c".into()),
        ),
        (
            "alert-limit",
            PeekKind::AgentLimit(AgentApp::Claude, limit),
            AgentCmd::Open(AiTarget::Panel),
        ),
    ] {
        let mut input = Input {
            clicked: Some((wid("agent.peek"), MouseButton::Left)),
            ..Input::default()
        };
        offscreen(400, 96, name, &mut input, |ui| {
            let body = Rect::new(45.0, 16.0, 310.0, 60.0);
            ui.c.fill_rect(Rect::new(0.0, 0.0, 400.0, 96.0), Color::hex(0x132034));
            ui.c.notch(body, 26.0, 0.0, Color::black(1.0), Some(look::SMOKE.border));
            draw_agent_peek(ui, &mut st, body, &kind);
        });
        assert_eq!(std::mem::take(&mut st.cmds), [Command::Agents(want)]);
    }
    let settings = st.settings.clone();
    offscreen(560, 640, "ai-settings", &mut Input::default(), |ui| {
        ui.c.fill_rect(Rect::new(0.0, 0.0, 560.0, 640.0), Color::hex(0xf2f2f7));
        let area = Rect::new(0.0, 0.0, 560.0, 640.0);
        crate::settings_window::draw_section(
            ui,
            crate::settings_window::Section::Todo,
            &settings,
            area,
            100.0,
            &mut Default::default(),
        );
    });
}

/// One frame at twice the size, without the notch page around it.
fn offscreen(w: i32, h: i32, name: &str, input: &mut Input, draw: impl FnOnce(&mut Ui)) {
    let mut gfx = Gfx::software(192.0, HWND::default()).unwrap();
    gfx.set_surface(w * 2, h * 2).unwrap();
    gfx.set_look(&look::SMOKE);
    let mut hits = Vec::new();
    {
        let mut c = gfx
            .begin(RECT {
                left: 0,
                top: 0,
                right: w * 2,
                bottom: h * 2,
            })
            .unwrap();
        draw(&mut Ui::new(&mut c, input, &mut hits, 100.0));
    }
    gfx.end().unwrap();
    if !name.is_empty() {
        export(&gfx, name);
    }
}

/// The closed bar upright beside the left edge: plain, in focus, and with music.
#[test]
fn side_pill_preview() {
    use notchneik_core::settings::NotchAnchor;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.settings.anchor = NotchAnchor::MiddleLeft;
    let pill = crate::activities::SIDE_PILL;
    let mut gfx = Gfx::software(96.0 * 3.0, HWND::default()).unwrap();
    let (w, h) = (240.0, 130.0);
    gfx.set_surface(w as i32 * 3, h as i32 * 3).unwrap();
    gfx.set_look(&look::SMOKE);
    let mut input = Input::default();
    let mut hits = Vec::new();
    {
        let mut c = gfx
            .begin(RECT {
                left: 0,
                top: 0,
                right: w as i32 * 3,
                bottom: h as i32 * 3,
            })
            .unwrap();
        c.fill_rect(Rect::new(0.0, 0.0, w, h), Color::hex(0x132034));
        for i in 0..3 {
            if i == 1 {
                st.pomodoro.start(st.wall - 183.0);
            }
            if i == 2 {
                if let Some(crate::events::AppEvent::Media(m)) =
                    crate::sim::parse(r#"{"media":{"title":"Bản tin sáng","playing":true,"art":"square"}}"#)
                {
                    st.media = m;
                }
            }
            assert!(crate::activities::side_pill(&st));
            let body = Rect::new(18.0 + i as f32 * 78.0, 16.0, pill.w, pill.h);
            c.notch(body, pill.r, 0.0, Color::black(1.0), Some(look::SMOKE.border));
            let mut ui = Ui::new(&mut c, &mut input, &mut hits, 100.0);
            crate::activities::draw_closed(&mut ui, &mut st, body);
        }
    }
    gfx.end().unwrap();
    export(&gfx, "side");
}

/// The small bar on the other screens, in each of its shapes.
#[test]
fn twin_preview() {
    use crate::twin::{draw, Face};
    use notchneik_core::settings::{NotchAnchor, Style};
    let mut st = fixture();
    let lying = crate::island::Geom::new(crate::activities::CLOSED_W, 30.0, 15.0);
    for (name, anchor, slim, geom) in [
        ("twin-top", NotchAnchor::TopCenter, false, lying),
        ("twin-side", NotchAnchor::MiddleRight, false, crate::activities::SIDE_PILL),
        ("twin-slim", NotchAnchor::MiddleRight, true, crate::activities::SIDE_SLIM),
    ] {
        st.settings.anchor = anchor;
        let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
        let face = Face {
            time: "09:41".into(),
            slim,
            upright: anchor.column() != 1,
            floating: true,
            geom,
            at: (100, 50),
            dpi: 288.0,
            style: Style::Smoke,
        };
        assert_eq!(
            draw(&mut gfx, &face, &look::SMOKE, &mut st).unwrap(),
            (97, 47),
            "room for the border"
        );
        export(&gfx, name);
    }
}

fn click(st: &mut AppState, input: &mut Input, id: crate::ui::WidgetId) {
    let hits = render(st, input, false, 1, "");
    let hit = hits.iter().find(|h| h.id == id).expect("the button is there");
    input.mouse = Some(hit.rect.center());
    input.clicked = Some((id, MouseButton::Left));
    render(st, input, false, 1, "");
}

fn tools_fixture() -> AppState {
    let mut st = fixture();
    st.ui.tools.show();
    st
}

#[test]
fn tools_convert_goes_from_choice_to_result() {
    use crate::commands::ToolCmd;
    use crate::services::convert::{News, Outcome, Picked};
    use notchneik_core::convert::{Kind, To};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    let mut input = Input::default();
    render(&mut st, &mut input, false, 2, "tools-convert");
    click(&mut st, &mut input, wid("tools.pick"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::Pick)]);
    let files = vec!["D:\\Hồ sơ\\Báo giá.docx".to_string()];
    let picked = Picked {
        kind: Kind::Document,
        files,
        skipped: 0,
        office: true,
    };
    st.ui.tools.news(News::Picked(Some(picked)));
    render(&mut st, &mut input, false, 2, "tools-offers");
    click(&mut st, &mut input, wid_n("tools.to", To::Pdf as u64));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::Start(To::Pdf))]);
    let job = st.ui.tools.begin(To::Pdf);
    st.ui.tools.news(News::Progress { job, part: 0.4 });
    render(&mut st, &mut input, false, 2, "tools-job");
    // Đóng thanh khi đang đổi: lần mở sau vẫn thấy lượt này.
    st.ui.tools.leave();
    assert!(st.ui.tools.open);
    // Tin của một lượt cũ không làm gì.
    let outcome = Outcome {
        made: vec!["D:\\Hồ sơ\\Báo giá.pdf".into()],
        ..Default::default()
    };
    let old = News::Done {
        job: job + 1,
        outcome: outcome.clone(),
    };
    assert!(st.ui.tools.news(old).is_none() && st.ui.tools.job.is_some());
    assert!(st.ui.tools.news(News::Done { job, outcome }).is_some());
    st.ui.tools.leave();
    assert!(st.ui.tools.open, "the result has not been seen");
    render(&mut st, &mut input, false, 2, "tools-done");
    click(&mut st, &mut input, wid("tools.open"));
    let open = ToolCmd::Open("D:\\Hồ sơ\\Báo giá.pdf".into());
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(open)]);
    st.ui.tools.leave();
    assert!(!st.ui.tools.open);
}

#[test]
fn tools_sheet_is_typed_line_by_line() {
    use crate::commands::ToolCmd;
    use crate::pages::tools::Tab;
    use crate::ui::KeyInput;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    st.ui.tools.tab = Tab::Calc;
    let mut input = Input::default();
    render(&mut st, &mut input, true, 2, "tools-calc-empty");
    let hits = render(&mut st, &mut input, false, 1, "");
    let field = hits.iter().find(|h| h.id == wid_n("calc.line", 0)).unwrap().rect.center();
    (input.mouse, input.press_pos) = (Some(field), Some(field));
    (input.pressed_id, input.just_pressed) = (Some(wid_n("calc.line", 0)), true);
    input.down = true;
    render(&mut st, &mut input, false, 1, "");
    (input.pressed_id, input.down) = (None, false);
    let mut keys = |st: &mut AppState, k: Vec<KeyInput>| {
        input.keys = k;
        render(st, &mut input, false, 1, "");
    };
    let typed = |s: &str| s.chars().map(KeyInput::Char).collect::<Vec<_>>();
    let mut all = typed("đơn giá = 250000");
    all.push(KeyInput::Enter);
    all.extend(typed("đơn giá * 12"));
    keys(&mut st, all);
    assert_eq!(st.store.sheets.text(), "đơn giá = 250000\nđơn giá * 12");
    keys(
        &mut st,
        vec![KeyInput::Enter, KeyInput::Paste("250 km in miles\r\n100 usd in vnd\r\n".into())],
    );
    assert_eq!(st.store.sheets.text().lines().count(), 4);
    // Xóa dòng trống, lên xuống giữa các dòng.
    keys(&mut st, vec![KeyInput::Enter]);
    assert_eq!(st.store.sheets.text().split('\n').count(), 5);
    keys(&mut st, vec![KeyInput::Backspace]);
    assert_eq!(st.store.sheets.text().split('\n').count(), 4);
    keys(&mut st, vec![KeyInput::Up, KeyInput::Up]);
    st.cmds.clear();
    render(&mut st, &mut input, false, 2, "tools-calc");
    click(&mut st, &mut input, wid_n("calc.answer", 1));
    let cmds = std::mem::take(&mut st.cmds);
    let [Command::Tool(ToolCmd::CopyAnswer(v))] = &cmds[..] else {
        panic!("{cmds:?}")
    };
    assert_eq!(v.for_pasting(','), "3000000");
    click(&mut st, &mut input, wid("calc.rates"));
    assert_eq!(st.cmds, [Command::Tool(ToolCmd::FetchRates)]);
}

#[test]
fn tools_text_changes_the_latest_clip() {
    use crate::commands::ToolCmd;
    use crate::pages::tools::Tab;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    st.ui.tools.tab = Tab::Text;
    let mut input = Input::default();
    render(&mut st, &mut input, false, 2, "tools-text-empty");
    st.clips.add("cũ", 9000);
    st.clips.add("CỘNG HÒA xã hội", 9500);
    render(&mut st, &mut input, false, 2, "tools-text");
    click(&mut st, &mut input, wid_n("text.tool", 0));
    let [Command::Tool(ToolCmd::Copy(text))] = &st.cmds[..] else {
        panic!("{:?}", st.cmds)
    };
    assert!(!text.is_empty() && text != "cũ");
    st.cmds.clear();
    click(&mut st, &mut input, wid("text.vi"));
    assert!(matches!(&st.cmds[..], [Command::Tool(ToolCmd::Translate(t, "vi"))] if t == "CỘNG HÒA xã hội"));
    st.cmds.clear();
    st.ui.tools.tab = Tab::Voice;
    render(&mut st, &mut input, false, 2, "tools-voice");
    click(&mut st, &mut input, wid("voice.both"));
    click(&mut st, &mut input, wid("voice.go"));
    assert!(matches!(&st.cmds[..], [Command::Tool(ToolCmd::RecordVoice(true))]));
    st.ui.tools.close();
    st.ui.controls.open = true;
    render(&mut st, &mut input, false, 2, "controls");
}

#[test]
fn notices_show_their_buttons() {
    use crate::commands::NoticeCmd;
    use notchneik_core::notify::parse_args;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let args = |list: &[&str]| parse_args(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap();
    let ask = args(&[
        "Chạy bộ kiểm thử?",
        "Dự án bán hàng",
        "--app",
        "Claude Code",
        "--action",
        "yes=Đồng ý",
        "--action",
        "no=Bỏ qua",
    ]);
    let done = args(&["Đã xuất xong báo cáo", "142 dòng", "--app", "Excel", "--level", "success"]);
    let mut st = fixture();
    let mut input = Input::default();
    let mut gfx = Gfx::software(192.0, HWND::default()).unwrap();
    gfx.set_surface(840, 320).unwrap();
    gfx.set_look(&look::SMOKE);
    let mut hits = Vec::new();
    input.clicked = Some((wid_n("notice.action", 1), MouseButton::Left));
    {
        let mut c = gfx.begin(RECT::default()).unwrap();
        c.fill_rect(Rect::new(0.0, 0.0, 420.0, 160.0), Color::hex(0x132034));
        let mut ui = Ui::new(&mut c, &mut input, &mut hits, 100.0);
        for (i, n) in [&ask, &done].into_iter().enumerate() {
            let body = Rect::new(10.0, 10.0 + i as f32 * 75.0, [400.0, 310.0][i], 60.0);
            ui.c.fill_rrect(body, 26.0, Color::black(1.0));
            crate::activities::draw_notice_peek(&mut ui, &mut st, body, n);
        }
    }
    gfx.end().unwrap();
    export(&gfx, "notices");
    assert_eq!(st.cmds, [Command::Notice(NoticeCmd::Choose(1))]);
    let yes = hits.iter().find(|h| h.id == wid_n("notice.action", 0)).unwrap().rect;
    let no = hits.iter().find(|h| h.id == wid_n("notice.action", 1)).unwrap().rect;
    assert!(yes.right() < no.x && yes.x > 120.0);
}

/// The taskbar strip on a dark and a light taskbar: a task, music, a message, focus.
#[test]
fn taskbar_theme_buttons_apply_one_choice_each() {
    use crate::settings_window::{preview_section, Section};
    use notchneik_core::settings::TaskbarTheme;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    for (i, theme) in TaskbarTheme::ALL.into_iter().enumerate() {
        let id = wid_n("set.seg", wid("set.n.theme") ^ i as u64);
        let mut input = Input {
            clicked: Some((id, MouseButton::Left)),
            ..Default::default()
        };
        offscreen(560, 760, if i == 1 { "theme-buttons" } else { "" }, &mut input, |ui| {
            let area = Rect::new(0.0, 0.0, 560.0, 760.0);
            ui.c.fill_rect(area, Color::hex(0xf2f2f7));
            let (_, changed) = preview_section(ui, Section::Notices, &st.settings, area, 100.0, &mut Default::default());
            let center = ui.hits.iter().find(|h| h.id == id).unwrap().rect.center();
            assert_eq!(ui.hits.iter().rev().find(|h| h.rect.contains(center)).unwrap().id, id);
            st.settings.notices.taskbar_theme = theme;
            assert!(changed.as_ref() == Some(&st.settings));
        });
        let room = notchneik_core::ui::strip_layout::Room {
            left: 0,
            right: 1200,
            top: 0,
            bottom: 96,
            dpi: 192,
        };
        let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
        gfx.set_surface(1, 1).unwrap();
        crate::strip::preview(&mut gfx, &room, &crate::strip::idle(&st), &st);
        export(&gfx, &format!("theme-{i}"));
    }
}

#[test]
fn taskbar_palette_buttons_keep_the_selected_decoration() {
    use crate::settings_window::{preview_section, Section};
    use notchneik_core::settings::{TaskbarPalette, TaskbarTheme};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.settings.notices.taskbar_theme = TaskbarTheme::Tet;
    for i in [1, 2, 3, 0] {
        let id = wid_n("set.seg", wid("set.n.palette") ^ i as u64);
        let mut input = Input {
            clicked: Some((id, MouseButton::Left)),
            ..Default::default()
        };
        offscreen(560, 760, if i == 2 { "theme-colors" } else { "" }, &mut input, |ui| {
            let area = Rect::new(0.0, 0.0, 560.0, 760.0);
            ui.c.fill_rect(area, Color::hex(0xf2f2f7));
            let (_, changed) = preview_section(ui, Section::Notices, &st.settings, area, 100.0, &mut Default::default());
            let center = ui.hits.iter().find(|h| h.id == id).unwrap().rect.center();
            assert_eq!(ui.hits.iter().rev().find(|h| h.rect.contains(center)).unwrap().id, id);
            st.settings.notices.taskbar_palette = TaskbarPalette::ALL[i];
            assert!(changed.as_ref() == Some(&st.settings));
        });
        let room = notchneik_core::ui::strip_layout::Room {
            left: 0,
            right: 1200,
            top: 0,
            bottom: 96,
            dpi: 192,
        };
        let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
        gfx.set_surface(1, 1).unwrap();
        crate::strip::preview(&mut gfx, &room, &crate::strip::idle(&st), &st);
        export(&gfx, &format!("palette-{i}"));
    }
}

#[test]
fn taskbar_strip_preview() {
    use crate::state::PeekKind;
    use notchneik_core::ui::strip_layout::Room;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let message = PeekKind::AppNotice {
        id: 1,
        reply: false,
        app: "Zalo".into(),
        title: "Phòng Kế toán".into(),
        body: "Anh gửi giúp em báo giá đã ký trước 15 giờ chiều nay nhé".into(),
    };
    let mut lines = vec![crate::strip::idle(&st), crate::strip::alert(&message, &st, None).unwrap()];
    if let Some(crate::events::AppEvent::Media(m)) =
        crate::sim::parse(r#"{"media":{"title":"Bản tin sáng","artist":"VOV","playing":true}}"#)
    {
        st.media = m;
    }
    st.pomodoro.start(st.wall - 183.0);
    lines.push(crate::strip::idle(&st));
    st.media = None;
    lines.push(crate::strip::idle(&st));
    let ask = notchneik_core::agents::News::NeedsYou(notchneik_core::agents::Ask::Input);
    let agent = demo_agent(
        notchneik_core::agents::AgentApp::Claude,
        "a",
        "Soạn báo giá tháng 1",
        notchneik_core::agents::AgentState::Idle,
    );
    lines.push(crate::strip::alert(&PeekKind::Agent(agent, ask), &st, None).unwrap());
    let mut widths = Vec::new();
    for (bar, height) in [("tall", 48), ("low", 32)] {
        for (i, line) in lines.iter().enumerate() {
            let room = Room {
                left: 0,
                right: 1200,
                top: 0,
                bottom: height * 2,
                dpi: 192,
            };
            let mut gfx = Gfx::software(96.0, HWND::default()).unwrap();
            gfx.set_surface(1, 1).unwrap();
            crate::strip::preview(&mut gfx, &room, line, &st);
            assert_eq!(gfx.surf_h, (height - 8) * 2);
            widths.push(gfx.surf_w);
            export(&gfx, &format!("strip-{bar}-{i}"));
        }
    }
    assert!(widths.iter().all(|w| (192..=680).contains(w)), "{widths:?}");
    assert!(widths[1] > widths[0], "a message gets more room");
}

/// Google Calendar beside the tasks, on every page that shows the day, and its settings.
#[test]
fn calendar_events_sit_among_the_tasks() {
    use crate::pages::planner::PlannerView;
    use crate::settings_window::{CalendarPanel, Section, SettingsAction};
    use crate::state::CalStatus;
    use notchneik_core::gcal::{Calendar, Event};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let today = Date::of(&st.local);
    st.store.todo.add("Gửi báo giá", Some(today), st.local);
    let late = st.store.todo.add("Cập nhật dự toán", Some(today), st.local).unwrap();
    st.store.todo.set_time(late, Some(11 * 60));
    let e = |n, start, end, title: &str| Event {
        day: today.add_days(n),
        start,
        end,
        title: title.into(),
    };
    st.calendar.events = Calendar::new(vec![
        e(0, Some(8 * 60), Some(9 * 60), "Giao ban"),
        e(0, Some(10 * 60), Some(11 * 60), "Họp với bên in"),
        e(0, Some(14 * 60), Some(15 * 60), "Phỏng vấn"),
        e(3, None, None, "Nghỉ Tết"),
    ]);
    let mut input = Input::default();
    st.page = PageKind::Dashboard;
    render(&mut st, &mut input, false, 2, "cal-home");
    st.page = PageKind::Todo;
    st.cmds.clear();
    input.clicked = Some((crate::ui::wid_in(wid("todo"), ".event", 1), MouseButton::Left));
    render(&mut st, &mut input, false, 2, "cal-today");
    assert_eq!(std::mem::take(&mut st.cmds), [Command::OpenCalendarDay(today)]);
    let strip = crate::strip::idle(&st);
    assert_eq!(strip.words(), ("Họp với bên in", "10:00 – 11:00"));
    for (name, view) in [("cal-month", PlannerView::Month), ("cal-week", PlannerView::Week)] {
        st.ui.planner = crate::pages::planner::PlannerUi::open_at(today, None);
        st.ui.planner.view = view;
        offscreen(800, 560, name, &mut Input::default(), |ui| {
            let body = Rect::new(20.0, 20.0, pages::PLANNER_W, pages::PLANNER_H);
            ui.c.fill_rect(Rect::new(0.0, 0.0, 800.0, 560.0), Color::hex(0x132034));
            ui.c.notch(body, 32.0, 0.0, Color::black(1.0), Some(look::SMOKE.border));
            crate::pages::planner::draw(ui, &mut st, body);
        });
    }

    let base = st.settings.clone();
    let shoot = |name: &str, saved: &str, status, click: Option<&str>| {
        let mut settings = base.clone();
        settings.google_calendar = saved.into();
        let mut panel = CalendarPanel { status, wrong: false };
        let mut action = None;
        let mut input = Input {
            clicked: click.map(|key| (wid(key), MouseButton::Left)),
            ..Default::default()
        };
        offscreen(560, 760, name, &mut input, |ui| {
            let area = Rect::new(0.0, 0.0, 560.0, 760.0);
            ui.c.fill_rect(area, Color::hex(0xf2f2f7));
            action = crate::settings_window::draw_section(ui, Section::Todo, &settings, area, 100.0, &mut panel);
        });
        action
    };
    assert!(shoot("cal-settings-new", "", CalStatus::Off, None).is_none());
    let paste = shoot("", "", CalStatus::Off, Some("set.gcal.paste"));
    assert!(matches!(paste, Some(SettingsAction::PasteCalendar)));
    let get = shoot("", "", CalStatus::Off, Some("set.gcal.get"));
    assert!(matches!(get, Some(SettingsAction::OpenCalendarSettings)));
    let read = CalStatus::Read(fixture().local);
    assert!(shoot("cal-settings-on", "00ff", read, None).is_none());
    shoot("cal-settings-bad", "00ff", CalStatus::Refused, None);
}

/// Tai nghe Sony: pin từng bên và nút chống ồn, cho cả đời máy mới (WF) và cũ (WH-1000XM4).
#[test]
fn sony_card_shows_levels_and_switches_noise() {
    use notchneik_core::devices::sony::{NoiseMode, Status};
    use notchneik_core::devices::{Battery, DeviceId, DeviceKind, DeviceReading, Source};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    st.page = PageKind::Devices;
    st.settings.devices.enabled = true;
    let mut add = |id: &str, source, name: &str, kind, percent| {
        let r = DeviceReading {
            id: DeviceId(id.into()),
            source,
            name: name.into(),
            kind,
            battery: Some(Battery { percent, charging: None }),
            asleep: false,
        };
        st.devices.upsert(r, 100.0);
    };
    add("wf", Source::Vendor, "WF-1000XM5", DeviceKind::Headset, 70);
    add("mouse", Source::Bluetooth, "MX Master 3S", DeviceKind::Mouse, 55);
    add("kb", Source::Bluetooth, "Keychron K3", DeviceKind::Keyboard, 90);
    let (wf, wh) = (DeviceId("wf".into()), DeviceId("wh".into()));
    st.sony.entry(wf.clone()).or_default().status = Status::sample_earbuds();
    let hits = render(&mut st, &mut input, false, 2, "sony-wf");
    for id in ["devices.nc.on", "devices.nc.ambient", "devices.nc.off"] {
        assert!(hits.iter().any(|h| h.id == wid(id)), "{id}");
    }
    click(&mut st, &mut input, wid("devices.nc.on"));
    assert!(st.cmds.contains(&Command::SonyNoise(wf.clone(), NoiseMode::Cancelling)));
    // Bấm lại nút đang chọn thì không gửi gì.
    st.cmds.clear();
    click(&mut st, &mut input, wid("devices.nc.on"));
    assert!(st.cmds.is_empty());
    render(&mut st, &mut input, true, 2, "sony-wf-light");
    st.sony.get_mut(&wf).unwrap().unreachable = true;
    let hits = render(&mut st, &mut input, false, 2, "sony-unreachable");
    assert!(!hits.iter().any(|h| h.id == wid("devices.nc.on")));
    // Tai chụp: một mức pin.
    st.devices.clear();
    st.sony.clear();
    st.devices.upsert(
        DeviceReading {
            id: wh.clone(),
            source: Source::Vendor,
            name: "WH-1000XM4".into(),
            kind: DeviceKind::Headset,
            battery: Some(Battery {
                percent: 90,
                charging: None,
            }),
            asleep: false,
        },
        100.0,
    );
    st.sony.entry(wh).or_default().status = Status::sample_headphones();
    render(&mut st, &mut input, false, 2, "sony-wh");
}

#[test]
fn rename_panel_goes_from_recipe_to_undo() {
    use crate::commands::ToolCmd;
    use crate::services::rename::Done;
    use notchneik_core::rename::{items, Report, Why};
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    let mut input = Input::default();
    let at = |n: &str| format!("D:\\Hồ sơ\\{n}");
    st.ui.tools.rename.show(items([(at("Báo giá tháng 12.docx"), false)]));
    render(&mut st, &mut input, false, 2, "rename-one");
    let names = [
        "IMG_0412.jpg",
        "IMG_0413.jpg",
        "Hóa đơn.pdf",
        "IMG_0415.jpg",
        "Hợp đồng",
        "IMG_0417.jpg",
    ];
    let six = || items(names.iter().map(|n| (at(n), !n.contains('.'))));
    st.ui.tools.rename.show(six());
    render(&mut st, &mut input, false, 2, "rename-empty");
    // Chưa có gì đổi thì nút không làm gì.
    click(&mut st, &mut input, wid("rename.go"));
    assert!(st.cmds.is_empty());
    st.ui.tools.rename.recipe.find = "IMG_".into();
    st.ui.tools.rename.recipe.replace = "Kho ".into();
    click(&mut st, &mut input, wid("rename.marks"));
    click(&mut st, &mut input, wid("rename.date"));
    render(&mut st, &mut input, false, 2, "rename-many");
    render(&mut st, &mut input, true, 2, "rename-many-light");
    click(&mut st, &mut input, wid("rename.go"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::Rename)]);
    let today = notchneik_core::datetime::Date::of(&st.local);
    assert!(st.ui.tools.rename.plan(today).is_some());
    st.ui.tools.rename.recipe.before = "a/b".into();
    assert!(st.ui.tools.rename.plan(today).is_none());
    render(&mut st, &mut input, false, 2, "rename-problem");
    st.ui.tools.rename.finished(Done {
        report: Report {
            moves: vec![(at("IMG_0412.jpg"), at("Kho 0412.jpg"))],
            renamed: 5,
            failed: vec![("Hóa đơn.pdf".into(), Why::Busy)],
        },
        undone: false,
    });
    render(&mut st, &mut input, false, 2, "rename-done");
    click(&mut st, &mut input, wid("rename.undo"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::UndoRename)]);
    // Lần sau vẫn hoàn tác được từ bảng nhập.
    st.ui.tools.leave();
    assert!(!st.ui.tools.rename.open());
    st.ui.tools.open = true;
    st.ui.tools.rename.show(six());
    render(&mut st, &mut input, false, 2, "rename-again");
    click(&mut st, &mut input, wid("rename.undo_last"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::UndoRename)]);
}

#[test]
fn more_tools_can_be_switched_and_snippets_saved() {
    use crate::commands::ToolCmd;
    use crate::pages::tools::Tab;
    use crate::ui::KeyInput;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    let mut input = Input::default();
    click(&mut st, &mut input, wid("tools.tab.more"));
    assert_eq!(st.ui.tools.tab, Tab::More);
    click(&mut st, &mut input, wid("more.voice"));
    assert_eq!(st.ui.tools.tab, Tab::Voice);
    click(&mut st, &mut input, wid("tools.tab.more"));
    assert_eq!(st.ui.tools.tab, Tab::More);
    render(&mut st, &mut input, false, 2, "more-off");
    for (id, cmd) in [
        ("tools.awake", ToolCmd::KeepAwake(true)),
        ("more.queue", ToolCmd::PasteQueue(true)),
        ("more.color", ToolCmd::PickColor),
    ] {
        click(&mut st, &mut input, wid(id));
        assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(cmd)]);
    }
    // Chưa có mục nào: bật gõ tắt là mở chỗ thêm mục.
    click(&mut st, &mut input, wid("more.snippets.on"));
    assert!(st.cmds.is_empty());
    render(&mut st, &mut input, false, 2, "snippets-empty");
    let mut fill = |st: &mut AppState, id: &str, keys: Vec<KeyInput>| {
        let hits = render(st, &mut input, false, 1, "");
        let at = hits.iter().find(|h| h.id == wid(id)).unwrap().rect.center();
        (input.mouse, input.press_pos) = (Some(at), Some(at));
        (input.pressed_id, input.just_pressed, input.down) = (Some(wid(id)), true, true);
        render(st, &mut input, false, 1, "");
        (input.pressed_id, input.down) = (None, false);
        input.keys = keys;
        render(st, &mut input, false, 1, "");
    };
    fill(&mut st, "snip.key", ";tk".chars().map(KeyInput::Char).collect());
    fill(
        &mut st,
        "snip.text",
        vec![KeyInput::Paste("Công ty Nami\r\nSTK 0123456789\r\n".into())],
    );
    click(&mut st, &mut input, wid("snip.save"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::SnippetsChanged)]);
    assert!(st.store.snippets.on);
    assert_eq!(st.store.snippets.items[0].text, "Công ty Nami\nSTK 0123456789");
    let _ = st.store.snippets.save(";kt", "Kính gửi anh chị,", None);
    click(&mut st, &mut input, wid_n("snip.row", 0));
    render(&mut st, &mut input, false, 2, "snippets-edit");
    click(&mut st, &mut input, wid_n("snip.del", 1));
    assert_eq!(st.store.snippets.items.len(), 1);
    click(&mut st, &mut input, wid("snip.save"));
    render(&mut st, &mut input, false, 2, "snippets-problem");
    click(&mut st, &mut input, wid("snip.back"));
    st.ui.tools.awake = true;
    st.paste_queue.start();
    for s in ["Nguyễn Văn An", "250000", "Hà Nội"] {
        st.paste_queue.add(s);
    }
    st.ui.tools.more.color = Some(0x2E86DE);
    render(&mut st, &mut input, false, 2, "more-on");
    render(&mut st, &mut input, true, 2, "more-on-light");
}

#[test]
fn chosen_shelf_items_can_be_renamed() {
    use crate::commands::ShelfCmd;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    let mut input = Input::default();
    st.store.shelf.clear();
    let files = ["D:\\a\\Báo giá.docx".to_string(), "D:\\a\\Ảnh kho.jpg".to_string()];
    st.store.shelf.add(&files, st.local);
    st.page = PageKind::Shelf;
    click(&mut st, &mut input, wid("shelf.select"));
    click(&mut st, &mut input, wid("shelf.select_all"));
    let hits = render(&mut st, &mut input, false, 2, "shelf-chosen");
    let find = |id: &str| hits.iter().find(|h| h.id == wid(id)).unwrap().rect;
    let (first, last) = (find("shelf.rename"), find("shelf.done"));
    assert!(first.x >= 16.0 && first.right() < last.x, "{first:?} {last:?}");
    st.cmds.clear();
    click(&mut st, &mut input, wid("shelf.rename"));
    assert!(st
        .cmds
        .iter()
        .any(|c| matches!(c, Command::Shelf(ShelfCmd::Rename(ids)) if ids.len() == 2)));
}

fn chat_notice(app: &str, title: &str, body: &str, reply: bool) -> notchneik_core::app_notify::AppNotice {
    notchneik_core::app_notify::AppNotice {
        app: app.into(),
        title: title.into(),
        body: body.into(),
        aumid: format!("Test.{app}"),
        reply: reply.then(|| notchneik_core::toast_reply::Reply {
            input: "box".into(),
            hint: String::new(),
            args: "a".into(),
        }),
        ..Default::default()
    }
}

#[test]
fn a_notice_can_be_read_answered_and_dropped() {
    use crate::commands::NoticeCmd;
    use crate::pages::notices::Sent;
    use crate::services::toast_reply::Outcome;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = fixture();
    st.settings.notices.app_notifications = true;
    let mut input = Input::default();
    for i in 0..7 {
        st.keep_notice(chat_notice("Outlook", &format!("Báo cáo tuần {i}"), "Gửi anh bản mới nhất", false));
    }
    st.wall += 400.0;
    let id = st.keep_notice(chat_notice(
        "Teams",
        "Phòng Kế toán",
        "Anh gửi giúp em báo giá đã ký trước 15 giờ chiều nay nhé, khách đang chờ để chốt đơn hàng trong ngày",
        true,
    ));
    assert_eq!(crate::pages::notices::unseen(&st), 8);
    render(&mut st, &mut input, false, 2, "home-bell");
    click(&mut st, &mut input, wid("office.notices"));
    assert!(st.ui.notices.open);
    render(&mut st, &mut input, false, 2, "notices-list");
    assert_eq!(crate::pages::notices::unseen(&st), 0);
    click(&mut st, &mut input, wid_n("notices.row", id));
    st.ui.notices.focus = true;
    render(&mut st, &mut input, false, 1, "");
    input.keys.push(crate::ui::KeyInput::Paste("Anh gửi ngay đây".into()));
    render(&mut st, &mut input, false, 2, "notices-reply");
    render(&mut st, &mut input, true, 2, "notices-reply-light");
    st.cmds.clear();
    click(&mut st, &mut input, wid("notices.send"));
    assert_eq!(st.cmds, [Command::Notice(NoticeCmd::Reply(id, "Anh gửi ngay đây".into()))]);
    assert_eq!(st.ui.notices.sent.get(&id), Some(&Sent::Sending));
    // No second answer while the first is on its way, nor after the app took it.
    let hits = render(&mut st, &mut input, false, 1, "");
    assert!(!hits.iter().any(|h| h.id == wid("notices.send")));
    st.ui.notices.replied(id, Outcome::NoWay);
    render(&mut st, &mut input, false, 2, "notices-noway");
    st.cmds.clear();
    click(&mut st, &mut input, wid("notices.copy"));
    assert_eq!(st.cmds, [Command::CopyText("Anh gửi ngay đây".into())]);
    st.ui.notices.replied(id, Outcome::Taken);
    let hits = render(&mut st, &mut input, false, 2, "notices-sent");
    assert!(!hits.iter().any(|h| h.id == wid("notices.send") || h.id == wid("notices.copy")));
    st.cmds.clear();
    click(&mut st, &mut input, wid("notices.clear"));
    assert_eq!(st.cmds, [Command::Notice(NoticeCmd::Forget(None))]);
    // Numbers are never used twice, so an old alert can't lead to a new message.
    st.recent_notices.clear();
    render(&mut st, &mut input, false, 2, "notices-empty");
    assert!(st.keep_notice(chat_notice("Zalo", "A", "B", false)) > id);
    assert!(st.ui.notices.sent.is_empty());
    for (name, reply, w) in [("notice-reply", true, 400), ("notice-plain", false, 310)] {
        let kind = crate::pages::controls::notice(
            &st.settings,
            5,
            chat_notice("Teams", "Phòng Kế toán", "Anh gửi giúp em báo giá nhé", reply),
        );
        offscreen(w, 60, name, &mut input, |ui| {
            let body = Rect::new(0.0, 0.0, w as f32, 60.0);
            ui.c.fill_rrect(body, 26.0, Color::black(1.0));
            crate::activities::draw_system_peek(ui, body, &kind);
            if reply {
                crate::activities::draw_reply_button(ui, &mut st, body, 5);
            }
        });
    }
}

#[test]
fn sorting_shows_where_files_go_before_it_moves_them() {
    use crate::commands::ToolCmd;
    use crate::services::sorting::{Done, News, Place, Refused};
    use notchneik_core::rename::{Report, Why};
    use notchneik_core::sorting::Entry;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    let mut input = Input::default();
    st.ui.tools.tab = crate::pages::tools::Tab::More;
    render(&mut st, &mut input, false, 2, "more-five");
    click(&mut st, &mut input, wid("more.sort"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::OpenSort)]);
    st.ui.tools.sort.show();
    render(&mut st, &mut input, false, 2, "sort-reading");
    click(&mut st, &mut input, wid("sort.go"));
    assert!(st.cmds.is_empty());
    let entry = |(name, m): (&str, u8)| Entry {
        name: name.into(),
        month: Some((2026, m)),
    };
    let files = [
        ("Báo giá tháng 12.pdf", 12),
        ("Hợp đồng.docx", 11),
        ("Bảng lương.xlsx", 12),
        ("IMG_0412.jpg", 12),
        ("IMG_0413.jpg", 10),
        ("ZaloSetup.exe", 9),
        ("clip.mp4", 9),
    ];
    let files: Vec<Entry> = files.into_iter().map(entry).collect();
    let folder = "C:\\Users\\Nami\\Downloads".to_string();
    st.ui.tools.sort.news(News::Looked(Place::Downloads, folder, Ok(files)));
    render(&mut st, &mut input, false, 2, "sort-kind");
    render(&mut st, &mut input, true, 2, "sort-kind-light");
    click(&mut st, &mut input, crate::ui::wid_n("sort.by", 1));
    let (_, steps) = st.ui.tools.sort.plan().unwrap();
    assert_eq!((steps.len(), steps[0].folder.as_str()), (7, "2026-12"));
    render(&mut st, &mut input, false, 2, "sort-month");
    click(&mut st, &mut input, wid("sort.go"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::Sort)]);
    st.ui.tools.sort.news(News::Done(Done {
        report: Report {
            renamed: 6,
            failed: vec![("Bảng lương.xlsx".into(), Why::Busy)],
            ..Default::default()
        },
        folders: 4,
        moves: vec![("a".into(), "b".into())],
        ..Default::default()
    }));
    render(&mut st, &mut input, false, 2, "sort-done");
    click(&mut st, &mut input, wid("sort.undo"));
    assert_eq!(std::mem::take(&mut st.cmds), [Command::Tool(ToolCmd::UndoSort)]);
    st.ui.tools.sort.show();
    let refused = News::Looked(Place::Other, "C:\\Windows".into(), Err(Refused::Protected));
    st.ui.tools.sort.news(refused);
    render(&mut st, &mut input, false, 2, "sort-refused");
    click(&mut st, &mut input, wid("sort.close"));
    assert!(!st.ui.tools.sort.open);
}

#[test]
fn focus_apps_are_ticked_and_the_timer_started() {
    use crate::commands::{PomodoroCmd, ToolCmd};
    use notchneik_core::settings::AwayApp;
    let _vi = notchneik_core::i18n::scoped(notchneik_core::i18n::Lang::Vi);
    let mut st = tools_fixture();
    let mut input = Input::default();
    st.ui.tools.focus.open = true;
    render(&mut st, &mut input, false, 2, "focus-empty");
    let app = |n: &str| AwayApp {
        exe: n.to_lowercase(),
        name: n.into(),
    };
    st.ui.tools.focus.running = ["Chrome", "Excel", "Spotify", "Telegram", "Zalo"].map(app).into();
    render(&mut st, &mut input, false, 2, "focus-open");
    click(&mut st, &mut input, crate::ui::wid_n("focus.app", 4));
    let cmds = std::mem::take(&mut st.cmds);
    let [Command::Tool(ToolCmd::SetFocus(cfg))] = &cmds[..] else {
        panic!("{cmds:?}")
    };
    assert!(cfg.sends_away() && cfg.away_list == [app("Zalo")]);
    st.settings.pomodoro = cfg.clone();
    render(&mut st, &mut input, false, 2, "focus-on");
    render(&mut st, &mut input, true, 2, "focus-on-light");
    click(&mut st, &mut input, wid("focus.start"));
    assert!(std::mem::take(&mut st.cmds).contains(&Command::Pomodoro(PomodoroCmd::Toggle)));
}
