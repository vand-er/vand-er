//! The item tooltip and the right-click menu.

use super::*;

/// The tooltip under the mouse (an item name, or a few lines split on newlines), in a
/// small box beside it.
pub(super) fn draw_tooltip(ui: &mut UiState, input: &Input) {
    let Input { mx, my, .. } = *input;
    if let Some(tip) = &ui.hovered_item {
        let lines: Vec<&str> = tip.lines().collect();
        let w = lines
            .iter()
            .map(|l| measure_text(l, None, 15, 1.0).width)
            .fold(0.0, f32::max)
            + 12.0;
        let h = 4.0 + 16.0 * lines.len() as f32;
        let x = (mx + 14.0).min(FRAME_W - w - 2.0);
        let y = (my - 6.0 - h).max(2.0);
        draw_rectangle(x, y, w, h, Color::new(0.08, 0.07, 0.05, 0.92));
        draw_rectangle_lines(x, y, w, h, 1.0, BRASS);
        for (i, l) in lines.iter().enumerate() {
            draw_text(l, x + 6.0, y + 15.0 + 16.0 * i as f32, 15.0, HIGHLIGHT);
        }
    }
}

/// The open right-click menu; choosing an option runs it.
pub(super) fn draw_context_menu(ui: &mut UiState, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        mx,
        my,
        clicked,
        ..
    } = *input;
    let mut mark_click_later = None;
    if let Some(menu) = &ui.context_menu {
        let mw = menu_width(&menu.options);
        let row_h = 22.0;
        let mh = 24.0 + menu.options.len() as f32 * row_h;
        draw_rectangle(menu.x, menu.y, mw, mh, Color::new(0.1, 0.08, 0.06, 0.95));
        draw_rectangle_lines(menu.x, menu.y, mw, mh, 2.0, BRASS);
        text(
            "Choose option",
            menu.x + 6.0,
            menu.y + 16.0,
            15.0,
            HIGHLIGHT,
        );
        for (i, opt) in menu.options.iter().enumerate() {
            let ry = menu.y + 22.0 + i as f32 * row_h;
            let r = Rect::new(menu.x, ry, mw, row_h);
            if r.contains(mouse) {
                draw_rectangle(menu.x + 2.0, ry, mw - 4.0, row_h, WALNUT_LIGHT);
                if clicked {
                    *action = Some(opt.action.clone());
                    if let Some(at) = ui.world_menu_at {
                        mark_click_later = Some((at, opt.action.clone()));
                    }
                }
            }
            text(&opt.label, menu.x + 6.0, ry + 16.0, 15.0, INK);
            let lw = measure_text(&opt.label, None, 15, 1.0).width;
            let tx = menu.x + 10.0 + lw;
            text(&opt.target_name, tx, ry + 16.0, 15.0, opt.target_color);
            if let Some((theirs, mine)) = opt.target_level {
                let nw = measure_text(&opt.target_name, None, 15, 1.0).width;
                let lvl = format!("(level-{theirs})");
                text(
                    &lvl,
                    tx + nw + 4.0,
                    ry + 16.0,
                    15.0,
                    level_color(theirs, mine),
                );
            }
        }
        // Moving well away from the menu closes it, like clicking elsewhere.
        let far = mx < menu.x - 30.0
            || mx > menu.x + mw + 30.0
            || my < menu.y - 30.0
            || my > menu.y + mh + 30.0;
        if clicked || far {
            ui.context_menu = None;
            ui.world_menu_at = None;
        }
    }
    if let Some((at, cmd)) = mark_click_later {
        mark_click(ui, at, &cmd);
    }
}
