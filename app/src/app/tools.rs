//! Các việc của bảng Công cụ: đổi tệp, tỷ giá, chép kết quả, giữ máy thức.

use super::*;
use crate::commands::ToolCmd;
use crate::services::convert::{self, News};
use notchneik_core::convert::{Kind, To};
use notchneik_core::shelf::ItemKind;
use notchneik_core::t;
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
                self.st.ui.tools.to_shelf = false;
                convert::choose(self.sink.clone());
            }
            ToolCmd::FromShelf => {
                let files = self.st.store.shelf.items.iter().filter(|i| i.kind == ItemKind::File);
                let files = files.map(|i| i.path.clone()).collect();
                self.convert_from_shelf(files);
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
            ToolCmd::Translate(text, to) => {
                let (url, whole) = notchneik_core::text_tools::translate_url(&text, to);
                self.st.ui.tools.paste_there = !whole;
                shell::open_url(&url);
            }
            ToolCmd::RecordVoice(computer) => self.start_voice(computer),
            ToolCmd::Show(tab) => {
                self.show_tools();
                self.st.ui.tools.tab = tab;
            }
            ToolCmd::ShowControls => {
                self.set_page(PageKind::Dashboard);
                self.st.ui.controls.open = true;
            }
            ToolCmd::ShowTimer => {
                self.set_page(PageKind::Dashboard);
                self.st.ui.dashboard.widgets = false;
                self.st.ui.dashboard.choosing_timer = true;
            }
            ToolCmd::OpenSort => {
                self.st.ui.tools.open = true;
                self.set_page(PageKind::Dashboard);
                self.st.ui.tools.sort.show();
                self.sort_cmd(ToolCmd::LookIn(Default::default()));
            }
            ToolCmd::LookIn(_) | ToolCmd::Sort | ToolCmd::UndoSort => self.sort_cmd(c),
            ToolCmd::OpenFocus => {
                self.st.ui.tools.open = true;
                self.set_page(PageKind::Dashboard);
                self.st.ui.tools.focus.running = shell::open_programs();
                self.st.ui.tools.focus.open = true;
            }
            ToolCmd::SetFocus(cfg) => self.set_focus(cfg),
            ToolCmd::Rename => self.start_rename(),
            ToolCmd::UndoRename => self.undo_rename(),
            ToolCmd::PasteQueue(on) => self.set_paste_queue(on),
            ToolCmd::SkipQueued => self.skip_queued(),
            ToolCmd::Snippets(on) => {
                self.st.store.snippets.on = on;
                self.store_changed();
                self.sync_typing();
            }
            ToolCmd::SnippetsChanged => {
                self.store_changed();
                self.sync_typing();
            }
            ToolCmd::PickColor => self.pick_color(),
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

    /// Kết quả của lượt đổi này cũng được đặt lên Kệ.
    pub(super) fn convert_from_shelf(&mut self, files: Vec<String>) {
        if self.st.ui.tools.job.is_none() {
            self.st.ui.tools.picking = true;
            self.st.ui.tools.to_shelf = true;
            convert::survey(files, self.sink.clone());
        }
        self.show_tools();
    }

    pub(super) fn zip_from_shelf(&mut self, files: Vec<String>) {
        if self.st.ui.tools.job.is_none() && !files.is_empty() {
            let tools = &mut self.st.ui.tools;
            let id = tools.begin_zip(files.clone());
            pinfo!("convert: {} item(s) to ZIP", files.len());
            tools.stop = Some(convert::start(id, files, Kind::Any, To::Zip, self.sink.clone()));
        }
        self.show_tools();
    }

    fn show_tools(&mut self) {
        self.st.ui.tools.open = true;
        self.st.ui.tools.tab = pages::tools::Tab::Convert;
        self.set_page(PageKind::Dashboard);
    }

    fn start_voice(&mut self, computer: bool) {
        if self.recorder.is_some() {
            return;
        }
        let path = services::recorder::voice_path_for(&self.st.settings.capture.record_save_dir);
        match services::recorder::RecorderHandle::start_voice(path, computer, self.sink.clone()) {
            Ok(h) => {
                pinfo!("voice: started (computer sound: {computer})");
                self.recorder = Some(h);
                self.st.recording = state::RecordingState {
                    active: true,
                    voice: true,
                    ..Default::default()
                };
                self.set_page(PageKind::Recorder);
            }
            Err(e) => {
                pwarn!("voice: failed to start ({e})");
                self.voice_saved(false);
            }
        }
    }

    /// Báo ghi âm đã lưu, hoặc vì sao không có gì được lưu.
    pub(super) fn voice_saved(&mut self, ok: bool) {
        let (title, detail) = if ok {
            (
                t!("Recording saved", "Đã lưu ghi âm"),
                t!("In your recordings folder", "Trong thư mục lưu video quay"),
            )
        } else {
            (
                t!("Couldn’t record", "Không ghi âm được"),
                t!("Check the microphone", "Kiểm tra lại micro"),
            )
        };
        let (title, detail) = (title.to_string(), detail.to_string());
        self.offer_system(PeekKind::ToolDone { title, detail, ok });
    }

    fn copy_from_tools(&mut self, text: &str) {
        let ok = services::clipboard::set_text(self.hwnd, text);
        self.st.ui.tools.copy_result(ok, clock::mono());
    }

    pub(super) fn put_on_shelf(&mut self, files: &[String]) -> bool {
        let added = self.st.store.shelf.add(files, clock::local_now()) > 0;
        if added {
            self.sync_landrop_files();
            self.refresh_shelf();
            self.store_changed();
            self.island.gulp();
        }
        added
    }

    pub(super) fn convert_news(&mut self, news: News) {
        // Hộp thoại chọn tệp lấy mất tiêu điểm nên thanh đã đóng: mở lại đúng chỗ.
        let chosen = matches!(news, News::Picked(Some(_)) | News::NoneFit);
        if let Some(outcome) = self.st.ui.tools.news(news) {
            pinfo!("convert: {} made, {} failed", outcome.made.len(), outcome.failed.len());
            if std::mem::take(&mut self.st.ui.tools.to_shelf) && self.st.settings.pages.shelf {
                self.put_on_shelf(&outcome.made);
            }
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
