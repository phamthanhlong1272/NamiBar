use super::*;
use crate::services::screenshot::Shot;

#[derive(Debug, Default)]
pub struct Gallery {
    pub open: bool,
    pub items: Vec<Shot>,
    pub saved: Option<bool>,
    selected: usize,
    size: usize,
    clear_until: f64,
    cleared: u64,
}

impl Gallery {
    pub fn close(&mut self) {
        self.open = false;
        self.clear_until = 0.;
        self.saved = None;
    }
    pub fn add(&mut self, shot: Shot) {
        if shot.id <= self.cleared {
            return;
        }
        self.clear_until = 0.;
        self.items.push(shot);
        self.items.sort_by_key(|s| std::cmp::Reverse(s.id));
        self.items.truncate(20);
        let mut bytes = 0;
        self.items.retain(|s| {
            bytes += s.png.len();
            bytes <= 48 * 1024 * 1024
        });
        self.selected = 0;
        self.saved = None;
    }
}

pub(super) fn draw(ui: &mut Ui, st: &mut AppState, body: Rect) {
    let g = &mut st.ui.controls.gallery;
    let Some(shot) = g.items.get(g.selected) else {
        g.open = false;
        ui.request_repaint();
        return;
    };
    let id = shot.id;
    let title = format!("{} / {}    {} × {}", g.selected + 1, g.items.len(), shot.width, shot.height);
    ui.c.text(
        &title,
        Rect::new(body.x + 134., body.y + 10., body.w - 250., 32.),
        &font(13.).center(),
    );
    if ui
        .icon_button(
            wid("gallery.back"),
            Rect::new(body.right() - 50., body.y + 10., 32., 32.),
            Icon::Close,
            palette::TEXT,
            14.,
        )
        .clicked
    {
        g.close();
        return;
    }
    let view = Rect::new(body.x + 50., body.y + 54., body.w - 100., body.h - 126.);
    draw_fit(ui, &shot.preview, view);
    let wheel = ui.wheel_in(view);
    let prev = ui
        .icon_button(
            wid("gallery.prev"),
            Rect::new(body.x + 9., view.center().y - 18., 36., 36.),
            Icon::ChevronLeft,
            palette::TEXT,
            18.,
        )
        .clicked;
    let next = ui
        .icon_button(
            wid("gallery.next"),
            Rect::new(body.right() - 45., view.center().y - 18., 36., 36.),
            Icon::ChevronRight,
            palette::TEXT,
            18.,
        )
        .clicked;
    if prev || next || wheel != 0. {
        g.selected = if prev || wheel > 0. {
            g.selected.saturating_sub(1)
        } else {
            (g.selected + 1).min(g.items.len() - 1)
        };
        g.saved = None;
        g.clear_until = 0.;
        ui.request_repaint();
    }
    let w = (body.w - 56.) / 4.;
    let button = |ui: &mut Ui, i: u64, label: &str| {
        ui.pill_button(
            wid_n("gallery.action", i),
            Rect::new(body.x + 16. + i as f32 * (w + 8.), body.bottom() - 48., w, 32.),
            label,
            None,
            Color::white(0.1),
            palette::TEXT,
        )
        .clicked
    };
    let sizes = [100, 75, 50, 25];
    if button(ui, 0, &format!("{}%", sizes[g.size])) {
        g.size = (g.size + 1) % sizes.len();
        g.saved = None;
    }
    for (i, label) in [(1, "PNG"), (2, "JPEG")] {
        if button(ui, i, label) {
            st.cmds.push(Command::ExportShot(id, i == 2, sizes[g.size]));
        }
    }
    let armed = ui.now < g.clear_until;
    if button(
        ui,
        3,
        if armed {
            t!("Confirm", "Xác nhận")
        } else {
            t!("Clear list", "Xóa danh sách")
        },
    ) {
        if armed {
            g.cleared = crate::services::screenshot::last_id();
            g.items.clear();
            g.open = false;
            g.clear_until = 0.;
        } else {
            g.clear_until = ui.now + 3.;
        }
    }
    if armed {
        ui.request_live_fps(2.);
    }
    let hint = match g.saved {
        Some(true) => t!("Saved", "Đã lưu"),
        Some(false) => t!("Save failed", "Lưu thất bại"),
        None => t!(
            "Select size and export · in memory only",
            "Chọn cỡ rồi xuất ảnh · chỉ giữ trong RAM"
        ),
    };
    ui.c.text(
        hint,
        Rect::new(body.x + 12., body.bottom() - 70., body.w - 24., 20.),
        &dim().center(),
    );
}
