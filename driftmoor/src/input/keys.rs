//! Hotkeys and camera control.

use crate::sim::command::Command;
use crate::ui::{self, in_game_view};
use crate::{GameState, render, types};
use macroquad::prelude::*;

/// A rebindable key (Settings > Keys), or the fixed letter that does the same while keys
/// aren't typing (with direct chat on, they always are).
fn hotkey(state: &GameState, id: &str, letter: Option<KeyCode>) -> bool {
    super::bindings::pressed(&state.settings.keybinds, id)
        || letter
            .is_some_and(|l| !state.ui.typing() && !state.settings.direct_chat && is_key_pressed(l))
}

/// Save, load, help, screenshots, Escape, run, map, mute, the leaderboard and the tabs.
pub(crate) fn hotkeys(state: &mut GameState) {
    if state.ui.rebinding.is_some() {
        // The Keys page takes the next key.
        return;
    }
    if hotkey(state, "save", None) {
        state.apply_command(Command::SaveGame);
    }
    if hotkey(state, "load", None) {
        state.apply_command(Command::LoadGame);
    }
    if hotkey(state, "screenshot", None) {
        state.ui.screenshot_due = Some("");
    }
    if hotkey(state, "help", None) {
        state.help.toggle_controls();
    }
    for (id, tab) in super::bindings::TABS {
        if hotkey(state, id, None) {
            state.ui.active_tab = tab;
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        // Close the topmost thing: a menu, a help window, the map, then other windows.
        let closed = state.ui.context_menu.take().is_some()
            || state.ui.bank_x.take().is_some()
            || state.ui.bank_search.take().is_some()
            || state.ui.market_buy.escape()
            || state.help.close_top()
            || (state.ui.world_map.as_mut()).is_some_and(|m| m.search.take().is_some())
            || state.ui.world_map.take().is_some();
        if closed {
            // That was the topmost thing.
        } else if state.ui.typing_chat || !state.ui.chat_input.is_empty() {
            state.ui.typing_chat = false;
            state.ui.labelling_tile = None;
            state.ui.chat_input.clear();
        } else {
            state.close_windows();
        }
    }
    if hotkey(state, "run", Some(KeyCode::R)) {
        state.apply_command(Command::ToggleRun);
    }
    // With the WASD camera on, W turns the camera instead.
    let map_letter = (!state.settings.keybinds.wasd_camera).then_some(KeyCode::W);
    if hotkey(state, "map", map_letter) {
        ui::WorldMapView::toggle(&mut state.ui.world_map, state.player_pos);
    }
    if is_key_pressed(KeyCode::F4)
        || (!state.ui.typing() && !state.settings.direct_chat && is_key_pressed(KeyCode::F))
    {
        // On the world map: the whole continent at once, and back.
        let home = vec2(
            state.player_pos.x as f32,
            state.player_pos.y.min(types::SURFACE_H - 1) as f32,
        );
        if let Some(map) = &mut state.ui.world_map {
            map.toggle_whole(home);
        }
    }
    if hotkey(state, "music", Some(KeyCode::M)) {
        state.apply_command(Command::ToggleMuteMusic);
    }
    if hotkey(state, "leaderboard", Some(KeyCode::H)) {
        state.apply_command(Command::ToggleLeaderboard);
    }
}

/// Arrow keys (and W, A, S, D with the WASD camera on) turn and tilt the camera; +/- and
/// Page Up/Down zoom.
pub(crate) fn camera_keys(state: &mut GameState, dt: f32) {
    let wasd = state.settings.keybinds.wasd_camera
        && !state.settings.direct_chat
        && state.ui.rebinding.is_none();
    let held =
        |arrow: KeyCode, letter: KeyCode| is_key_down(arrow) || (wasd && is_key_down(letter));
    if held(KeyCode::Left, KeyCode::A) {
        state.cam_yaw -= 1.8 * dt;
    }
    if held(KeyCode::Right, KeyCode::D) {
        state.cam_yaw += 1.8 * dt;
    }
    if held(KeyCode::Up, KeyCode::W) {
        state.cam_pitch = render::camera::clamp_pitch(state.cam_pitch + 1.2 * dt);
    }
    if held(KeyCode::Down, KeyCode::S) {
        state.cam_pitch = render::camera::clamp_pitch(state.cam_pitch - 1.2 * dt);
    }
    // Keyboard zoom: +/- or Page Up/Down, held for a steady glide.
    let zoom_in =
        is_key_down(KeyCode::Equal) || is_key_down(KeyCode::KpAdd) || is_key_down(KeyCode::PageUp);
    let zoom_out = is_key_down(KeyCode::Minus)
        || is_key_down(KeyCode::KpSubtract)
        || is_key_down(KeyCode::PageDown);
    if zoom_in != zoom_out {
        let notches = if zoom_in { 8.0 * dt } else { -8.0 * dt };
        state.cam_dist_target =
            render::camera::zoom_target(state.cam_dist_target, notches, &state.settings.camera);
    }
}

/// Mouse camera: the wheel zooms and a middle-button drag turns and tilts,
/// but only over the open 3D view (scrolling a panel or window never zooms).
pub(crate) fn mouse_camera(state: &mut GameState, dt: f32) {
    let mouse = Vec2::from(mouse_position());
    let view_free = in_game_view(mouse.x, mouse.y)
        && !state.ui.bank_open
        && !state.ui.shop_open
        && !state.ui.market_open
        && state.ui.slayer_rewards.is_none()
        && !state.ui.leaderboard_open
        && state.ui.world_map.is_none()
        && state.ui.quest_journal.is_none()
        && state.ui.skill_guide.is_none()
        && state.active_trade.is_none()
        && state.ui.context_menu.is_none()
        && !state.help.blocks_mouse(mouse);
    let wheel = mouse_wheel().1;
    if view_free && wheel.abs() > 0.01 {
        // Some platforms report whole notches, others pixels: keep one step per event.
        state.cam_dist_target = render::camera::zoom_target(
            state.cam_dist_target,
            wheel.signum(),
            &state.settings.camera,
        );
    }
    if is_mouse_button_pressed(MouseButton::Middle) && view_free {
        state.cam_drag_from = Some(mouse);
    }
    // End the drag when the button is up, or when the cursor has left the
    // window (a release out there may never reach us, which left it stuck).
    let in_window =
        mouse.x >= 0.0 && mouse.y >= 0.0 && mouse.x < screen_width() && mouse.y < screen_height();
    if !is_mouse_button_down(MouseButton::Middle) || !in_window {
        state.cam_drag_from = None;
    }
    if let Some(from) = state.cam_drag_from {
        let d = mouse - from;
        (state.cam_yaw, state.cam_pitch) = render::camera::drag_rotate(
            state.cam_yaw,
            state.cam_pitch,
            d.x,
            d.y,
            &state.settings.camera,
        );
        state.cam_drag_from = Some(mouse);
    }
    state.cam_dist = render::camera::ease_dist(state.cam_dist, state.cam_dist_target, dt);
}
