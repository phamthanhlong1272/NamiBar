//! Các việc của bảng Công cụ: đổi tệp, tỷ giá, chép kết quả, giữ máy thức.

use super::*;
use crate::commands::ToolCmd;
use crate::services::convert::{self, News};
use notchneik_core::shelf::ItemKind;
use std::sync::atomic::Ordering;
use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};

/// Windows giữ yêu cầu này theo luồng: chỉ gọi từ luồng giao diện. Hết hiệu
/// lực ngay khi NamiBar thoát.
fn stay_awake(on: bool) -> bool {
    let wanted = if on {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    unsafe { SetThreadExecutionState(wanted) }.0 != 0
}

impl App {
    pub(super) fn tool_cmd(&mut self, c: ToolCmd) {
        match c {
            ToolCmd::Pick => {
                self.st.ui.tools.picking = true;
                convert::choose(self.sink.clone());
            }
            ToolCmd::FromShelf => {
                let files = self.st.store.shelf.items.iter().filter(|i| i.kind == ItemKind::File);
                let files = files.map(|i| i.path.clone()).collect();
                self.st.ui.tools.picking = true;
                convert::survey(files, self.sink.clone());
            }
            ToolCmd::Start(to) => {
                let tools = &mut self.st.ui.tools;
                if tools.job.is_some() {
                    return;
                }
                let Some(p) = tools.picked.clone() else { return };
                pinfo!("convert: {} file(s) to {to:?}", p.files.len());
                let id = tools.begin(to);
                tools.stop = Some(convert::start(id, p.files, p.kind, to, self.sink.clone()));
            }
            ToolCmd::Stop => {
                if let Some(stop) = &self.st.ui.tools.stop {
                    stop.store(true, Ordering::Relaxed);
                }
            }
            ToolCmd::Open(path) => {
                shell::open(&path);
            }
            ToolCmd::Copy(text) => self.copy_from_tools(&text),
            ToolCmd::CopyAnswer(v) => self.copy_from_tools(&v.for_pasting(crate::platform::winfmt::decimal_separator())),
            ToolCmd::FetchRates => services::rates::refresh(self.sink.clone()),
            ToolCmd::KeepAwake(on) => {
                if stay_awake(on) {
                    self.st.ui.tools.awake = on;
                    pinfo!("keep awake: {on}");
                } else {
                    pwarn!("keep awake: Windows refused");
                }
            }
        }
        self.request_frame();
    }

    fn copy_from_tools(&mut self, text: &str) {
        let ok = services::clipboard::set_text(self.hwnd, text);
        self.st.ui.tools.copy_result(ok, clock::mono());
    }

    pub(super) fn convert_news(&mut self, news: News) {
        // Hộp thoại chọn tệp lấy mất tiêu điểm nên thanh đã đóng: mở lại đúng chỗ.
        let chosen = matches!(news, News::Picked(Some(_)) | News::NoneFit);
        if let Some(outcome) = self.st.ui.tools.news(news) {
            pinfo!("convert: {} made, {} failed", outcome.made.len(), outcome.failed.len());
            if !self.expanded && !outcome.stopped {
                let (title, detail) = pages::tools::finished_text(&outcome);
                let ok = outcome.failed.is_empty() && !outcome.made.is_empty();
                self.offer_system(PeekKind::ToolDone { title, detail, ok });
            }
        }
        if chosen {
            self.st.ui.tools.open = true;
            self.set_page(PageKind::Dashboard);
            self.expand();
            self.arm_tray_auto_close();
        }
        self.request_frame();
    }
}
