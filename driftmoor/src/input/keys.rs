//! Hotkeys and camera control.

use crate::sim::command::Command;
use crate::ui::{self, in_game_view};
use crate::{GameState, render, types};
use macroquad::prelude::*;

/// A letter hotkey and the F-key that always does the same: the letter works only while
/// keys aren't typing (with direct chat on, they always are).
fn hotkey(state: &GameState, letter: KeyCode, f_key: KeyCode) -> bool {
    is_key_pressed(f_key)
        || (!state.ui.typing() && !state.settings.direct_chat && is_key_pressed(letter))
}

/// Save, load, help, Escape, run, map, mute and the leaderboard.
pub(crate) fn hotkeys(state: &mut GameState) {
    if is_key_pressed(KeyCode::F5) {
        state.apply_command(Command::SaveGame);
    }
    if is_key_pressed(KeyCode::F9) {
        state.apply_command(Command::LoadGame);
    }
    if is_key_pressed(KeyCode::F8) {
        state.ui.screenshot_due = Some("");
    }
    if is_key_pressed(KeyCode::F1) {
        state.help.toggle_controls();
    }
    if is_key_pressed(KeyCode::Escape) {
        // Close the topmost thing: a menu, a help window, the map, then other windows.
        let closed = state.ui.context_menu.take().is_some()
            || state.ui.bank_search.take().is_some()
            || state.help.close_top()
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
    if hotkey(state, KeyCode::R, KeyCode::F2) {
        state.apply_command(Command::ToggleRun);
    }
    if hotkey(state, KeyCode::W, KeyCode::F3) {
        ui::WorldMapView::toggle(&mut state.ui.world_map, state.player_pos);
    }
    if hotkey(state, KeyCode::F, KeyCode::F4) {
        // On the world map: the whole continent at once, and back.
        let home = vec2(
            state.player_pos.x as f32,
            state.player_pos.y.min(types::SURFACE_H - 1) as f32,
        );
        if let Some(map) = &mut state.ui.world_map {
            map.toggle_whole(home);
        }
    }
    if hotkey(state, KeyCode::M, KeyCode::F6) {
        state.apply_command(Command::ToggleMuteMusic);
    }
    if hotkey(state, KeyCode::H, KeyCode::F7) {
        state.apply_command(Command::ToggleLeaderboard);
    }
}

/// Arrow keys turn and tilt the camera; +/- and Page Up/Down zoom.
pub(crate) fn camera_keys(state: &mut GameState, dt: f32) {
    if is_key_down(KeyCode::Left) {
        state.cam_yaw -= 1.8 * dt;
    }
    if is_key_down(KeyCode::Right) {
        state.cam_yaw += 1.8 * dt;
    }
    if is_key_down(KeyCode::Up) {
        state.cam_pitch = render::camera::clamp_pitch(state.cam_pitch + 1.2 * dt);
    }
    if is_key_down(KeyCode::Down) {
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
