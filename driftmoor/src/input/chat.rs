//! Typing in the chat box and sending a line.

use crate::sim::command::Command;
use crate::types::{ChatMessage, Skill};
use crate::{GameState, tools};
use macroquad::prelude::*;

/// Enter opens the chat box, or sends what was typed (a creative-mode command, or a chat
/// line that nearby bots may answer). With direct chat on, the line is always open.
pub(crate) fn enter_pressed(state: &mut GameState) {
    if let Some(tile) = state.ui.labelling_tile.take() {
        // Typing a tile marker's label, not chat.
        let text = std::mem::take(&mut state.ui.chat_input);
        state.ui.typing_chat = false;
        state.apply_command(Command::LabelTile(tile, text));
        return;
    }
    if state.ui.typing_chat || state.settings.direct_chat {
        let text = state.ui.chat_input.trim().to_string();
        if let Some(pattern) = text.strip_prefix("!tag ") {
            // Highlight monsters by name pattern, as in "!tag gob*".
            state.apply_command(Command::TagNpcPattern(pattern.to_string()));
            state.ui.chat_input.clear();
            state.ui.typing_chat = false;
            return;
        }
        if state.creative && tools::creative::chat_command(state, &text) {
            // A creative-mode command, not chat.
        } else if !text.is_empty() {
            state.player_overhead = Some((text.clone(), 7));
            state.chat_log.push(ChatMessage {
                sender: Some(state.profile.clone()),
                text: driftmoor_core::chat_effects::strip(&text).to_string(),
                is_trade: text.to_lowercase().contains("selling")
                    || text.to_lowercase().contains("buying"),
                is_game: false,
                ..Default::default()
            });
            // A `!` command gets its answer as a game message.
            if let Some(answer) = state.chat_command(&text) {
                state.log_game(answer);
            }
            let lower = text.to_lowercase();
            if lower.contains("wc lvl")
                || lower.contains("fish lvl")
                || lower.contains("mining lvl")
            {
                for bot in &mut state.bots {
                    if bot.pos.chebyshev_distance(state.player_pos) <= 14 {
                        let lvl = if lower.contains("wc") {
                            bot.skills.get_level(Skill::Woodcutting)
                        } else if lower.contains("fish") {
                            bot.skills.get_level(Skill::Fishing)
                        } else {
                            bot.skills.get_level(Skill::Mining)
                        };
                        bot.say(&format!("{}", lvl), &mut state.chat_log, false);
                        break;
                    }
                }
            }
        }
        state.ui.chat_input.clear();
        state.ui.typing_chat = false;
    } else {
        state.ui.typing_chat = true;
    }
}

/// Adds typed characters to the chat box.
pub(crate) fn type_chars(state: &mut GameState) {
    while let Some(c) = get_char_pressed() {
        if !c.is_control() && state.ui.chat_input.len() < 75 {
            state.ui.chat_input.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        state.ui.chat_input.pop();
    }
}
