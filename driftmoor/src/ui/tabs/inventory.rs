//! The inventory tab: 28 slots; left-click uses an item, right-click lists its options, and
//! dragging an item onto another slot swaps the two.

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
    let (px, py) = panel_origin();
    let (cw, ch) = (PANEL_INNER_W / 4.0, 48.0);
    let trading = active_trade.is_some();
    // A "Use" pick lapses when its item leaves the slot or a window opens.
    if let Some((i, id)) = ui.selected_use
        && (inventory.slots[i].map(|s| s.id) != Some(id)
            || trading
            || ui.shop_open
            || ui.bank_open
            || ui.market_open)
    {
        ui.selected_use = None;
    }
    let slot_at = |p: Vec2| {
        (0..INVENTORY_SIZE).find(|&i| {
            let x = px + (i % 4) as f32 * cw;
            let y = py - 2.0 + (i / 4) as f32 * ch;
            Rect::new(x, y, cw, ch).contains(p)
        })
    };
    // A held item follows the mouse once it has moved a few pixels; letting go over another
    // slot swaps the two, and letting go where it was pressed is a click.
    if !is_mouse_button_down(MouseButton::Left) && !is_mouse_button_released(MouseButton::Left) {
        ui.inv_press = None;
    }
    let dragging = ui
        .inv_press
        .filter(|(_, at)| at.distance(mouse) > DRAG_PX && !trading);
    if let Some((from, _)) = ui.inv_press
        && is_mouse_button_released(MouseButton::Left)
    {
        ui.inv_press = None;
        let over = slot_at(mouse);
        match (dragging, over) {
            (Some(_), Some(to)) if to != from => {
                *action = Some(Command::SwapInventorySlots(from, to))
            }
            (None, Some(to)) if to == from => {
                if let Some(stack) = inventory.slots[from] {
                    click_item(ui, v, input, action, trading, from, stack.id);
                }
            }
            _ => {}
        }
    }
    // A loadout shown in the bank outlines the slots that don't match it in red.
    let mismatched = (ui.bank_open)
        .then(|| ui.bank_loadout.and_then(|i| v.settings.loadouts.get(i)))
        .flatten()
        .map(|l| l.mismatched(inventory))
        .unwrap_or_default();
    for idx in 0..INVENTORY_SIZE {
        let x = px + (idx % 4) as f32 * cw;
        let y = py - 2.0 + (idx / 4) as f32 * ch;
        let r = Rect::new(x, y, cw, ch);
        if mismatched.contains(&idx) {
            let red = Color::new(1.0, 0.3, 0.25, 0.9);
            draw_rectangle_lines(x + 1.0, y, cw - 2.0, ch, 2.0, red);
        }
        let Some(stack) = inventory.slots[idx] else {
            continue;
        };
        if r.contains(mouse) {
            draw_rectangle(x, y, cw, ch, Color::new(1.0, 1.0, 1.0, 0.08));
        }
        if dragging.is_some_and(|(from, _)| from == idx) {
            // The slot shows empty while its item is under the mouse.
            continue;
        }
        item_cell(models, stack, x + (cw - 48.0) / 2.0, y, 48.0);
        if let Some(c) = v.settings.markers.item_tag(stack.id) {
            let col = crate::render::markers::tile_colour(c);
            draw_rectangle_lines(x + 4.0, y + 2.0, cw - 8.0, ch - 4.0, 1.5, col);
        }
        if ui.selected_use.is_some_and(|(i, _)| i == idx) {
            draw_rectangle_lines(x + 2.0, y + 1.0, cw - 4.0, ch - 2.0, 2.0, WHITE);
        }
        if !r.contains(mouse) || dragging.is_some() {
            continue;
        }
        ui.hovered_item = Some(price_tip(stack.id, stack.amount));
        let heal = stack.id.def().heal_amount;
        ui.hovered_heal = (heal > 0).then_some(heal);
        let window = trading || ui.shop_open || ui.market_open || ui.bank_open;
        ui.hover_text = match ui.selected_use {
            Some((_, picked)) => format!("Use {} -> {}", picked.def().name, stack.id.def().name),
            None => match swapped_click(v, idx, stack.id) {
                Some((verb, _)) if !window => format!(
                    "{verb} {} / right-click for more options",
                    stack.id.def().name
                ),
                _ => hover_label(ui, trading, stack.id, v.shop),
            },
        };
        if stack.noted && ui.selected_use.is_none() && !window {
            let name = stack.id.def().name;
            ui.hover_text = format!("{name} (note): a bank swaps it back / right-click for more");
        }
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if left_clicked && shift && v.settings.shift_drop && !window {
            *action = Some(Command::DropInventorySlot(idx));
        } else if left_clicked {
            // Acts on release, so a drag never uses the item.
            ui.inv_press = Some((idx, mouse));
        } else if right_clicked && !menu_open {
            open_item_menu(ui, v, trading, idx, stack.id, input);
        }
    }
    // The item under the mouse while it is dragged.
    if let Some((from, _)) = dragging
        && let Some(stack) = inventory.slots[from]
    {
        item_cell(models, stack, mouse.x - 24.0, mouse.y - 24.0, 48.0);
    }
}

/// Pixels the mouse moves with an item held before the item is dragged.
const DRAG_PX: f32 = 5.0;

/// A left click on the item in slot `idx`: a menu when it can make more than one thing,
/// otherwise its primary action.
fn click_item(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    trading: bool,
    idx: usize,
    item: ItemId,
) {
    // With an item picked by "Use", the click uses it on this one (clicking it again lets go).
    if let Some((picked, picked_id)) = ui.selected_use {
        ui.selected_use = None;
        if picked == idx {
            *action = Some(Command::SelectUse(None));
            return;
        }
        let _ = (picked_id, input);
        *action = Some(Command::UseItemOn(picked, idx));
        return;
    }
    // Making more than one thing opens the Make-X menu (`sim::making`).
    let window = trading || ui.shop_open || ui.market_open || ui.bank_open;
    *action = Some(match swapped_click(v, idx, item) {
        Some((_, cmd)) if !window => cmd,
        _ => primary(ui, v, trading, idx, item),
    });
}

/// The left-click the player chose for this item (Shift + right-click), outside windows.
fn swapped_click(v: &HudView, idx: usize, item: ItemId) -> Option<(&'static str, Command)> {
    match v.settings.left_click_for(item.def().name)? {
        "Use" => Some(("Use", Command::SelectUse(Some(idx)))),
        "Drop" => Some(("Drop", Command::DropInventorySlot(idx))),
        _ => None,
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
        Command::DepositInventorySlot(idx, ui.bank_amount(v.settings))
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
    } else if item == ItemId::TrackingGem {
        format!("Check {} / right-click for more options", def.name)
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
        let mut o = quantity::bank_options(
            "Deposit",
            name,
            v.settings.bank_last_x,
            Some(count),
            |n| Command::DepositInventorySlot(idx, n),
            crate::sim::command::BankX::Deposit(idx),
        );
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
    let verb = hover_label(ui, trading, item, v.shop);
    let verb = verb.split(" / ").next().unwrap_or_default();
    let verb = verb.strip_suffix(name).unwrap_or(verb).to_string();
    let mut options = fletch_options(ui, v, trading, item);
    options.extend([
        item_option(&verb, name, primary(ui, v, trading, idx, item)),
        item_option("Use ", &format!("{name} ->"), Command::SelectUse(Some(idx))),
        item_option("Drop ", name, Command::DropInventorySlot(idx)),
        item_option(
            "Examine ",
            name,
            Command::Examine(crate::ui::help::item_examine(item)),
        ),
    ]);
    // The chosen left-click goes first, as it is what a left-click does.
    if let Some((want, _)) = swapped_click(v, idx, item)
        && let Some(i) = options.iter().position(|o| o.label.trim() == want)
    {
        let o = options.remove(i);
        options.insert(0, o);
    }
    if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
        options.extend(tag_options(v, item));
        options.extend(left_click_choices(v, item));
    }
    quantity::open_menu(ui, input, options);
}

/// Shift + right-click: make Use or Drop the item's left-click, or put it back.
fn left_click_choices(v: &HudView, item: ItemId) -> Vec<MenuOption> {
    let name = item.def().name;
    let current = v.settings.left_click_for(name);
    let mut options: Vec<MenuOption> = ["Use", "Drop"]
        .into_iter()
        .filter(|&verb| current != Some(verb))
        .map(|verb| {
            let set = Command::SetLeftClick(name.to_string(), Some(verb.to_string()));
            item_option("Left-click ", &format!("{verb} {name}"), set)
        })
        .collect();
    if current.is_some() {
        let reset = Command::SetLeftClick(name.to_string(), None);
        options.push(item_option("Reset left-click ", name, reset));
    }
    options
}

/// Shift + right-click: tag the item in one of the marker colours, or untag it.
fn tag_options(v: &HudView, item: ItemId) -> Vec<MenuOption> {
    use crate::render::markers::{COLOUR_NAMES, tile_colour};
    let name = item.def().name;
    let current = v.settings.markers.item_tag(item);
    let mut options: Vec<MenuOption> = (0..COLOUR_NAMES.len() as u8)
        .filter(|&c| current != Some(c))
        .map(|c| {
            let mut o = item_option(
                &format!("Tag {} ", COLOUR_NAMES[c as usize]),
                name,
                Command::TagItem(item, Some(c)),
            );
            o.target_color = tile_colour(c);
            o
        })
        .collect();
    if current.is_some() {
        options.push(item_option("Untag ", name, Command::TagItem(item, None)));
    }
    options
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
