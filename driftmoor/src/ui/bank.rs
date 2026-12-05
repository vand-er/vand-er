//! The bank window.

use super::*;

/// The bank window.
pub(super) fn draw_bank(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView { models, bank, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        menu_open,
        ..
    } = *input;
    let (bw, bh) = (500.0, 380.0);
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
    let visible_rows = ((bh - 28.0 - 50.0) / cell).floor() as usize;
    let total_rows = bank.len().div_ceil(cols);
    let max_scroll = total_rows.saturating_sub(visible_rows);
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
    for (i, stack) in bank
        .iter()
        .enumerate()
        .skip(first)
        .take(visible_rows * cols)
    {
        let x = bx + 8.0 + ((i - first) % cols) as f32 * cell;
        let y = by + 6.0 + ((i - first) / cols) as f32 * cell;
        let r = Rect::new(x, y, cell - 2.0, cell - 2.0);
        if r.contains(mouse) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.08));
            let name = stack.id.def().name;
            ui.hover_text = format!("Withdraw {name} / right-click for more options");
            ui.hovered_item = Some(price_tip(stack.id, stack.amount));
            if left_clicked {
                *action = Some(Command::WithdrawBankIndex(i, ui.bank_quantity));
            } else if right_clicked && !menu_open {
                let options =
                    quantity::options("Withdraw", name, &quantity::BANK, Some(stack.amount), |n| {
                        Command::WithdrawBankIndex(i, n)
                    });
                quantity::open_menu(ui, input, options);
            }
        }
        item_cell(models, *stack, x + 3.0, y + 3.0, cell - 8.0);
    }
    let dep = frame::button(
        bx + 8.0,
        by + bh - 28.0 - 40.0,
        180.0,
        32.0,
        false,
        Rect::new(bx + 8.0, by + bh - 68.0, 180.0, 32.0).contains(mouse),
    );
    centered(
        "Deposit inventory",
        dep.x + dep.w / 2.0,
        dep.y + 21.0,
        16.0,
        INK,
    );
    if left_clicked && dep.contains(mouse) {
        *action = Some(Command::DepositAll);
    }
    quantity::row(
        bx + 200.0,
        by + bh - 68.0 + 3.0,
        &quantity::BANK,
        &mut ui.bank_quantity,
        input,
    );
    if max_scroll > 0 {
        text(
            &format!(
                "Scroll for more ({}/{})",
                ui.bank_scroll + 1,
                max_scroll + 1
            ),
            bx + bw - 230.0,
            by - 9.0,
            15.0,
            HIGHLIGHT,
        );
    }
}
