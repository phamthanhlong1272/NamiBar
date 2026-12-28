//! Thông báo do chương trình khác gửi tới: xếp hàng, hiện, trả lời.

use super::*;
use crate::services::notify::{self, Answer};
use crate::services::toast_reply;
use notchneik_core::notify::{Level, Notice};

/// Số thông báo chờ nhiều nhất; quá số này thì từ chối.
const MAX_WAITING: usize = 8;

impl App {
    /// `false` nếu người dùng đã tắt mục này hoặc hàng chờ đã đầy.
    pub(super) fn offer_notice(&mut self, notice: Notice, reply: Option<isize>) -> bool {
        if !self.st.settings.notices.scripts || self.notices.len() >= MAX_WAITING {
            return false;
        }
        self.st.keep_notice(notchneik_core::app_notify::AppNotice {
            app: notice.app.clone(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            ..Default::default()
        });
        // Im lặng: chỉ câu hỏi đang có chương trình chờ trả lời mới hiện.
        if self.st.ui.dashboard.quiet && reply.is_none() {
            return true;
        }
        self.notices.push_back((notice, reply));
        self.show_next_alert();
        true
    }

    /// Hiện thông báo tiếp theo trong hàng, bỏ những câu hỏi không còn ai chờ.
    pub(super) fn show_next_notice(&mut self) {
        while let Some((notice, reply)) = self.notices.pop_front() {
            if reply.is_some_and(|to| !notify::still_waiting(to)) {
                continue;
            }
            pinfo!("peek: notice from a program");
            let sound = reply.is_some() || notice.level == Level::Error;
            self.notice_reply = reply;
            self.forget_asked();
            self.show_peek(PeekKind::Notice(notice), sound);
            return;
        }
    }

    pub(super) fn reply_notice(&mut self, a: Answer) {
        if let Some(to) = self.notice_reply.take() {
            notify::answer(to, a);
        }
    }

    pub(super) fn notice_cmd(&mut self, c: crate::commands::NoticeCmd) {
        use crate::commands::NoticeCmd;
        match c {
            NoticeCmd::Open(id) => return self.open_notice(id, true),
            NoticeCmd::Reply(id, text) => return self.answer_app(id, text),
            NoticeCmd::Launch(id) => {
                if let Some(n) = self.kept_notice(id) {
                    toast_reply::open(n.aumid.clone(), n.launch.clone());
                    self.collapse();
                }
                return;
            }
            NoticeCmd::Forget(one) => {
                self.st.recent_notices.retain(|(id, _)| one.is_some_and(|one| *id != one));
                self.request_frame();
                return;
            }
            NoticeCmd::Choose(_) | NoticeCmd::Press => {}
        }
        let Some(PeekKind::Notice(n)) = &self.peek else { return };
        let url = n.url.clone();
        match c {
            NoticeCmd::Choose(_) if self.allow_asked() => {}
            NoticeCmd::Choose(i) => self.reply_notice(Answer::Action(i)),
            _ => {
                if let Some(url) = url {
                    shell::open_url(&url);
                }
                self.reply_notice(Answer::Dismissed);
            }
        }
        self.end_peek();
    }

    fn kept_notice(&self, id: u64) -> Option<&notchneik_core::app_notify::AppNotice> {
        self.st.recent_notices.iter().find(|(k, _)| *k == id).map(|(_, n)| n)
    }

    /// Mở danh sách ở thông báo `id`. `typing`: đặt sẵn con trỏ vào ô trả lời, tức là lấy bàn phím.
    pub(super) fn open_notice(&mut self, id: u64, typing: bool) {
        self.expand();
        // Đang có ứng dụng toàn màn hình thì thanh không mở.
        if !self.expanded {
            return;
        }
        let known = self.kept_notice(id).map(|n| n.reply.is_some());
        self.st.ui.controls.close();
        self.st.ui.tools.close();
        self.st.ui.dashboard.widgets = false;
        self.set_page(PageKind::Dashboard);
        self.st.ui.notices.show(known.map(|_| id));
        if typing && known == Some(true) && !self.st.ui.notices.sent.contains_key(&id) {
            self.st.ui.notices.focus = true;
            self.focus_text();
        }
        self.request_frame();
    }

    fn answer_app(&mut self, id: u64, text: String) {
        let Some(n) = self.kept_notice(id) else { return };
        let Some(r) = n.reply.clone() else { return };
        toast_reply::answer(id, n.aumid.clone(), r.input, r.args, text, self.sink.clone());
    }
}
