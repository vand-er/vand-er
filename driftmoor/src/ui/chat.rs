//! The chat box.

use super::*;

/// The chat box: filter buttons, the last lines of the log and the typing prompt.
pub(super) fn draw_chat(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView {
        chat_log,
        settings,
        player_name: name,
        ..
    } = *v;
    let direct_chat = settings.direct_chat;
    let shown = settings.chat_filter;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    // Filter buttons in a row of eight slots under the chat; unused slots stay plain wood.
    let filters: [Option<(ChatFilter, &str)>; 8] = [
        Some((ChatFilter::All, "All")),
        Some((ChatFilter::Game, "Game")),
        Some((ChatFilter::Public, "Public")),
        None,
        None,
        None,
        Some((ChatFilter::Trade, "Trade")),
        None,
    ];
    let l = frame::layout();
    let row = l.filter_row();
    let slot_w = l.filter_row_w() / filters.len() as f32;
    for (i, f) in filters.iter().enumerate() {
        let r = Rect::new(row.x + i as f32 * slot_w, row.y, slot_w - 4.0, FILTER_H);
        let Some((f, name)) = f else {
            continue;
        };
        frame::button(r.x, r.y, r.w, r.h, shown == *f, r.contains(mouse));
        if *f == ChatFilter::Game {
            // The game filter's mode sits under the name: green on, yellow filtered, red off.
            let mode = settings.game_filter;
            let col = match mode {
                GameFilter::On => Color::new(0.35, 0.95, 0.35, 1.0),
                GameFilter::Filtered => Color::new(1.0, 0.9, 0.3, 1.0),
                GameFilter::Off => Color::new(1.0, 0.35, 0.3, 1.0),
            };
            centered(name, r.x + r.w / 2.0, r.y + 13.0, 14.0, INK);
            centered(mode.label(), r.x + r.w / 2.0, r.y + 25.0, 12.0, col);
            if r.contains(mouse) {
                ui.hover_text = "Game: click again to cycle on / filtered / off".to_string();
            }
        } else {
            centered(name, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        }
        if left_clicked && r.contains(mouse) {
            // Clicking the shown Game tab again steps its filter.
            *action = Some(if *f == ChatFilter::Game && shown == ChatFilter::Game {
                Command::CycleGameFilter
            } else {
                Command::SetChatFilter(*f)
            });
        }
    }
    // A clock button turns chat timestamps on and off.
    let r = Rect::new(row.x + 5.0 * slot_w, row.y, slot_w - 4.0, FILTER_H);
    frame::button(
        r.x,
        r.y,
        r.w,
        r.h,
        settings.chat_timestamps,
        r.contains(mouse),
    );
    centered("Times", r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
    if r.contains(mouse) {
        ui.hover_text = "Toggle chat timestamps".to_string();
        if left_clicked {
            *action = Some(Command::ToggleChatTimestamps);
        }
    }
    let (chat_x, chat_y) = (l.chat_x(), l.chat_y());
    let fy = chat_y + CHAT_H - 22.0;
    let visible: Vec<&ChatMessage> = chat_log
        .iter()
        .filter(|m| match shown {
            ChatFilter::All => m.sender.is_some() || settings.game_filter.shows(m.spam),
            ChatFilter::Game => m.sender.is_none() && settings.game_filter.shows(m.spam),
            ChatFilter::Public => m.sender.is_some() && !m.is_trade,
            ChatFilter::Trade => m.is_trade,
        })
        .collect();
    let lines = 7;
    // The wheel scrolls back through the log while the mouse is over the chat box.
    if l.chat().contains(mouse) {
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            ui.chat_scroll += 1;
        } else if wheel < 0.0 {
            ui.chat_scroll = ui.chat_scroll.saturating_sub(1);
        }
    }
    // Wrap from the newest message back, only as far as the view needs.
    let width = CHAT_W - 20.0;
    let mut wrapped: Vec<ChatLine> = Vec::new();
    let mut all_wrapped = true;
    for msg in visible.iter().rev() {
        if wrapped.len() >= lines + ui.chat_scroll {
            all_wrapped = false;
            break;
        }
        let mut msg_lines = wrap_message(msg, width, settings.chat_timestamps);
        msg_lines.reverse();
        wrapped.extend(msg_lines);
    }
    let max_scroll = if all_wrapped {
        wrapped.len().saturating_sub(lines)
    } else {
        usize::MAX
    };
    ui.chat_scroll = ui.chat_scroll.min(max_scroll);
    let shown_lines: Vec<&ChatLine> = wrapped.iter().skip(ui.chat_scroll).take(lines).collect();
    for (i, line) in shown_lines.iter().rev().enumerate() {
        let y = chat_y + 18.0 + (i + lines - shown_lines.len()) as f32 * 19.0;
        let mut x = chat_x + 8.0;
        if let Some(head) = &line.head {
            text(head, x, y, 16.0, INK);
            x += measure(head, 16.0);
        }
        text(&line.text, x, y, 16.0, line.col);
    }
    if ui.chat_scroll > 0 {
        let note = format!(
            "Scrolled back {} lines (wheel down for newest)",
            ui.chat_scroll
        );
        let w = measure(&note, 14.0);
        let (nx, ny) = (chat_x + CHAT_W - w - 12.0, chat_y + 4.0);
        draw_rectangle(nx - 4.0, ny, w + 8.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.55));
        text(&note, nx, ny + 13.0, 14.0, HIGHLIGHT);
    }
    draw_line(
        chat_x + 4.0,
        fy - 6.0,
        chat_x + CHAT_W - 4.0,
        fy - 6.0,
        1.0,
        BRASS_DARK,
    );
    let prompt = if ui.labelling_tile.is_some() {
        format!("Tile label: {}*", ui.chat_input)
    } else {
        chat_prompt(name, &ui.chat_input, ui.typing_chat || direct_chat)
    };
    text(
        &prompt,
        chat_x + 8.0,
        fy + 16.0,
        16.0,
        if ui.typing_chat || direct_chat {
            Color::new(0.55, 0.8, 1.0, 1.0)
        } else {
            Color::new(0.65, 0.68, 0.62, 1.0)
        },
    );
}

/// The chat input line: the player's name, then what is being typed and a cursor, or how
/// to start typing.
fn chat_prompt(name: &str, input: &str, open: bool) -> String {
    if open {
        format!("{name}: {input}*")
    } else {
        format!("{name}: (press Enter to chat)")
    }
}

/// One wrapped line of chat: the sender's name on the first line only.
struct ChatLine {
    head: Option<String>,
    text: String,
    col: Color,
}

/// Splits a message into lines that fit `width`, breaking between words (a word too long
/// for a line is broken where it must be).
fn wrap_message(msg: &ChatMessage, width: f32, stamp: bool) -> Vec<ChatLine> {
    // With timestamps on, the play time it was said at leads the line: [h:mm].
    let time = match msg.tick.filter(|_| stamp) {
        Some(t) => {
            let mins = t * 600 / 60_000;
            format!("[{}:{:02}] ", mins / 60, mins % 60)
        }
        None => String::new(),
    };
    let head = match &msg.sender {
        Some(s) => Some(format!("{time}{s}: ")),
        None if !time.is_empty() => Some(time),
        None => None,
    };
    let col = match (&msg.sender, msg.is_trade) {
        (Some(_), true) => Color::new(0.95, 0.55, 0.95, 1.0),
        (Some(_), false) => Color::new(0.55, 0.8, 1.0, 1.0),
        (None, _) => Color::new(0.85, 0.88, 0.8, 1.0),
    };
    let fits = |s: &str, room: f32| measure(s, 16.0) <= room;
    let mut room = width - head.as_ref().map_or(0.0, |h| measure(h, 16.0));
    let mut out: Vec<ChatLine> = Vec::new();
    let mut current = String::new();
    for word in msg.text.split(' ') {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if fits(&candidate, room) {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            out.push(ChatLine {
                head: None,
                text: std::mem::take(&mut current),
                col,
            });
            room = width;
        }
        // A word wider than a whole line is cut into pieces.
        let mut rest = word;
        while !fits(rest, room) {
            let first = rest.chars().next().map_or(rest.len(), char::len_utf8);
            let mut cut = rest.len();
            while cut > first && !fits(&rest[..cut], room) {
                cut = rest[..cut]
                    .char_indices()
                    .last()
                    .map_or(first, |(i, _)| i.max(first));
            }
            out.push(ChatLine {
                head: None,
                text: rest[..cut].to_string(),
                col,
            });
            room = width;
            rest = &rest[cut..];
        }
        current = rest.to_string();
    }
    out.push(ChatLine {
        head: None,
        text: current,
        col,
    });
    out[0].head = head;
    out
}

/// The level-up dialog's headline, in Driftmoor's own words.
fn level_up_headline(skill: Skill) -> String {
    format!("Well earned! Your {} skill has grown.", skill.name())
}

/// The level-up message over the chat box, until the next click.
/// https://oldschool.runescape.wiki/w/Level_up
pub(super) fn draw_level_up(skill: Skill, lvl: u32) {
    let chat = frame::layout().chat();
    let (x, y, w, h) = (chat.x + 4.0, chat.y + 4.0, CHAT_W - 8.0, CHAT_H - 8.0);
    draw_rectangle(x, y, w, h, Color::new(0.87, 0.80, 0.62, 1.0));
    let blue = Color::new(0.05, 0.10, 0.55, 1.0);
    let ink = Color::new(0.10, 0.07, 0.03, 1.0);
    let line = |t: &str, ty: f32, size: f32, c: Color| {
        crate::render::text::centred(t, x + w / 2.0, y + ty, size, c);
    };
    line(&level_up_headline(skill), h * 0.34, 20.0, blue);
    line(
        &format!("Your {} level is now {lvl}.", skill.name()),
        h * 0.56,
        18.0,
        ink,
    );
    line("Click here to continue", h * 0.84, 16.0, blue);
}

#[cfg(test)]
mod tests {
    use super::{Skill, chat_prompt, level_up_headline};

    #[test]
    fn the_level_up_headline_is_our_own() {
        let h = level_up_headline(Skill::Attack);
        assert_eq!(h, "Well earned! Your Attack skill has grown.");
        assert!(!h.contains("Congratulations") && !h.contains("advanced"));
    }

    #[test]
    fn the_prompt_names_the_player() {
        assert_eq!(
            chat_prompt("Rowan", "", false),
            "Rowan: (press Enter to chat)"
        );
        assert_eq!(chat_prompt("Rowan", "hi", true), "Rowan: hi*");
    }
}
