//! The bar on every screen: which screens get a small copy, what it shows, and moving the
//! real bar to the one the pointer goes to. Only one real bar exists, so the services, the
//! memory they take and the open page are never doubled.

use super::*;
use crate::services::fullscreen::{self, Front};
use crate::twin::{Face, Twin};
use windows::Win32::Graphics::Gdi::HMONITOR;

impl App {
    /// The screens, the setting or the place of the real bar changed.
    pub(super) fn refresh_twins(&mut self) {
        if !self.st.settings.all_screens {
            self.twins.clear();
            return;
        }
        let here = self.monitor.handle;
        let others: Vec<MonitorInfo> = window::displays()
            .iter()
            .filter(|d| d.handle != here)
            .filter_map(|d| window::monitor_info(HMONITOR(d.handle as *mut core::ffi::c_void)))
            .collect();
        self.twins.retain(|t| others.iter().any(|m| m.handle == t.monitor.handle));
        let hidden = self.st.settings.hide_in_capture;
        for m in others {
            if let Some(t) = self.twins.iter_mut().find(|t| t.monitor.handle == m.handle) {
                t.monitor = m;
                continue;
            }
            match Twin::open(m, hidden) {
                Ok(t) => self.twins.push(t),
                Err(e) => pwarn!("second screen: not started ({e})"),
            }
        }
        self.sync_twins();
    }

    /// Cheap when nothing changed: called every minute and when another window comes up.
    pub(super) fn sync_twins(&mut self) {
        if self.twins.is_empty() {
            return;
        }
        let front = fullscreen::front_window();
        let mut twins = std::mem::take(&mut self.twins);
        let style = self.style();
        let look = notchneik_core::look::look_for(style);
        self.st.local = clock::local_now();
        for t in &mut twins {
            let mon = t.monitor.rect;
            if !self.st.settings.hide_fullscreen {
                t.hidden_by = None;
            } else if !t.hidden_by.is_some_and(|h| fullscreen::fills(h, &mon)) {
                t.hidden_by = fullscreen::front_filling(&mon);
            }
            let full = self.twin_face(&t.monitor, false, style);
            t.covering = match front {
                _ if !self.st.settings.dodge => false,
                Front::Unsure => t.covering,
                Front::Desktop => false,
                Front::Window(r) => placement::overlaps(face_px(&full), r),
            };
            let slim = self.st.settings.minimal || t.covering;
            let face = if slim { self.twin_face(&t.monitor, true, style) } else { full };
            t.show(t.hidden_by.is_none().then_some(face), look, &mut self.st);
        }
        self.twins = twins;
    }

    /// Screens can go on moving for a moment after Windows announced a change or woke up.
    pub(super) fn recheck_displays(&self) {
        unsafe {
            SetTimer(self.hwnd, TIMER_DISPLAY, DISPLAY_SETTLE_MS, None);
        }
    }

    pub(super) fn raise_twins(&self) {
        for t in &self.twins {
            t.raise();
        }
    }

    fn twin_face(&mut self, m: &MonitorInfo, slim: bool, style: notchneik_core::settings::Style) -> Face {
        let was = std::mem::replace(&mut self.st.slim, slim);
        let upright = activities::beside_edge(&self.st);
        let geom = if slim {
            activities::slim_geom(&self.st)
        } else if upright {
            activities::SIDE_PILL
        } else {
            Geom::new(activities::CLOSED_W, 30.0, 15.0)
        };
        let gap = top_gap_for(&Mode::Closed, &self.st);
        self.st.slim = was;
        let dpi = placement::fitted_dpi(m.dpi, self.st.settings.scale, m.work);
        let at = placement::on_screen_px(&self.st.settings, m, dpi / 96.0, geom, gap);
        Face {
            time: crate::winfmt::time_short(&self.st.local, self.st.settings.time_format),
            slim,
            upright,
            floating: self.st.settings.shape == notchneik_core::settings::NotchShape::Floating,
            geom,
            at: (at.left, at.top),
            dpi,
            style,
        }
    }

    /// The pointer reached the copy: bring the real bar there. It then opens like always.
    pub fn twin_touched(&mut self, hwnd: HWND, click: bool) {
        let Some(m) = self.twins.iter().find(|t| t.is(hwnd)).map(|t| t.monitor) else {
            return;
        };
        if self.drag_island.is_some() || self.capture_win.is_some() || self.planner_open {
            return;
        }
        if self.expanded {
            // Passing over it does not take an open page away; a click does.
            if !click {
                return;
            }
            self.collapse();
        }
        self.use_monitor(m);
        if let Some(w) = &self.fullscreen_watch {
            w.report_on(HMONITOR(m.handle as *mut core::ffi::c_void));
        }
        self.check_covering();
        if click {
            self.expand_default();
        }
        self.request_frame();
    }
}

fn face_px(f: &Face) -> RECT {
    let s = f.dpi / 96.0;
    RECT {
        left: f.at.0,
        top: f.at.1,
        right: f.at.0 + (f.geom.w * s) as i32,
        bottom: f.at.1 + (f.geom.h * s) as i32,
    }
}
