//! The Trading Post window.

use super::*;

/// The Trading Post window.
pub(super) fn draw_market(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView { models, market, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        ..
    } = *input;
    let (bw, bh) = (560.0, 380.0);
    let (bx, by, close) = modal("Trading Post", bw, bh, mouse, left_clicked);
    if close {
        *action = Some(Command::CloseGe);
    }
    text(
        "Click an item in your inventory to sell it. Quick buys:",
        bx + 10.0,
        by + 20.0,
        15.0,
        INK,
    );
    draw_quick_buys(models, bx, by, input, action);
    text(
        "Your offers (click to collect, right-click for Abort) - 6 slots",
        bx + 10.0,
        by + 144.0,
        15.0,
        HIGHLIGHT,
    );
    // Collect every offer at once, into the inventory or the bank.
    let buttons = [
        ("Collect all", Command::MarketCollectAll(false)),
        ("To bank", Command::MarketCollectAll(true)),
    ];
    for (k, (label, cmd)) in buttons.into_iter().enumerate() {
        let r = Rect::new(
            bx + bw - 190.0 + k as f32 * 92.0,
            by + bh - 40.0,
            88.0,
            26.0,
        );
        frame::button(r.x, r.y, r.w, r.h, false, r.contains(mouse));
        centered(label, r.x + r.w / 2.0, r.y + 18.0, 14.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(cmd);
        }
    }
    for i in 0..6 {
        let x = bx + 10.0 + (i % 3) as f32 * 180.0;
        let y = by + 154.0 + (i / 3) as f32 * 92.0;
        let r = Rect::new(x, y, 172.0, 86.0);
        draw_rectangle(r.x, r.y, r.w, r.h, SLATE_DARK);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, BRASS_DARK);
        if let Some(offer) = market.offers.get(i) {
            draw_offer(models, offer, x, y);
            if r.contains(mouse) {
                let name = offer.item.def().name;
                ui.hover_text = format!("Collect {name} / right-click for more options");
                if left_clicked {
                    *action = Some(Command::MarketCollectSlot(i));
                } else if right_clicked && !input.menu_open {
                    // Aborting is never one click away (OSRS: Abort offer on the menu).
                    let option = |label: &str, action| MenuOption {
                        label: label.to_string(),
                        target_name: name.to_string(),
                        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
                        target_level: None,
                        action,
                    };
                    let options = vec![
                        option("Collect ", Command::MarketCollectSlot(i)),
                        option("Abort offer ", Command::MarketAbortSlot(i)),
                    ];
                    quantity::open_menu(ui, input, options);
                }
            }
        } else {
            centered(
                "Empty",
                x + 86.0,
                y + 48.0,
                15.0,
                Color::new(0.5, 0.52, 0.5, 1.0),
            );
        }
    }
}

/// One of your offers: what, buy or sell, and how much of it has gone through.
fn draw_offer(models: &ItemModels, offer: &crate::economy::MarketOffer, x: f32, y: f32) {
    models.draw_icon(offer.item, x + 4.0, y + 6.0, 40.0);
    text(
        if offer.is_buy { "Buy" } else { "Sell" },
        x + 50.0,
        y + 18.0,
        15.0,
        if offer.is_buy {
            Color::new(0.5, 0.8, 1.0, 1.0)
        } else {
            Color::new(1.0, 0.7, 0.4, 1.0)
        },
    );
    let name: String = offer.item.def().name.chars().take(14).collect();
    text(&name, x + 50.0, y + 34.0, 14.0, INK);
    let pct = offer.quantity_filled as f32 / offer.quantity_total.max(1) as f32;
    // The track shows the whole bar even before anything fills.
    draw_rectangle(x + 4.0, y + 62.0, 164.0, 10.0, SLATE_LIGHT);
    draw_rectangle_lines(x + 4.0, y + 62.0, 164.0, 10.0, 1.0, BRASS_DARK);
    draw_rectangle(
        x + 4.0,
        y + 62.0,
        164.0 * pct,
        10.0,
        if pct >= 1.0 {
            Color::new(0.2, 0.8, 0.3, 1.0)
        } else {
            Color::new(0.9, 0.6, 0.1, 1.0)
        },
    );
    text(
        &format!(
            "{}/{} @ {}gp",
            offer.quantity_filled,
            offer.quantity_total,
            commas(offer.price_each as u64)
        ),
        x + 4.0,
        y + 56.0,
        13.0,
        INK,
    );
    if offer.coins_or_items_ready > 0 {
        text(
            "Ready to collect",
            x + 4.0,
            y + 84.0,
            12.0,
            Color::new(0.4, 1.0, 0.45, 1.0),
        );
    }
}

/// Buttons that put in a buy offer for a few common things.
fn draw_quick_buys(
    models: &ItemModels,
    bx: f32,
    by: f32,
    input: &Input,
    action: &mut Option<Command>,
) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let quick: [(ItemId, u32, &str); 4] = [
        (ItemId::Shrimps, 10, "10 Shrimps"),
        (ItemId::StarmetalScimitar, 1, "Starmetal scimitar"),
        (ItemId::StarmetalPlatebody, 1, "Starmetal platebody"),
        (ItemId::AirRune, 50, "50 Air runes"),
    ];
    for (i, (item, qty, label)) in quick.iter().enumerate() {
        let x = bx + 10.0 + (i % 2) as f32 * 272.0;
        let y = by + 30.0 + (i / 2) as f32 * 48.0;
        let r = frame::button(
            x,
            y,
            264.0,
            42.0,
            false,
            Rect::new(x, y, 264.0, 42.0).contains(mouse),
        );
        models.draw_icon(*item, x + 4.0, y + 3.0, 36.0);
        text(label, x + 46.0, y + 18.0, 16.0, INK);
        text(
            &format!(
                "{} gp each",
                commas(driftmoor_core::economy::TradingPost::market_guide_price(*item) as u64)
            ),
            x + 46.0,
            y + 35.0,
            13.0,
            HIGHLIGHT,
        );
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::MarketPlaceBuy(*item, *qty));
        }
    }
}
