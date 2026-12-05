//! The settings tab: saving and loading, and the player's options (see `Settings`).

use super::*;

/// A 30-pixel-high button with a smaller label; true when it was left-clicked.
fn text_button_small(label: &str, r: Rect, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centered(label, r.x + r.w / 2.0, r.y + 20.0, 15.0, INK);
    input.left_clicked && hover
}

/// The settings tab: save and load buttons, the run and music toggles, and the controls.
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
    for (i, (label, act)) in buttons.into_iter().enumerate() {
        let y = py + 34.0 + i as f32 * 48.0;
        if text_button(label, Rect::new(px, y, pw, 40.0), INK, input) {
            *action = Some(act);
        }
    }
    // Two toggles side by side, lit while on.
    let y = py + 140.0;
    let half = (pw - 6.0) / 2.0;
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
        let r = Rect::new(px, y + 72.0 + i as f32 * 34.0, pw, 30.0);
        let label = format!("{}: {}", who, opt.label());
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
    }
    let r = Rect::new(px, y + 72.0 + 2.0 * 34.0, pw, 30.0);
    let label = if v.settings.shift_drop {
        "Shift-click drop: on"
    } else {
        "Shift-click drop: off"
    };
    if text_button_small(label, r, input) {
        *action = Some(Command::ToggleShiftDrop);
    }
    let r = Rect::new(px, y + 72.0 + 3.0 * 34.0, pw, 30.0);
    let label = if v.settings.max_hit_trim {
        "Max hit trim: on"
    } else {
        "Max hit trim: off"
    };
    if text_button_small(label, r, input) {
        *action = Some(Command::ToggleMaxHitTrim);
    }
    let help = [
        "Arrow keys / wheel: camera",
        "Enter: chat   H: leaderboard",
        "M: music   F5/F9: save/load",
    ];
    for (i, l) in help.iter().enumerate() {
        text(l, px, y + 224.0 + i as f32 * 17.0, 14.0, INK);
    }
}
