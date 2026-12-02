//! Art for the fixed-frame interface: carved walnut frame, brass trim, slate panels,
//! and hand-drawn tab icons. Pure drawing helpers; layout lives in ui.rs.

use macroquad::prelude::*;

/// Fixed logical size of the whole interface.
pub const FRAME_W: f32 = 1024.0;
pub const FRAME_H: f32 = 700.0;
/// The 3D game view inside the frame.
pub const VIEW_X: f32 = 8.0;
pub const VIEW_Y: f32 = 8.0;
pub const VIEW_W: f32 = 740.0;
pub const VIEW_H: f32 = 500.0;
/// Chat box under the game view.
pub const CHAT_X: f32 = 8.0;
pub const CHAT_Y: f32 = 516.0;
pub const CHAT_W: f32 = 740.0;
pub const CHAT_H: f32 = 176.0;
/// Right-hand column: minimap on top, then the tabbed side panel.
pub const SIDE_X: f32 = 756.0;
pub const SIDE_W: f32 = 260.0;
pub const MAP_CY: f32 = 92.0;
pub const TAB_H: f32 = 34.0;
pub const TOP_TABS_Y: f32 = 182.0;
pub const PANEL_Y: f32 = TOP_TABS_Y + TAB_H;
pub const PANEL_H: f32 = 434.0;
pub const BOTTOM_TABS_Y: f32 = PANEL_Y + PANEL_H;

pub const WALNUT: Color = Color::new(0.33, 0.21, 0.12, 1.0);
pub const WALNUT_DARK: Color = Color::new(0.2, 0.12, 0.07, 1.0);
pub const WALNUT_LIGHT: Color = Color::new(0.47, 0.31, 0.18, 1.0);
pub const BRASS: Color = Color::new(0.79, 0.64, 0.29, 1.0);
pub const BRASS_DARK: Color = Color::new(0.52, 0.4, 0.16, 1.0);
pub const SLATE: Color = Color::new(0.2, 0.25, 0.24, 1.0);
pub const SLATE_DARK: Color = Color::new(0.13, 0.16, 0.16, 1.0);
pub const SLATE_LIGHT: Color = Color::new(0.3, 0.36, 0.34, 1.0);
pub const INK: Color = Color::new(0.93, 0.9, 0.8, 1.0);
pub const HIGHLIGHT: Color = Color::new(0.98, 0.84, 0.42, 1.0);

/// Deterministic wood grain so the frame doesn't shimmer frame to frame.
fn grain(i: u32) -> f32 {
    let mut h = i.wrapping_mul(2654435761);
    h ^= h >> 15;
    (h % 1000) as f32 / 1000.0
}

/// A walnut slab with horizontal grain lines.
pub fn wood(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, WALNUT);
    let mut yy = y + 3.0;
    let mut i = (x as u32) ^ ((y as u32) << 8);
    while yy < y + h - 2.0 {
        let g = grain(i);
        let c = if g > 0.5 { WALNUT_LIGHT } else { WALNUT_DARK };
        draw_line(x + 2.0, yy, x + w - 2.0, yy + (g - 0.5) * 2.0, 1.0, Color::new(c.r, c.g, c.b, 0.35));
        yy += 4.0 + g * 5.0;
        i = i.wrapping_add(7);
    }
}

/// Brass trim with rivets at the corners.
pub fn brass_border(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle_lines(x, y, w, h, 3.0, BRASS_DARK);
    draw_rectangle_lines(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 1.0, BRASS);
    for (cx, cy) in [(x + 5.0, y + 5.0), (x + w - 5.0, y + 5.0), (x + 5.0, y + h - 5.0), (x + w - 5.0, y + h - 5.0)] {
        draw_circle(cx, cy, 3.0, BRASS_DARK);
        draw_circle(cx - 0.6, cy - 0.6, 1.8, BRASS);
    }
}

/// A recessed slate panel.
pub fn slate(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, SLATE);
    draw_line(x, y, x + w, y, 2.0, SLATE_DARK);
    draw_line(x, y, x, y + h, 2.0, SLATE_DARK);
    draw_line(x, y + h, x + w, y + h, 1.0, SLATE_LIGHT);
    draw_line(x + w, y, x + w, y + h, 1.0, SLATE_LIGHT);
}

/// A raised button; returns the rect for hit testing.
pub fn button(x: f32, y: f32, w: f32, h: f32, active: bool, hover: bool) -> Rect {
    let base = if active { Color::new(0.45, 0.24, 0.14, 1.0) } else if hover { WALNUT_LIGHT } else { WALNUT };
    draw_rectangle(x, y, w, h, base);
    draw_line(x, y, x + w, y, 1.0, if active { BRASS } else { WALNUT_LIGHT });
    draw_line(x, y + h, x + w, y + h, 1.0, WALNUT_DARK);
    if active {
        draw_rectangle_lines(x, y, w, h, 2.0, BRASS);
    }
    Rect::new(x, y, w, h)
}

/// Hand-drawn tab icons, centred at (cx, cy).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabIcon {
    Combat,
    Skills,
    Quests,
    Inventory,
    Equipment,
    Prayer,
    Magic,
    Leaderboard,
    Music,
    Settings,
}

pub fn draw_tab_icon(icon: TabIcon, cx: f32, cy: f32) {
    let steel = Color::new(0.8, 0.82, 0.86, 1.0);
    match icon {
        TabIcon::Combat => {
            for s in [-1.0f32, 1.0] {
                draw_line(cx - 9.0 * s, cy + 9.0, cx + 8.0 * s, cy - 9.0, 3.0, steel);
                draw_line(cx - 7.0 * s - 3.0, cy + 4.0, cx - 7.0 * s + 3.0, cy + 9.0, 2.0, BRASS);
            }
        }
        TabIcon::Skills => {
            for (i, h) in [6.0, 11.0, 8.0, 15.0].iter().enumerate() {
                draw_rectangle(cx - 10.0 + i as f32 * 5.5, cy + 9.0 - h, 4.0, *h, [BRASS, steel, HIGHLIGHT, Color::new(0.4, 0.75, 0.45, 1.0)][i]);
            }
        }
        TabIcon::Quests => {
            draw_rectangle(cx - 8.0, cy - 9.0, 16.0, 18.0, Color::new(0.92, 0.86, 0.68, 1.0));
            draw_circle(cx - 8.0, cy - 9.0, 3.0, Color::new(0.82, 0.74, 0.55, 1.0));
            draw_circle(cx + 8.0, cy + 9.0, 3.0, Color::new(0.82, 0.74, 0.55, 1.0));
            for k in 0..3 {
                draw_line(cx - 5.0, cy - 4.0 + k as f32 * 4.0, cx + 5.0, cy - 4.0 + k as f32 * 4.0, 1.0, WALNUT_DARK);
            }
        }
        TabIcon::Inventory => {
            draw_rectangle(cx - 9.0, cy - 5.0, 18.0, 14.0, Color::new(0.55, 0.36, 0.2, 1.0));
            draw_rectangle(cx - 9.0, cy - 5.0, 18.0, 5.0, Color::new(0.45, 0.28, 0.15, 1.0));
            draw_circle_lines(cx, cy - 6.0, 4.0, 2.0, Color::new(0.45, 0.28, 0.15, 1.0));
            draw_rectangle(cx - 2.0, cy - 1.0, 4.0, 3.0, BRASS);
        }
        TabIcon::Equipment => {
            draw_rectangle(cx - 7.0, cy - 8.0, 14.0, 15.0, steel);
            draw_triangle(vec2(cx - 7.0, cy + 7.0), vec2(cx + 7.0, cy + 7.0), vec2(cx, cy + 11.0), steel);
            draw_rectangle(cx - 5.0, cy - 3.0, 10.0, 2.0, SLATE_DARK);
            draw_line(cx, cy - 1.0, cx, cy + 6.0, 1.5, SLATE_DARK);
        }
        TabIcon::Prayer => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let r = if k % 2 == 0 { 11.0 } else { 6.0 };
                draw_line(cx, cy, cx + a.cos() * r, cy + a.sin() * r, 2.0, HIGHLIGHT);
            }
            draw_circle(cx, cy, 4.0, Color::new(1.0, 0.97, 0.85, 1.0));
        }
        TabIcon::Magic => {
            let hat = Color::new(0.3, 0.35, 0.8, 1.0);
            draw_triangle(vec2(cx - 9.0, cy + 6.0), vec2(cx + 9.0, cy + 6.0), vec2(cx + 2.0, cy - 11.0), hat);
            draw_rectangle(cx - 11.0, cy + 6.0, 22.0, 3.0, hat);
            draw_circle(cx - 1.0, cy - 1.0, 1.5, HIGHLIGHT);
            draw_circle(cx + 3.0, cy + 3.0, 1.2, HIGHLIGHT);
        }
        TabIcon::Leaderboard => {
            draw_rectangle(cx - 7.0, cy - 9.0, 14.0, 9.0, HIGHLIGHT);
            draw_circle(cx, cy - 1.0, 7.0, HIGHLIGHT);
            draw_rectangle(cx - 1.5, cy + 4.0, 3.0, 4.0, BRASS);
            draw_rectangle(cx - 6.0, cy + 8.0, 12.0, 3.0, BRASS_DARK);
            draw_circle_lines(cx - 8.0, cy - 4.0, 3.5, 1.5, HIGHLIGHT);
            draw_circle_lines(cx + 8.0, cy - 4.0, 3.5, 1.5, HIGHLIGHT);
        }
        TabIcon::Music => {
            draw_circle(cx - 5.0, cy + 6.0, 3.5, INK);
            draw_circle(cx + 6.0, cy + 4.0, 3.5, INK);
            draw_line(cx - 2.0, cy + 6.0, cx - 2.0, cy - 8.0, 2.0, INK);
            draw_line(cx + 9.0, cy + 4.0, cx + 9.0, cy - 10.0, 2.0, INK);
            draw_line(cx - 2.0, cy - 8.0, cx + 9.0, cy - 10.0, 3.0, INK);
        }
        TabIcon::Settings => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                draw_rectangle(cx + a.cos() * 8.0 - 2.0, cy + a.sin() * 8.0 - 2.0, 4.0, 4.0, steel);
            }
            draw_circle(cx, cy, 8.0, steel);
            draw_circle(cx, cy, 3.0, SLATE_DARK);
        }
    }
}

/// A round status orb (hitpoints, prayer, run) with a fill level.
pub fn orb(cx: f32, cy: f32, fill: f32, color: Color, label: &str, value: &str) {
    draw_circle(cx, cy, 19.0, BRASS_DARK);
    draw_circle(cx, cy, 17.0, SLATE_DARK);
    let fill = fill.clamp(0.0, 1.0);
    // Fill from the bottom up with horizontal slices.
    let r = 15.0f32;
    let top = cy + r - 2.0 * r * fill;
    let mut y = top.max(cy - r);
    while y < cy + r {
        let dy = y - cy;
        let half = (r * r - dy * dy).max(0.0).sqrt();
        draw_line(cx - half, y, cx + half, y, 1.5, color);
        y += 1.0;
    }
    let tw = measure_text(value, None, 16, 1.0).width;
    draw_text(value, cx - tw / 2.0 + 1.0, cy + 6.0, 16.0, BLACK);
    draw_text(value, cx - tw / 2.0, cy + 5.0, 16.0, WHITE);
    let lw = measure_text(label, None, 11, 1.0).width;
    draw_text(label, cx - lw / 2.0, cy + 30.0, 11.0, INK);
}
