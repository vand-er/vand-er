//! The inventory tab: 28 slots; left-click uses an item, right-click lists its options.

use super::*;

/// The inventory tab: 28 slots; left-click uses an item, right-click lists its options.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let HudView {
        models,
        inventory,
        active_trade,
        ..
    } = *v;
    let Input {
        mouse,
        right_clicked,
        menu_open,
        left_clicked,
        ..
    } = *input;
    let (px, py) = (PANEL_INNER_X, PANEL_Y + 6.0);
    let (cw, ch) = (PANEL_INNER_W / 4.0, 48.0);
    let trading = active_trade.is_some();
    for idx in 0..INVENTORY_SIZE {
        let x = px + (idx % 4) as f32 * cw;
        let y = py - 2.0 + (idx / 4) as f32 * ch;
        let r = Rect::new(x, y, cw, ch);
        let Some(stack) = inventory.slots[idx] else {
            continue;
        };
        if r.contains(mouse) {
            draw_rectangle(x, y, cw, ch, Color::new(1.0, 1.0, 1.0, 0.08));
        }
        item_cell(models, stack, x + (cw - 48.0) / 2.0, y, 48.0);
        if !r.contains(mouse) {
            continue;
        }
        let def = stack.id.def();
        ui.hovered_item = Some(def.name.to_string());
        ui.hover_text = hover_label(ui, trading, stack.id, v.shop);
        if left_clicked {
            *action = Some(primary(ui, trading, idx, stack.id));
        } else if right_clicked && !menu_open {
            open_item_menu(ui, trading, idx, stack.id, input);
        }
    }
}

/// What a left-click does with the item in slot `idx`, given the windows that are open.
fn primary(ui: &UiState, trading: bool, idx: usize, item: ItemId) -> Command {
    if trading {
        Command::TradeOfferInvSlot(idx)
    } else if ui.shop_open {
        Command::ShopSellSlot(idx)
    } else if ui.market_open {
        Command::MarketPlaceSell(item)
    } else if ui.bank_open {
        Command::DepositInventorySlot(idx)
    } else {
        Command::UseInventorySlot(idx)
    }
}

/// The hover line for an item: the left-click verb, and a hint about right-click.
fn hover_label(
    ui: &UiState,
    trading: bool,
    item: ItemId,
    shop: &crate::economy::GeneralStore,
) -> String {
    let def = item.def();
    if trading {
        format!("Offer {}", def.name)
    } else if ui.shop_open {
        format!("Sell {} ({} gp)", def.name, shop.sell_price(item))
    } else if ui.market_open {
        format!("Sell {} on the Trading Post", def.name)
    } else if ui.bank_open {
        format!("Deposit {}", def.name)
    } else if def.equip_slot.is_some() {
        format!("Wear {} / right-click for more options", def.name)
    } else if def.heal_amount > 0 {
        format!("Eat {} / right-click for more options", def.name)
    } else {
        format!("Use {} / right-click for more options", def.name)
    }
}

/// Every option for the item, as in the game view (drop is never a misclick).
fn open_item_menu(ui: &mut UiState, trading: bool, idx: usize, item: ItemId, input: &Input) {
    let name = item.def().name;
    let first = ui.hover_text.split(" / ").next().unwrap_or_default();
    let verb = first.strip_suffix(name).unwrap_or(first).to_string();
    let option = |label: &str, action: Command| MenuOption {
        label: label.to_string(),
        target_name: name.to_string(),
        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
        action,
    };
    let options = vec![
        option(&verb, primary(ui, trading, idx, item)),
        option("Drop ", Command::DropInventorySlot(idx)),
        option(
            "Examine ",
            Command::Examine(crate::ui::help::item_examine(item)),
        ),
    ];
    ui.context_menu = Some(RightClickMenu {
        x: input.mx.min(FRAME_W - 252.0),
        y: input.my.min(FRAME_H - 24.0 - 22.0 * options.len() as f32),
        options,
    });
}
