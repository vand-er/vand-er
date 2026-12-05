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
    if driftmoor_core::rules::multi::is_multi(player_pos) {
        // Any number of monsters can fight here: two overlapping shields mark it.
        let (x, y) = (VIEW_X + VIEW_W - 140.0, VIEW_Y + VIEW_H - 86.0);
        draw_rectangle(x, y, 130.0, 30.0, Color::new(0.05, 0.05, 0.1, 0.75));
        for (dx, c) in [(0.0, Color::new(0.75, 0.6, 0.3, 1.0)), (8.0, INK)] {
            draw_rectangle(x + 8.0 + dx, y + 6.0 + dx * 0.5, 12.0, 14.0, c);
            draw_rectangle_lines(x + 8.0 + dx, y + 6.0 + dx * 0.5, 12.0, 14.0, 1.5, BLACK);
        }
        text("Multicombat", x + 36.0, y + 20.0, 16.0, INK);
    }
    if world.is_blightlands(player_pos) {
        let lvl = world.blight_level(player_pos);
        let label = format!("Blightlands level {}", lvl);
        // The box fits its text: skull, gap, label and a margin.
        let w = 34.0 + measure_text(&label, None, 16, 1.0).width + 10.0;
        let x = VIEW_X + VIEW_W - w - 10.0;
        draw_rectangle(
            x,
            VIEW_Y + VIEW_H - 46.0,
            w,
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
