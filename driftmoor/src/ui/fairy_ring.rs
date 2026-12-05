//! The fairy ring dial window: three dials of four symbols, a Travel button, and the
//! travel log of rings visited (click one to set its code).

use super::*;
use driftmoor_core::rules::fairy_rings::{DIALS, code_name, code_of};

pub(super) fn draw(ui: &mut UiState, log: &[String], input: &Input, action: &mut Option<Command>) {
    let Some((from, mut code)) = ui.fairy_dial else {
        return;
    };
    let (w, h) = (520.0, 280.0);
    let (x, y, close) = modal("Fairy ring", w, h, input.mouse, input.left_clicked);
    if close {
        ui.fairy_dial = None;
        return;
    }
    // The dials: a symbol between two arrows, each in its own column.
    for (d, symbols) in DIALS.iter().enumerate() {
        let cx = x + 14.0 + d as f32 * 92.0;
        draw_rectangle(cx, y + 12.0, 84.0, 120.0, SLATE_DARK);
        draw_rectangle_lines(cx, y + 12.0, 84.0, 120.0, 1.5, BRASS_DARK);
        centered(
            symbols[code[d] as usize],
            cx + 42.0,
            y + 66.0,
            20.0,
            HIGHLIGHT,
        );
        for (k, (label, step)) in [("<", 3u8), (">", 1u8)].into_iter().enumerate() {
            let r = Rect::new(cx + 4.0 + k as f32 * 42.0, y + 96.0, 34.0, 28.0);
            let hover = r.contains(input.mouse);
            frame::button(r.x, r.y, r.w, r.h, false, hover);
            centered(label, r.x + r.w / 2.0, r.y + 19.0, 18.0, INK);
            if hover && input.left_clicked {
                code[d] = (code[d] + step) % 4;
            }
        }
    }
    text(&code_name(code), x + 14.0, y + 156.0, 18.0, INK);
    let r = Rect::new(x + 14.0, y + 172.0, 260.0, 36.0);
    if text_button("Travel", r, HIGHLIGHT, input) {
        *action = Some(Command::DialFairyRing(code));
    }
    // The travel log.
    let lx = x + 296.0;
    draw_rectangle(lx, y + 12.0, w - 310.0, h - 52.0, SLATE_DARK);
    draw_rectangle_lines(lx, y + 12.0, w - 310.0, h - 52.0, 1.5, BRASS_DARK);
    text("Travel log", lx + 6.0, y + 30.0, 16.0, HIGHLIGHT);
    if log.is_empty() {
        text("No rings visited yet.", lx + 6.0, y + 52.0, 14.0, INK);
    }
    for (i, name) in log.iter().take(10).enumerate() {
        let Some(c) = code_of(name) else {
            continue;
        };
        let row = Rect::new(lx + 2.0, y + 38.0 + i as f32 * 19.0, w - 314.0, 18.0);
        let hover = row.contains(input.mouse);
        if hover {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
            ui.hover_text = format!("Set the dials to {}", code_name(c));
            if input.left_clicked {
                code = c;
            }
        }
        let place = name.trim_start_matches("Ring of the ");
        text(&code_name(c), lx + 6.0, row.y + 14.0, 13.0, HIGHLIGHT);
        text(place, lx + 104.0, row.y + 14.0, 13.0, INK);
    }
    if let Some(dial) = ui.fairy_dial.as_mut() {
        *dial = (from, code);
    }
}
