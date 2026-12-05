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
pub(super) fn draw(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    running: &mut bool,
) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (px, py, pw) = (PANEL_INNER_X, PANEL_Y + 6.0, PANEL_INNER_W);
    // Two pages: Game (saving, controls, alerts) and Display (optional overlays).
    for (i, name) in ["Game", "Display"].into_iter().enumerate() {
        let r = Rect::new(px + 70.0 + i as f32 * 76.0, py, 72.0, 22.0);
        let on = ui.settings_page == i as u8;
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        centered(name, r.x + r.w / 2.0, r.y + 16.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            ui.settings_page = i as u8;
        }
    }
    text("Settings", px, py + 16.0, 19.0, HIGHLIGHT);
    if ui.settings_page == 1 {
        draw_display(v, input, action);
        return;
    }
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
        let r = Rect::new(px + i as f32 * (half + 6.0), y, half, 32.0);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        let label = if on { on_label } else { off_label };
        centered(label, r.x + r.w / 2.0, r.y + 22.0, 18.0, INK);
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
    // Option rows, 30 px apart under the "Attack option" heading.
    let row_y = |k: f32| y + 58.0 + k * 30.0;
    text("Attack option", px, y + 52.0, 15.0, HIGHLIGHT);
    for (i, (who, opt, cmd)) in attack_rows.into_iter().enumerate() {
        let r = Rect::new(px, row_y(i as f32), pw, 28.0);
        let label = format!("{}: {}", who, opt.label());
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
    }
    let r = Rect::new(px, row_y(2.0), pw, 28.0);
    let label = if v.settings.shift_drop {
        "Shift-click drop: on"
    } else {
        "Shift-click drop: off"
    };
    if text_button_small(label, r, input) {
        *action = Some(Command::ToggleShiftDrop);
    }
    // Two smaller toggles share the last row.
    let row = row_y(3.0);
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
    let row = row_y(4.0);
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
    let row = row_y(5.0);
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
    // Alerts: lit while on (a chime and a flash around the game view).
    let row = row_y(6.0);
    let third = (pw - 8.0) / 3.0;
    let alerts = [
        (v.settings.alerts.idle, "Idle alert"),
        (v.settings.alerts.inventory_full, "Full alert"),
        (v.settings.alerts.low_hp, "HP alert"),
    ];
    for (i, (on, name)) in alerts.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (third + 4.0), row, third, 28.0);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        centered(name, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::ToggleAlert(i as u8));
        }
    }
}

/// The Display page: a lit button per optional overlay.
fn draw_display(v: &HudView, input: &Input, action: &mut Option<Command>) {
    let (px, py, pw) = (PANEL_INNER_X, PANEL_Y + 6.0, PANEL_INNER_W);
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    for (i, t) in driftmoor_core::settings::DisplayToggle::ALL
        .into_iter()
        .enumerate()
    {
        let r = Rect::new(px, py + 36.0 + i as f32 * 32.0, pw, 28.0);
        let on = v.settings.display.get(t);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        let label = format!("{}: {}", t.label(), if on { "on" } else { "off" });
        centered(&label, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::ToggleDisplay(t));
        }
    }
    // "Hide loot under": - and + either side of the threshold.
    let n = driftmoor_core::settings::DisplayToggle::ALL.len() as f32;
    let row = py + 36.0 + n * 32.0;
    let small = 34.0;
    let under = v.settings.display.hide_loot_under;
    let label = if under == 0 {
        "Hide loot: off".to_string()
    } else {
        format!("Hide loot under {under} gp")
    };
    centered(&label, px + pw / 2.0, row + 19.0, 15.0, INK);
    if text_button_small("-", Rect::new(px, row, small, 28.0), input) {
        *action = Some(Command::LootThreshold(-1));
    }
    if text_button_small("+", Rect::new(px + pw - small, row, small, 28.0), input) {
        *action = Some(Command::LootThreshold(1));
    }
}
