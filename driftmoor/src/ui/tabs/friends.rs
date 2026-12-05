//! The friends list.

use super::*;

/// The friends list.
pub(super) fn draw(_ui: &mut UiState, v: &HudView) {
    let HudView { world, bots, .. } = *v;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text(
        &format!("Friends ({} online)", bots.len()),
        px,
        py + 16.0,
        19.0,
        HIGHLIGHT,
    );
    for (i, b) in bots.iter().take(15).enumerate() {
        let y = py + 40.0 + i as f32 * 20.0;
        text(b.name, px + 4.0, y, 15.0, INK);
        let where_: String = world.current_region(b.pos).chars().take(16).collect();
        let w = measure_text(&where_, None, 13, 1.0).width;
        text(
            &where_,
            px + pw - w - 4.0,
            y,
            13.0,
            Color::new(0.4, 1.0, 0.45, 1.0),
        );
    }
}
