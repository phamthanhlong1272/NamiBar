//! A small copy of the closed bar on a screen the real bar is not on. It only shows the
//! time (or the handle at the edge); pointing at it brings the real bar there.

use crate::activities;
use crate::gfx::Gfx;
use crate::island::{shoulder_for, Geom};
use crate::state::AppState;
use crate::ui::{Input, Ui};
use crate::window::MonitorInfo;
use notchneik_core::geom::{palette, Rect};
use notchneik_core::look::Look;
use notchneik_core::settings::Style;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Everything the picture depends on: nothing is drawn again while it stays the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub time: String,
    pub slim: bool,
    /// Beside the left or right edge.
    pub upright: bool,
    pub floating: bool,
    pub geom: Geom,
    /// Top left corner of the bar (screen px).
    pub at: (i32, i32),
    pub dpi: f32,
    pub style: Style,
}

/// Room around the bar for its border, and for the ears of the classic shape (dp).
fn margin(face: &Face) -> f32 {
    if face.floating {
        1.0
    } else {
        shoulder_for(face.geom.r) + 1.0
    }
}

/// Draws `face` and returns where its window goes.
pub fn draw(gfx: &mut Gfx, face: &Face, look: &'static Look, st: &mut AppState) -> Result<(i32, i32)> {
    gfx.set_dpi(face.dpi);
    gfx.set_look(look);
    let s = gfx.scale();
    let pad = margin(face);
    // The classic shape hangs from the very top: no room above it.
    let pad_y = if face.floating { pad } else { 0.0 };
    let (px, py) = ((pad * s).round(), (pad_y * s).round());
    let w = (face.geom.w * s + 2.0 * px).ceil() as i32;
    let h = (face.geom.h * s + py + pad * s).ceil() as i32;
    gfx.set_surface(w, h)?;
    {
        let mut c = gfx.begin(RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        })?;
        let body = Rect::new(px / s, py / s, face.geom.w, face.geom.h);
        let shoulder = if face.floating { 0.0 } else { shoulder_for(face.geom.r) };
        let border = c.look().border;
        c.notch(body, face.geom.r, shoulder, palette::ISLAND, Some(border));
        let (mut input, mut hits) = (Input::default(), Vec::new());
        activities::draw_twin(&mut Ui::new(&mut c, &mut input, &mut hits, 0.0), st, body, face);
    }
    gfx.end()?;
    Ok((face.at.0 - px as i32, face.at.1 - py as i32))
}

pub struct Twin {
    hwnd: HWND,
    gfx: Gfx,
    shown: Option<Face>,
    pub monitor: MonitorInfo,
    /// It lay over the window in use the last time that could be told.
    pub covering: bool,
    /// The full-screen window that hides it.
    pub hidden_by: Option<HWND>,
}

const CLASS: windows::core::PCWSTR = w!("NamiBarTwin");

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // Sized by `draw` for its own screen.
        WM_DPICHANGED => LRESULT(0),
        WM_MOUSEMOVE | WM_LBUTTONUP => {
            crate::app::with_app(|app| app.twin_touched(hwnd, msg == WM_LBUTTONUP));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

impl Twin {
    pub fn open(monitor: MonitorInfo, hidden: bool) -> Result<Self> {
        let hwnd = unsafe {
            let hinst = GetModuleHandleW(None)?;
            let class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: CLASS,
                ..Default::default()
            };
            // The second one finds the class registered already, which is fine.
            RegisterClassExW(&class);
            let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            CreateWindowExW(ex, CLASS, w!("NamiBar"), WS_POPUP, 0, 0, 1, 1, None, None, hinst, None)?
        };
        if hidden && !crate::window::leave_out_of_capture(hwnd) {
            crate::pwarn!("second screen: Windows refused to leave the bar out of captures");
        }
        match Gfx::software(96.0, hwnd) {
            Ok(gfx) => Ok(Self {
                hwnd,
                gfx,
                shown: None,
                monitor,
                covering: false,
                hidden_by: None,
            }),
            Err(e) => {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                Err(e)
            }
        }
    }

    pub fn is(&self, hwnd: HWND) -> bool {
        self.hwnd == hwnd
    }

    /// Shows `next`, or hides with `None`.
    pub fn show(&mut self, next: Option<Face>, look: &'static Look, st: &mut AppState) {
        if next == self.shown {
            return;
        }
        let was_hidden = self.shown.is_none();
        let drawn = match &next {
            Some(face) => {
                let gfx = &mut self.gfx;
                draw(gfx, face, look, st).and_then(|(x, y)| crate::window::keep_layered_reset(|| gfx.present(x, y)))
            }
            None => Ok(()),
        };
        if let Err(e) = &drawn {
            crate::pwarn!("second screen: drawing failed ({e})");
        }
        self.shown = next.filter(|_| drawn.is_ok());
        unsafe {
            if self.shown.is_none() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            } else if was_hidden {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.to_top();
            }
        }
    }

    fn to_top(&self) {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
        }
    }

    /// Back above another topmost window (a taskbar that was clicked) that covers it.
    pub fn raise(&self) {
        if self.shown.is_none() {
            return;
        }
        let mut r = RECT::default();
        if unsafe { GetWindowRect(self.hwnd, &mut r) }.is_err() {
            return;
        }
        let mid = POINT {
            x: (r.left + r.right) / 2,
            y: (r.top + r.bottom) / 2,
        };
        if unsafe { WindowFromPoint(mid) } != self.hwnd {
            self.to_top();
        }
    }
}

impl Drop for Twin {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
