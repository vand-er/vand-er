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
        ui.hovered_item = Some(price_tip(stack.id, stack.amount));
        ui.hover_text = hover_label(ui, trading, stack.id, v.shop);
        let fletch = fletch_options(ui, v, trading, stack.id);
        if left_clicked && fletch.len() > 1 {
            // More than one thing to make: let the player choose.
            quantity::open_menu(ui, input, fletch);
        } else if left_clicked {
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let window = trading || ui.shop_open || ui.market_open || ui.bank_open;
            *action = Some(if shift && v.settings.shift_drop && !window {
                Command::DropInventorySlot(idx)
            } else {
                primary(ui, v, trading, idx, stack.id)
            });
        } else if right_clicked && !menu_open {
            open_item_menu(ui, v, trading, idx, stack.id, input);
        }
    }
}

/// What a left-click does with the item in slot `idx`, given the windows that are open.
/// In a shop it only tells you the price: selling is on the right-click menu.
fn primary(ui: &UiState, v: &HudView, trading: bool, idx: usize, item: ItemId) -> Command {
    if trading {
        Command::TradeOfferInvSlot(idx, 1)
    } else if ui.shop_open {
        Command::Examine(shop_value(v, item))
    } else if ui.market_open {
        Command::MarketPlaceSell(item)
    } else if ui.bank_open {
        Command::DepositInventorySlot(idx, ui.bank_quantity)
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
        format!(
            "Value {} ({} gp) / right-click to sell",
            def.name,
            commas(shop.sell_price(item) as u64)
        )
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

/// What the open shop pays for one `item`.
fn shop_value(v: &HudView, item: ItemId) -> String {
    let name = item.def().name;
    if item == ItemId::Coins {
        return "You can't sell coins to a shop!".to_string();
    }
    format!(
        "{}: the shop will buy it for {} coins.",
        name,
        v.shop.sell_price(item)
    )
}

/// Every option for the item, as in the game view (drop is never a misclick). In the bank,
/// a shop or a trade the menu lists every amount instead.
fn open_item_menu(
    ui: &mut UiState,
    v: &HudView,
    trading: bool,
    idx: usize,
    item: ItemId,
    input: &Input,
) {
    let name = item.def().name;
    let count = v.inventory.count(item);
    let amounts = if trading {
        Some(quantity::options(
            "Offer",
            name,
            &quantity::TRADE,
            Some(count),
            |n| Command::TradeOfferInvSlot(idx, n),
        ))
    } else if ui.shop_open {
        let mut o = quantity::options("Sell", name, &quantity::SHOP, None, |n| {
            Command::ShopSellSlot(idx, n)
        });
        o.insert(
            0,
            item_option("Value ", name, Command::Examine(shop_value(v, item))),
        );
        Some(o)
    } else if ui.bank_open {
        let mut o = quantity::options("Deposit", name, &quantity::BANK, Some(count), |n| {
            Command::DepositInventorySlot(idx, n)
        });
        // Food, potions and gear can still be used with the bank open.
        if let Some(verb) = bank_use_verb(item) {
            o.push(item_option(
                &format!("{verb} "),
                name,
                Command::UseInventorySlot(idx),
            ));
        }
        Some(o)
    } else {
        None
    };
    if let Some(mut options) = amounts {
        options.push(item_option(
            "Examine ",
            name,
            Command::Examine(crate::ui::help::item_examine(item)),
        ));
        quantity::open_menu(ui, input, options);
        return;
    }
    let first = ui.hover_text.split(" / ").next().unwrap_or_default();
    let verb = first.strip_suffix(name).unwrap_or(first).to_string();
    let mut options = fletch_options(ui, v, trading, item);
    options.extend([
        item_option(&verb, name, primary(ui, v, trading, idx, item)),
        item_option("Drop ", name, Command::DropInventorySlot(idx)),
        item_option(
            "Examine ",
            name,
            Command::Examine(crate::ui::help::item_examine(item)),
        ),
    ]);
    quantity::open_menu(ui, input, options);
}

/// The fletching recipes clicking `item` could make right now (none while a bank, shop,
/// market or trade window is open).
fn fletch_options(ui: &UiState, v: &HudView, trading: bool, item: ItemId) -> Vec<MenuOption> {
    use driftmoor_core::rules::fletching::RECIPES;
    if trading || ui.shop_open || ui.bank_open || ui.market_open {
        return Vec::new();
    }
    let level = v.skills.get_level(crate::types::Skill::Fletching);
    RECIPES
        .iter()
        .enumerate()
        .filter(|(_, r)| r.used_by_clicking(item) && r.ready(v.inventory, level))
        .map(|(i, r)| item_option(r.label, "", Command::Fletch(i)))
        .collect()
}

/// The use offered on an item while the bank is open: eat, drink, wield or wear.
fn bank_use_verb(item: ItemId) -> Option<&'static str> {
    use crate::types::EquipSlot;
    let def = item.def();
    if item == ItemId::Beer
        || item == ItemId::Antipoison
        || driftmoor_core::rules::potions::dose(item).is_some()
    {
        Some("Drink")
    } else if def.heal_amount > 0 {
        Some("Eat")
    } else if def.equip_slot == Some(EquipSlot::Weapon) || def.equip_slot == Some(EquipSlot::Shield)
    {
        Some("Wield")
    } else if def.equip_slot.is_some() {
        Some("Wear")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_offers_eat_drink_and_equip() {
        assert_eq!(bank_use_verb(ItemId::Shrimps), Some("Eat"));
        assert_eq!(bank_use_verb(ItemId::AttackPotion), Some("Drink"));
        assert_eq!(bank_use_verb(ItemId::BronzeSword), Some("Wield"));
        assert_eq!(bank_use_verb(ItemId::BronzePlatebody), Some("Wear"));
        assert_eq!(bank_use_verb(ItemId::Logs), None);
    }
}

/// One line of an item's right-click menu.
fn item_option(label: &str, name: &str, action: Command) -> MenuOption {
    MenuOption {
        label: label.to_string(),
        target_name: name.to_string(),
        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
        target_level: None,
        action,
    }
}
