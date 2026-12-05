//! The Make-X menu over the chatbox: a picture of each product (greyed when the level is
//! too low) and the amount buttons 1, 5, 10 and All. Clicking a product, Space (the first)
//! or a number key makes it; Esc closes the menu.
//! https://oldschool.runescape.wiki/w/Update:Halloween_2017_%26_Make-All

use super::*;
use crate::sim::making::MAKE_AMOUNTS;

pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let Some(choices) = ui.make_menu.clone() else {
        return;
    };
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (x, y, w, h) = (CHAT_X, CHAT_Y, CHAT_W, CHAT_H);
    draw_rectangle(x, y, w, h, SLATE_DARK);
    draw_rectangle_lines(x, y, w, h, 2.0, BRASS_DARK);
    let amount = v.settings.make_amount;
    text(
        "What would you like to make?",
        x + 12.0,
        y + 22.0,
        17.0,
        HIGHLIGHT,
    );
    // The amount buttons along the top right; the remembered one is lit.
    for (i, &n) in MAKE_AMOUNTS.iter().enumerate() {
        let r = Rect::new(
            x + w - 4.0 * 52.0 - 8.0 + i as f32 * 52.0,
            y + 6.0,
            48.0,
            24.0,
        );
        let on = n == amount;
        frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
        let label = if n == 0 {
            "All".to_string()
        } else {
            n.to_string()
        };
        centered(&label, r.x + r.w / 2.0, r.y + 17.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::SetMakeAmount(n));
        }
    }
    // The products in a row, each a picture with its name and number key.
    let cw = 96.0;
    let x0 = x + (w - cw * choices.len() as f32).max(0.0) / 2.0;
    let mut picked = None;
    for (i, c) in choices.iter().enumerate() {
        let r = Rect::new(x0 + i as f32 * cw + 4.0, y + 40.0, cw - 8.0, h - 52.0);
        let hover = r.contains(mouse) && c.can;
        frame::button(r.x, r.y, r.w, r.h, false, hover);
        let stack = ItemStack {
            id: c.product,
            amount: 1,
            noted: false,
        };
        v.models
            .draw_stack_icon(stack, r.x + (r.w - 56.0) / 2.0, r.y + 6.0, 56.0);
        if !c.can {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.55));
        }
        let name = c.product.def().name;
        let mut size = 14u16;
        while size > 10 && measure_text(name, None, size, 1.0).width > r.w - 6.0 {
            size -= 1;
        }
        centered(name, r.x + r.w / 2.0, r.y + 78.0, size as f32, INK);
        // Products made from different materials say which (shafts from logs or oak).
        if let crate::sim::making::MakeJob::Fletch(rec) = c.job {
            let from = driftmoor_core::rules::fletching::RECIPES[rec].uses[0].0;
            let label = format!("({})", from.def().name);
            centered(&label, r.x + r.w / 2.0, r.y + 96.0, 12.0, HIGHLIGHT);
        }
        centered(
            &format!("{}", i + 1),
            r.x + 10.0,
            r.y + 16.0,
            13.0,
            HIGHLIGHT,
        );
        if hover {
            ui.hover_text = format!("Make {name}");
            if left_clicked {
                picked = Some(*c);
            }
        }
    }
    if !ui.typing() {
        if is_key_pressed(KeyCode::Space) {
            picked = choices.iter().find(|c| c.can).copied();
        }
        let digits = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        for (i, k) in digits.into_iter().enumerate() {
            if is_key_pressed(k) && choices.get(i).is_some_and(|c| c.can) {
                picked = Some(choices[i]);
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            ui.make_menu = None;
        }
    }
    if let Some(c) = picked {
        ui.make_menu = None;
        *action = Some(Command::Make(c.job, amount));
    }
}
