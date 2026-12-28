use super::*;
use notchneik_core::finder::fold;

#[derive(Debug, Default)]
pub(super) enum Extra {
    #[default]
    Closed,
    Windows {
        rows: Vec<(isize, u32, String)>,
        filter: String,
        first: usize,
        selected: usize,
        failed: bool,
    },
    Dev {
        input: String,
        output: Option<String>,
        copied: bool,
    },
}

impl SearchUi {
    pub fn window_failed(&mut self) {
        if let Extra::Windows { failed, .. } = &mut self.extra {
            *failed = true;
        }
    }
    pub fn edit_text(&mut self, input: String) {
        self.extra = Extra::Dev {
            input,
            output: None,
            copied: false,
        };
        self.focus = true;
    }
}

fn window_rows() -> Vec<(isize, u32, String)> {
    if cfg!(test) {
        return vec![(1, 1, "NamiBar • README.md".into()), (2, 2, "Report.xlsx".into())];
    }
    crate::shell::switchable_windows()
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) -> bool {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(body.x + x, body.y + y, w, h);
    let su = &mut st.ui.search;
    let accent = legible(ui, ACCENT);
    if matches!(su.extra, Extra::Closed) {
        if ui
            .pill(
                wid("search.windows"),
                at(290., 40., 88., 34.),
                t!("Windows", "Cửa sổ"),
                None,
                PillStyle::Neutral,
            )
            .clicked
        {
            su.extra = Extra::Windows {
                rows: window_rows(),
                filter: String::new(),
                first: 0,
                selected: 0,
                failed: false,
            };
            su.focus = true;
            ui.blur();
            return true;
        }
        if ui
            .pill(wid("search.dev"), at(384., 40., 56., 34.), "Dev", None, PillStyle::Neutral)
            .clicked
        {
            su.edit_text(String::new());
            ui.blur();
            return true;
        }
        return false;
    }
    if ui
        .pill(
            wid("extra.back"),
            at(20., 40., 94., 34.),
            t!("Search", "Tìm kiếm"),
            Some(Icon::ChevronLeft),
            PillStyle::Neutral,
        )
        .clicked
    {
        su.extra = Extra::Closed;
        su.focus = true;
        ui.blur();
        return true;
    }
    let focus = std::mem::take(&mut su.focus);
    let small = TextStyle::new(12.).color(palette::TEXT_DIM);
    match &mut su.extra {
        Extra::Closed => {}
        Extra::Windows {
            rows,
            filter,
            first,
            selected,
            failed,
        } => {
            let id = wid("windows.input");
            if focus {
                ui.focus_field(id, filter, 120);
            }
            let field = ui.text_field(
                id,
                at(120., 40., 278., 34.),
                filter,
                t!("Filter windows…", "Tìm cửa sổ đang mở…"),
                120,
            );
            if ui
                .icon_button(wid("windows.refresh"), at(404., 40., 36., 34.), Icon::Reset, accent, 16.)
                .clicked
            {
                *rows = window_rows();
                *selected = 0;
                *first = 0;
                *failed = false;
            }
            if field.changed {
                *first = 0;
                *selected = 0;
                *failed = false;
            }
            let q = fold(filter);
            let matches: Vec<_> = rows.iter().filter(|r| q.is_empty() || fold(&r.2).contains(&q)).collect();
            let max = matches.len().saturating_sub(1);
            let wheel = ui.wheel_in(at(20., 82., 420., 228.));
            if wheel != 0. {
                *first = first
                    .saturating_add_signed(if wheel > 0. { -1 } else { 1 })
                    .min(matches.len().saturating_sub(6));
                *selected = (*selected).clamp(*first, (*first + 5).min(max));
            }
            if ui.input.focused == Some(id) {
                for key in &ui.input.keys {
                    match key {
                        KeyInput::Up => *selected = selected.saturating_sub(1),
                        KeyInput::Down => *selected = (*selected + 1).min(max),
                        _ => continue,
                    }
                    *first = (*first).clamp((*selected + 1).saturating_sub(6), *selected);
                }
            }
            for (i, (handle, pid, title)) in matches.iter().enumerate().skip(*first).take(6) {
                let r = at(20., 82. + (i - *first) as f32 * 38., 420., 36.);
                let hit = ui.button(wid_n("windows.item", *handle as u64), r);
                if i == *selected || hit.hovered {
                    ui.c.fill_rrect(r, 10., accent.with_alpha(0.15));
                }
                ui.c.icon(Icon::Monitor, Rect::new(r.x + 9., r.y + 10., 16., 16.), accent);
                ui.c.text(title, Rect::new(r.x + 34., r.y, 378., 36.), &TextStyle::new(13.));
                if hit.clicked || (field.submitted && i == *selected) {
                    st.cmds.push(Command::Search(SearchCmd::SwitchWindow(*handle, *pid)));
                }
            }
            let help = if *failed {
                t!("Cannot switch. Refresh the list.", "Không chuyển được. Hãy tải lại danh sách.")
            } else if matches.is_empty() {
                t!("No matching windows", "Không có cửa sổ phù hợp")
            } else {
                t!("↑ ↓ Select    Enter Switch", "↑ ↓ Chọn cửa sổ    Enter Chuyển tới")
            };
            ui.c.text(help, at(22., 311., 415., 22.), &small);
        }
        Extra::Dev { input, output, copied } => {
            let id = wid("dev.input");
            if focus {
                ui.focus_field(id, input, 16000);
            }
            // Single-line fields flatten line breaks. Preserve the source for line tools.
            if ui.input.focused == Some(id) {
                if let Some(KeyInput::Paste(text)) = ui
                    .input
                    .keys
                    .iter()
                    .find(|k| matches!(k,KeyInput::Paste(s) if s.contains(['\n','\r','\t'])))
                {
                    *input = text.chars().take(16000).collect();
                    *output = None;
                    *copied = false;
                    ui.input.keys.retain(|k| !matches!(k, KeyInput::Paste(_)));
                    ui.focus_field(id, input, 16000);
                    ui.request_repaint();
                }
            }
            if ui
                .text_field(
                    id,
                    at(120., 40., 320., 34.),
                    input,
                    t!("Paste text or JSON…", "Dán văn bản hoặc JSON…"),
                    16000,
                )
                .changed
            {
                *output = None;
                *copied = false;
            }
            let labels = [
                t!("Format JSON", "Dàn JSON"),
                t!("Minify JSON", "Gọn JSON"),
                "Base64 +",
                "Base64 −",
                "URL +",
                "URL −",
                t!("Trim", "Cắt khoảng"),
                t!("Sort lines", "Xếp dòng"),
                t!("Deduplicate", "Bỏ trùng"),
                t!("Uppercase", "CHỮ HOA"),
                t!("Lowercase", "chữ thường"),
                t!("One line", "Một dòng"),
            ];
            for (i, label) in labels.iter().enumerate() {
                if ui
                    .pill(
                        wid_n("dev.op", i as u64),
                        at(20. + (i % 4) as f32 * 106., 84. + (i / 4) as f32 * 34., 101., 29.),
                        label,
                        None,
                        PillStyle::Neutral,
                    )
                    .clicked
                {
                    *output = Some(notchneik_core::text_tools::transform(i, input).unwrap_or_default());
                    *copied = false;
                }
            }
            let area = at(20., 190., 420., 86.);
            ui.c.fill_rrect(area, 12., accent.with_alpha(0.08));
            let preview = match output.as_deref() {
                None => t!("Choose a tool. Input stays local.", "Chọn công cụ. Dữ liệu chỉ xử lý trên máy."),
                Some("") => t!("Invalid or empty result", "Dữ liệu không hợp lệ hoặc kết quả trống"),
                Some(v) => v,
            };
            ui.c.text(
                &preview.chars().take(400).collect::<String>(),
                area.inset(10., 7.),
                &TextStyle::new(12.5).wrap(),
            );
            if let Some(value) = output.as_ref().filter(|s| !s.is_empty()) {
                if ui
                    .pill(
                        wid("dev.copy"),
                        at(260., 286., 180., 34.),
                        if *copied {
                            t!("Copied", "Đã chép")
                        } else {
                            t!("Copy result", "Chép kết quả")
                        },
                        Some(Icon::Clipboard),
                        PillStyle::Primary(accent),
                    )
                    .clicked
                {
                    st.cmds.push(Command::CopyText(value.clone()));
                    *copied = true;
                }
            }
            if ui
                .pill(
                    wid("dev.clear"),
                    at(20., 286., 95., 34.),
                    t!("Clear", "Xóa"),
                    None,
                    PillStyle::Neutral,
                )
                .clicked
            {
                ui.blur();
                input.clear();
                *output = None;
                su.focus = true;
            }
        }
    }
    true
}
