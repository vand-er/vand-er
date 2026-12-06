//! Trading with a bot: the offer screen (take items back, see what each side is worth),
//! then a second screen that lists the whole deal to confirm.

use super::*;

/// The trade window with a bot.
pub(super) fn draw_trade(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    trade: &crate::trade::TradeSession,
) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (bw, bh) = (560.0, 360.0);
    let title = if trade.confirming {
        format!("Trading with {}: check the deal", trade.bot_name)
    } else {
        format!("Trading with {}", trade.bot_name)
    };
    let (bx, by, close) = modal(&title, bw, bh, mouse, left_clicked);
    if close {
        *action = Some(Command::TradeDecline);
    }
    let (mine, theirs) = trade.values();
    if trade.confirming {
        draw_confirm(trade, bx, by);
    } else {
        draw_offers(ui, v, input, action, trade, bx, by, (mine, theirs));
    }
    let status = if trade.confirming {
        "Are you sure you want to make this trade?".to_string()
    } else if trade.bot_accepted {
        format!("{} has accepted.", trade.bot_name)
    } else {
        format!(
            "{} wants a fair price: {} gp more.",
            trade.bot_name,
            commas(theirs.saturating_sub(mine) as u64)
        )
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

/// The first screen: both offers side by side with their values. Left-click one of your
/// items to take one back; right-click for more.
#[allow(clippy::too_many_arguments)]
fn draw_offers(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    trade: &crate::trade::TradeSession,
    bx: f32,
    by: f32,
    (mine, theirs): (u32, u32),
) {
    let HudView { models, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        menu_open,
        ..
    } = *input;
    for (side, (title, items, x, value)) in [
        (
            "Your offer".to_string(),
            &trade.player_offer,
            bx + 10.0,
            mine,
        ),
        (
            format!("{}'s offer", trade.bot_name),
            &trade.bot_offer,
            bx + 286.0,
            theirs,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        draw_rectangle(x, by + 8.0, 264.0, 230.0, SLATE_DARK);
        draw_rectangle_lines(x, by + 8.0, 264.0, 230.0, 1.5, BRASS_DARK);
        // The value goes right; a long trader's name drops "Value:" and is then cut.
        let gp = format!("{} gp", commas(value as u64));
        let long = format!("Value: {gp}");
        let room = |w: &str| 252.0 - 10.0 - measure(w, 14.0);
        let worth = if measure(&title, 16.0) <= room(&long) {
            long
        } else {
            gp
        };
        text(
            &fit(&title, 16.0, room(&worth)),
            x + 6.0,
            by + 26.0,
            16.0,
            HIGHLIGHT,
        );
        text(
            &worth,
            x + 258.0 - measure(&worth, 14.0),
            by + 26.0,
            14.0,
            INK,
        );
        for (i, st) in items.iter().enumerate() {
            let cx = x + 6.0 + (i % 5) as f32 * 51.0;
            let cy = by + 34.0 + (i / 5) as f32 * 51.0;
            item_cell(models, *st, cx, cy, 46.0);
            if !Rect::new(cx, cy, 46.0, 46.0).contains(mouse) {
                continue;
            }
            let name = st.id.def().name;
            if side == 1 {
                ui.hover_text = format!("{name} x{}", st.amount);
                continue;
            }
            draw_rectangle(cx, cy, 46.0, 46.0, Color::new(1.0, 1.0, 1.0, 0.08));
            ui.hover_text = format!("Remove {name} / right-click for more options");
            if left_clicked {
                *action = Some(Command::TradeRemoveOffer(i, 1));
            } else if right_clicked && !menu_open {
                let options =
                    quantity::options("Remove", name, &quantity::TRADE, Some(st.amount), |n| {
                        Command::TradeRemoveOffer(i, n)
                    });
                quantity::open_menu(ui, input, options);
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
}

/// The second screen: each side's items as a list, to read over before accepting.
fn draw_confirm(trade: &crate::trade::TradeSession, bx: f32, by: f32) {
    let (mine, theirs) = trade.values();
    for (title, items, x, value) in [
        (
            "You are about to give:",
            &trade.player_offer,
            bx + 10.0,
            mine,
        ),
        (
            "In return you will receive:",
            &trade.bot_offer,
            bx + 286.0,
            theirs,
        ),
    ] {
        draw_rectangle(x, by + 8.0, 264.0, 230.0, SLATE_DARK);
        draw_rectangle_lines(x, by + 8.0, 264.0, 230.0, 1.5, BRASS_DARK);
        text(title, x + 6.0, by + 26.0, 16.0, HIGHLIGHT);
        for (i, st) in items.iter().take(9).enumerate() {
            let line = format!("{} x {}", st.id.def().name, commas(st.amount as u64));
            text(&line, x + 10.0, by + 50.0 + i as f32 * 19.0, 15.0, INK);
        }
        if items.len() > 9 {
            text(
                &format!("...and {} more", items.len() - 9),
                x + 10.0,
                by + 50.0 + 9.0 * 19.0,
                15.0,
                INK,
            );
        }
        text(
            &format!("Value: {} gp", commas(value as u64)),
            x + 6.0,
            by + 228.0,
            15.0,
            HIGHLIGHT,
        );
    }
}
