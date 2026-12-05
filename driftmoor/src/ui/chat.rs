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
        chat_log, settings, ..
    } = *v;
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
    let slot_w = (VIEW_X * 2.0 + VIEW_W) / filters.len() as f32;
    for (i, f) in filters.iter().enumerate() {
        let r = Rect::new(2.0 + i as f32 * slot_w, FILTER_Y, slot_w - 4.0, FILTER_H);
        let Some((f, name)) = f else {
            continue;
        };
        frame::button(r.x, r.y, r.w, r.h, shown == *f, r.contains(mouse));
        centered(name, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::SetChatFilter(*f));
        }
    }
    let fy = CHAT_Y + CHAT_H - 22.0;
    let visible: Vec<&ChatMessage> = chat_log
        .iter()
        .filter(|m| match shown {
            ChatFilter::All => true,
            ChatFilter::Game => m.sender.is_none(),
            ChatFilter::Public => m.sender.is_some() && !m.is_trade,
            ChatFilter::Trade => m.is_trade,
        })
        .collect();
    let lines = 7;
    // The wheel scrolls back through the log while the mouse is over the chat box.
    if Rect::new(CHAT_X, CHAT_Y, CHAT_W, CHAT_H).contains(mouse) {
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
        let mut msg_lines = wrap_message(msg, width);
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
        let y = CHAT_Y + 18.0 + (i + lines - shown_lines.len()) as f32 * 19.0;
        let mut x = CHAT_X + 8.0;
        if let Some(head) = &line.head {
            text(head, x, y, 16.0, INK);
            x += measure_text(head, None, 16, 1.0).width;
        }
        text(&line.text, x, y, 16.0, line.col);
    }
    if ui.chat_scroll > 0 {
        let note = format!(
            "Scrolled back {} lines (wheel down for newest)",
            ui.chat_scroll
        );
        let w = measure_text(&note, None, 14, 1.0).width;
        let (nx, ny) = (CHAT_X + CHAT_W - w - 12.0, CHAT_Y + 4.0);
        draw_rectangle(nx - 4.0, ny, w + 8.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.55));
        text(&note, nx, ny + 13.0, 14.0, HIGHLIGHT);
    }
    draw_line(
        CHAT_X + 4.0,
        fy - 6.0,
        CHAT_X + CHAT_W - 4.0,
        fy - 6.0,
        1.0,
        BRASS_DARK,
    );
    let prompt = if ui.typing_chat {
        format!("You: {}*", ui.chat_input)
    } else {
        "You: (press Enter to chat)".to_string()
    };
    text(
        &prompt,
        CHAT_X + 8.0,
        fy + 16.0,
        16.0,
        if ui.typing_chat {
            Color::new(0.55, 0.8, 1.0, 1.0)
        } else {
            Color::new(0.65, 0.68, 0.62, 1.0)
        },
    );
}

/// One wrapped line of chat: the sender's name on the first line only.
struct ChatLine {
    head: Option<String>,
    text: String,
    col: Color,
}

/// Splits a message into lines that fit `width`, breaking between words (a word too long
/// for a line is broken where it must be).
fn wrap_message(msg: &ChatMessage, width: f32) -> Vec<ChatLine> {
    let head = msg.sender.as_ref().map(|s| format!("{s}: "));
    let col = match (&msg.sender, msg.is_trade) {
        (Some(_), true) => Color::new(0.95, 0.55, 0.95, 1.0),
        (Some(_), false) => Color::new(0.55, 0.8, 1.0, 1.0),
        (None, _) => Color::new(0.85, 0.88, 0.8, 1.0),
    };
    let fits = |s: &str, room: f32| measure_text(s, None, 16, 1.0).width <= room;
    let mut room = width
        - head
            .as_ref()
            .map_or(0.0, |h| measure_text(h, None, 16, 1.0).width);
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
