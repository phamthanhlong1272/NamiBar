//! Đổi tên trên Kệ, dán lần lượt, gõ tắt và lấy mã màu.

use super::*;
use crate::services::rename::{self, Done, Job};
use crate::services::typing;
use notchneik_core::rename::{follow, items};
use notchneik_core::shelf::ItemKind;
use notchneik_core::{t, tf};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

/// Một lần chép trong Excel báo nhiều lượt liền nhau: chỉ tính là một mục.
const COPY_SETTLE_MS: u32 = 120;

/// Phần của dán lần lượt nằm giữa bảng nhớ tạm và hàng chờ.
#[derive(Default)]
pub(super) struct QueueClip {
    /// Văn bản vừa chép, chờ hết loạt báo.
    pending: Option<String>,
    /// Lần đặt bảng nhớ tạm gần nhất là của chính hàng chờ.
    own: u32,
    /// Người dùng vừa chép ảnh hoặc mật khẩu: lần dán tới là thứ đó, không phải mục đầu hàng.
    guest: bool,
}

impl App {
    // ------------------------------------------------------------ đổi tên

    pub(super) fn rename_from_shelf(&mut self, ids: &[u64]) {
        let chosen = self.st.store.shelf.items.iter().filter(|i| ids.contains(&i.id));
        let list = items(chosen.map(|i| (i.path.clone(), i.kind == ItemKind::Folder)));
        if list.is_empty() {
            return;
        }
        self.st.ui.tools.open = true;
        self.st.ui.notices.close();
        self.set_page(PageKind::Dashboard);
        self.st.ui.tools.rename.show(list);
        self.request_frame();
    }

    pub(super) fn start_rename(&mut self) {
        let today = notchneik_core::datetime::Date::of(&self.st.local);
        let ren = &mut self.st.ui.tools.rename;
        if ren.working {
            return;
        }
        let Some((items, rows)) = ren.plan(today) else { return };
        pinfo!("rename: {} item(s)", rows.len());
        ren.working = rename::start(Job::Rename(items, rows), self.sink.clone());
    }

    pub(super) fn undo_rename(&mut self) {
        let ren = &mut self.st.ui.tools.rename;
        if ren.working || ren.last.is_empty() {
            return;
        }
        ren.working = rename::start(Job::Undo(ren.last.clone()), self.sink.clone());
    }

    pub(super) fn renamed(&mut self, done: Done) {
        pinfo!(
            "rename: {} done, {} failed (undo: {})",
            done.report.renamed,
            done.report.failed.len(),
            done.undone
        );
        for item in &mut self.st.store.shelf.items {
            item.path = follow(&item.path, &done.report.moves);
        }
        self.sync_landrop_files();
        self.refresh_shelf();
        self.store_changed();
        if !self.expanded {
            let (title, detail) = pages::rename::finished_text(&done);
            let ok = done.report.failed.is_empty();
            self.offer_system(PeekKind::ToolDone { title, detail, ok });
        }
        self.st.ui.tools.rename.finished(done);
        self.request_frame();
    }

    // ------------------------------------------------------------ gõ tắt và dán lần lượt

    /// Hook bàn phím chỉ có mặt khi có việc cho nó.
    pub(super) fn sync_typing(&mut self) {
        let queue = self.st.paste_queue.on() && !self.st.paste_queue.is_empty();
        typing::sync(&mut self.typing, self.st.store.snippets.active(), queue, &self.sink);
    }

    pub(super) fn set_paste_queue(&mut self, on: bool) {
        self.queue_clip = QueueClip::default();
        if on {
            self.st.paste_queue.start();
        } else {
            self.st.paste_queue.stop();
        }
        pinfo!("paste in turn: {on}");
        self.sync_clip_listener();
        self.sync_typing();
    }

    pub(super) fn skip_queued(&mut self) {
        self.st.paste_queue.skip();
        self.queue_clip.guest = false;
        self.sync_typing();
        self.put_next();
    }

    /// `true`: bảng nhớ tạm đổi do chính hàng chờ đặt vào, không phải người dùng chép.
    pub(super) fn queue_put_this(&self) -> bool {
        self.queue_clip.own != 0 && self.queue_clip.own == unsafe { GetClipboardSequenceNumber() }
    }

    /// Người dùng vừa chép; `None`: ảnh hoặc dữ liệu riêng tư, không đưa vào hàng.
    pub(super) fn queue_copied(&mut self, text: Option<&str>) {
        if !self.st.paste_queue.on() {
            return;
        }
        match text {
            Some(t) => {
                self.queue_clip.pending = Some(t.to_string());
                self.arm_queue(COPY_SETTLE_MS);
            }
            // Một loạt báo có thể kết thúc bằng lượt trống: giữ văn bản đã nhận.
            None if self.queue_clip.pending.is_none() => {
                self.queue_clip.guest = !self.st.paste_queue.is_empty();
                typing::queue_ready();
            }
            None => {}
        }
    }

    fn arm_queue(&self, ms: u32) {
        unsafe {
            SetTimer(self.hwnd, TIMER_QUEUE, ms, None);
        }
    }

    pub(super) fn queue_timer(&mut self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_QUEUE);
        }
        if let Some(text) = self.queue_clip.pending.take() {
            self.queue_clip.guest = false;
            self.st.paste_queue.add(&text);
            self.sync_typing();
        }
        self.put_next();
    }

    /// Đưa mục đầu hàng vào bảng nhớ tạm; ứng dụng khác đang giữ nó thì thử lại.
    fn put_next(&mut self) {
        let Some(next) = self.st.paste_queue.next() else { return };
        if services::clipboard::set_text(self.hwnd, next) {
            self.queue_clip.own = unsafe { GetClipboardSequenceNumber() };
            typing::queue_ready();
        } else {
            self.arm_queue(COPY_SETTLE_MS);
        }
    }

    pub(super) fn queue_pasted(&mut self) {
        if !self.st.paste_queue.on() {
            return;
        }
        if std::mem::take(&mut self.queue_clip.guest) {
            self.put_next();
            return;
        }
        let Some(n) = self.st.paste_queue.advance() else {
            self.put_next();
            return;
        };
        pinfo!("paste in turn: finished ({n})");
        self.queue_clip = QueueClip::default();
        self.sync_clip_listener();
        self.sync_typing();
        if !self.expanded {
            self.offer_system(PeekKind::ToolDone {
                title: tf!("All {n} items pasted", "Đã dán hết {n} mục"),
                detail: t!("Paste in turn is off again", "Dán lần lượt đã tự tắt").into(),
                ok: true,
            });
        }
    }

    // ------------------------------------------------------------ mã màu

    pub(super) fn pick_color(&mut self) {
        if self.capture_win.is_none() {
            self.capture_pick = true;
            self.begin_capture(true);
        }
    }

    pub(super) fn color_picked(&mut self, rgb: u32) {
        let hex = pages::extras::hex(rgb);
        let ok = services::clipboard::set_text(self.hwnd, &hex);
        let more = &mut self.st.ui.tools.more;
        more.color = Some(rgb);
        more.color_until = if ok { clock::mono() + 4.0 } else { 0.0 };
        if !self.expanded {
            let detail = if ok {
                t!("Colour copied, paste with Ctrl+V", "Đã chép mã màu, dán bằng Ctrl+V")
            } else {
                t!("Couldn’t copy", "Không chép được")
            };
            self.offer_system(PeekKind::ToolDone {
                title: hex,
                detail: detail.into(),
                ok,
            });
        }
        self.request_frame();
    }
}
