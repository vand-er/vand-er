//! Text drawn over the game view.

use super::*;

/// Text over the game view: what the mouse is over, the region, the Blightlands level.
pub(super) fn draw_overlays(ui: &mut UiState, v: &HudView) {
    let HudView {
        world,
        player_pos,
        region_name,
        ..
    } = *v;
    text(&ui.hover_text, VIEW_X + 6.0, VIEW_Y + 20.0, 20.0, INK);
    text(region_name, VIEW_X + 6.0, VIEW_Y + 40.0, 16.0, HIGHLIGHT);
    if world.is_blightlands(player_pos) {
        let lvl = world.blight_level(player_pos);
        let label = format!("Blightlands level {}", lvl);
        let x = VIEW_X + VIEW_W - 170.0;
        draw_rectangle(
            x,
            VIEW_Y + VIEW_H - 46.0,
            160.0,
            36.0,
            Color::new(0.1, 0.02, 0.02, 0.75),
        );
        // A skull drawn from shapes.
        draw_circle(x + 18.0, VIEW_Y + VIEW_H - 30.0, 9.0, INK);
        draw_rectangle(x + 12.0, VIEW_Y + VIEW_H - 25.0, 12.0, 7.0, INK);
        draw_circle(x + 14.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        draw_circle(x + 21.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        text(
            &label,
            x + 34.0,
            VIEW_Y + VIEW_H - 23.0,
            16.0,
            Color::new(1.0, 0.4, 0.3, 1.0),
        );
    }
}
