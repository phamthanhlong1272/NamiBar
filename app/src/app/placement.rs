//! Anchor the visible pill, not the fixed-size transparent renderer window.
use super::*;
use notchneik_core::settings::{NotchAnchor, NotchShape};

pub(super) fn placed(area: Rect, g: Geom, anchor: NotchAnchor, shift: Point, gap: f32) -> Rect {
    let inset = 12.0;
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

    pub(super) fn placed_body(&self, g: Geom, gap: f32) -> Rect {
        let s = self.gfx.scale();
        let cfg = &self.st.settings;
        let y = if cfg.shape == NotchShape::Floating { cfg.offset_y } else { 0 };
        let target = placed(self.work_area(), g, cfg.anchor, Point::new(cfg.offset_x as f32, y as f32), gap);
        let ox = (self.surface.x - self.monitor.work.left) as f32 / s;
        let oy = (self.surface.y - self.monitor.top()) as f32 / s;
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
        let dx = cursor.x - start.x;
        let dy = cursor.y - start.y;
        let s = self.gfx.scale();
        if (dx.abs().max(dy.abs()) as f32) < 3.0 * s {
            return;
        }
        let desired = Point::new(
            (x + dx - self.monitor.work.left) as f32 / s,
            (y + dy - self.monitor.top()) as f32 / s,
        );
        let (a, ox, oy) = drag_location(self.work_area(), self.island.current(), desired, crate::island::FLOATING_TOP_GAP);
        let cfg = &mut self.st.settings;
        cfg.shape = NotchShape::Floating;
        cfg.anchor = a;
        cfg.offset_x = ox;
        cfg.offset_y = oy;
        self.request_frame();
    }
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
}
