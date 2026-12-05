//! Game settings.

use super::*;

/// Game settings.
pub(super) fn draw(
    _ui: &mut UiState,
    input: &Input,
    action: &mut Option<Command>,
    running: &mut bool,
) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text("Settings", px, py + 16.0, 19.0, HIGHLIGHT);
    let buttons: [(&str, Command); 2] = [
        ("Save game (F5)", Command::SaveGame),
        ("Load game (F9)", Command::LoadGame),
    ];
    for (i, (label, act)) in buttons.into_iter().enumerate() {
        let y = py + 34.0 + i as f32 * 48.0;
        let r = frame::button(
            px,
            y,
            pw,
            40.0,
            false,
            Rect::new(px, y, pw, 40.0).contains(mouse),
        );
        centered(label, r.x + r.w / 2.0, r.y + 26.0, 18.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(act);
        }
    }
    let y = py + 140.0;
    let r = frame::button(
        px,
        y,
        pw,
        40.0,
        *running,
        Rect::new(px, y, pw, 40.0).contains(mouse),
    );
    centered(
        if *running {
            "Running: on"
        } else {
            "Running: off"
        },
        r.x + r.w / 2.0,
        r.y + 26.0,
        18.0,
        INK,
    );
    if left_clicked && r.contains(mouse) {
        *running = !*running;
    }
    let help = [
        "Left click: default action",
        "Right click: all options",
        "Arrow keys / wheel: camera",
        "Enter: chat   H: leaderboard",
        "M: music   F5/F9: save/load",
    ];
    for (i, l) in help.iter().enumerate() {
        text(l, px, y + 70.0 + i as f32 * 20.0, 14.0, INK);
    }
}
