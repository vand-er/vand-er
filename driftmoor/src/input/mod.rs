//! Mouse and keys to Commands and view changes: hotkeys, chat, camera control and the
//! right-click menu over the world.

pub(crate) mod bindings;
pub(crate) mod chat;
pub(crate) mod keys;
pub(crate) mod menus;

use crate::GameState;
use macroquad::prelude::*;

/// All keyboard and mouse handling for one frame, before the world is drawn.
pub(crate) fn handle(state: &mut GameState, dt: f32) {
    keys::hotkeys(state);
    if !state.ui.bank_open {
        state.ui.bank_search = None;
    }
    let map_search = (state.ui.world_map.as_mut()).and_then(|m| m.search.as_mut());
    if let Some(query) = state.ui.bank_search.as_mut().or(map_search) {
        // Typing in the bank or world map search box; Enter does not open the chat.
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && query.len() < 30 {
                query.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            query.pop();
        }
    } else if is_key_pressed(KeyCode::Enter) {
        chat::enter_pressed(state);
    } else if state.ui.typing_chat {
        chat::type_chars(state);
    } else {
        // With direct chat on, keys type into the chat line, except while the Make menu
        // takes Space and the digits.
        if state.settings.direct_chat && state.ui.make_menu.is_none() {
            chat::type_chars(state);
        }
        keys::camera_keys(state, dt);
    }
    keys::mouse_camera(state, dt);
}

/// Applies a command from a click, noting whether Ctrl was held so a walk runs (or walks)
/// that once against the run setting.
pub(crate) fn apply_click(state: &mut GameState, cmd: crate::sim::command::Command) {
    if cmd.starts_walk() {
        state.run_invert = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    }
    state.apply_command(cmd);
}
