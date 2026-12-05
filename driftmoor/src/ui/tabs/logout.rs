//! The logout tab.

use super::*;

/// The logout tab.
pub(super) fn draw(ui: &mut UiState, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    centered(
        "When you have finished playing",
        px + pw / 2.0,
        py + 40.0,
        16.0,
        INK,
    );
    centered(
        "Driftmoor, always use the button",
        px + pw / 2.0,
        py + 60.0,
        16.0,
        INK,
    );
    centered(
        "below to save and log out.",
        px + pw / 2.0,
        py + 80.0,
        16.0,
        INK,
    );
    let r = Rect::new(px + 20.0, py + 120.0, pw - 40.0, 44.0);
    frame::button(r.x, r.y, r.w, r.h, false, r.contains(mouse));
    centered(
        "Click here to logout",
        r.x + r.w / 2.0,
        r.y + 28.0,
        18.0,
        HIGHLIGHT,
    );
    if r.contains(mouse) {
        ui.hover_text = "Save and logout".to_string();
        if left_clicked {
            *action = Some(Command::Logout);
        }
    }
}
