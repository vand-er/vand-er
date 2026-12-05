//! Mouse and keys to Commands and view changes: hotkeys, chat, camera control and the
//! right-click menu over the world.

pub(crate) mod chat;
pub(crate) mod keys;
pub(crate) mod menus;

use crate::GameState;
use macroquad::prelude::*;

/// All keyboard and mouse handling for one frame, before the world is drawn.
pub(crate) fn handle(state: &mut GameState, dt: f32) {
    keys::hotkeys(state);
    if is_key_pressed(KeyCode::Enter) {
        chat::enter_pressed(state);
    } else if state.ui.typing_chat {
        chat::type_chars(state);
    } else {
        keys::camera_keys(state, dt);
    }
    keys::mouse_camera(state, dt);
}
