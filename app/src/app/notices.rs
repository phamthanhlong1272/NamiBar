//! Thông báo do chương trình khác gửi tới: xếp hàng, hiện, trả lời.

use super::*;
use crate::services::notify::{self, Answer};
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
        let Some(PeekKind::Notice(n)) = &self.peek else { return };
        let url = n.url.clone();
        match c {
            NoticeCmd::Choose(i) => self.reply_notice(Answer::Action(i)),
            NoticeCmd::Press => {
                if let Some(url) = url {
                    shell::open_url(&url);
                }
                self.reply_notice(Answer::Dismissed);
            }
        }
        self.end_peek();
    }
}
