//! The settings tab: saving and loading, and the player's options (see `Settings`).

use super::*;
use driftmoor_core::settings::NameLabels;

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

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
    let ((px, py), pw) = (panel_origin(), PANEL_INNER_W);
    // Four pages: Game (saving, controls, alerts), Display (optional overlays), Media
    // (sound and screenshots) and Keys.
    let w = (pw - 12.0) / 4.0;
    for (i, name) in ["Game", "Display", "Media", "Keys"].into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (w + 4.0), py, w, 22.0);
        let on = ui.settings_page == i as u8;
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        centered(name, r.x + r.w / 2.0, r.y + 16.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            ui.settings_page = i as u8;
        }
    }
    match ui.settings_page {
        1 => return draw_display(v, input, action),
        2 => return draw_sound(v, input, action),
        3 => return draw_keys(ui, v, input, action),
        _ => {}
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
    // Shift-click drop, and typing straight into the chat line.
    let pairs = [
        (
            v.settings.shift_drop,
            "Shift drop",
            Command::ToggleShiftDrop,
        ),
        (
            v.settings.direct_chat,
            "Direct chat",
            Command::ToggleDirectChat,
        ),
    ];
    for (i, (on, name, cmd)) in pairs.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), row_y(2.0), half, 28.0);
        let label = format!("{name}: {}", if on { "on" } else { "off" });
        if text_button_small(&label, r, input) {
            *action = Some(cmd);
        }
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
    // Bots: name labels (off, friends, all), overhead chat, and hiding them (all but one
    // fighting you), each with its setting under its name and lit while on.
    let row = row_y(4.0);
    let third = (pw - 8.0) / 3.0;
    let names = v.settings.bot_names;
    let bots = [
        (
            names != NameLabels::Off,
            "Bot names",
            names.label(),
            "Bot name labels: off, friends only or all (click to change)",
            Command::CycleBotNames,
        ),
        (
            v.settings.bot_chatter,
            "Bot chat",
            on_off(v.settings.bot_chatter),
            "Bots' overhead chat",
            Command::ToggleBotChatter,
        ),
        (
            v.settings.hide_bots,
            "Hide bots",
            on_off(v.settings.hide_bots),
            "Hide every bot except one fighting you",
            Command::ToggleHideBots,
        ),
    ];
    for (i, (on, label, mode, tip, cmd)) in bots.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (third + 4.0), row, third, 28.0);
        let hover = r.contains(mouse);
        frame::button(r.x, r.y, r.w, r.h, on, hover);
        centered(label, r.x + r.w / 2.0, r.y + 12.0, 13.0, INK);
        centered(mode, r.x + r.w / 2.0, r.y + 24.0, 12.0, HIGHLIGHT);
        if hover {
            ui.hover_text = tip.to_string();
            if left_clicked {
                *action = Some(cmd);
            }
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

/// The Display page: the game client layout, a lit button per optional overlay, the loot
/// threshold and the camera options.
fn draw_display(v: &HudView, input: &Input, action: &mut Option<Command>) {
    use driftmoor_core::settings::{ClientLayout, DisplayToggle};
    let ((px, py), pw) = (panel_origin(), PANEL_INNER_W);
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let half = (pw - 6.0) / 2.0;
    // Game client layout: the fixed frame, or a view that fills the window.
    for (i, layout) in [ClientLayout::Fixed, ClientLayout::Resizable]
        .into_iter()
        .enumerate()
    {
        let r = Rect::new(px + i as f32 * (half + 6.0), py + 28.0, half, 28.0);
        let on = v.settings.display.layout == layout;
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        centered(layout.label(), r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) && !on {
            *action = Some(Command::SetClientLayout(layout));
        }
    }
    // The overlays in two columns, lit while on (a little tighter than other rows, so the
    // camera options still fit below).
    let top = py + 62.0;
    const PITCH: f32 = 28.0;
    for (i, t) in DisplayToggle::ALL.into_iter().enumerate() {
        let (col, line) = ((i % 2) as f32, (i / 2) as f32);
        let r = Rect::new(
            px + col * (half + 6.0),
            top + line * PITCH,
            half,
            PITCH - 2.0,
        );
        let on = v.settings.display.get(t);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        centered(t.label(), r.x + r.w / 2.0, r.y + 18.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::ToggleDisplay(t));
        }
    }
    // The destination tile's colour: each click steps to the next.
    let lines = DisplayToggle::ALL.len().div_ceil(2) as f32;
    let row = top + lines * PITCH;
    let colour = v.settings.display.destination_colour;
    let label = format!("Destination tile: {}", colour.label());
    let r = Rect::new(px, row, pw, 28.0);
    frame::button(r.x, r.y, r.w, r.h, false, r.contains(mouse));
    let swatch = crate::render::palette::tile_colour(colour);
    draw_rectangle_lines(r.x + 8.0, r.y + 8.0, 12.0, 12.0, 2.0, swatch);
    centered(&label, r.x + r.w / 2.0 + 8.0, r.y + 19.0, 15.0, INK);
    if left_clicked && r.contains(mouse) {
        *action = Some(Command::CycleDestinationColour);
    }
    // "Hide loot under": - and + either side of the threshold.
    let row = row + 32.0;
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
    } // Camera: drag direction and far zoom side by side, then the zoom speed.
    let row = row + 40.0;
    text("Camera", px, row - 2.0, 15.0, HIGHLIGHT);
    let cam = v.settings.camera;
    let pairs = [
        (cam.invert_drag, "Invert drag", Command::ToggleInvertDrag),
        (cam.far_zoom, "Far zoom", Command::ToggleFarZoom),
    ];
    for (i, (on, name, cmd)) in pairs.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (half + 6.0), row + 4.0, half, 28.0);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        let label = format!("{name}: {}", if on { "on" } else { "off" });
        centered(&label, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(cmd);
        }
    }
    let row = row + 36.0;
    let label = format!("Zoom speed: {}", cam.zoom_speed);
    centered(&label, px + pw / 2.0, row + 19.0, 15.0, INK);
    if text_button_small("-", Rect::new(px, row, small, 28.0), input) {
        *action = Some(Command::ZoomSpeed(-1));
    }
    if text_button_small("+", Rect::new(px + pw - small, row, small, 28.0), input) {
        *action = Some(Command::ZoomSpeed(1));
    }
}

/// The Sound page: music on or off, and the music and effect volumes.
fn draw_sound(v: &HudView, input: &Input, action: &mut Option<Command>) {
    let ((px, py), pw) = (panel_origin(), PANEL_INNER_W);
    let r = Rect::new(px, py + 36.0, pw, 28.0);
    let music_on = !v.settings.music_muted;
    frame::button(r.x, r.y, r.w, r.h, music_on, r.contains(input.mouse));
    let label = if music_on { "Music: on" } else { "Music: off" };
    centered(label, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
    if input.left_clicked && r.contains(input.mouse) {
        *action = Some(Command::ToggleMuteMusic);
    }
    let rows = [
        ("Music volume", v.settings.music_volume, true),
        ("Effects volume", v.settings.sfx_volume, false),
    ];
    let small = 34.0;
    for (i, (name, vol, music)) in rows.into_iter().enumerate() {
        let row = py + 72.0 + i as f32 * 52.0;
        text(name, px, row + 12.0, 15.0, HIGHLIGHT);
        let bar = row + 18.0;
        if text_button_small("-", Rect::new(px, bar, small, 28.0), input) {
            *action = Some(Command::Volume(music, -1));
        }
        if text_button_small("+", Rect::new(px + pw - small, bar, small, 28.0), input) {
            *action = Some(Command::Volume(music, 1));
        }
        // One lit block per step.
        let steps = driftmoor_core::settings::VOLUME_STEPS;
        let (x0, x1) = (px + small + 6.0, px + pw - small - 6.0);
        let bw = (x1 - x0) / steps as f32;
        for k in 0..steps {
            let lit = k < vol;
            let c = if lit {
                Color::new(0.85, 0.68, 0.3, 1.0)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.35)
            };
            draw_rectangle(x0 + k as f32 * bw + 1.0, bar + 6.0, bw - 2.0, 16.0, c);
        }
    }
    // Screenshots: F8 any time, and on their own at these moments (lit while on).
    let row = py + 72.0 + 2.0 * 52.0 + 8.0;
    text("Screenshots (F8)", px, row + 12.0, 15.0, HIGHLIGHT);
    let shots = v.settings.auto_shots;
    let third = (pw - 8.0) / 3.0;
    let switches = [
        (shots.level_ups, "Levels"),
        (shots.quests, "Quests"),
        (shots.boss_kills, "Bosses"),
    ];
    for (i, (on, name)) in switches.into_iter().enumerate() {
        let r = Rect::new(px + i as f32 * (third + 4.0), row + 18.0, third, 28.0);
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(input.mouse));
        centered(name, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if input.left_clicked && r.contains(input.mouse) {
            *action = Some(Command::ToggleAutoShot(i as u8));
        }
    }
}

/// The Keys page: every rebindable action and its key in two columns. Click one, then
/// press a key (with or without Shift) to bind it; Backspace unbinds it and Esc keeps it.
/// Below: the WASD camera switch and a reset.
fn draw_keys(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    use crate::input::bindings;
    use driftmoor_core::keybinds::ACTIONS;
    let ((px, py), pw) = (panel_origin(), PANEL_INNER_W);
    if let Some(id) = ui.rebinding {
        if is_key_pressed(KeyCode::Escape) {
            ui.rebinding = None;
        } else if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
            *action = Some(Command::BindKey(id.to_string(), String::new()));
            ui.rebinding = None;
        } else if let Some(key) = bindings::pressed_name() {
            *action = Some(Command::BindKey(id.to_string(), key));
            ui.rebinding = None;
        }
    }
    let binds = &v.settings.keybinds;
    let half = (pw - 6.0) / 2.0;
    let rows = ACTIONS.len().div_ceil(2);
    for (i, (id, label, _)) in ACTIONS.iter().enumerate() {
        let (col, row) = (i / rows, i % rows);
        let r = Rect::new(
            px + col as f32 * (half + 6.0),
            py + 30.0 + row as f32 * 34.0,
            half,
            31.0,
        );
        let waiting = ui.rebinding == Some(*id);
        frame::button(r.x, r.y, r.w, r.h, waiting, r.contains(input.mouse));
        text(label, r.x + 6.0, r.y + 13.0, 13.0, INK);
        let key = binds.key(id);
        let shown = if waiting {
            "press a key..."
        } else if key.is_empty() {
            "-"
        } else {
            key
        };
        text(shown, r.x + 6.0, r.y + 27.0, 13.0, HIGHLIGHT);
        if r.contains(input.mouse) {
            ui.hover_text = format!("Change the key for {label}");
            if input.left_clicked {
                ui.rebinding = if waiting { None } else { Some(id) };
            }
        }
    }
    let row = py + 30.0 + rows as f32 * 34.0 + 4.0;
    let r = Rect::new(px, row, half, 28.0);
    let wasd = binds.wasd_camera;
    frame::button(r.x, r.y, r.w, r.h, wasd, r.contains(input.mouse));
    let label = if wasd {
        "WASD camera: on"
    } else {
        "WASD camera: off"
    };
    centered(label, r.x + r.w / 2.0, r.y + 19.0, 14.0, INK);
    if input.left_clicked && r.contains(input.mouse) {
        *action = Some(Command::ToggleWasdCamera);
    }
    if text_button_small(
        "Reset keys",
        Rect::new(px + half + 6.0, row, half, 28.0),
        input,
    ) {
        *action = Some(Command::ResetKeys);
        ui.rebinding = None;
    }
}
