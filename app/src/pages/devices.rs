//! Trang Thiết bị (spec thiết bị, 6.2): mỗi hàng một thiết bị gồm biểu
//! tượng, tên, pin và trạng thái đang sạc hoặc thời gian không phản hồi.
//! Sắp xếp từ pin thấp đến cao.

use crate::commands::Command;
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::state::{AppState, SonyState};
use crate::ui::{wid, CursorKind, PillStyle, Ui};
use notchneik_core::devices::sony::NoiseMode;
use notchneik_core::devices::Device;
use notchneik_core::geom::{palette, Color, Point, Rect};
use notchneik_core::i18n::Text;

const EMPTY: Text = Text::new("No devices with a battery connected", "Chưa có thiết bị dùng pin nào được kết nối");
const OFF: Text = Text::new(
    "Turn on battery reading in Settings > Devices",
    "Bật đọc pin trong Cài đặt > Thiết bị",
);
const CHARGING: Text = Text::new("charging", "đang sạc");
const UNREACHABLE: Text = Text::new(
    "Can't reach the controls. Is Sony's app open on your phone?",
    "Chưa nối được. App Sony trên điện thoại có đang mở không?",
);
const RESCAN: Text = Text::new("Rescan", "Quét lại");

/// Vùng nội dung cân đối trên notch 460×156 (tránh thanh đầu trang và mép dưới mở dock).
const LEFT: f32 = 24.0;
const RIGHT: f32 = 24.0;
const TOP: f32 = 42.0;
const BODY_H: f32 = 100.0;
const ROW_H: f32 = 30.0;
const ROW_GAP: f32 = 5.0;
const COL_GAP: f32 = 10.0;
const ROWS: usize = 3;
const EMPTY_ICON: f32 = 20.0;

/// "vừa mới thấy", "thấy 12 phút trước" hoặc "thấy 2 giờ trước"
/// ("seen just now", "seen 12 min ago", "seen 2 h ago").
pub fn ago_text(seen_s: f64, now_s: f64) -> String {
    let s = (now_s - seen_s).max(0.0);
    if s < 60.0 {
        notchneik_core::t!("seen just now", "vừa mới thấy").into()
    } else if s < 3600.0 {
        let m = (s / 60.0) as u64;
        notchneik_core::tf!("seen {m} min ago", "thấy {m} phút trước")
    } else {
        let h = (s / 3600.0) as u64;
        notchneik_core::tf!("seen {h} h ago", "thấy {h} giờ trước")
    }
}

pub fn draw(ui: &mut Ui, st: &mut AppState, area: Rect) {
    let s = &st.settings.devices;
    let note = |ui: &mut Ui, text: &str, dy: f32| {
        let cy = area.y + TOP + BODY_H / 2.0 + dy;
        let icon_r = Rect::from_center(Point::new(area.center().x, cy - 12.0), EMPTY_ICON, EMPTY_ICON);
        ui.c.icon(Icon::Battery, icon_r, palette::TEXT_FAINT);
        let r = Rect::new(area.x + LEFT, icon_r.bottom() + 4.0, area.w - LEFT - RIGHT, 18.0);
        ui.c.text(text, r, &TextStyle::new(12.0).color(palette::TEXT_DIM).center());
        r.bottom()
    };
    if !s.enabled {
        note(ui, &OFF, 0.0);
        return;
    }

    // Nút quét lại nhỏ ở góc trên bên phải (đồng bộ với vị trí nút trên trang Nhạc).
    let refresh_r = Rect::from_center(Point::new(area.right() - 25.0, area.y + 18.0), 22.0, 22.0);
    let rresp = ui.interact(wid("devices.rescan"), refresh_r, CursorKind::Hand);
    if rresp.hovered {
        ui.c.fill_circle(refresh_r.center(), 11.0, Color::white(0.12));
    }
    ui.c.icon(
        Icon::Reset,
        Rect::from_center(refresh_r.center(), 13.0, 13.0),
        if rresp.hovered { palette::TEXT } else { palette::TEXT_DIM },
    );
    if rresp.clicked {
        st.devices_round_s = Some(st.now);
        st.cmds.push(Command::RefreshDevices);
    }

    let mut list = st.devices.visible(&s.hidden);
    if list.is_empty() {
        let bottom = note(ui, &EMPTY, -14.0);
        let label = RESCAN.to_string();
        let pill_w = ui.pill_width(&label, true, true).max(86.0);
        let pill_r = Rect::new(area.center().x - pill_w / 2.0, bottom + 10.0, pill_w, 22.0);
        if ui
            .pill(wid("devices.rescan.empty"), pill_r, &label, Some(Icon::Reset), PillStyle::Utility)
            .clicked
        {
            st.devices_round_s = Some(st.now);
            st.cmds.push(Command::RefreshDevices);
        }
        return;
    }
    let threshold = s.low_threshold;
    // Tai nghe Sony đầu tiên có thẻ riêng cao hai hàng, kèm nút chống ồn.
    let sony = list.iter().position(|d| st.sony.contains_key(&d.id)).map(|i| list.remove(i));
    let used = if sony.is_some() { 2 } else { 0 };
    let rows = ROWS - used;
    let two_cols = list.len() > rows;
    let usable_w = area.w - LEFT - RIGHT;
    let col_w = if two_cols { (usable_w - COL_GAP) / 2.0 } else { usable_w };
    let visible_rows = used + list.len().min(rows);
    let total_h = visible_rows as f32 * ROW_H + visible_rows.saturating_sub(1) as f32 * ROW_GAP;
    let start_y = area.y + TOP + ((BODY_H - total_h) / 2.0).max(0.0);
    if let Some(d) = &sony {
        let r = Rect::new(area.x + LEFT, start_y, usable_w, 2.0 * ROW_H + ROW_GAP);
        draw_sony(ui, st, d, r, threshold);
    }
    for (i, d) in list.iter().take(rows * 2).enumerate() {
        let (col, row) = (i / rows, used + i % rows);
        let x = area.x + LEFT + col as f32 * (col_w + COL_GAP);
        let y = start_y + row as f32 * (ROW_H + ROW_GAP);
        draw_row(ui, d, Rect::new(x, y, col_w, ROW_H), threshold, st.now, !two_cols);
    }
}

/// Thẻ tai nghe Sony: tên và pin ở trên, pin từng bên và chế độ chống ồn ở dưới.
fn draw_sony(ui: &mut Ui, st: &mut AppState, d: &Device, r: Rect, threshold: u8) {
    let Some(sony) = st.sony.get_mut(&d.id) else { return };
    ui.c.fill_rrect(r, 9.0, Color::white(0.05));
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 8.5, Color::white(0.08), 1.0);
    let top = Rect::new(r.x, r.y + 1.0, r.w, ROW_H);
    // Không nối được thì mức pin từng bên đã cũ, không hiện.
    let levels = if sony.unreachable { String::new() } else { sony.status.summary() };
    draw_content(ui, d, top, threshold, st.now, levels.is_empty());
    // Mức pin từng bên nằm giữa tên và vòng pin.
    let name = TextStyle::new(13.5).weight(Weight::Semibold);
    let from = r.x + 46.0 + ui.c.measure(&d.name, &name, 400.0).0;
    let levels_r = Rect::new(from, top.y + 7.0, (r.right() - 76.0 - from).max(0.0), 16.0);
    ui.c.text(&levels, levels_r, &TextStyle::new(11.5).color(palette::TEXT_DIM).right());
    let line = Rect::new(r.x + 34.0, r.bottom() - 32.0, r.w - 44.0, 26.0);
    if sony.unreachable {
        let small = TextStyle::new(11.5).color(palette::TEXT_DIM);
        ui.c.text(&UNREACHABLE, Rect::new(line.x, line.y + 5.0, line.w, 16.0), &small);
        return;
    }
    if let Some(mode) = noise_buttons(ui, sony, line) {
        sony.wanted = Some(mode);
        st.cmds.push(Command::SonyNoise(d.id.clone(), mode));
    }
}

/// Ba nút chế độ, xếp từ trái sang, thẳng hàng với tên tai nghe.
fn noise_buttons(ui: &mut Ui, sony: &SonyState, line: Rect) -> Option<NoiseMode> {
    let noise = sony.status.noise.as_ref()?;
    let now = sony.wanted.unwrap_or(noise.mode());
    let modes = [
        (
            NoiseMode::Cancelling,
            "devices.nc.on",
            notchneik_core::t!("Noise cancelling", "Chống ồn"),
        ),
        (NoiseMode::Ambient, "devices.nc.ambient", notchneik_core::t!("Ambient", "Xuyên âm")),
        (NoiseMode::Off, "devices.nc.off", notchneik_core::t!("Off", "Tắt")),
    ];
    let mut x = line.x;
    let mut picked = None;
    for (mode, id, label) in modes {
        if !noise.can(mode) {
            continue;
        }
        let on = now == mode;
        let style = TextStyle::new(11.5).weight(Weight::Semibold).center();
        let w = ui.c.measure(label, &style, 200.0).0.ceil() + 18.0;
        let b = Rect::new(x, line.y + 1.0, w, 24.0);
        x = b.right() + 4.0;
        let resp = ui.interact(wid(id), b, CursorKind::Hand);
        let fill = match (on, resp.hovered) {
            (true, _) => palette::AURORA_SKY.with_alpha(0.24),
            (false, true) => Color::white(0.14),
            (false, false) => Color::white(0.06),
        };
        ui.c.fill_rrect(b, 12.0, fill);
        let color = if on || resp.hovered { palette::TEXT } else { palette::TEXT_DIM };
        ui.c.text(label, Rect::new(b.x, b.y + 4.0, b.w, 16.0), &style.color(color));
        if resp.clicked && !on {
            picked = Some(mode);
        }
    }
    picked
}

fn draw_row(ui: &mut Ui, d: &Device, r: Rect, threshold: u8, now: f64, wide: bool) {
    ui.c.fill_rrect(r, 9.0, Color::white(0.05));
    ui.c.stroke_rrect(r.inset(0.5, 0.5), 8.5, Color::white(0.08), 1.0);
    draw_content(ui, d, r, threshold, now, wide);
}

/// Biểu tượng, tên, trạng thái và vòng pin của một hàng, không có nền.
fn draw_content(ui: &mut Ui, d: &Device, r: Rect, threshold: u8, now: f64, wide: bool) {
    let dim = if d.asleep { 0.45 } else { 1.0 };
    let cy = r.y + r.h / 2.0;
    let icon = crate::activities::device_icon(d.kind);
    ui.c.icon(
        icon,
        Rect::from_center(Point::new(r.x + 18.0, cy), 16.0, 16.0),
        Color::white(0.9 * dim),
    );
    let pct_w = 38.0;
    let pct_right = r.right() - 10.0;
    let ring_c = Point::new(pct_right - pct_w - 10.0, cy);
    let status_w = if wide { 116.0 } else { 0.0 };
    let name_x = r.x + 34.0;
    let name_w = (ring_c.x - 14.0 - status_w - name_x).max(20.0);
    let name_st = TextStyle::new(13.0).weight(Weight::Semibold).color(Color::white(0.96 * dim));
    ui.c.text(&d.name, Rect::new(name_x, cy - 9.0, name_w, 18.0), &name_st);
    let charging = d.battery.and_then(|b| b.charging) == Some(true);
    if wide {
        let sr = Rect::new(ring_c.x - 14.0 - status_w, cy - 8.0, status_w, 16.0);
        let st = TextStyle::new(11.5).color(palette::TEXT_DIM).right();
        if charging {
            ui.c.text(&CHARGING, sr, &st);
        } else if d.asleep {
            ui.c.text(&ago_text(d.seen_s, now), sr, &st);
        }
    }
    let (pct, fill) = match d.battery {
        Some(b) if b.percent <= threshold && !charging => (Some(b.percent), palette::RED),
        Some(b) => (Some(b.percent), palette::GREEN),
        None => (None, Color::white(0.6)),
    };
    let fill = fill.with_alpha(dim);
    let p = pct.unwrap_or(0) as f32 / 100.0;
    ui.c.ring(ring_c, 8.5, 2.5, p, fill.with_alpha(0.28 * dim), fill);
    if charging {
        ui.c.icon(Icon::Bolt, Rect::from_center(ring_c, 9.0, 9.0), Color::white(0.95));
    }
    let text = pct.map(notchneik_core::i18n::percent).unwrap_or_else(|| "—".into());
    let st = TextStyle::new(13.0)
        .weight(Weight::Semibold)
        .right()
        .tabular()
        .color(Color::white(0.96 * dim));
    ui.c.text(&text, Rect::new(pct_right - pct_w, cy - 9.0, pct_w, 18.0), &st);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ago_text_buckets() {
        assert_eq!(ago_text(100.0, 130.0), "seen just now");
        assert_eq!(ago_text(0.0, 720.0), "seen 12 min ago");
        assert_eq!(ago_text(0.0, 7200.0), "seen 2 h ago");
    }
}
