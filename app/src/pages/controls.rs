//! Expandable quick controls. The two columns scroll independently, sharing the
//! same settings and services as the native settings window.
use super::{PageKind, CONTROLS_H, CONTROLS_W, PAGE_W};
use crate::commands::{ClipCmd, Command, MediaCmd, PomodoroCmd};
use crate::gfx::{Image, TextStyle, Weight};
use crate::icons::Icon;
use crate::services::mixer::{Action, Snapshot};
use crate::settings_window::Section;
use crate::shell::WindowsSettings;
use crate::state::{AppState, PeekKind};
use crate::ui::{wid, wid_in, wid_n, Ui};
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::settings::Settings;
use notchneik_core::t;

mod gallery;
mod preferences;
pub use preferences::{notice, OptionKey};

#[derive(Debug)]
pub struct Controls {
    pub open: bool,
    pub gallery: gallery::Gallery,
    pub wide: bool,
    pub height: f32,
    pub audio: Snapshot,
    pub pending: bool,
    pub reading: bool,
    pub level: Option<u8>,
    pub preview: Option<(Image, Option<u64>)>,
    pub capture: Option<(Image, Option<std::path::PathBuf>)>,
    pub right: bool,
    pub scroll: [f32; 2],
    pub sample: Option<PeekKind>,
    refresh_at: f64,
    content: [f32; 2],
    go_to: Option<Section>,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            open: false,
            gallery: Default::default(),
            wide: true,
            height: CONTROLS_H,
            audio: Snapshot::default(),
            pending: false,
            reading: false,
            level: None,
            preview: None,
            capture: None,
            right: false,
            scroll: [0.0; 2],
            sample: None,
            refresh_at: 0.0,
            content: [0.0; 2],
            go_to: None,
        }
    }
}
impl Controls {
    pub fn fit(&mut self, w: f32, h: f32) {
        self.wide = w >= CONTROLS_W * 1.09 + 72.0;
        self.height = ((h - 86.0) / 1.09).clamp(314.0, CONTROLS_H);
    }
    pub fn width(&self) -> f32 {
        if self.wide {
            CONTROLS_W
        } else {
            PAGE_W
        }
    }
    pub fn close(&mut self) {
        self.open = false;
        self.gallery.close();
        self.preview = None;
        self.sample = None;
        self.right = false;
        self.go_to = None;
        self.scroll = [0.0; 2];
        self.refresh_at = 0.0;
    }
}

fn font(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold)
}
fn dim() -> TextStyle {
    TextStyle::new(12.0).color(palette::TEXT_DIM)
}
fn blue(ui: &Ui) -> Color {
    if ui.c.look().light {
        Color::hex(0x115CCC)
    } else {
        Color::hex(0x90C6FF)
    }
}
fn card(ui: &mut Ui, r: Rect) {
    ui.c.fill_rrect(r, 16.0, Color::white(0.065));
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 15.5, Color::white(0.09), 1.0);
}
fn icon(ui: &mut Ui, i: Icon, x: f32, y: f32, size: f32, c: Color) {
    ui.c.icon(i, Rect::from_center(Point::new(x, y), size, size), c);
}
fn caption(ui: &mut Ui, r: Rect, s: &str) {
    ui.c.text(s, r, &font(12.5).color(palette::TEXT_DIM));
}
/// The bottom row of Home. The short Home has no control center button there.
pub(super) fn shortcuts(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let a = blue(ui);
    let full = st.settings.home_full;
    let gap = if full { 6.0 } else { 7.0 };
    let third = (r.w - 2.0 * gap) / 3.0;
    let tools = Rect::new(r.x, r.y, if full { 88.0 } else { third }, r.h);
    let (fill, tint) = if st.ui.tools.awake {
        (a.with_alpha(0.22), a)
    } else {
        (Color::white(0.075), palette::TEXT)
    };
    if ui
        .pill_button(wid("tools.open"), tools, t!("Tools", "Công cụ"), Some(Icon::Wrench), fill, tint)
        .clicked
    {
        st.ui.notices.close();
        st.ui.tools.show();
    }
    let last = Rect::new(
        r.right() - if full { 32.0 } else { third },
        r.y,
        if full { 32.0 } else { third },
        r.h,
    );
    let prefs = if full { 142.0 } else { third };
    let s = Rect::new(last.x - gap - prefs, r.y, prefs, r.h);
    if full {
        control_center(ui, st, Rect::new(tools.right() + gap, r.y, s.x - tools.right() - 2.0 * gap, r.h));
    }
    let toggled = if full {
        ui.c.fill_rrect(last, 13.0, Color::white(0.075));
        ui.icon_button(wid("home.less"), last, Icon::ChevronUp, palette::TEXT, 16.0).clicked
    } else {
        let (label, icon) = (t!("Show more", "Xem thêm"), Some(Icon::ChevronDown));
        ui.pill_button(wid("home.more"), last, label, icon, Color::white(0.075), palette::TEXT)
            .clicked
    };
    if toggled {
        st.cmd(Command::QuickOption(OptionKey::HomeFull));
    }
    if ui
        .pill_button(
            wid("controls.prefs"),
            s,
            t!("Quick settings", "Thiết lập nhanh"),
            Some(Icon::Gear),
            Color::white(0.075),
            palette::TEXT,
        )
        .clicked
    {
        st.ui.controls.close();
        st.ui.controls.open = true;
        st.ui.controls.right = true;
        st.ui.controls.scroll[1] = 0.0;
    }
}

fn control_center(ui: &mut Ui, st: &mut AppState, b: Rect) {
    let a = blue(ui);
    let hit = ui.button(wid("controls.open"), b);
    ui.c.fill_rrect(b, 13.0, a.with_alpha(if hit.hovered { 0.24 } else { 0.15 }));
    ui.c.stroke_rrect(b.inset(0.5, 0.5), 12.5, a.with_alpha(0.27), 1.0);
    icon(ui, Icon::Sliders, b.x + 21.0, b.center().y, 17.0, a);
    ui.c.text(
        t!("Control center", "Bảng điều khiển"),
        Rect::new(b.x + 35.0, b.y, b.w - 39.0, b.h),
        &font(13.5).color(a),
    );
    if hit.clicked {
        st.ui.controls.close();
        st.ui.controls.open = true;
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let wide = body.w > PAGE_W + 100.0;
    let top = body.y + 10.0;
    let back = Rect::new(body.x + 16.0, top, 113.0, 32.0);
    if ui
        .pill_button(
            wid("controls.back"),
            back,
            t!("Home", "Trang chủ"),
            Some(Icon::ChevronLeft),
            Color::white(0.085),
            palette::TEXT,
        )
        .clicked
    {
        st.ui.controls.close();
        st.ui.dashboard.widgets = false;
        return;
    }
    if st.ui.controls.gallery.open {
        gallery::draw(ui, st, body);
        return;
    }
    if st.ui.controls.preview.is_some() {
        draw_preview(ui, st, body);
        return;
    }
    let a = blue(ui);
    if wide {
        ui.button(wid("controls.drag"), Rect::new(back.right() + 8.0, top, 180.0, 32.0));
        ui.c.text(
            t!("Control center", "Bảng điều khiển"),
            Rect::new(back.right() + 14.0, top, 197.0, 32.0),
            &font(16.0),
        );
        ui.c.text(
            t!("Quick settings", "Thiết lập nhanh"),
            Rect::new(body.center().x + 10.0, top, 216.0, 32.0),
            &font(16.0),
        );
        if ui
            .pill_button(
                wid("controls.all"),
                Rect::new(body.right() - 166.0, top, 145.0, 32.0),
                t!("All settings", "Tất cả cài đặt"),
                Some(Icon::Gear),
                Color::white(0.075),
                palette::TEXT,
            )
            .clicked
        {
            st.cmd(Command::OpenSettings);
        }
    } else {
        let on = st.ui.controls.right;
        for (i, title) in [t!("Controls", "Điều khiển"), t!("Settings", "Thiết lập")].into_iter().enumerate() {
            let r = Rect::new(back.right() + 10.0 + i as f32 * 129.0, top, 123.0, 32.0);
            let chosen = on == (i == 1);
            if ui
                .pill_button(
                    wid_n("controls.tab", i as u64),
                    r,
                    title,
                    None,
                    if chosen { a.with_alpha(0.18) } else { Color::white(0.055) },
                    if chosen { a } else { palette::TEXT },
                )
                .clicked
            {
                st.ui.controls.right = i == 1;
            }
        }
    }
    if ui
        .icon_button(
            wid("controls.reload"),
            Rect::new(if wide { body.center().x - 55.0 } else { body.right() - 56.0 }, top, 36.0, 32.0),
            Icon::Reset,
            palette::TEXT,
            16.0,
        )
        .clicked
    {
        st.ui.controls.refresh_at = 0.0;
    }
    if st.page == PageKind::Dashboard && st.ui.controls.open && (wide || !st.ui.controls.right) {
        let ctl = &mut st.ui.controls;
        if ui.now >= ctl.refresh_at && !ctl.pending && !ui.input.down {
            if ctl.refresh_at == 0.0 && !ctl.reading {
                ctl.reading = true;
                ctl.level = None;
                st.cmds.push(Command::DisplayLevel(None));
            }
            ctl.pending = true;
            ctl.refresh_at = ui.now + 4.0;
            st.cmds.push(Command::Mixer(Action::Refresh));
        }
        ui.request_live_fps(2.0);
    }
    let w = if wide { (body.w - 48.0) * 0.5 } else { body.w - 32.0 };
    let viewport = Rect::new(body.x + 16.0, body.y + 51.0, w, body.h - 67.0);
    if wide || !st.ui.controls.right {
        column(ui, st, viewport, 0);
    }
    if wide || st.ui.controls.right {
        column(ui, st, if wide { viewport.offset(w + 16.0, 0.0) } else { viewport }, 1);
    }
    if let Some(sample) = st.ui.controls.sample.clone() {
        let msg = Rect::new(body.right() - 340.0, body.bottom() - 92.0, 310.0, 60.0);
        ui.c.fill_rrect(msg, 22.0, palette::ISLAND);
        ui.c.stroke_rrect(msg, 22.0, a, 1.0);
        crate::activities::draw_system_peek(ui, msg, &sample);
        if ui.button(wid("sample.close"), msg).clicked {
            st.ui.controls.sample = None;
        }
        icon(ui, Icon::Close, msg.right() - 12.0, msg.y + 11.0, 12.0, a);
    }
}

fn column(ui: &mut Ui, st: &mut AppState, view: Rect, i: usize) {
    let wheel = ui.wheel_in(view);
    let old = st.ui.controls.content[i];
    let max = (old - view.h).max(0.0);
    let mut offset = (st.ui.controls.scroll[i] - wheel * 54.0).clamp(0.0, max);
    let mut dragging = false;
    if max > 0.0 {
        let rail = Rect::new(view.right() - 9.0, view.y + 5.0, 12.0, view.h - 10.0);
        let resp = ui.button(wid_n("panel.scroll", i as u64), rail);
        let thumb = (view.h / old * rail.h).max(36.0);
        if resp.pressed || resp.clicked {
            dragging = true;
            if let Some(p) = ui.input.mouse {
                offset = ((p.y - rail.y - thumb / 2.0) / (rail.h - thumb)).clamp(0.0, 1.0) * max;
            }
        }
        ui.c.fill_rrect(
            Rect::new(rail.center().x - 1.7, rail.y + (rail.h - thumb) * offset / max, 3.4, thumb),
            1.7,
            Color::white(if resp.hovered { 0.52 } else { 0.25 }),
        );
    }
    st.ui.controls.scroll[i] = offset;
    ui.c.clip(view);
    let first = ui.hits.len();
    let x = view.x;
    let scroll_id = wid_n("panel.slide", i as u64);
    if dragging {
        ui.input.motion_states.remove(&scroll_id);
    }
    let animated = ui.motion(scroll_id, offset, offset, false).clamp(0.0, max);
    let reveal = ui.motion(wid_n("panel.reveal", i as u64), 1.0, 0.0, true);
    let y = view.y - animated + (1.0 - reveal) * (14.0 + i as f32 * 10.0);
    let width = view.w - 10.0;
    let end = if i == 0 {
        left(ui, st, x, y, width)
    } else {
        preferences::draw(ui, st, x, y, width)
    };
    ui.c.unclip();
    // Clip hit zones as well as pixels. Hidden rows must never cover the title bar or dock.
    let mut kept = first;
    for idx in first..ui.hits.len() {
        let mut hit = ui.hits[idx];
        let top = hit.rect.y.max(view.y);
        let bottom = hit.rect.bottom().min(view.bottom());
        if bottom > top {
            hit.rect.y = top;
            hit.rect.h = bottom - top;
            ui.hits[kept] = hit;
            kept += 1;
        }
    }
    ui.hits.truncate(kept);
    let content = (end - y).round();
    st.ui.controls.content[i] = content;
    let next = st.ui.controls.scroll[i].min((content - view.h).max(0.0));
    if next != offset || content != old || wheel != 0.0 {
        ui.request_repaint();
    }
    st.ui.controls.scroll[i] = next;
}

fn player(ui: &mut Ui, st: &mut AppState, r: Rect) {
    let a = blue(ui);
    let media = st.media.as_ref().filter(|_| st.settings.pages.music);
    let tint = media.and_then(|m| m.art_color).filter(|_| st.settings.cover_tint).unwrap_or(a);
    ui.c.fill_rrect_gradient(r, 17.0, tint.with_alpha(0.34), tint.with_alpha(0.09), true);
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 16.5, tint.with_alpha(0.29), 1.0);
    let art = Rect::new(r.x + 8.0, r.y + 8.0, 56.0, 56.0);
    if let Some((media, img)) = media.and_then(|m| m.art.as_ref().map(|img| (m, img))) {
        let turn = media.timeline.position_at(st.now).rem_euclid(12.0) / 12.0;
        if media.is_playing() && !media.is_video() {
            ui.request_live_fps(24.0);
            ui.c.image_circle_rotated(img, art.center(), 27.0, turn as f32 * std::f32::consts::TAU);
            ui.c.stroke_circle(art.center(), 26.5, Color::white(0.32), 1.0);
            ui.c.fill_circle(art.center(), 3.0, Color::hex(0x172033));
        } else {
            ui.c.image(img, art, 12.0);
        }
    } else {
        ui.c.fill_rrect(art, 12.0, a.with_alpha(0.16));
        icon(ui, Icon::Music, art.center().x, art.center().y, 24.0, a);
    }
    let primary = Rect::new(art.right() + 11.0, r.y + 13.0, r.w - 144.0, 24.0);
    let label = media.map(|m| m.title.as_str()).unwrap_or(t!("Music & video", "Nhạc và video"));
    let sub = media
        .map(|m| {
            if m.artist.is_empty() {
                m.app_name.as_str()
            } else {
                m.artist.as_str()
            }
        })
        .unwrap_or(t!("Nothing playing", "Chưa có nội dung phát"));
    ui.c.text(label, primary, &font(15.0));
    ui.c.text(sub, primary.offset(0.0, 22.0), &dim());
    let play = Rect::from_center(Point::new(r.right() - 34.0, r.center().y), 42.0, 42.0);
    if st.settings.pages.music {
        let action = media.is_some_and(|m| m.can_play_pause);
        let playing = media.is_some_and(|m| m.is_playing());
        let hit = ui.button(wid("panel.media"), r);
        let radius = ui.motion(wid("panel.play.motion"), if playing { 21.0 } else { 18.0 }, 15.0, true);
        ui.c.fill_circle(play.center(), radius, Color::white(0.14));
        let glyph = if !action {
            Icon::ChevronRight
        } else if playing {
            Icon::Pause
        } else {
            Icon::Play
        };
        if ui.icon_button(wid("panel.play"), play, glyph, palette::TEXT, 20.0).clicked {
            st.cmd(if action {
                Command::Media(MediaCmd::PlayPause)
            } else {
                Command::SetPage(PageKind::Music)
            });
        } else if hit.clicked {
            st.cmd(Command::SetPage(PageKind::Music));
        }
    }
}

fn tile(ui: &mut Ui, key: &str, r: Rect, glyph: Icon, title: &str, state: &str, on: bool) -> bool {
    let hit = ui.button(wid(key), r);
    let color = blue(ui);
    card(ui, r);
    if on || hit.hovered {
        ui.c.fill_rrect(r, 16.0, color.with_alpha(if on { 0.15 } else { 0.08 }));
    }
    ui.c.fill_circle(Point::new(r.x + 25.0, r.center().y), 16.0, color.with_alpha(0.14));
    icon(ui, glyph, r.x + 25.0, r.center().y, 17.0, color);
    ui.c.text(title, Rect::new(r.x + 49.0, r.y + 8.0, r.w - 53.0, 21.0), &font(13.5));
    ui.c.text(
        state,
        Rect::new(r.x + 49.0, r.y + 28.0, r.w - 53.0, 19.0),
        &dim().color(if on { color } else { palette::TEXT_DIM }),
    );
    hit.clicked
}
fn left(ui: &mut Ui, st: &mut AppState, x: f32, mut y: f32, w: f32) -> f32 {
    player(ui, st, Rect::new(x, y, w, 72.0));
    y += 81.0;
    let half = (w - 8.0) * 0.5;
    let q = st.ui.dashboard.quiet;
    if tile(
        ui,
        "panel.quiet",
        Rect::new(x, y, half, 55.0),
        Icon::Bell,
        t!("Quiet", "Im lặng"),
        if q { t!("On", "Đang bật") } else { t!("Off", "Đang tắt") },
        q,
    ) {
        st.ui.dashboard.quiet = !q;
    }
    let second = Rect::new(x + half + 8.0, y, half, 55.0);
    if st.settings.pages.pomodoro {
        let running = st.pomodoro.is_running();
        let time = notchneik_core::datetime::fmt_countdown(st.pomodoro.remaining(st.wall));
        if tile(
            ui,
            "panel.focus",
            second,
            Icon::Timer,
            t!("Focus", "Tập trung"),
            if running { &time } else { t!("Start", "Bắt đầu") },
            running,
        ) {
            st.cmd(Command::Pomodoro(PomodoroCmd::Toggle));
        }
    } else if tile(
        ui,
        "panel.focus",
        second,
        Icon::Gear,
        t!("Tools", "Tiện ích"),
        t!("Open", "Mở"),
        false,
    ) {
        st.cmd(Command::SettingsSection(Section::Widgets));
    }
    y += 64.0;
    card(ui, Rect::new(x, y, w, 76.0));
    let a = blue(ui);
    for (i, (title, glyph, sec)) in [
        (t!("Lyrics", "Lời nhạc"), Icon::Music, Some(Section::Music)),
        (t!("Notices", "Thông báo"), Icon::Bell, Some(Section::Notices)),
        (t!("Headsets", "Tai nghe"), Icon::Headphones, Some(Section::Devices)),
        (t!("Screenshot", "Chụp ảnh"), Icon::Camera, None),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::new(x + i as f32 * w / 4.0, y, w / 4.0, 76.0);
        let id = if sec.is_some() {
            wid_n("panel.jump", i as u64)
        } else {
            wid("panel.capture")
        };
        let hit = ui.button(id, r);
        let c = Point::new(r.center().x, y + 26.0);
        ui.c.fill_circle(c, 19.0, Color::hex(if hit.hovered { 0x438AFF } else { 0x246FE5 }));
        icon(ui, glyph, c.x, c.y, 18.0, palette::ON_ACCENT);
        ui.c.text(title, Rect::new(r.x, y + 47.0, r.w, 21.0), &font(12.5).center());
        if hit.clicked {
            if let Some(section) = sec {
                st.ui.controls.right = true;
                st.ui.controls.go_to = Some(section);
            } else {
                st.cmd(Command::StartCapture);
            }
        }
    }
    y += 85.0;
    if !st.ui.controls.gallery.items.is_empty() {
        let line = Rect::new(x, y, w, 37.);
        card(ui, line);
        if link(
            ui,
            "panel.gallery",
            line,
            Icon::Camera,
            t!("Recent screenshots", "Ảnh chụp gần đây"),
        ) {
            st.ui.controls.gallery.open = true;
        }
        y += 46.;
    }
    let rows = st.ui.controls.audio.apps.len().max(1);
    let mixer_h = 146.0 + rows as f32 * 34.0;
    card(ui, Rect::new(x, y, w, mixer_h));
    caption(
        ui,
        Rect::new(x + 14.0, y + 7.0, w - 150.0, 27.0),
        t!("Sound & display", "Âm thanh và màn hình"),
    );
    if let Some((id, muted)) = &st.ui.controls.audio.mic {
        let label = if *muted {
            t!("Mic off", "Mic tắt")
        } else {
            t!("Mic on", "Mic bật")
        };
        let r = Rect::new(x + w - 110.0, y + 5.0, 100.0, 30.0);
        if ui
            .pill_button(
                wid("panel.mic"),
                r,
                label,
                Some(if *muted { Icon::MicOff } else { Icon::Mic }),
                Color::white(0.085),
                if *muted { palette::RED } else { a },
            )
            .clicked
        {
            st.cmd(Command::Mixer(Action::Mic(id.clone(), !*muted)));
        }
    }
    let master = Rect::new(x + 9.0, y + 41.0, w - 18.0, 37.0);
    let vol = st.volume;
    if vol.known {
        let icon = if vol.muted { Icon::VolumeMute } else { Icon::Volume };
        if ui
            .icon_button(
                wid("panel.mute"),
                Rect::new(master.x, master.y, 36.0, 37.0),
                icon,
                palette::TEXT,
                18.0,
            )
            .clicked
        {
            st.cmd(Command::SetMute(!vol.muted));
        }
        let mid = Rect::new(master.x + 39.0, master.y, master.w - 39.0, master.h);
        if let Some(v) = slider(ui, wid("panel.volume"), mid, vol.level, vol.muted, true) {
            st.cmd(Command::SetVolume(v));
        }
    } else if link(ui, "panel.sound", master, Icon::Volume, t!("Windows sound", "Âm thanh Windows")) {
        st.cmd(Command::SystemSettings(WindowsSettings::Sound));
    }
    let screen = master.offset(0.0, 43.0);
    if let Some(v) = st.ui.controls.level {
        icon(ui, Icon::Sun, screen.x + 18.0, screen.center().y, 18.0, palette::TEXT);
        if let Some(n) = slider(
            ui,
            wid("panel.brightness"),
            Rect::new(screen.x + 39.0, screen.y, screen.w - 39.0, screen.h),
            v as f32 / 100.0,
            false,
            false,
        ) {
            if !st.ui.controls.reading {
                st.ui.controls.reading = true;
                st.cmd(Command::DisplayLevel(Some((n * 100.0).round() as u8)));
            }
        }
    } else if link(
        ui,
        "panel.display",
        screen,
        Icon::Sun,
        if st.ui.controls.reading {
            t!("Reading display…", "Đang đọc màn hình…")
        } else {
            t!("Windows display settings", "Cài đặt màn hình Windows")
        },
    ) {
        st.cmd(Command::SystemSettings(WindowsSettings::Display));
    }
    let start = y + 132.0;
    if st.ui.controls.audio.apps.is_empty() {
        ui.c.text(
            t!("No audio sessions", "Chưa có ứng dụng phát âm thanh"),
            Rect::new(x + 15.0, start, w - 30.0, 33.0),
            &dim(),
        );
    }
    for (i, app) in st.ui.controls.audio.apps.iter().enumerate() {
        let row = Rect::new(x + 9.0, start + i as f32 * 34.0, w - 18.0, 34.0);
        let label = if app.name.is_empty() {
            t!("System", "Hệ thống")
        } else {
            &app.name
        };
        let key = wid(&app.id);
        let hit = ui.button(wid_in(key, "mute", 0), Rect::new(row.x, row.y, 131.0, row.h));
        icon(
            ui,
            if app.muted { Icon::VolumeMute } else { Icon::Volume },
            row.x + 17.0,
            row.center().y,
            15.0,
            if app.muted { palette::RED } else { a },
        );
        ui.c.text(label, Rect::new(row.x + 34.0, row.y, 94.0, row.h), &font(12.6));
        if hit.clicked {
            st.cmds.push(Command::Mixer(Action::Mute(app.id.clone(), !app.muted)));
        }
        if let Some(level) = slider(
            ui,
            wid_in(key, "mix", 0),
            Rect::new(row.x + 136.0, row.y, row.w - 136.0, row.h),
            app.level,
            app.muted,
            false,
        ) {
            st.cmds.push(Command::Mixer(Action::SetLevel(app.id.clone(), level)));
        }
    }
    y += mixer_h + 10.0;
    if st.ui.controls.audio.failed {
        if link(
            ui,
            "panel.error",
            Rect::new(x, y, w, 37.0),
            Icon::Info,
            t!("Check Windows sound settings", "Kiểm tra âm thanh trong Windows"),
        ) {
            st.cmd(Command::SystemSettings(WindowsSettings::Sound));
        }
        y += 42.0;
    }
    let out_h = 86.0 + st.ui.controls.audio.outputs.len() as f32 * 44.0;
    card(ui, Rect::new(x, y, w, out_h));
    if link(
        ui,
        "panel.outputs",
        Rect::new(x + 6.0, y + 4.0, w - 12.0, 34.0),
        Icon::Headphones,
        t!("Playback devices", "Thiết bị phát"),
    ) {
        st.cmd(Command::SystemSettings(WindowsSettings::Sound));
    }
    for (i, out) in st.ui.controls.audio.outputs.iter().enumerate() {
        let row = Rect::new(x + 8.0, y + 39.0 + i as f32 * 44.0, w - 16.0, 42.0);
        let hit = ui.button(wid_in(wid(&out.id), "output", 0), row);
        if out.current || hit.hovered {
            ui.c.fill_rrect(row, 10.0, a.with_alpha(if out.current { 0.14 } else { 0.075 }));
        }
        icon(
            ui,
            if out.current { Icon::CheckCircle } else { Icon::Circle },
            row.x + 18.0,
            row.center().y,
            17.0,
            if out.current { a } else { palette::TEXT_DIM },
        );
        let (name, desc) = out
            .name
            .split_once(" (")
            .map(|(n, d)| (n, d.trim_end_matches(')')))
            .unwrap_or((&out.name, ""));
        let a1 = Rect::new(row.x + 37.0, row.y + 2.0, row.w - 44.0, 20.0);
        ui.c.text(name, if desc.is_empty() { a1.offset(0.0, 9.0) } else { a1 }, &font(13.0));
        ui.c.text(desc, a1.offset(0.0, 18.0), &dim());
        if hit.clicked && !out.current {
            st.cmds.push(Command::Mixer(Action::Output(out.id.clone())));
        }
    }
    if link(
        ui,
        "panel.pair",
        Rect::new(x + 6.0, y + out_h - 43.0, w - 12.0, 37.0),
        Icon::Bluetooth,
        t!("Pair headphones or speakers", "Ghép tai nghe, loa mới"),
    ) {
        st.cmd(Command::SystemSettings(WindowsSettings::Bluetooth));
    }
    y += out_h + 10.0;
    if st.settings.pages.clipboard {
        y = clips(ui, st, x, y, w) + 10.0;
    }
    card(ui, Rect::new(x, y, w, 163.0));
    for (i, (glyph, s, cmd)) in [
        (
            Icon::Monitor,
            t!("Position & appearance", "Vị trí và giao diện"),
            Command::SettingsSection(Section::Appearance),
        ),
        (
            Icon::Info,
            concat!("NamiBar   ·   ", env!("CARGO_PKG_VERSION")),
            Command::SettingsSection(Section::About),
        ),
        (Icon::Gear, t!("All settings", "Tất cả cài đặt"), Command::OpenSettings),
    ]
    .into_iter()
    .enumerate()
    {
        if link(
            ui,
            &format!("panel.more.{i}"),
            Rect::new(x + 6.0, y + 5.0 + i as f32 * 38.0, w - 12.0, 38.0),
            glyph,
            s,
        ) {
            st.cmd(cmd);
        }
    }
    let auto = st.autostart.unwrap_or(st.settings.autostart);
    if toggle(
        ui,
        "panel.auto",
        Rect::new(x + 6.0, y + 119.0, w - 12.0, 38.0),
        Icon::Bolt,
        t!("Start with Windows", "Khởi động cùng Windows"),
        auto,
    ) {
        st.cmd(Command::SetAutostart(!auto));
    }
    y + 164.0
}

fn slider(ui: &mut Ui, id: u64, r: Rect, level: f32, muted: bool, live: bool) -> Option<f32> {
    let a = if muted { palette::TEXT_DIM } else { blue(ui) };
    let track = Rect::new(r.x + 4.0, r.center().y - 3.5, r.w - 57.0, 7.0);
    let scrub = ui.scrub_bar(id, track, level, a, true, r.h);
    let value = scrub.held.or(scrub.released).unwrap_or(level);
    ui.c.fill_circle(Point::new(track.x + track.w * value, track.center().y), 5.4, a);
    ui.c.text(
        &format!("{:.0}%", value * 100.0),
        Rect::new(r.right() - 49.0, r.y, 45.0, r.h),
        &font(12.0).tabular().right(),
    );
    scrub
        .released
        .or(if live { scrub.held } else { None })
        .filter(|n| (*n - level).abs() >= 0.001 || muted)
}

fn link(ui: &mut Ui, key: &str, r: Rect, glyph: Icon, label: &str) -> bool {
    let hit = ui.button(wid(key), r);
    if hit.hovered {
        ui.c.fill_rrect(r, 10.0, Color::white(0.075));
    }
    icon(ui, glyph, r.x + 19.0, r.center().y, 16.0, blue(ui));
    ui.c.text(label, Rect::new(r.x + 37.0, r.y, r.w - 65.0, r.h), &font(13.0));
    icon(ui, Icon::ChevronRight, r.right() - 16.0, r.center().y, 14.0, palette::TEXT_DIM);
    hit.clicked
}
fn toggle(ui: &mut Ui, key: &str, r: Rect, glyph: Icon, label: &str, on: bool) -> bool {
    let hit = ui.button(wid(key), r);
    if hit.hovered {
        ui.c.fill_rrect(r, 10.0, Color::white(0.07));
    }
    icon(
        ui,
        glyph,
        r.x + 19.0,
        r.center().y,
        16.0,
        if on { blue(ui) } else { palette::TEXT_DIM },
    );
    ui.c.text(label, Rect::new(r.x + 37.0, r.y, r.w - 100.0, r.h), &TextStyle::new(13.3));
    let track = Rect::from_center(Point::new(r.right() - 30.0, r.center().y), 42.0, 23.0);
    let to = if on { 1.0 } else { 0.0 };
    let progress = ui.motion(wid_in(wid(key), "travel", 0), to, to, true);
    ui.c.fill_rrect(
        track,
        11.5,
        Color::lerp(Color::white(0.19), Color::hex(0x2673F6), progress.clamp(0.0, 1.0)),
    );
    let cx = track.x + 11.5 + progress * (track.w - 23.0);
    ui.c.fill_circle(Point::new(cx, track.center().y), 9.0, palette::ON_ACCENT);
    hit.clicked
}

fn clips(ui: &mut Ui, st: &mut AppState, x: f32, y: f32, w: f32) -> f32 {
    let n = st.clips.items.len().min(3);
    let h = 50.0 + n.max(1) as f32 * 51.0;
    card(ui, Rect::new(x, y, w, h));
    let label = if st.ui.clipboard.copied_until > st.now {
        if st.ui.clipboard.copy_failed {
            t!("Copy failed", "Chép thất bại")
        } else {
            t!("Copied", "Đã sao chép")
        }
    } else {
        t!("Recent clipboard", "Bộ nhớ tạm gần đây")
    };
    if link(
        ui,
        "panel.clips",
        Rect::new(x + 6.0, y + 4.0, w - 12.0, 36.0),
        Icon::Clipboard,
        label,
    ) {
        st.ui.clipboard.tab = super::clipboard::ClipTab::History;
        st.cmd(Command::SetPage(PageKind::Clipboard));
    }
    if n == 0 {
        ui.c.text(
            t!("Nothing copied yet", "Chưa có nội dung đã chép"),
            Rect::new(x + 17.0, y + 41.0, w - 34.0, 44.0),
            &dim(),
        );
    }
    for (i, c) in st.clips.items.iter().take(n).enumerate() {
        let row = Rect::new(x + 10.0, y + 42.0 + i as f32 * 51.0, w - 20.0, 48.0);
        let hit = ui.button(wid_n("panel.clip", c.id), Rect::new(row.x, row.y, row.w - 41.0, row.h));
        if hit.hovered {
            ui.c.fill_rrect(row, 9.0, Color::white(0.075));
        }
        let label = Rect::new(row.x + 70.0, row.y + 3.0, row.w - 113.0, 22.0);
        if let Some(meta) = c.image {
            if let Some(img) = st.clip_images.get(&c.id) {
                draw_fit(ui, &img.thumb, Rect::new(row.x + 3.0, row.y + 4.0, 59.0, 40.0));
            }
            ui.c.text(t!("Image", "Ảnh"), label, &font(13.0));
            ui.c.text(&format!("{} × {}", meta.width, meta.height), label.offset(0.0, 19.0), &dim());
            if hit.clicked {
                st.cmds.push(Command::ViewClip(c.id));
            }
        } else {
            icon(ui, Icon::Type, row.x + 32.0, row.center().y, 19.0, blue(ui));
            ui.c.text(&c.line, label, &font(13.0));
            ui.c.text(
                &notchneik_core::cliphist::age_label(st.wall as i64, c.at),
                label.offset(0.0, 19.0),
                &dim(),
            );
            if hit.clicked {
                st.cmds.push(Command::Clip(ClipCmd::Copy(c.id)));
            }
        }
        if ui
            .icon_button(
                wid_n("panel.copy", c.id),
                Rect::new(row.right() - 40.0, row.y + 4.0, 40.0, 40.0),
                Icon::Copy,
                palette::TEXT,
                17.0,
            )
            .clicked
        {
            st.cmds.push(Command::Clip(ClipCmd::Copy(c.id)));
        }
    }
    y + h
}
fn draw_fit(ui: &mut Ui, image: &Image, r: Rect) {
    let f = (r.w / image.width as f32).min(r.h / image.height as f32);
    ui.c.image(
        image,
        Rect::from_center(r.center(), image.width as f32 * f, image.height as f32 * f),
        5.0,
    );
}
fn draw_preview(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let Some((img, id)) = &st.ui.controls.preview else { return };
    ui.c.text(
        t!("Image preview", "Xem ảnh"),
        Rect::new(body.x + 138.0, body.y + 10.0, 135.0, 32.0),
        &font(15.0),
    );
    draw_fit(ui, img, Rect::new(body.x + 18.0, body.y + 55.0, body.w - 36.0, body.h - 74.0));
    if let Some(id) = *id {
        let copied = st.ui.clipboard.copied_until > st.now && !st.ui.clipboard.copy_failed;
        let label = if copied {
            t!("Copied", "Đã chép")
        } else {
            t!("Copy", "Chép ảnh")
        };
        if ui
            .pill_button(
                wid("panel.imagecopy"),
                Rect::new(body.right() - 173.0, body.y + 10.0, 117.0, 32.0),
                label,
                Some(Icon::Copy),
                Color::white(0.1),
                palette::TEXT,
            )
            .clicked
        {
            st.cmd(Command::Clip(ClipCmd::Copy(id)));
        }
    }
    if ui
        .icon_button(
            wid("panel.closeimg"),
            Rect::new(body.right() - 52.0, body.y + 10.0, 34.0, 32.0),
            Icon::Close,
            palette::TEXT,
            17.0,
        )
        .clicked
    {
        st.ui.controls.preview = None;
    }
}
