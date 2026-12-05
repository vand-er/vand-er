//! Trading with a bot.

use super::*;

/// The trade window with a bot.
pub(super) fn draw_trade(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    trade: &crate::trade::TradeSession,
) {
    let HudView { models, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (bw, bh) = (560.0, 360.0);
    let (bx, by, close) = modal(
        &format!("Trading with {}", trade.bot_name),
        bw,
        bh,
        mouse,
        left_clicked,
    );
    if close {
        *action = Some(Command::TradeDecline);
    }
    for (side, (title, items, x)) in [
        ("Your offer", &trade.player_offer, bx + 10.0),
        (
            &*format!("{}'s offer", trade.bot_name),
            &trade.bot_offer,
            bx + 286.0,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        draw_rectangle(x, by + 8.0, 264.0, 230.0, SLATE_DARK);
        draw_rectangle_lines(x, by + 8.0, 264.0, 230.0, 1.5, BRASS_DARK);
        text(title, x + 6.0, by + 26.0, 16.0, HIGHLIGHT);
        for (i, st) in items.iter().enumerate() {
            let cx = x + 6.0 + (i % 5) as f32 * 51.0;
            let cy = by + 34.0 + (i / 5) as f32 * 51.0;
            item_cell(models, *st, cx, cy, 46.0);
            if Rect::new(cx, cy, 46.0, 46.0).contains(mouse) {
                ui.hover_text = format!("{} x{}", st.id.def().name, st.amount);
            }
        }
        if side == 0 && items.is_empty() {
            text(
                "Click items in your inventory to offer them.",
                x + 6.0,
                by + 60.0,
                13.0,
                INK,
            );
        }
    }
    let status = if trade.bot_accepted {
        format!("{} has accepted.", trade.bot_name)
    } else {
        format!("{} wants a fair price.", trade.bot_name)
    };
    text(
        &status,
        bx + 10.0,
        by + 262.0,
        16.0,
        if trade.bot_accepted {
            Color::new(0.4, 1.0, 0.45, 1.0)
        } else {
            HIGHLIGHT
        },
    );
    let (y, green, red) = (
        by + 280.0,
        Color::new(0.5, 1.0, 0.5, 1.0),
        Color::new(1.0, 0.5, 0.45, 1.0),
    );
    if text_button(
        "Accept",
        Rect::new(bx + 120.0, y, 140.0, 36.0),
        green,
        input,
    ) {
        *action = Some(Command::TradeAccept);
    }
    if text_button("Decline", Rect::new(bx + 300.0, y, 140.0, 36.0), red, input) {
        *action = Some(Command::TradeDecline);
    }
}
