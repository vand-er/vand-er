//! The settings tab: saving and loading, and the player's options (see `Settings`).

use super::*;

/// A short button with a smaller label; true when it was left-clicked.
fn text_button_small(label: &str, r: Rect, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, 15.0, INK);
    input.left_clicked && hover
}

/// The settings tab: save and load buttons, the run and music toggles, and the options.
/// The controls live in the F1 panel.
pub(super) fn draw(v: &HudView, input: &Input, action: &mut Option<Command>, running: &mut bool) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (px, py, pw) = (PANEL_INNER_X, PANEL_Y + 6.0, PANEL_INNER_W);
    text("Settings", px, py + 16.0, 19.0, HIGHLIGHT);
    let buttons: [(&str, Command); 2] = [
        ("Save game (F5)", Command::SaveGame),
        ("Load game (F9)", Command::LoadGame),
    ];
    let half = (pw - 6.0) / 2.0;
    for (i, (label, act)) in buttons.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), py + 28.0, half, 36.0);
        if text_button_small(label, r, input) {
            *action = Some(act);
        }
    }
    // Two toggles side by side, lit while on.
    let y = py + 72.0;
    let music_on = !v.settings.music_muted;
    let toggles = [
        (*running, "Run: on", "Run: off"),
        (music_on, "Music: on", "Music: off"),
    ];
    for (i, (on, on_label, off_label)) in toggles.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), y, half, 40.0);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        let label = if on { on_label } else { off_label };
        centered(label, r.x + r.w / 2.0, r.y + 26.0, 18.0, INK);
        if left_clicked && r.contains(mouse) {
            if i == 0 {
                *action = Some(Command::ToggleRun);
            } else {
                *action = Some(Command::ToggleMuteMusic);
            }
        }
    }
    // Where "Attack" goes in the menus; each click steps to the next choice.
    let attack_rows = [
        (
            "Monsters",
            v.settings.npc_attack,
            Command::CycleNpcAttackOption,
        ),
        (
            "Players",
            v.settings.player_attack,
            Command::CyclePlayerAttackOption,
        ),
    ];
    text("Attack option", px, y + 64.0, 15.0, HIGHLIGHT);
    for (i, (who, opt, cmd)) in attack_rows.into_iter().enumerate() {
        let r = Rect::new(px, y + 72.0 + i as f32 * 31.0, pw, 28.0);
        let label = format!("{}: {}", who, opt.label());
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
    }
    let r = Rect::new(px, y + 72.0 + 2.0 * 31.0, pw, 28.0);
    let label = if v.settings.shift_drop {
        "Shift-click drop: on"
    } else {
        "Shift-click drop: off"
    };
    if text_button_small(label, r, input) {
        *action = Some(Command::ToggleShiftDrop);
    }
    // Two smaller toggles share the last row.
    let row = y + 72.0 + 3.0 * 31.0;
    let pairs = [
        (
            v.settings.max_hit_trim,
            "Max hit",
            Command::ToggleMaxHitTrim,
        ),
        (
            v.settings.opponent_info,
            "Foe box",
            Command::ToggleOpponentInfo,
        ),
    ];
    for (i, (on, name, cmd)) in pairs.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), row, half, 28.0);
        let label = format!("{name}: {}", if on { "on" } else { "off" });
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
    }
    // Bots: name labels over their heads, and their overhead chat.
    let row = y + 72.0 + 4.0 * 31.0;
    let pairs = [
        (v.settings.bot_names, "Bot names", Command::ToggleBotNames),
        (
            v.settings.bot_chatter,
            "Bot chat",
            Command::ToggleBotChatter,
        ),
    ];
    for (i, (on, name, cmd)) in pairs.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), row, half, 28.0);
        let label = format!("{name}: {}", if on { "on" } else { "off" });
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
    }
    // How far the world is drawn: - and + either side of the distance.
    let row = y + 72.0 + 5.0 * 31.0;
    let small = 34.0;
    let less = Rect::new(px, row, small, 28.0);
    let more = Rect::new(px + pw - small, row, small, 28.0);
    let label = format!("View distance: {}", v.settings.view_distance);
    centered(&label, px + pw / 2.0, row + 19.0, 15.0, INK);
    if text_button_small("-", less, input) {
        *action = Some(Command::ViewDistance(-1));
    }
    if text_button_small("+", more, input) {
        *action = Some(Command::ViewDistance(1));
    }
}
