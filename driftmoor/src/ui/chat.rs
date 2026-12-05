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
    for (i, msg) in visible[visible.len().saturating_sub(lines)..]
        .iter()
        .enumerate()
    {
        let y = CHAT_Y + 18.0 + i as f32 * 19.0;
        if let Some(sender) = &msg.sender {
            let head = format!("{}: ", sender);
            text(&head, CHAT_X + 8.0, y, 16.0, INK);
            let w = measure_text(&head, None, 16, 1.0).width;
            let col = if msg.is_trade {
                Color::new(0.95, 0.55, 0.95, 1.0)
            } else {
                Color::new(0.55, 0.8, 1.0, 1.0)
            };
            text(&msg.text, CHAT_X + 8.0 + w, y, 16.0, col);
        } else {
            text(
                &msg.text,
                CHAT_X + 8.0,
                y,
                16.0,
                Color::new(0.85, 0.88, 0.8, 1.0),
            );
        }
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
