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
            .map(|l| measure(tip_colour(l).0, 15.0))
            .fold(0.0, f32::max)
            + 12.0;
        let h = 4.0 + 16.0 * lines.len() as f32;
        let x = (mx + 14.0).min(frame::layout().screen.w - w - 2.0);
        let y = (my - 6.0 - h).max(2.0);
        draw_rectangle(x, y, w, h, Color::new(0.08, 0.07, 0.05, 0.92));
        draw_rectangle_lines(x, y, w, h, 1.0, BRASS);
        for (i, l) in lines.iter().enumerate() {
            let (l, col) = tip_colour(l);
            crate::render::text::text(l, x + 6.0, y + 15.0 + 16.0 * i as f32, 15.0, col);
        }
    }
}

/// A tooltip line starting with this is drawn green (something the player has).
pub(crate) const TIP_GOOD: char = '\u{1}';
/// A tooltip line starting with this is drawn red (something the player lacks).
pub(crate) const TIP_BAD: char = '\u{2}';

/// A tooltip line's text without its colour mark, and its colour.
fn tip_colour(line: &str) -> (&str, Color) {
    if let Some(rest) = line.strip_prefix(TIP_GOOD) {
        (rest, Color::new(0.35, 0.9, 0.35, 1.0))
    } else if let Some(rest) = line.strip_prefix(TIP_BAD) {
        (rest, Color::new(1.0, 0.4, 0.3, 1.0))
    } else {
        (line, HIGHLIGHT)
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
            let lw = measure(&opt.label, 15.0);
            let tx = menu.x + 10.0 + lw;
            text(&opt.target_name, tx, ry + 16.0, 15.0, opt.target_color);
            if let Some((theirs, mine)) = opt.target_level {
                let nw = measure(&opt.target_name, 15.0);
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
