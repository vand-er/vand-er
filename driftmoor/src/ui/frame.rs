//! Art for the fixed-frame interface: carved walnut frame, brass trim, slate panels,
//! and hand-drawn tab icons. Pure drawing helpers; layout lives in ui.rs.

use macroquad::prelude::*;

/// Fixed logical size of the whole interface. The layout follows the classic fixed-frame
/// arrangement (game view top-left, chat box under it, minimap with orbs top-right, tab rows
/// above and below the side panel), with Driftmoor's own art.
pub const FRAME_W: f32 = 1020.0;
pub const FRAME_H: f32 = 671.0;
/// The 3D game view inside the frame.
pub const VIEW_X: f32 = 5.0;
pub const VIEW_Y: f32 = 5.0;
pub const VIEW_W: f32 = 683.0;
pub const VIEW_H: f32 = 445.0;
/// Chat box under the game view (messages and the input line); the filter buttons sit below it.
pub const CHAT_X: f32 = 9.0;
pub const CHAT_Y: f32 = 459.0;
pub const CHAT_W: f32 = 674.0;
pub const CHAT_H: f32 = 174.0;
pub const FILTER_Y: f32 = 640.0;
pub const FILTER_H: f32 = 28.0;
/// Right-hand column: minimap with compass and orbs on top, then the tabbed side panel.
pub const SIDE_X: f32 = 696.0;
pub const SIDE_W: f32 = 320.0;
pub const MAP_CX: f32 = 864.0;
pub const MAP_CY: f32 = 108.0;
pub const MAP_R: f32 = 88.0;
pub const COMPASS: (f32, f32) = (750.0, 28.0);
pub const TAB_H: f32 = 46.0;
pub const TOP_TABS_Y: f32 = 224.0;
pub const PANEL_Y: f32 = TOP_TABS_Y + TAB_H;
pub const PANEL_H: f32 = 351.0;
pub const BOTTOM_TABS_Y: f32 = PANEL_Y + PANEL_H;
/// The usable area inside the side panel.
pub const PANEL_INNER_X: f32 = 733.0;
pub const PANEL_INNER_W: f32 = 246.0;

/// Demo-only: when set, the 3D view fills the whole frame and no interface is drawn
/// (see `demo.rs`, `DRIFTMOOR_DEMO_BARE`). Off in normal play.
static FULL_VIEW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_full_view(on: bool) {
    FULL_VIEW.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn full_view() -> bool {
    FULL_VIEW.load(std::sync::atomic::Ordering::Relaxed)
}

/// Where the 3D view is drawn: the framed view, or the whole frame in a bare demo.
pub fn view_rect() -> Rect {
    if full_view() { Rect::new(0.0, 0.0, FRAME_W, FRAME_H) } else { Rect::new(VIEW_X, VIEW_Y, VIEW_W, VIEW_H) }
}

pub const WALNUT: Color = Color::new(0.33, 0.21, 0.12, 1.0);
pub const WALNUT_DARK: Color = Color::new(0.2, 0.12, 0.07, 1.0);
pub const WALNUT_LIGHT: Color = Color::new(0.47, 0.31, 0.18, 1.0);
pub const BRASS: Color = Color::new(0.79, 0.64, 0.29, 1.0);
pub const BRASS_DARK: Color = Color::new(0.52, 0.4, 0.16, 1.0);
// The recessed panels (side panel, chatbox): warm dark browns that sit with the walnut frame.
pub const SLATE: Color = Color::new(0.24, 0.2, 0.16, 1.0);
pub const SLATE_DARK: Color = Color::new(0.15, 0.12, 0.09, 1.0);
pub const SLATE_LIGHT: Color = Color::new(0.34, 0.28, 0.21, 1.0);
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
        draw_line(
            x + 2.0,
            yy,
            x + w - 2.0,
            yy + (g - 0.5) * 2.0,
            1.0,
            Color::new(c.r, c.g, c.b, 0.35),
        );
        yy += 4.0 + g * 5.0;
        i = i.wrapping_add(7);
    }
}

/// Brass trim with rivets at the corners.
pub fn brass_border(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle_lines(x, y, w, h, 3.0, BRASS_DARK);
    draw_rectangle_lines(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 1.0, BRASS);
    for (cx, cy) in [
        (x + 5.0, y + 5.0),
        (x + w - 5.0, y + 5.0),
        (x + 5.0, y + h - 5.0),
        (x + w - 5.0, y + h - 5.0),
    ] {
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
    let base = if active {
        Color::new(0.45, 0.24, 0.14, 1.0)
    } else if hover {
        WALNUT_LIGHT
    } else {
        WALNUT
    };
    draw_rectangle(x, y, w, h, base);
    draw_line(
        x,
        y,
        x + w,
        y,
        1.0,
        if active { BRASS } else { WALNUT_LIGHT },
    );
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
    Friends,
    Logout,
    Loot,
    XpTracker,
}

pub fn draw_tab_icon(icon: TabIcon, cx: f32, cy: f32) {
    let steel = Color::new(0.8, 0.82, 0.86, 1.0);
    match icon {
        TabIcon::Combat => {
            for s in [-1.0f32, 1.0] {
                draw_line(cx - 9.0 * s, cy + 9.0, cx + 8.0 * s, cy - 9.0, 3.0, steel);
                draw_line(
                    cx - 7.0 * s - 3.0,
                    cy + 4.0,
                    cx - 7.0 * s + 3.0,
                    cy + 9.0,
                    2.0,
                    BRASS,
                );
            }
        }
        TabIcon::Skills => {
            for (i, h) in [6.0, 11.0, 8.0, 15.0].iter().enumerate() {
                draw_rectangle(
                    cx - 10.0 + i as f32 * 5.5,
                    cy + 9.0 - h,
                    4.0,
                    *h,
                    [BRASS, steel, HIGHLIGHT, Color::new(0.4, 0.75, 0.45, 1.0)][i],
                );
            }
        }
        TabIcon::Quests => {
            draw_rectangle(
                cx - 8.0,
                cy - 9.0,
                16.0,
                18.0,
                Color::new(0.92, 0.86, 0.68, 1.0),
            );
            draw_circle(cx - 8.0, cy - 9.0, 3.0, Color::new(0.82, 0.74, 0.55, 1.0));
            draw_circle(cx + 8.0, cy + 9.0, 3.0, Color::new(0.82, 0.74, 0.55, 1.0));
            for k in 0..3 {
                draw_line(
                    cx - 5.0,
                    cy - 4.0 + k as f32 * 4.0,
                    cx + 5.0,
                    cy - 4.0 + k as f32 * 4.0,
                    1.0,
                    WALNUT_DARK,
                );
            }
        }
        TabIcon::Inventory => {
            draw_rectangle(
                cx - 9.0,
                cy - 5.0,
                18.0,
                14.0,
                Color::new(0.55, 0.36, 0.2, 1.0),
            );
            draw_rectangle(
                cx - 9.0,
                cy - 5.0,
                18.0,
                5.0,
                Color::new(0.45, 0.28, 0.15, 1.0),
            );
            draw_circle_lines(cx, cy - 6.0, 4.0, 2.0, Color::new(0.45, 0.28, 0.15, 1.0));
            draw_rectangle(cx - 2.0, cy - 1.0, 4.0, 3.0, BRASS);
        }
        TabIcon::Equipment => {
            draw_rectangle(cx - 7.0, cy - 8.0, 14.0, 15.0, steel);
            draw_triangle(
                vec2(cx - 7.0, cy + 7.0),
                vec2(cx + 7.0, cy + 7.0),
                vec2(cx, cy + 11.0),
                steel,
            );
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
            draw_triangle(
                vec2(cx - 9.0, cy + 6.0),
                vec2(cx + 9.0, cy + 6.0),
                vec2(cx + 2.0, cy - 11.0),
                hat,
            );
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
        TabIcon::Friends => {
            let face = Color::new(0.95, 0.8, 0.35, 1.0);
            for (dx, s) in [(-5.0f32, 0.8f32), (5.0, 1.0)] {
                draw_circle(cx + dx, cy - 4.0 * s, 4.5 * s, face);
                draw_rectangle(cx + dx - 6.0 * s, cy + 2.0, 12.0 * s, 8.0, face);
            }
        }
        TabIcon::Logout => {
            draw_rectangle(cx - 7.0, cy - 10.0, 14.0, 20.0, WALNUT_DARK);
            draw_rectangle(
                cx - 5.0,
                cy - 8.0,
                10.0,
                18.0,
                Color::new(0.55, 0.36, 0.2, 1.0),
            );
            draw_circle(cx + 2.5, cy + 1.0, 1.5, BRASS);
            draw_rectangle(cx - 9.0, cy + 9.0, 18.0, 2.0, BRASS_DARK);
        }
        TabIcon::Loot => {
            // A tied sack with a coin in front.
            let sack = Color::new(0.62, 0.46, 0.28, 1.0);
            draw_circle(cx, cy + 3.0, 8.0, sack);
            draw_triangle(
                vec2(cx - 4.0, cy - 9.0),
                vec2(cx + 4.0, cy - 9.0),
                vec2(cx, cy - 3.0),
                sack,
            );
            draw_rectangle(cx - 4.0, cy - 5.0, 8.0, 2.0, WALNUT_DARK);
            draw_circle(cx + 5.0, cy + 6.0, 4.0, BRASS);
            draw_circle_lines(cx + 5.0, cy + 6.0, 4.0, 1.0, BRASS_DARK);
        }
        TabIcon::XpTracker => {
            // A ring with an arrow rising through it.
            draw_circle_lines(cx, cy, 9.0, 2.5, BRASS);
            draw_triangle(
                vec2(cx, cy - 8.0),
                vec2(cx - 6.0, cy - 1.0),
                vec2(cx + 6.0, cy - 1.0),
                steel,
            );
            draw_rectangle(cx - 2.0, cy - 2.0, 4.0, 9.0, steel);
        }
        TabIcon::Settings => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                draw_rectangle(
                    cx + a.cos() * 8.0 - 2.0,
                    cy + a.sin() * 8.0 - 2.0,
                    4.0,
                    4.0,
                    steel,
                );
            }
            draw_circle(cx, cy, 8.0, steel);
            draw_circle(cx, cy, 3.0, SLATE_DARK);
        }
    }
}

/// Small glyphs drawn inside the status orbs.
#[derive(Clone, Copy)]
pub enum OrbGlyph {
    Heart,
    Star,
    Boot,
    Blade,
}

/// A round status orb beside the minimap: fill level inside, the value to its left (coloured
/// green, yellow or red by how full it is).
pub fn orb(cx: f32, cy: f32, fill: f32, color: Color, glyph: OrbGlyph, value: &str, lit: bool) {
    let fill = fill.clamp(0.0, 1.0);
    // Value plaque to the left.
    draw_rectangle(cx - 46.0, cy - 9.0, 30.0, 18.0, WALNUT_DARK);
    let vcol = if fill > 0.66 {
        Color::new(0.35, 1.0, 0.35, 1.0)
    } else if fill > 0.33 {
        Color::new(1.0, 0.9, 0.2, 1.0)
    } else {
        Color::new(1.0, 0.3, 0.25, 1.0)
    };
    pixel_number(value, cx - 31.0, cy - 5.0, 2.0, vcol);
    draw_circle(cx, cy, 17.0, if lit { HIGHLIGHT } else { BRASS_DARK });
    draw_circle(cx, cy, 15.0, SLATE_DARK);
    // The drained part is a darker shade of the orb's colour.
    draw_circle(cx, cy, 14.0, drained(color));
    // Fill from the bottom up with horizontal slices.
    let r = 14.0f32;
    let top = cy + r - 2.0 * r * fill;
    let mut y = top.max(cy - r);
    while y < cy + r {
        let dy = y - cy;
        let half = (r * r - dy * dy).max(0.0).sqrt();
        draw_line(cx - half, y, cx + half, y, 1.5, color);
        y += 1.0;
    }
    let ink = Color::new(1.0, 1.0, 1.0, 0.9);
    match glyph {
        OrbGlyph::Heart => {
            draw_circle(cx - 3.0, cy - 2.0, 3.5, ink);
            draw_circle(cx + 3.0, cy - 2.0, 3.5, ink);
            draw_triangle(
                vec2(cx - 6.4, cy - 1.0),
                vec2(cx + 6.4, cy - 1.0),
                vec2(cx, cy + 7.0),
                ink,
            );
        }
        OrbGlyph::Star => {
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                draw_line(
                    cx - a.cos() * 7.0,
                    cy - a.sin() * 7.0,
                    cx + a.cos() * 7.0,
                    cy + a.sin() * 7.0,
                    2.0,
                    ink,
                );
            }
        }
        OrbGlyph::Boot => {
            // A boot facing right: shaft, heel, foot and a rounded toe, outlined in black.
            let parts = |grow: f32, c: Color| {
                draw_rectangle(cx - 5.0 - grow, cy - 8.0 - grow, 6.0 + 2.0 * grow, 12.0 + 2.0 * grow, c);
                draw_rectangle(cx - 5.0 - grow, cy + 2.0 - grow, 10.0 + 2.0 * grow, 5.0 + 2.0 * grow, c);
                draw_circle(cx + 5.0, cy + 4.5, 2.5 + grow, c);
                // The instep slopes from the shaft down to the toe; the heel sticks out back.
                draw_triangle(
                    vec2(cx + 1.0 + grow, cy - 2.0 - grow),
                    vec2(cx + 1.0 + grow, cy + 2.0),
                    vec2(cx + 6.0 + grow, cy + 2.0),
                    c,
                );
                draw_rectangle(cx - 6.5 - grow, cy + 3.0 - grow, 2.0 + grow, 4.0 + 2.0 * grow, c);
            };
            parts(1.0, BLACK);
            parts(0.0, ink);
            // The cuff and the sole.
            draw_line(cx - 5.0, cy - 5.0, cx + 1.0, cy - 5.0, 1.0, BLACK);
            draw_line(cx - 5.0, cy + 6.0, cx + 7.0, cy + 6.0, 1.0, Color::new(0.4, 0.3, 0.2, 1.0));
        }
        OrbGlyph::Blade => {
            // A sword point-up and to the right: outlined blade, crossguard and grip.
            let (tip, base) = (vec2(cx + 7.0, cy - 7.0), vec2(cx - 2.0, cy + 2.0));
            draw_line(base.x, base.y, tip.x, tip.y, 5.0, BLACK);
            draw_line(base.x, base.y, tip.x, tip.y, 2.5, ink);
            draw_line(cx - 6.0, cy - 2.0, cx + 2.0, cy + 6.0, 4.0, BLACK);
            draw_line(cx - 5.0, cy - 1.0, cx + 1.0, cy + 5.0, 2.0, BRASS);
            draw_line(cx - 2.0, cy + 2.0, cx - 7.0, cy + 7.0, 3.0, Color::new(0.45, 0.28, 0.14, 1.0));
        }
    }
}

/// The orb colour's drained shade: the same hue, much darker.
pub fn drained(c: Color) -> Color {
    Color::new(c.r * 0.3, c.g * 0.3, c.b * 0.3, 1.0)
}

/// 3x5 pixel digits, one row per entry, high bit on the left. Zero is hollow (no dot or
/// slash), so "100" never reads as "188".
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// Draws the digits of `value` in blocky pixels `px` wide, centred on `cx` with the top
/// at `top`, over a solid one-pixel shadow. Other characters are skipped.
pub fn pixel_number(value: &str, cx: f32, top: f32, px: f32, color: Color) {
    let digits: Vec<usize> = value
        .chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as usize))
        .collect();
    let w = digits.len() as f32 * 4.0 * px - px;
    let x0 = (cx - w / 2.0).round();
    let top = top.round();
    for (shadow, c) in [(px.max(1.0) / 2.0, BLACK), (0.0, color)] {
        for (i, &d) in digits.iter().enumerate() {
            let x = x0 + i as f32 * 4.0 * px;
            for (row, bits) in DIGITS[d].iter().enumerate() {
                for col in 0..3 {
                    if bits & (0b100 >> col) != 0 {
                        draw_rectangle(
                            x + col as f32 * px + shadow,
                            top + row as f32 * px + shadow,
                            px,
                            px,
                            c,
                        );
                    }
                }
            }
        }
    }
}

/// The compass beside the minimap; the needle points north as seen from the camera.
pub fn compass(cx: f32, cy: f32, cam_yaw: f32) {
    draw_circle(cx, cy, 20.0, BRASS_DARK);
    draw_circle(cx, cy, 18.0, Color::new(0.9, 0.85, 0.72, 1.0));
    // World north (-z) on screen: see `camera::north_on_screen`.
    let north = crate::render::camera::north_on_screen(cam_yaw);
    let (c, s) = (north.x, north.y);
    let tip = vec2(cx + c * 14.0, cy + s * 14.0);
    let tail = vec2(cx - c * 14.0, cy - s * 14.0);
    let side = vec2(-s, c) * 4.0;
    let mid = vec2(cx, cy);
    draw_triangle(
        tip,
        mid + side,
        mid - side,
        Color::new(0.8, 0.15, 0.12, 1.0),
    );
    draw_triangle(tail, mid + side, mid - side, SLATE_DARK);
    let n = vec2(cx + c * 7.0, cy + s * 7.0);
    crate::render::text::text("N", n.x - 3.0, n.y + 5.0, 13.0, WHITE);
}

/// A small spade (the clue dig marker), its blade's tip at (x, y).
pub fn spade(x: f32, y: f32, scale: f32) {
    let (x, y, k) = (x.round(), y.round(), scale);
    let wood = Color::new(0.55, 0.36, 0.18, 1.0);
    let steel = Color::new(0.78, 0.8, 0.84, 1.0);
    draw_line(x, y - 5.0 * k, x, y - 15.0 * k, 4.0 * k, BLACK);
    draw_line(x, y - 5.0 * k, x, y - 15.0 * k, 2.0 * k, wood);
    draw_line(x - 3.0 * k, y - 15.0 * k, x + 3.0 * k, y - 15.0 * k, 2.0 * k, wood);
    let (l, r, t) = (vec2(x - 4.0 * k, y - 6.0 * k), vec2(x + 4.0 * k, y - 6.0 * k), vec2(x, y));
    draw_triangle(l, r, t, steel);
    draw_rectangle(x - 4.0 * k, y - 8.0 * k, 8.0 * k, 2.5 * k, steel);
    draw_triangle_lines(l, r, t, 1.0, BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_zero_is_hollow_and_digits_differ() {
        assert_eq!(DIGITS[0][2], 0b101, "zero has something in its middle");
        for a in 0..10 {
            for b in a + 1..10 {
                assert_ne!(DIGITS[a], DIGITS[b], "{a} and {b} look the same");
            }
        }
        // 8 differs from 0 by its middle bar, the readability bug this fixes.
        assert_ne!(DIGITS[8][2], DIGITS[0][2]);
    }

    #[test]
    fn drained_shade_is_darker_and_same_hue() {
        let c = Color::new(0.8, 0.4, 0.2, 1.0);
        let d = drained(c);
        assert!(d.r < c.r && d.g < c.g && d.b < c.b);
        assert!((d.r / d.g - c.r / c.g).abs() < 1e-4);
    }

    #[test]
    fn panels_are_warm_brown() {
        for c in [SLATE, SLATE_DARK, SLATE_LIGHT] {
            assert!(c.r > c.g && c.g > c.b, "{c:?} is not a warm brown");
        }
        assert!(SLATE_DARK.r < SLATE.r && SLATE.r < SLATE_LIGHT.r);
    }
}
