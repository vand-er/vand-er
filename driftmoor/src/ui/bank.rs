//! The bank window.

use super::*;
use crate::sim::command::BankX;

/// The bank window.
pub(super) fn draw_bank(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView {
        models,
        bank,
        bank_tabs,
        settings,
        inventory,
        equipment,
        ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        menu_open,
        ..
    } = *input;
    let (bw, bh) = (516.0, 430.0);
    // The title carries the bank's worth at Trading Post prices (RuneLite's Bank plugin).
    let title = format!(
        "The Bank of Driftmoor (Value: {} gp)",
        commas(TradingPost::value_of(bank))
    );
    let (bx, by, close) = modal(&title, bw, bh, mouse, left_clicked);
    if close {
        *action = Some(Command::CloseBank);
    }
    let cell = 54.0;
    let cols = 9;
    // The tab strip: All, then each tab that holds something (its first item's icon).
    let used = bank_tabs.used(bank);
    if ui.bank_tab != 0 && !used.contains(&ui.bank_tab) {
        ui.bank_tab = 0;
    }
    // While searching the strip shows the search instead (it covers every tab), and a shown
    // loadout shows what it is missing.
    let loadout_shown = ui.bank_loadout.is_some_and(|i| i < settings.loadouts.len());
    let strip: Vec<u8> = if ui.bank_search.is_some() || loadout_shown {
        Vec::new()
    } else {
        std::iter::once(0).chain(used.iter().copied()).collect()
    };
    for (k, tab) in strip.into_iter().enumerate() {
        let r = Rect::new(bx + 8.0 + k as f32 * 48.0, by + 4.0, 44.0, 30.0);
        let hover = r.contains(mouse);
        frame::button(r.x, r.y, r.w, r.h, ui.bank_tab == tab, hover);
        if tab == 0 {
            centered("All", r.x + r.w / 2.0, r.y + 20.0, 15.0, INK);
        } else {
            if let Some(&first) = bank_tabs.view(bank, tab).first() {
                models.draw_icon(bank[first].id, r.x + 9.0, r.y + 1.0, 28.0);
            }
            text(&tab.to_string(), r.x + 3.0, r.y + 13.0, 13.0, HIGHLIGHT);
        }
        if hover {
            ui.hover_text = if tab == 0 {
                "View all items".to_string()
            } else {
                format!("View tab {tab}")
            };
            if left_clicked {
                ui.bank_tab = tab;
                ui.bank_scroll = 0;
            }
        }
    }
    // While searching, only matching lines show (keeping their bank index), from every tab.
    let shown: Vec<usize> = match &ui.bank_search {
        Some(q) => search(bank, q),
        None => match ui.bank_loadout.and_then(|i| settings.loadouts.get(i)) {
            // A shown loadout narrows the bank to its own items.
            Some(l) => (0..bank.len()).filter(|&i| l.has(bank[i].id)).collect(),
            None => bank_tabs.view(bank, ui.bank_tab),
        },
    };
    let grid_y = by + 40.0;
    let visible_rows = ((bh - 28.0 - 92.0 - 34.0) / cell).floor() as usize;
    let total_rows = shown.len().div_ceil(cols);
    let max_scroll = total_rows.saturating_sub(visible_rows);
    // A scrollbar down the right of the grid: drag or click the track to move.
    let track = Rect::new(
        bx + bw - 18.0,
        grid_y,
        12.0,
        visible_rows as f32 * cell - 2.0,
    );
    draw_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );
    if max_scroll > 0 {
        let thumb_h = (track.h * visible_rows as f32 / total_rows as f32).max(20.0);
        let thumb_y = track.y + (track.h - thumb_h) * ui.bank_scroll as f32 / max_scroll as f32;
        frame::button(
            track.x,
            thumb_y,
            track.w,
            thumb_h,
            false,
            track.contains(mouse),
        );
        if is_mouse_button_down(MouseButton::Left) && track.contains(mouse) && !menu_open {
            let f = ((mouse.y - track.y - thumb_h / 2.0) / (track.h - thumb_h)).clamp(0.0, 1.0);
            ui.bank_scroll = (f * max_scroll as f32).round() as usize;
        }
    }
    if Rect::new(bx, by, bw, bh).contains(mouse) {
        let wheel = mouse_wheel().1;
        if wheel < 0.0 {
            ui.bank_scroll = (ui.bank_scroll + 1).min(max_scroll);
        } else if wheel > 0.0 {
            ui.bank_scroll = ui.bank_scroll.saturating_sub(1);
        }
    }
    ui.bank_scroll = ui.bank_scroll.min(max_scroll);
    let first = ui.bank_scroll * cols;
    for (slot, &i) in shown
        .iter()
        .enumerate()
        .skip(first)
        .take(visible_rows * cols)
    {
        let stack = &bank[i];
        let x = bx + 8.0 + ((slot - first) % cols) as f32 * cell;
        let y = grid_y + ((slot - first) / cols) as f32 * cell;
        let r = Rect::new(x, y, cell - 2.0, cell - 2.0);
        let placeholder = stack.amount == 0;
        if r.contains(mouse) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.08));
            let name = stack.id.def().name;
            if placeholder {
                ui.hover_text = format!("Placeholder for {name} / right-click to release");
            } else {
                ui.hover_text = format!("Withdraw {name} / right-click for more options");
                ui.hovered_item = Some(price_tip(stack.id, stack.amount));
            }
            if left_clicked && !placeholder {
                let n = ui.bank_amount(settings);
                *action = Some(Command::WithdrawBankIndex(i, n));
            } else if right_clicked && !menu_open {
                let mut options = if placeholder {
                    Vec::new()
                } else {
                    quantity::bank_options(
                        "Withdraw",
                        name,
                        settings.bank_last_x,
                        Some(stack.amount),
                        |n| Command::WithdrawBankIndex(i, n),
                        BankX::Withdraw(i),
                    )
                };
                let mut extra = vec![if placeholder {
                    ("Release".to_string(), Command::ReleasePlaceholders(Some(i)))
                } else {
                    ("Placeholder".to_string(), Command::WithdrawPlaceholder(i))
                }];
                extra.extend(tab_options(bank_tabs, bank, stack.id));
                for (label, cmd) in extra {
                    options.push(MenuOption {
                        label,
                        target_name: name.to_string(),
                        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
                        target_level: None,
                        action: cmd,
                    });
                }
                quantity::open_menu(ui, input, options);
            }
        }
        if placeholder {
            // A placeholder is the item's icon, faded, with no amount.
            models.draw_icon(stack.id, x + 3.0, y + 3.0, cell - 8.0);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.16, 0.14, 0.12, 0.62));
        } else {
            item_cell(models, *stack, x + 3.0, y + 3.0, cell - 8.0);
        }
    }
    // Deposit the inventory, or everything worn: two buttons side by side.
    let deposits = [
        ("inventory", Command::DepositAll),
        ("worn items", Command::DepositWorn),
    ];
    for (k, (what, cmd)) in deposits.into_iter().enumerate() {
        let r = Rect::new(bx + 8.0 + k as f32 * 74.0, by + bh - 104.0, 70.0, 32.0);
        frame::button(r.x, r.y, r.w, r.h, false, r.contains(mouse));
        centered("Deposit", r.x + r.w / 2.0, r.y + 14.0, 13.0, INK);
        centered(what, r.x + r.w / 2.0, r.y + 27.0, 13.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(cmd);
        }
    }
    quantity_row(ui, settings, bx + 156.0, by + bh - 101.0, input, action);
    // Search: click to start typing a name, click again (or Esc) to clear it.
    let sr = Rect::new(bx + bw - 70.0, by + bh - 104.0, 62.0, 32.0);
    frame::button(
        sr.x,
        sr.y,
        sr.w,
        sr.h,
        ui.bank_search.is_some(),
        sr.contains(mouse),
    );
    centered("Search", sr.x + sr.w / 2.0, sr.y + 21.0, 15.0, INK);
    if left_clicked && sr.contains(mouse) {
        ui.bank_search = match ui.bank_search {
            Some(_) => None,
            None => Some(String::new()),
        };
        ui.bank_scroll = 0;
    }
    // The second row: the placeholder switch and Release all.
    let row2 = by + bh - 64.0;
    let pr = Rect::new(bx + 8.0, row2, 156.0, 28.0);
    frame::button(
        pr.x,
        pr.y,
        pr.w,
        pr.h,
        settings.bank_placeholders,
        pr.contains(mouse),
    );
    let on = if settings.bank_placeholders {
        "on"
    } else {
        "off"
    };
    centered(
        &format!("Placeholders: {on}"),
        pr.x + pr.w / 2.0,
        pr.y + 19.0,
        15.0,
        INK,
    );
    if pr.contains(mouse) {
        ui.hover_text = "Always leave a placeholder when a bank line empties".to_string();
        if left_clicked {
            *action = Some(Command::ToggleBankPlaceholders);
        }
    }
    let held = bank.iter().filter(|l| l.amount == 0).count();
    let rr = Rect::new(bx + 170.0, row2, 156.0, 28.0);
    frame::button(
        rr.x,
        rr.y,
        rr.w,
        rr.h,
        false,
        rr.contains(mouse) && held > 0,
    );
    let col = if held > 0 {
        INK
    } else {
        Color::new(0.45, 0.42, 0.38, 1.0)
    };
    centered(
        &format!("Release all ({held})"),
        rr.x + rr.w / 2.0,
        rr.y + 19.0,
        15.0,
        col,
    );
    if left_clicked && rr.contains(mouse) && held > 0 {
        *action = Some(Command::ReleasePlaceholders(None));
    }
    // The Note/Item switch: what a withdrawal comes out as.
    let nr = Rect::new(bx + 332.0, row2, 66.0, 28.0);
    let noted = settings.bank_withdraw_noted;
    frame::button(nr.x, nr.y, nr.w, nr.h, noted, nr.contains(mouse));
    let mode = if noted { "Note" } else { "Item" };
    centered(mode, nr.x + nr.w / 2.0, nr.y + 19.0, 15.0, INK);
    if nr.contains(mouse) {
        ui.hover_text = if noted {
            "Withdrawing as notes: one stack that can't be used. Click for items"
        } else {
            "Withdrawing as items. Click to withdraw as notes"
        }
        .to_string();
        if left_clicked {
            *action = Some(Command::ToggleBankNoted);
        }
    }
    // Loadouts: a menu to save, show or delete them. Showing one is a view, like OSRS's bank
    // tag layouts: its items are withdrawn and worn by hand.
    let lr = Rect::new(bx + bw - 112.0, row2, 104.0, 28.0);
    let shown_l = ui.bank_loadout.and_then(|i| settings.loadouts.get(i));
    frame::button(
        lr.x,
        lr.y,
        lr.w,
        lr.h,
        shown_l.is_some(),
        lr.contains(mouse),
    );
    centered("Loadouts", lr.x + lr.w / 2.0, lr.y + 19.0, 15.0, INK);
    if lr.contains(mouse) {
        ui.hover_text = match shown_l {
            Some(l) => format!("Showing {}: click for loadout options", l.name),
            None => "Save and show gear and pack loadouts".to_string(),
        };
        if left_clicked && !menu_open {
            let menu = loadout_menu(&settings.loadouts, ui.bank_loadout);
            quantity::open_menu(ui, input, menu);
        }
    }
    if let Some((_, typed)) = &ui.bank_x {
        draw_x_prompt(typed, bx + bw / 2.0, by + bh / 2.0 - 40.0);
    }
    // A shown loadout names what is nowhere to be found: not worn, carried or banked.
    if let (Some(l), None) = (shown_l, &ui.bank_search) {
        let missing = l.missing(bank, equipment, inventory);
        let line = match missing.as_slice() {
            [] => format!("{}: everything is here", l.name),
            ids => {
                let names: Vec<&str> = ids.iter().map(|id| id.def().name).collect();
                format!("{}: missing {}", l.name, names.join(", "))
            }
        };
        let color = if missing.is_empty() {
            HIGHLIGHT
        } else {
            Color::new(1.0, 0.35, 0.3, 1.0)
        };
        text(&line, bx + 12.0, by + 24.0, 15.0, color);
    }
    if let Some(q) = &ui.bank_search {
        let caret = if (get_time() * 2.0) as i64 % 2 == 0 {
            "_"
        } else {
            " "
        };
        text(
            &format!("Search: {q}{caret}  ({} found)", shown.len()),
            bx + 12.0,
            by + 24.0,
            15.0,
            HIGHLIGHT,
        );
    }
}

/// The 1/5/10/X/All buttons. X moves the last typed amount; until one is typed (or on
/// right-click) it asks for one.
/// https://oldschool.runescape.wiki/w/Bank#Quantity_toggle
fn quantity_row(
    ui: &mut UiState,
    settings: &Settings,
    x: f32,
    y: f32,
    input: &Input,
    action: &mut Option<Command>,
) {
    let before = ui.bank_quantity;
    quantity::row(x, y, &quantity::BANK_ROW, &mut ui.bank_quantity, input);
    let xr = Rect::new(x + 68.0 + 3.0 * 44.0, y, 40.0, 26.0);
    if xr.contains(input.mouse) {
        ui.hover_text = match settings.bank_last_x {
            0 => "Set a custom quantity".to_string(),
            n => format!("Move {n} at a time / right-click to set a new amount"),
        };
        let ask = Some(Command::BankAskX(BankX::LeftClick));
        if ui.bank_quantity == BANK_LAST_X && before != BANK_LAST_X && settings.bank_last_x == 0 {
            ui.bank_quantity = before;
            *action = ask;
        } else if input.right_clicked && !input.menu_open {
            *action = ask;
        }
    }
}

/// The amount prompt over the bank: what is typed so far, and how to finish.
fn draw_x_prompt(typed: &str, cx: f32, y: f32) {
    let (w, h) = (260.0, 64.0);
    frame::wood(cx - w / 2.0, y, w, h);
    frame::brass_border(cx - w / 2.0, y, w, h);
    centered("Enter amount:", cx, y + 22.0, 16.0, WHITE);
    let caret = if (get_time() * 2.0) as i64 % 2 == 0 {
        "*"
    } else {
        " "
    };
    centered(&format!("{typed}{caret}"), cx, y + 46.0, 18.0, HIGHLIGHT);
}

/// The Loadouts button's menu: each loadout's Show / Delete, then Save.
fn loadout_menu(
    list: &[driftmoor_core::loadouts::Loadout],
    shown: Option<usize>,
) -> Vec<MenuOption> {
    let opt = |label: &str, target: &str, action: Command| MenuOption {
        label: label.to_string(),
        target_name: target.to_string(),
        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
        target_level: None,
        action,
    };
    let mut out = Vec::new();
    if shown.is_some() {
        out.push(opt("Stop showing", "", Command::ShowLoadout(None)));
    }
    for (i, l) in list.iter().enumerate() {
        if shown != Some(i) {
            out.push(opt("Show ", &l.name, Command::ShowLoadout(Some(i))));
        }
        out.push(opt("Delete ", &l.name, Command::DeleteLoadout(i)));
    }
    if list.len() < driftmoor_core::loadouts::MAX_LOADOUTS {
        out.push(opt("Save worn and carried items", "", Command::SaveLoadout));
    }
    out
}

/// "Move to tab N" for the other tabs in use, "New tab" while one is free, and "Take out
/// of tab" for a tabbed item.
fn tab_options(
    tabs: &driftmoor_core::bank_tabs::BankTabs,
    bank: &[ItemStack],
    id: ItemId,
) -> Vec<(String, Command)> {
    let own = tabs.tab_of(id);
    let mut out: Vec<(String, Command)> = tabs
        .used(bank)
        .into_iter()
        .filter(|&t| t != own)
        .map(|t| (format!("Move to tab {t}"), Command::SetBankTab(id, t)))
        .collect();
    if let Some(t) = tabs.next_free(bank) {
        out.push(("Move to new tab".to_string(), Command::SetBankTab(id, t)));
    }
    if own > 0 {
        out.push(("Take out of tab".to_string(), Command::SetBankTab(id, 0)));
    }
    out
}

/// Bank lines whose item name holds `query`, ignoring case, by bank index.
pub(super) fn search(bank: &[ItemStack], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    (bank.iter().enumerate())
        .filter(|(_, s)| s.id.def().name.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_keeps_bank_indices() {
        let line = |id| ItemStack {
            id,
            amount: 1,
            noted: false,
        };
        let bank = [
            line(ItemId::Logs),
            line(ItemId::Coins),
            line(ItemId::OakLogs),
        ];
        assert_eq!(search(&bank, "LOGS"), vec![0, 2]);
        assert_eq!(search(&bank, ""), vec![0, 1, 2]);
        assert!(search(&bank, "dragon").is_empty());
    }
}
