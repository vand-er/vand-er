//! Banner Clash on screen: team colours and the score box.

use crate::banner_clash::BannerClashMatch;
use crate::ui::frame::{INK, VIEW_H, VIEW_W, VIEW_X, VIEW_Y};
use macroquad::prelude::*;

/// Team colours, for the standards and the score box.
pub const AZURE_COLOR: Color = Color::new(0.25, 0.5, 0.95, 1.0);
pub const CRIMSON_COLOR: Color = Color::new(0.85, 0.18, 0.15, 1.0);

/// The score box in the corner of the game view while a match is on (it sits
/// where the Blightlands level box goes; the arena is never in the Blightlands).
pub fn draw_clash_hud(m: &BannerClashMatch) {
    if !m.active {
        return;
    }
    let text = |t: &str, x: f32, y: f32, col: Color| {
        draw_text(
            t,
            x.round() + 1.0,
            y.round() + 1.0,
            16.0,
            Color::new(0.0, 0.0, 0.0, 0.7),
        );
        draw_text(t, x.round(), y.round(), 16.0, col);
    };
    let rows = if m.player_has_enemy_flag { 3.0 } else { 2.0 };
    let (w, h) = (170.0, 10.0 + rows * 16.0);
    let (x, y) = (VIEW_X + VIEW_W - w - 10.0, VIEW_Y + VIEW_H - h - 10.0);
    draw_rectangle(x, y, w, h, Color::new(0.04, 0.04, 0.08, 0.75));
    let secs = m.ticks_remaining * 6 / 10;
    text(
        &format!("Banner Clash  {}:{:02}", secs / 60, secs % 60),
        x + 8.0,
        y + 17.0,
        INK,
    );
    let azure = format!("Azure {}", m.azure_score);
    text(&azure, x + 8.0, y + 33.0, AZURE_COLOR);
    let aw = measure_text(&azure, None, 16, 1.0).width;
    text("-", x + 14.0 + aw, y + 33.0, INK);
    text(
        &format!("{} Crimson", m.crimson_score),
        x + 28.0 + aw,
        y + 33.0,
        CRIMSON_COLOR,
    );
    if m.player_has_enemy_flag {
        text(
            "You have their standard!",
            x + 8.0,
            y + 49.0,
            crate::ui::frame::HIGHLIGHT,
        );
    }
}
