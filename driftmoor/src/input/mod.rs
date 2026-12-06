//! Mouse and keys to Commands and view changes: hotkeys, chat, camera control and the
//! right-click menu over the world.

pub(crate) mod bindings;
pub(crate) mod chat;
pub(crate) mod keys;
pub(crate) mod menus;

use crate::GameState;
use crate::sim::command::Command;
use macroquad::prelude::*;

/// All keyboard and mouse handling for one frame, before the world is drawn.
pub(crate) fn handle(state: &mut GameState, dt: f32) {
    keys::hotkeys(state);
    if !state.ui.bank_open {
        state.ui.bank_search = None;
        state.ui.bank_x = None;
    }
    if !state.ui.market_open {
        state.ui.market_buy.close();
    }
    let map_search = (state.ui.world_map.as_mut()).and_then(|m| m.search.as_mut());
    if let Some((target, typed)) = state.ui.bank_x.as_mut() {
        // The bank's X amount: digits, with k (thousands) or m (millions) at the end.
        type_into(typed, 12, |c| c.is_ascii_digit() || "kmKM".contains(c));
        if is_key_pressed(KeyCode::Enter) {
            let target = *target;
            match driftmoor_core::buy_offer::parse_amount(typed) {
                Some(n) => state.apply_command(Command::BankEnterX(target, n)),
                None => state.ui.bank_x = None,
            }
        }
    } else if let Some(query) = state.ui.bank_search.as_mut().or(map_search) {
        // Typing in the bank or world map search box; Enter does not open the chat.
        type_into(query, 30, |c| !c.is_control());
    } else if let Some((text, number)) = state.ui.market_buy.text_box() {
        // The Trading Post's item search, or a typed quantity or price ("25k" works).
        if number {
            type_into(text, 12, |c| c.is_ascii_digit() || "kmKM".contains(c));
        } else {
            type_into(text, 30, |c| !c.is_control());
        }
        if is_key_pressed(KeyCode::Enter) {
            state.ui.market_buy.enter();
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

/// Types this frame's characters that `allow` takes into a text box, up to `max` long;
/// Backspace takes the last one off.
fn type_into(text: &mut String, max: usize, allow: impl Fn(char) -> bool) {
    while let Some(c) = get_char_pressed() {
        if allow(c) && text.len() < max {
            text.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        text.pop();
    }
}

/// Applies a command from a click, noting whether Ctrl was held so a walk runs (or walks)
/// that once against the run setting.
pub(crate) fn apply_click(state: &mut GameState, cmd: crate::sim::command::Command) {
    if cmd.starts_walk() {
        state.run_invert = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    }
    state.apply_command(cmd);
}
