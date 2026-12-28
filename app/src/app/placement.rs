//! Anchor the visible pill, not the fixed-size transparent renderer window.
use super::*;
use notchneik_core::settings::{MonitorChoice, NotchAnchor, NotchShape};
use notchneik_core::spring::Spring;
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST};

pub(super) fn placed(area: Rect, g: Geom, anchor: NotchAnchor, shift: Point, gap: f32) -> Rect {
    let inset = side_inset(g.w);
    let dock = 48.0 * ((g.h - 60.0) / 85.0).clamp(0.0, 1.0);
    let x = match anchor.column() {
        0 => area.x + inset,
        2 => area.right() - g.w - inset,
        _ => area.center().x - g.w * 0.5,
    };
    let y = match anchor.row() {
        1 => area.center().y - g.h * 0.5,
        2 => area.bottom() - gap - dock - g.h,
        _ => area.y + gap,
    };
    Rect::new(
        (x + shift.x).clamp(area.x, (area.right() - g.w).max(area.x)),
        (y + shift.y).clamp(area.y, (area.bottom() - g.h - dock).max(area.y)),
        g.w,
        g.h,
    )
}

/// Gap to the side of the screen: none for the handle, so that a pointer thrown at the edge
/// lands on it, small for the upright pill, full for everything wider.
fn side_inset(w: f32) -> f32 {
    4.0 * ((w - 12.0) / 24.0).clamp(0.0, 1.0) + 8.0 * ((w - 50.0) / 26.0).clamp(0.0, 1.0)
}

/// Smallest open page plus its gap, dock and margins must fit: the user's size
/// setting is reduced on small or highly scaled screens instead of being cut off.
pub(super) fn fitted_dpi(dpi: u32, scale: f32, work: RECT) -> f32 {
    let wanted = dpi as f32 * scale;
    let w = (work.right - work.left) as f32 / (pages::PAGE_W + 24.0);
    let h = (work.bottom - work.top) as f32 / (pages::OFFICE_H + 64.0);
    wanted.min(w.min(h) * 96.0).max(48.0)
}

/// Where content is anchored inside the moving outline: 0 = left/top, 1 = right/bottom.
pub(super) fn anchor_fraction(anchor: NotchAnchor, floating: bool, dock_held: bool) -> (f32, f32) {
    let ay = match (floating, dock_held) {
        (false, _) => 0.0,
        (_, true) => 1.0,
        _ => anchor.row() as f32 * 0.5,
    };
    (anchor.column() as f32 * 0.5, ay)
}

/// Space the open panel and its dock are about to cover while the outline is still moving.
pub(super) fn opening_zone(target: Rect) -> Rect {
    Rect::new(target.x, target.y, target.w, target.h + DOCK_STRIP)
}

/// Reaches from the closed bar to the screen edge it sits at (dp).
const EDGE_BRIDGE: f32 = 13.0;
/// Gap plus tab bar below an open panel (dp).
pub(super) const DOCK_STRIP: f32 = 48.0;
/// How long the area of the previous page keeps the bar open after the page shrinks away.
const PAGE_GRACE_S: f64 = 2.5;

/// Keeps the bar usable while pages of different heights replace each other.
pub(super) struct PageHold {
    /// Middle row: bottom edge of the panel (work-area dp), so the tab bar stays under the pointer.
    bottom: Option<f32>,
    /// Vertical distance still to travel after `bottom` is let go (dp).
    lift: Spring,
    /// Area of the page just replaced (work-area dp) and when it stops counting.
    grace: Option<(Rect, f64)>,
}

impl Default for PageHold {
    fn default() -> Self {
        Self {
            bottom: None,
            lift: Spring::smooth(0.0),
            grace: None,
        }
    }
}

impl PageHold {
    pub(super) fn held(&self) -> bool {
        self.bottom.is_some()
    }
    pub(super) fn moving(&self) -> bool {
        !self.lift.is_settled()
    }
    pub(super) fn step(&mut self, dt: f32) {
        self.lift.step(dt);
    }
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
    fn y(&self, free: Rect) -> f32 {
        match self.bottom {
            Some(b) => b - free.h,
            None => free.y + self.lift.value,
        }
    }
    /// Let go of the dock without a jump: `free` is the unheld place of the current outline.
    fn release(&mut self, free: Rect) {
        if let Some(b) = self.bottom.take() {
            self.lift.snap(b - free.h - free.y);
            self.lift.set_target(0.0);
        }
    }
    fn in_grace(&self, p: Point, now: f64) -> bool {
        self.grace.is_some_and(|(r, until)| now < until && r.contains(p))
    }
}

fn drag_location(area: Rect, g: Geom, desired: Point, gap: f32) -> (NotchAnchor, i32, i32) {
    let mut best = (NotchAnchor::TopCenter, 0, 0);
    let mut nearest = f32::INFINITY;
    let bounds = placed(
        area,
        g,
        NotchAnchor::TopCenter,
        Point::new(desired.x - area.center().x + g.w * 0.5, desired.y - area.y - gap),
        gap,
    );
    for a in NotchAnchor::ALL {
        let base = placed(area, g, a, Point::new(0.0, 0.0), gap);
        let dx = bounds.x - base.x;
        let dy = bounds.y - base.y;
        let score = dx * dx + dy * dy;
        if score < nearest {
            nearest = score;
            best = (a, dx.round() as i32, dy.round() as i32);
        }
    }
    best
}

impl App {
    fn work_area(&self) -> Rect {
        let work = self.monitor.work;
        let s = self.gfx.scale();
        Rect::new(
            0.0,
            0.0,
            (work.right - work.left) as f32 / s,
            (work.bottom - self.monitor.top()) as f32 / s,
        )
    }

    /// Place of `g` in the work area (dp) when no page is being held.
    fn free_place(&self, g: Geom, gap: f32) -> Rect {
        let cfg = &self.st.settings;
        let y = if cfg.shape == NotchShape::Floating { cfg.offset_y } else { 0 };
        placed(self.work_area(), g, cfg.anchor, Point::new(cfg.offset_x as f32, y as f32), gap)
    }

    /// Origin of the window inside the work area (dp).
    fn surface_origin(&self) -> Point {
        let s = self.gfx.scale();
        Point::new(
            (self.surface.x - self.monitor.work.left) as f32 / s,
            (self.surface.y - self.monitor.top()) as f32 / s,
        )
    }

    /// The outline is about to change size while open. Remember what the pointer was on, so
    /// the bar neither closes nor pulls its tabs away from under the pointer.
    pub(super) fn hold_page(&mut self) {
        let (Some(p), true) = (self.cursor_dip(), self.expanded && self.hovering) else {
            return;
        };
        let o = self.surface_origin();
        let body = self.island.body_rect_at(self.cx);
        let was = opening_zone(self.placed_body(self.island.target(), self.island.top_gap()));
        self.page_hold.grace = Some((was.offset(o.x, o.y), clock::mono() + PAGE_GRACE_S));
        let on_dock = self.st.ui.header.dock_hit.is_some_and(|r| r.contains(p)) && p.y >= body.bottom();
        let cfg = &self.st.settings;
        if on_dock && cfg.shape == NotchShape::Floating && cfg.anchor.row() == 1 && !self.page_hold.held() {
            self.page_hold.lift.snap(0.0);
            self.page_hold.bottom = Some(body.bottom() + o.y);
        }
    }

    pub(super) fn release_page(&mut self) {
        if self.page_hold.held() {
            let free = self.free_place(self.island.current(), self.island.top_gap());
            self.page_hold.release(free);
        }
        self.page_hold.grace = None;
    }

    /// Areas outside the click mask that still count as being on the open bar: where it is
    /// about to be, the closed pill it grew from, and the page it just replaced.
    pub(super) fn keeps_open(&self, p: Point) -> bool {
        if !self.expanded {
            return false;
        }
        let o = self.surface_origin();
        let at = Point::new(p.x + o.x, p.y + o.y);
        let pill = self.free_place(self.geom_for(&Mode::Closed), top_gap_for(&Mode::Closed, &self.st));
        let b = if self.slim_at_rest() { EDGE_BRIDGE } else { 0.0 };
        pill.inset(-b, -b).contains(at)
            || self.page_hold.in_grace(at, clock::mono())
            || (!self.island.settled() && opening_zone(self.target_hover_rect()).contains(p))
    }

    /// Where a page is laid out: its final place, so it stands still while the outline moves.
    pub(super) fn content_rect(&self, mode: &Mode, body: Rect) -> Rect {
        match mode {
            Mode::Open(_) | Mode::Lyrics | Mode::Planner => self.placed_body(self.island.target(), self.island.top_gap()),
            _ => body,
        }
    }

    pub(super) fn placed_body(&self, g: Geom, gap: f32) -> Rect {
        let s = self.gfx.scale();
        let mut target = self.free_place(g, gap);
        target.y = self.page_hold.y(target).max(0.0);
        let Point { x: ox, y: oy } = self.surface_origin();
        let x = (target.x - ox).clamp(0.0, (self.surface.w as f32 / s - g.w).max(0.0));
        let room = 48.0 * ((g.h - 60.0) / 85.0).clamp(0.0, 1.0);
        let y = (target.y - oy).clamp(0.0, (self.surface.h as f32 / s - g.h - room).max(0.0));
        Rect::new((x * s).round() / s, (y * s).round() / s, g.w, g.h)
    }

    pub(super) fn start_reposition(&mut self) {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_err() {
            return;
        }
        let body = self.island.body_rect_at(self.cx);
        let s = self.gfx.scale();
        let x = self.surface.x + (body.x * s).round() as i32;
        let y = self.surface.y + (body.y * s).round() as i32;
        self.cancel_empty_click();
        self.drag_island = Some((p, x, y));
        if !self.expanded {
            self.hover.force_close();
            self.sync_hover_timer();
        }
        unsafe {
            SetCapture(self.hwnd);
        }
    }

    pub(super) fn move_bar(&mut self) {
        let Some((start, x, y)) = self.drag_island else { return };
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err() {
            return;
        }
        let from = self.gfx.scale();
        let crossed = self.cross_to_monitor_at(cursor);
        let s = self.gfx.scale();
        let (start, x, y) = if crossed {
            let (x, y) = regrab(cursor, (start, x, y), from, s);
            self.drag_island = Some((cursor, x, y));
            (cursor, x, y)
        } else {
            (start, x, y)
        };
        let dx = cursor.x - start.x;
        let dy = cursor.y - start.y;
        if !crossed && (dx.abs().max(dy.abs()) as f32) < 3.0 * s {
            return;
        }
        let desired = Point::new(
            (x + dx - self.monitor.work.left) as f32 / s,
            (y + dy - self.monitor.top()) as f32 / s,
        );
        let (a, ox, oy) = drag_location(self.work_area(), self.island.current(), desired, crate::island::FLOATING_TOP_GAP);
        self.page_hold.reset();
        let cfg = &mut self.st.settings;
        cfg.shape = NotchShape::Floating;
        cfg.anchor = a;
        cfg.offset_x = ox;
        cfg.offset_y = oy;
        self.request_frame();
    }

    /// Dropped close to the left or right side: sit on it, as the upright pill.
    pub(super) fn snap_to_side(&mut self) {
        let cfg = &mut self.st.settings;
        if cfg.anchor.column() != 1 && cfg.offset_x.abs() <= SNAP_REACH {
            cfg.offset_x = 0;
        }
    }

    /// The closed bar rests as a handle on the edge: chosen as "Minimal", or because it
    /// would cover the window in use.
    pub(super) fn slim_at_rest(&self) -> bool {
        (self.st.settings.minimal || self.covering) && !self.st.recording.active
    }

    pub(super) fn slim_now(&self) -> bool {
        self.slim_at_rest() && !self.hovering && !self.expanded && self.drag_island.is_none()
    }

    /// The handle sits on the very edge and the bar it turns into does not: this strip
    /// between them keeps the pointer on the bar.
    pub(super) fn edge_bridge(&self) -> Option<Rect> {
        if !self.hovering || self.expanded || self.peek.is_some() || !self.slim_at_rest() {
            return None;
        }
        let r = self.placed_body(self.island.target(), self.island.top_gap());
        let b = EDGE_BRIDGE;
        Some(match (activities::beside_edge(&self.st), self.st.settings.anchor.column()) {
            (true, 0) => Rect::new(r.x - b, r.y, r.w + b, r.h),
            (true, _) => Rect::new(r.x, r.y, r.w + b, r.h),
            _ if self.st.settings.anchor.row() == 2 => Rect::new(r.x, r.y, r.w, r.h + b),
            _ => Rect::new(r.x, r.y - b, r.w, r.h + b),
        })
    }

    /// Start or stop looking at what is under the closed bar.
    pub(super) fn sync_dodge(&mut self) {
        unsafe {
            if self.st.settings.dodge || self.st.settings.all_screens {
                SetTimer(self.hwnd, TIMER_DODGE, DODGE_MS, None);
            } else {
                let _ = KillTimer(self.hwnd, TIMER_DODGE);
            }
        }
        self.check_covering();
    }

    pub(super) fn check_covering(&mut self) {
        use services::fullscreen::Front;
        self.sync_twins();
        if self.expanded || self.fullscreen || self.drag_island.is_some() {
            return;
        }
        let covering = self.st.settings.dodge
            && match services::fullscreen::front_window() {
                Front::Unsure => return,
                Front::Desktop => false,
                Front::Window(r) => overlaps(self.closed_place_px(), r),
            };
        if covering != self.covering {
            self.covering = covering;
            self.request_frame();
        }
    }

    /// Where the closed bar sits at its full size (screen px).
    pub(super) fn closed_place_px(&mut self) -> RECT {
        let slim = std::mem::replace(&mut self.st.slim, false);
        let g = geom_for_mode(&Mode::Closed, &self.st, false);
        let gap = top_gap_for(&Mode::Closed, &self.st);
        self.st.slim = slim;
        on_screen_px(&self.st.settings, &self.monitor, self.gfx.scale(), g, gap)
    }

    /// Dragged onto another screen: the bar takes that screen's scaling and stays there.
    /// The place chosen by hand wins over following the screen in use.
    fn cross_to_monitor_at(&mut self, cursor: POINT) -> bool {
        let hmon = unsafe { MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST) };
        if hmon.is_invalid() || hmon.0 as isize == self.monitor.handle {
            return false;
        }
        let Some(info) = window::monitor_info(hmon) else { return false };
        let Some(d) = window::displays().into_iter().find(|d| d.handle == info.handle) else {
            return false;
        };
        self.st.settings.follow_screen = false;
        self.st.settings.monitor = if d.primary {
            MonitorChoice::Primary
        } else {
            MonitorChoice::Device { id: d.id, name: d.name }
        };
        self.use_monitor(info);
        true
    }
}

/// Place of an outline on the screen `m` (screen px), for the user's position settings.
pub(super) fn on_screen_px(cfg: &Settings, m: &MonitorInfo, s: f32, g: Geom, gap: f32) -> RECT {
    let (x, y) = (m.work.left as f32, m.top() as f32);
    let area = Rect::new(0.0, 0.0, (m.work.right as f32 - x) / s, (m.work.bottom as f32 - y) / s);
    let oy = if cfg.shape == NotchShape::Floating { cfg.offset_y } else { 0 };
    let r = placed(area, g, cfg.anchor, Point::new(cfg.offset_x as f32, oy as f32), gap);
    RECT {
        left: (x + r.x * s).round() as i32,
        top: (y + r.y * s).round() as i32,
        right: (x + r.right() * s).round() as i32,
        bottom: (y + r.bottom() * s).round() as i32,
    }
}

/// Distance from the side (dp) within which a dropped bar goes all the way.
const SNAP_REACH: i32 = 48;

pub(super) fn overlaps(a: RECT, b: RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Top left corner (screen px) that keeps the same spot of the bar under the cursor
/// after the scale changes from `from` to `to`.
fn regrab(cursor: POINT, (start, x, y): (POINT, i32, i32), from: f32, to: f32) -> (i32, i32) {
    let k = to / from.max(0.01);
    (
        cursor.x - ((start.x - x) as f32 * k).round() as i32,
        cursor.y - ((start.y - y) as f32 * k).round() as i32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_anchors_keep_visible_controls_inside_the_work_area() {
        for scale in [1.0, 1.5, 1.8, 2.25, 3.0] {
            let area = Rect::new(0.0, 0.0, 3840.0 / scale, 2070.0 / scale);
            for a in NotchAnchor::ALL {
                let pill = placed(area, Geom::new(150.0, 30.0, 15.0), a, Point::new(0.0, 0.0), 8.0);
                let panel = placed(
                    area,
                    Geom::new(760.0, ((area.h - 86.0) / 1.09).min(646.0), 32.0),
                    a,
                    Point::new(0.0, 0.0),
                    8.0,
                );
                assert!(panel.x >= 0.0 && panel.y >= 0.0 && panel.right() <= area.w && panel.bottom() + 45.0 <= area.h);
                assert!(pill.center().x >= panel.x && pill.center().x <= panel.right());
                assert!(pill.center().y >= panel.y && pill.center().y <= panel.bottom() + 48.0);
                if a.row() != 0 {
                    assert!(pill.y > 120.0);
                }
            }
        }
    }
    #[test]
    fn the_handle_touches_the_edge_and_the_bar_stays_within_reach_of_it() {
        let area = Rect::new(0.0, 0.0, 1600.0, 900.0);
        let at = |g, a, gap| placed(area, g, a, Point::new(0.0, 0.0), gap);
        let (line, bar) = (activities::SLIM, Geom::new(150.0, 30.0, 15.0));
        assert_eq!(at(line, NotchAnchor::TopCenter, 0.0).y, 0.0);
        assert_eq!(at(line, NotchAnchor::BottomLeft, 0.0).bottom(), 900.0);
        assert!(at(bar, NotchAnchor::TopCenter, 8.0).y <= EDGE_BRIDGE);
        assert!(at(bar, NotchAnchor::BottomLeft, 8.0).bottom() + EDGE_BRIDGE >= 900.0);
        let (line, bar) = (activities::SIDE_SLIM, activities::SIDE_PILL);
        assert_eq!(at(line, NotchAnchor::MiddleLeft, 0.0).x, 0.0);
        assert_eq!(at(line, NotchAnchor::MiddleRight, 0.0).right(), 1600.0);
        assert!(at(bar, NotchAnchor::MiddleLeft, 8.0).x <= EDGE_BRIDGE);
        assert_eq!(at(Geom::new(460.0, 336.0, 32.0), NotchAnchor::MiddleLeft, 8.0).x, 12.0);
    }

    #[test]
    fn each_screen_has_its_own_place_for_the_bar() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let second = MonitorInfo {
            handle: 2,
            rect: r(1920, 0, 4480, 1440),
            work: r(1920, 0, 4480, 1380),
            dpi: 144,
        };
        let mut cfg = Settings::default();
        cfg.shape = NotchShape::Floating;
        let bar = Geom::new(150.0, 30.0, 15.0);
        assert_eq!(on_screen_px(&cfg, &second, 1.5, bar, 8.0), r(3088, 12, 3313, 57));
        cfg.anchor = NotchAnchor::BottomRight;
        let at = on_screen_px(&cfg, &second, 1.5, bar, 8.0);
        assert_eq!((at.right, at.bottom), (4480 - 18, 1380 - 12));
    }

    #[test]
    fn only_a_window_under_the_bar_is_in_the_way() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let bar = r(885, 8, 1035, 38);
        assert!(overlaps(bar, r(0, 0, 1920, 1032)), "maximized");
        assert!(!overlaps(bar, r(0, 38, 1920, 1032)), "starts right below");
        assert!(!overlaps(bar, r(-1920, 0, 0, 1080)), "other screen");
    }

    #[test]
    fn dropping_the_header_round_trips_without_dpi_jumps() {
        let area = Rect::new(0.0, 0.0, 2133.0, 1140.0);
        let g = Geom::new(460.0, 336.0, 32.0);
        for p in [
            Point::new(43.0, 38.0),
            Point::new(144.5, 670.0),
            Point::new(1300.0, 310.0),
            Point::new(1630.0, 744.0),
        ] {
            let (a, x, y) = drag_location(area, g, p, 8.0);
            let actual = placed(area, g, a, Point::new(x as f32, y as f32), 8.0);
            assert!((p.x - actual.x).abs() <= 0.51 && (p.y - actual.y).abs() <= 0.51);
        }
    }

    #[test]
    fn crossing_to_another_screen_keeps_the_grabbed_spot() {
        let start = POINT { x: 1000, y: 40 };
        let cursor = POINT { x: -300, y: 500 };
        assert_eq!(regrab(cursor, (start, 900, 20), 1.0, 1.0), (-400, 480));
        assert_eq!(regrab(cursor, (start, 900, 20), 1.0, 1.5), (-450, 470));
        assert_eq!(regrab(cursor, (start, 900, 20), 2.0, 1.0), (-350, 490));
    }

    #[test]
    fn small_and_highly_scaled_screens_still_fit_a_page() {
        for (w, h, dpi) in [
            (1366, 720, 96),
            (1366, 696, 168),
            (1920, 1008, 192),
            (1280, 680, 144),
            (1080, 1872, 144),
            (3840, 2052, 216),
        ] {
            for user in [0.8, 1.15, 1.6] {
                let work = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                let s = fitted_dpi(dpi, user, work) / 96.0;
                assert!(s <= dpi as f32 / 96.0 * user + 1e-4, "never larger than asked");
                let area = Rect::new(0.0, 0.0, w as f32 / s, h as f32 / s);
                for a in NotchAnchor::ALL {
                    let page = placed(area, Geom::new(pages::PAGE_W, pages::OFFICE_H, 32.0), a, Point::new(0.0, 0.0), 8.0);
                    assert!(page.x >= 0.0 && page.right() <= area.w, "{w}x{h} {a:?}");
                    assert!(page.y >= 0.0 && page.bottom() + DOCK_STRIP <= area.h + 0.01, "{w}x{h} {a:?}");
                }
            }
        }
        // An ordinary screen keeps the size the user chose.
        let hd = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        assert_eq!(fitted_dpi(96, 1.15, hd), 96.0 * 1.15);
    }

    #[test]
    fn a_held_page_keeps_its_dock_and_lets_go_without_a_jump() {
        let area = Rect::new(0.0, 0.0, 1600.0, 900.0);
        let at = |h: f32| placed(area, Geom::new(460.0, h, 32.0), NotchAnchor::MiddleLeft, Point::new(0.0, 0.0), 8.0);
        let (home, music) = (at(336.0), at(156.0));
        assert_eq!(home.bottom() - music.bottom(), 90.0, "without a hold the tabs move away");
        let mut hold = PageHold {
            bottom: Some(home.bottom()),
            ..Default::default()
        };
        for h in [336.0, 280.0, 200.0, 156.0] {
            assert_eq!(hold.y(at(h)) + h, home.bottom(), "tabs stand still while the page shrinks");
        }
        let before = hold.y(music);
        hold.release(music);
        assert!((hold.y(music) - before).abs() < 0.01, "no jump on release");
        assert!(hold.moving());
        let mut last = hold.y(music);
        for _ in 0..240 {
            hold.step(1.0 / 60.0);
            let y = hold.y(music);
            assert!(y <= last + 1e-3, "glides one way");
            last = y;
        }
        assert!(!hold.moving());
        assert_eq!(hold.y(music), music.y);
    }

    #[test]
    fn the_replaced_page_counts_as_inside_for_a_while() {
        let old = Rect::new(100.0, 8.0, 460.0, 384.0);
        let hold = PageHold {
            grace: Some((old, 10.0)),
            ..Default::default()
        };
        let on_old_dock = Point::new(300.0, 370.0);
        assert!(hold.in_grace(on_old_dock, 9.0));
        assert!(!hold.in_grace(on_old_dock, 10.0), "ends");
        assert!(!hold.in_grace(Point::new(300.0, 500.0), 9.0), "only over the old page");
    }

    #[test]
    fn the_pill_under_the_pointer_opens_over_it_at_the_bottom() {
        let area = Rect::new(0.0, 0.0, 1600.0, 900.0);
        for a in [NotchAnchor::BottomLeft, NotchAnchor::BottomCenter, NotchAnchor::BottomRight] {
            let pill = placed(area, Geom::new(150.0, 30.0, 15.0), a, Point::new(0.0, 0.0), 8.0);
            let page = placed(area, Geom::new(460.0, 336.0, 32.0), a, Point::new(0.0, 0.0), 8.0);
            assert!(!page.contains(pill.center()), "the page itself opens above the pointer");
            assert!(opening_zone(page).contains(pill.center()), "{a:?}: pointer lands on the tab bar");
        }
    }

    #[test]
    fn content_grows_from_the_docked_edge() {
        assert_eq!(anchor_fraction(NotchAnchor::TopCenter, true, false), (0.5, 0.0));
        assert_eq!(anchor_fraction(NotchAnchor::BottomRight, true, false), (1.0, 1.0));
        assert_eq!(anchor_fraction(NotchAnchor::MiddleLeft, true, false), (0.0, 0.5));
        assert_eq!(anchor_fraction(NotchAnchor::MiddleLeft, true, true), (0.0, 1.0));
        assert_eq!(anchor_fraction(NotchAnchor::TopLeft, false, false), (0.0, 0.0));
    }
}
