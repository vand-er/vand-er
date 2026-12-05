//! The item tooltip and the right-click menu.

use super::*;

/// The name of the item under the mouse, in a small box beside it.
pub(super) fn draw_tooltip(ui: &mut UiState, input: &Input) {
    let Input { mx, my, .. } = *input;
    if let Some(name) = &ui.hovered_item {
        let w = measure_text(name, None, 15, 1.0).width + 12.0;
        let (x, y) = ((mx + 14.0).min(FRAME_W - w - 2.0), my - 26.0);
        draw_rectangle(x, y, w, 20.0, Color::new(0.08, 0.07, 0.05, 0.92));
        draw_rectangle_lines(x, y, w, 20.0, 1.0, BRASS);
        draw_text(name, x + 6.0, y + 15.0, 15.0, HIGHLIGHT);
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
    if let Some(menu) = &ui.context_menu {
        let mw = 250.0;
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
                }
            }
            text(&opt.label, menu.x + 6.0, ry + 16.0, 15.0, INK);
            let lw = measure_text(&opt.label, None, 15, 1.0).width;
            text(
                &opt.target_name,
                menu.x + 10.0 + lw,
                ry + 16.0,
                15.0,
                opt.target_color,
            );
        }
        // Moving well away from the menu closes it, like clicking elsewhere.
        let far = mx < menu.x - 30.0
            || mx > menu.x + mw + 30.0
            || my < menu.y - 30.0
            || my > menu.y + mh + 30.0;
        if clicked || far {
            ui.context_menu = None;
        }
    }
}
