//! The music player.

use super::*;

/// The music player.
pub(super) fn draw(_ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let music_muted = v.settings.music_muted;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text("Music", px, py + 16.0, 19.0, HIGHLIGHT);
    text("Now playing:", px, py + 50.0, 15.0, BRASS);
    text("Morning on the Moor", px, py + 70.0, 18.0, INK);
    let r = frame::button(
        px,
        py + 100.0,
        pw,
        40.0,
        !music_muted,
        Rect::new(px, py + 100.0, pw, 40.0).contains(mouse),
    );
    centered(
        if music_muted {
            "Music: off (M)"
        } else {
            "Music: on (M)"
        },
        r.x + r.w / 2.0,
        r.y + 26.0,
        18.0,
        INK,
    );
    if left_clicked && r.contains(mouse) {
        *action = Some(Command::ToggleMuteMusic);
    }
}
