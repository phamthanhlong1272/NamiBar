//! Dải thông tin trên taskbar: khi nào hiện, hiện gì, bấm vào thì mở đâu.

use super::*;
use crate::commands::AgentCmd;
use crate::services::taskbar::TaskbarRoom;
use crate::strip::{self, Line, Strip};
use notchneik_core::settings::AiTarget;
use notchneik_core::ui::strip_layout::Room;

pub(super) struct StripState {
    window: Strip,
    /// Đo lại chỗ trống mỗi khi taskbar có thể vừa đổi.
    watch: TaskbarRoom,
    room: Option<Room>,
    /// Thông báo đang hiện và lúc hết hạn (`clock::mono`).
    alert: Option<(Line, f64)>,
}

impl App {
    /// Bật hoặc tắt dải theo cài đặt.
    pub(super) fn apply_strip_setting(&mut self) {
        let s = &self.st.settings;
        let (on, hide) = (s.notices.taskbar, s.hide_in_capture);
        // Đổi việc ẩn khi chụp cũng tạo lại: Windows chỉ nhận lúc cửa sổ còn mới.
        self.strip = None;
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_STRIP);
        }
        if on {
            let watch = match TaskbarRoom::start(self.sink.clone()) {
                Ok(w) => w,
                Err(e) => return pwarn!("taskbar strip: not started ({e})"),
            };
            match Strip::open(hide) {
                Ok(window) => {
                    self.strip = Some(StripState {
                        window,
                        watch,
                        room: None,
                        alert: None,
                    });
                }
                Err(e) => pwarn!("taskbar strip: not started ({e})"),
            }
        }
    }

    pub(super) fn strip_room(&mut self, room: Option<Room>) {
        pinfo!("taskbar strip: {}", if room.is_some() { "has room" } else { "no room" });
        if let Some(s) = &mut self.strip {
            s.room = room;
        }
        self.sync_strip();
    }

    /// Taskbar có thể vừa đổi: thêm bớt nút, đổi màn hình, Explorer mở lại.
    pub(super) fn strip_changed_around(&self) {
        if let Some(s) = &self.strip {
            s.window.raise();
            s.watch.measure();
        }
    }

    /// Hiện `kind` trên dải, kể cả khi thanh đang bận với thứ khác.
    pub(super) fn strip_alert(&mut self, kind: &PeekKind) {
        let Some(line) = strip::alert(kind, &self.st, peek_page(kind)) else {
            return;
        };
        let secs = peek_secs(kind);
        let Some(s) = &mut self.strip else { return };
        s.alert = Some((line, clock::mono() + secs));
        unsafe {
            SetTimer(self.hwnd, TIMER_STRIP, (secs * 1000.0) as u32 + 20, None);
        }
        self.sync_strip();
    }

    /// Thông báo đã được xem hoặc trả lời.
    pub(super) fn end_strip_alert(&mut self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_STRIP);
        }
        if self.strip.as_mut().is_some_and(|s| s.alert.take().is_some()) {
            self.sync_strip();
        }
    }

    /// Đưa nội dung hiện tại lên dải. Gọi thoải mái: không đổi thì không vẽ.
    pub(super) fn sync_strip(&mut self) {
        let Some(s) = &mut self.strip else { return };
        if s.alert.as_ref().is_some_and(|(_, until)| clock::mono() >= *until) {
            s.alert = None;
        }
        let show = s.room.is_some() && !self.fullscreen && !self.over_full;
        let line = show.then(|| match &s.alert {
            Some((line, _)) => line.clone(),
            None => strip::idle(&self.st),
        });
        s.window.show(line, s.room, &self.st);
    }

    pub fn strip_clicked(&mut self, menu: bool) {
        if menu {
            unsafe {
                let _ = PostMessageW(self.helper, WM_APP_TRAY, WPARAM(0), LPARAM(WM_RBUTTONUP as isize));
            }
            return;
        }
        let Some((page, alert)) = self.strip.as_ref().and_then(|s| s.window.line()).map(|l| (l.page, l.alert)) else {
            return;
        };
        if alert {
            self.end_strip_alert();
            // Như bấm vào thông báo trên thanh: tới phiên đó, hoặc mở bảng AI.
            let agent = match &self.peek {
                Some(PeekKind::Agent(a, _)) => Some(AgentCmd::Show(a.app, a.id.clone())),
                Some(PeekKind::AgentLimit(..)) => Some(AgentCmd::Open(AiTarget::Panel)),
                _ => None,
            };
            if let Some(cmd) = agent {
                return self.agents_cmd(cmd);
            }
            if let Some(PeekKind::AppNotice { id, .. }) = &self.peek {
                let id = *id;
                self.open_notice(id, false);
                if self.expanded && !self.hovering {
                    self.arm_tray_auto_close();
                }
                return;
            }
            if let Some(PeekKind::Notice(n)) = &self.peek {
                // Câu hỏi có nút thì trả lời trên thanh.
                if n.actions.is_empty() {
                    self.notice_cmd(crate::commands::NoticeCmd::Press);
                }
                return;
            }
        } else if self.expanded {
            self.collapse();
            self.request_frame();
            return;
        }
        match page.filter(|p| pages::page_on(*p, &self.st.settings.pages)) {
            Some(p) => {
                self.set_page(p);
                self.expand();
            }
            None => self.expand_default(),
        }
        if self.expanded && !self.hovering {
            self.arm_tray_auto_close();
        }
        self.request_frame();
    }
}
