//! The general store window.

use super::*;

/// The general store window.
pub(super) fn draw_shop(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView { models, shop, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        menu_open,
        ..
    } = *input;
    let cols = 9;
    let cell = 54.0;
    let rows = shop.stock.len().div_ceil(cols);
    let (bw, bh) = (500.0, 28.0 + 14.0 + rows as f32 * (cell + 12.0) + 34.0);
    let (bx, by, close) = modal(&shop.name, bw, bh, mouse, left_clicked);
    if close {
        *action = Some(Command::CloseShop);
    }
    for (i, stack) in shop.stock.iter().enumerate() {
        let x = bx + 8.0 + (i % cols) as f32 * cell;
        let y = by + 6.0 + (i / cols) as f32 * (cell + 12.0);
        let def = stack.id.def();
        let r = Rect::new(x, y, cell - 2.0, cell + 10.0);
        if r.contains(mouse) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.08));
            ui.hover_text = format!(
                "Buy {} for {} gp ({} in stock)",
                def.name,
                commas(shop.buy_price(stack.id) as u64),
                stack.amount
            );
            ui.hovered_item = Some(def.name.to_string());
            if left_clicked {
                *action = Some(Command::ShopBuyIndex(i, ui.shop_quantity));
            } else if right_clicked && !menu_open {
                let options = quantity::options("Buy", def.name, &quantity::SHOP, None, |n| {
                    Command::ShopBuyIndex(i, n)
                });
                quantity::open_menu(ui, input, options);
            }
        }
        item_cell(models, *stack, x + 3.0, y + 3.0, cell - 8.0);
        centered(
            &format!("{}gp", commas(shop.buy_price(stack.id) as u64)),
            x + cell / 2.0,
            y + cell + 6.0,
            12.0,
            Color::new(0.5, 1.0, 0.5, 1.0),
        );
    }
    quantity::row(
        bx + 8.0,
        by + bh - 28.0 - 32.0,
        &quantity::SHOP,
        &mut ui.shop_quantity,
        input,
    );
}
