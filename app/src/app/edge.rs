//! While a full-screen app hides the bar: resting the pointer on the screen edge brings it back
//! until it is no longer used.

use super::*;
use notchneik_core::edge::{inside, strip};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorInfo, CURSORINFO, CURSOR_SHOWING};

const LOOK_MS: u32 = 150;
/// Added on both sides of the bar's own width (dp).
const SLACK: f32 = 40.0;
/// Farther from the edge than this (dp), the bar has no edge.
const NEAR: f32 = 80.0;

/// The pointer, unless it is hidden (a film, a game) or something is being dragged.
fn free_pointer() -> Option<POINT> {
    let mut c = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetCursorInfo(&mut c) }.ok()?;
    let pressed = |k: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    let free = c.flags.0 & CURSOR_SHOWING.0 != 0 && ![VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().any(pressed);
    free.then_some(c.ptScreenPos)
}

impl App {
    /// The timer runs only while the bar is hidden by a full-screen app, or shown over one.
    pub(super) fn sync_edge(&mut self) {
        let want = self.over_full || (self.fullscreen && self.st.settings.edge_reveal);
        if want != self.edge_armed {
            self.edge_armed = want;
            unsafe {
                if want {
                    SetTimer(self.hwnd, TIMER_EDGE, LOOK_MS, None);
                } else {
                    let _ = KillTimer(self.hwnd, TIMER_EDGE);
                }
            }
        }
    }

    pub(super) fn edge_timer(&mut self) {
        let now = clock::mono();
        let on_edge = free_pointer().is_some_and(|p| self.on_edge(p));
        if self.over_full {
            let used = self.expanded || self.hovering || self.planner_open || self.drag_island.is_some() || on_edge;
            if self.edge.unused(used, now) {
                self.set_fullscreen(true);
            }
        } else if self.fullscreen && self.edge.resting(on_edge, now) && !services::fullscreen::exclusive() {
            self.over_full = true;
            self.fullscreen = false;
            self.show_bar();
            pinfo!("fullscreen: notch shown from the edge");
            self.request_frame();
        }
    }

    fn on_edge(&mut self, p: POINT) -> bool {
        let of = |r: RECT| (r.left, r.top, r.right, r.bottom);
        let (screen, s) = (of(self.monitor.rect), self.monitor.scale());
        if !inside(screen, p.x, p.y) {
            return false;
        }
        let bar = of(self.closed_place_px());
        strip(screen, bar, (SLACK * s) as i32, (NEAR * s) as i32).is_some_and(|b| inside(b, p.x, p.y))
    }
}
