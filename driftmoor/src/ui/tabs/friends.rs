//! The friends list: every bot, scrolled with the wheel and sorted by name or location.

use super::loot::small_button;
use super::*;

/// Rows that fit in the panel.
const ROWS: usize = 15;

/// The friends list.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input) {
    let HudView { world, bots, .. } = *v;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text(
        &format!("Friends ({} online)", bots.len()),
        px,
        py + 16.0,
        19.0,
        HIGHLIGHT,
    );
    let sort = if ui.friends_by_location {
        "By place"
    } else {
        "By name"
    };
    if small_button(sort, Rect::new(px + pw - 76.0, py, 74.0, 22.0), input) {
        ui.friends_by_location = !ui.friends_by_location;
    }
    let mut rows: Vec<(&str, String)> = bots
        .iter()
        .map(|b| (b.name, world.current_region(b.pos).to_string()))
        .collect();
    if ui.friends_by_location {
        rows.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    } else {
        rows.sort_by_key(|r| r.0.to_lowercase());
    }
    let max_scroll = rows.len().saturating_sub(ROWS);
    if Rect::new(px, py + 26.0, pw, ROWS as f32 * 20.0 + 10.0).contains(input.mouse) {
        let wheel = mouse_wheel().1;
        if wheel < 0.0 {
            ui.friends_scroll += 1;
        } else if wheel > 0.0 {
            ui.friends_scroll = ui.friends_scroll.saturating_sub(1);
        }
    }
    ui.friends_scroll = ui.friends_scroll.min(max_scroll);
    for (i, (name, place)) in rows.iter().skip(ui.friends_scroll).take(ROWS).enumerate() {
        let y = py + 40.0 + i as f32 * 20.0;
        text(name, px + 4.0, y, 15.0, INK);
        // The place takes the room the name leaves, cut short when it is longer.
        let place = fit(place, 13.0, pw - 22.0 - measure(name, 15.0));
        let w = measure(&place, 13.0);
        text(
            &place,
            px + pw - w - 10.0,
            y,
            13.0,
            Color::new(0.4, 1.0, 0.45, 1.0),
        );
    }
    if max_scroll > 0 {
        // A thin scrollbar on the right edge.
        let track = ROWS as f32 * 20.0;
        let (ty, th) = (py + 28.0, track * ROWS as f32 / rows.len() as f32);
        let at = ty + (track - th) * ui.friends_scroll as f32 / max_scroll as f32;
        draw_rectangle(px + pw - 4.0, ty, 4.0, track, SLATE_DARK);
        draw_rectangle(px + pw - 4.0, at, 4.0, th, BRASS_DARK);
    }
}
