//! Session picker and explicit delivery review. Typing, pasting and pressing Enter never send.
use super::clipboard::ClipTab;
use crate::commands::{Command, NoteCmd};
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::services::sessions::{Failure, Provider, Reply, Session};
use crate::state::AppState;
use crate::ui::{wid, wid_n, Ui};
use notchneik_core::geom::{palette, Color, Rect};
use notchneik_core::notes::MAX_NOTE_CHARS;
use notchneik_core::{t, tf};

#[derive(Default, Debug, PartialEq)]
enum Phase {
    #[default]
    New,
    Loading,
    Browse,
    Review,
    Sending,
    Delivered,
    Error(Failure),
}
#[derive(Debug, Default)]
pub struct SessionUi {
    provider: Provider,
    rows: Vec<Session>,
    phase: Phase,
    selected: Option<usize>,
    filter: String,
    scroll: usize,
    pending: String,
    preview_offset: f32,
}

impl SessionUi {
    pub fn receive(&mut self, reply: Reply, draft: &mut String) {
        match reply {
            Reply::List(provider, result) if provider == self.provider && self.phase == Phase::Loading => {
                self.phase = match result {
                    Ok(rows) => {
                        self.rows = rows;
                        Phase::Browse
                    }
                    Err(e) => Phase::Error(e),
                };
            }
            Reply::Sent(result) if self.phase == Phase::Sending => {
                self.phase = match result {
                    Ok(()) => {
                        if *draft == self.pending {
                            draft.clear();
                        }
                        Phase::Delivered
                    }
                    Err(e) => Phase::Error(e),
                };
                self.pending.clear();
                self.selected = None;
            }
            _ => {}
        }
    }

    pub fn leave(&mut self) {
        if self.phase != Phase::Sending {
            self.selected = None;
            self.filter.clear();
            self.scroll = 0;
            if !matches!(self.phase, Phase::Loading | Phase::New) {
                self.phase = Phase::Browse;
            }
        }
    }

    pub fn sending(&self) -> bool {
        self.phase == Phase::Sending
    }

    fn load(&mut self, p: Provider) -> Command {
        self.rows.clear();
        self.selected = None;
        self.filter.clear();
        self.scroll = 0;
        self.provider = p;
        self.phase = Phase::Loading;
        Command::LoadSessions(p)
    }

    fn submit(&mut self, draft: &str) -> Option<Command> {
        if self.phase != Phase::Review || draft.trim().is_empty() {
            return None;
        }
        let dest = self.rows.get(self.selected?)?;
        if dest.busy || dest.provider != self.provider {
            return None;
        }
        self.phase = Phase::Sending;
        self.pending = draft.to_owned();
        Some(Command::SendNote(dest.clone(), self.pending.clone()))
    }
}

fn text(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold)
}
fn message(state: &SessionUi) -> &'static str {
    match state.phase {
        Phase::Loading | Phase::New => t!("Loading recent sessions…", "Đang tải danh sách phiên…"),
        Phase::Sending => t!("Sending…", "Đang gửi…"),
        Phase::Error(Failure::SignedOut) => t!(
            "Signed out. Sign in from the AI panel.",
            "Chưa đăng nhập. Mở Phiên AI để đăng nhập."
        ),
        Phase::Error(Failure::Missing | Failure::AppOnly) => {
            t!("CLI not found. Check the installation.", "Không tìm thấy công cụ dòng lệnh.")
        }
        Phase::Error(Failure::Busy) => t!("Session in use. Refresh the list.", "Phiên đang mở. Hãy tải lại danh sách."),
        Phase::Error(Failure::Timeout) => t!("Session list timed out.", "Quá thời gian tải danh sách."),
        Phase::Error(Failure::UnknownDelivery) => t!(
            "Unconfirmed. Check the session before retrying.",
            "Chưa xác nhận. Kiểm tra phiên trước khi gửi lại."
        ),
        Phase::Error(Failure::Unavailable | Failure::OwnService) => {
            t!("Session unavailable. Refresh the list.", "Phiên không khả dụng. Hãy tải lại.")
        }
        Phase::Delivered if state.provider == Provider::Codex => {
            t!("Added to the next turn’s context.", "Đã ghi vào ngữ cảnh Codex cho lượt sau.")
        }
        Phase::Delivered => t!("Claude Code confirmed this session.", "Claude Code đã xác nhận đúng phiên."),
        _ if state.rows.is_empty() => t!("No local sessions found.", "Chưa có phiên cục bộ."),
        _ => t!("Select a session below.", "Chọn phiên muốn nhận ghi chú."),
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(body.x + x, body.y + y, w, h);
    let s = &mut st.ui.sessions;
    let clip = &mut st.ui.clipboard;
    let draft = &mut clip.note_draft;
    let accent = if ui.c.look().light {
        Color::hex(0x006658)
    } else {
        Color::hex(0x74E6C7)
    };
    let dim = TextStyle::new(12.0).color(palette::TEXT_DIM);
    if s.phase == Phase::New && st.page == super::PageKind::Clipboard {
        st.cmds.push(s.load(s.provider));
    }
    if matches!(s.phase, Phase::Review | Phase::Sending) {
        let Some(target) = s.selected.and_then(|idx| s.rows.get(idx)) else {
            s.phase = Phase::Browse;
            return;
        };
        let codex = s.provider == Provider::Codex;
        let name = if codex { "Codex" } else { "Claude Code" };
        let line = format!("{}    /    {}    ·    #{}", name, target.project, target.short_id());
        ui.c.text(&line, at(22.0, 39.0, 416.0, 20.0), &text(12.5).color(accent));
        ui.c.text(&target.title, at(22.0, 60.0, 416.0, 24.0), &text(15.0));
        let card = at(20.0, 89.0, 420.0, 135.0);
        ui.c.fill_rrect(card, 13.0, Color::white(0.065));
        let note = if s.phase == Phase::Sending { &s.pending } else { draft };
        let inner = card.inset(12.0, 9.0);
        let style = TextStyle::new(13.0).top().wrap();
        let height = ui.c.measure(note, &style, inner.w).1.ceil().max(inner.h);
        let max = height - inner.h;
        s.preview_offset = (s.preview_offset - ui.wheel_in(card) * 42.0).clamp(0.0, max);
        ui.c.clip(inner);
        ui.c.text(note, Rect::new(inner.x, inner.y - s.preview_offset, inner.w, height), &style);
        ui.c.unclip();
        if max > 0.0 {
            let thumb = inner.h * inner.h / height;
            ui.c.fill_rrect(
                Rect::new(card.right() - 6.0, inner.y + s.preview_offset / max * (inner.h - thumb), 3.0, thumb),
                1.5,
                accent,
            );
        }
        let warning = if codex {
            t!(
                "Context only. No chat bubble or new turn.",
                "Lưu vào ngữ cảnh. Không hiện tin nhắn hay gọi AI."
            )
        } else {
            t!(
                "Claude reads the note and replies. Uses quota.",
                "Claude sẽ đọc và trả lời. Tốn một lượt sử dụng."
            )
        };
        ui.c.text(warning, at(21.0, 228.0, 420.0, 35.0), &text(12.5).color(palette::TEXT_DIM).wrap());
        if s.phase == Phase::Sending {
            ui.c.text(message(s), at(20.0, 270.0, 420.0, 36.0), &text(14.0).center());
        } else if ui
            .pill_button(
                wid("ai.back"),
                at(20.0, 270.0, 122.0, 36.0),
                t!("Back", "Quay lại"),
                Some(Icon::ChevronLeft),
                Color::white(0.09),
                palette::TEXT,
            )
            .clicked
        {
            s.phase = Phase::Browse;
        } else {
            let send = if codex {
                t!("Save to Codex", "Ghi vào Codex")
            } else {
                t!("Send to Claude · 1 turn", "Gửi Claude · 1 lượt")
            };
            if ui
                .pill_button(
                    wid("ai.send"),
                    at(200.0, 270.0, 240.0, 36.0),
                    send,
                    Some(Icon::ArrowUpRight),
                    accent,
                    if ui.c.look().light {
                        Color::black(1.0)
                    } else {
                        Color::hex(0x092B25)
                    },
                )
                .clicked
            {
                if let Some(cmd) = s.submit(&clip.note_draft) {
                    st.cmds.push(cmd);
                }
            }
        }
        return;
    }
    if ui
        .pill_button(
            wid("ai.local"),
            at(20.0, 38.0, 103.0, 31.0),
            t!("My notes", "Đã lưu"),
            Some(Icon::ChevronLeft),
            Color::white(0.08),
            palette::TEXT,
        )
        .clicked
    {
        ui.blur();
        s.leave();
        clip.tab = ClipTab::Notes;
        return;
    }
    for (id, p, label, r) in [
        ("ai.codex", Provider::Codex, "Codex", at(133.0, 38.0, 109.0, 31.0)),
        ("ai.claude", Provider::Claude, "Claude Code", at(248.0, 38.0, 145.0, 31.0)),
    ] {
        let on = p == s.provider;
        let fill = if on { accent.with_alpha(0.16) } else { Color::white(0.055) };
        if ui
            .pill_button(wid(id), r, label, None, fill, if on { accent } else { palette::TEXT })
            .clicked
            && !on
        {
            st.cmds.push(s.load(p));
            ui.blur();
        }
        if on {
            ui.c.stroke_rrect(r.inset(0.5, 0.5), 15.0, accent.with_alpha(0.55), 1.0);
        }
    }
    if ui
        .icon_button(wid("ai.reload"), at(403.0, 37.0, 36.0, 33.0), Icon::Reset, palette::TEXT, 16.0)
        .clicked
        && s.phase != Phase::Loading
    {
        st.cmds.push(s.load(s.provider));
    }
    let edit = ui.text_field(
        wid("ai.draft"),
        at(20.0, 78.0, 420.0, 35.0),
        draft,
        t!("Write a note…", "Nhập hoặc dán ghi chú…"),
        MAX_NOTE_CHARS,
    );
    if edit.changed && s.phase == Phase::Delivered {
        s.phase = Phase::Browse;
    }
    let query = ui.text_field(
        wid("ai.search"),
        at(20.0, 121.0, 267.0, 30.0),
        &mut s.filter,
        t!("Find title, project or ID", "Tìm tên phiên, dự án hoặc ID"),
        80,
    );
    if query.cancelled {
        s.filter.clear();
    }
    if query.changed || query.cancelled {
        s.selected = None;
        s.scroll = 0;
    }
    let needle = s.filter.trim().to_lowercase();
    let rows: Vec<_> = s
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            needle.is_empty()
                || row.title.to_lowercase().contains(&needle)
                || row.project.to_lowercase().contains(&needle)
                || row.id.contains(&needle)
        })
        .collect();
    let n = rows.len();
    let list = at(20.0, 157.0, 420.0, 105.0);
    let wheel = ui.wheel_in(list);
    let up = ui.icon_button(wid("ai.up"), at(366.0, 120.0, 34.0, 32.0), Icon::ChevronUp, palette::TEXT, 16.0);
    let down = ui.icon_button(wid("ai.down"), at(405.0, 120.0, 34.0, 32.0), Icon::ChevronDown, palette::TEXT, 16.0);
    if up.clicked || wheel > 0.0 {
        s.scroll = s.scroll.saturating_sub(1);
    }
    if down.clicked || wheel < 0.0 {
        s.scroll += 1;
    }
    s.scroll = s.scroll.min(n.saturating_sub(3));
    let start = if n == 0 { 0 } else { s.scroll + 1 };
    ui.c.text(&format!("{start} / {n}"), at(291.0, 121.0, 71.0, 30.0), &dim.center().tabular());
    if n == 0 {
        let msg = if s.rows.is_empty() {
            message(s)
        } else {
            t!("No matching sessions", "Không tìm thấy phiên phù hợp")
        };
        ui.c.text(msg, list, &text(13.0).center().color(palette::TEXT_DIM));
    }
    for (pos, (idx, dest)) in rows.iter().skip(s.scroll).take(3).enumerate() {
        let row = at(20.0, 157.0 + pos as f32 * 35.0, 420.0, 33.0);
        let on = s.selected == Some(*idx);
        let hit = ui.button(wid_n("ai.row", *idx as u64), row);
        if on || hit.hovered {
            ui.c.fill_rrect(row, 9.0, if on { accent.with_alpha(0.15) } else { Color::white(0.075) });
        }
        let icon = if on { Icon::CheckCircle } else { Icon::Circle };
        ui.c.icon(
            icon,
            Rect::new(row.x + 6.0, row.y + 9.0, 15.0, 15.0),
            if on { accent } else { palette::TEXT_DIM },
        );
        ui.c.text(
            &dest.title,
            Rect::new(row.x + 28.0, row.y, 237.0, row.h),
            &text(12.7).color(if dest.busy { palette::TEXT_DIM } else { palette::TEXT }),
        );
        let right = if dest.busy {
            t!("Open", "Đang mở").to_owned()
        } else {
            format!("{} · {}", dest.project.chars().take(12).collect::<String>(), dest.short_id())
        };
        ui.c.text(
            &right,
            Rect::new(row.x + 267.0, row.y, 146.0, row.h),
            &TextStyle::new(11.5).right().color(palette::TEXT_DIM),
        );
        if hit.clicked {
            ui.blur();
            if dest.busy {
                s.selected = None;
                s.phase = Phase::Error(Failure::Busy);
            } else {
                s.selected = Some(*idx);
                s.phase = Phase::Browse;
            }
        }
    }
    let can_save = !draft.trim().is_empty();
    let can_review = can_save && s.selected.is_some() && s.phase == Phase::Browse;
    if let Phase::Error(_) | Phase::Delivered = s.phase {
        ui.c.text(message(s), at(20.0, 268.0, 324.0, 40.0), &text(12.0).color(accent).wrap());
        if ui
            .pill_button(
                wid("ai.ok"),
                at(350.0, 271.0, 89.0, 34.0),
                t!("OK", "Đóng"),
                None,
                Color::white(0.09),
                palette::TEXT,
            )
            .clicked
        {
            s.phase = Phase::Browse;
        }
    } else {
        let save = ui.pill_button(
            wid("ai.save"),
            at(20.0, 271.0, 114.0, 35.0),
            t!("Save locally", "Lưu máy"),
            Some(Icon::Save),
            Color::white(0.08),
            if can_save { palette::TEXT } else { palette::TEXT_DIM },
        );
        if save.clicked && can_save {
            st.cmds.push(Command::Note(NoteCmd::Add(std::mem::take(draft))));
            clip.tab = ClipTab::Notes;
            clip.note_scroll = 0;
            ui.blur();
            s.leave();
            return;
        }
        let hint = if let Some(dest) = s.selected.and_then(|k| s.rows.get(k)) {
            format!("#{} · {}/{}", dest.short_id(), draft.chars().count(), MAX_NOTE_CHARS)
        } else {
            tf!("Select · {}/300", "Chọn phiên · {}/300", draft.chars().count())
        };
        ui.c.text(&hint, at(139.0, 271.0, 150.0, 35.0), &dim.center());
        let view = ui.pill_button(
            wid("ai.review"),
            at(296.0, 271.0, 144.0, 35.0),
            t!("Review", "Xem trước"),
            Some(Icon::ChevronRight),
            if can_review { accent.with_alpha(0.20) } else { Color::white(0.05) },
            if can_review { accent } else { palette::TEXT_DIM },
        );
        if view.clicked && can_review {
            ui.blur();
            s.preview_offset = 0.0;
            s.phase = Phase::Review;
        }
    }
}
