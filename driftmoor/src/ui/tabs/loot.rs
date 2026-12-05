//! The loot tracker: drops by monster, with kill counts and Trading Post value.
//! https://github.com/runelite/runelite/wiki/Loot-Tracker

use super::*;
use driftmoor_core::text::commas;

/// A small button with a label; true when it was left-clicked.
pub(super) fn small_button(label: &str, r: Rect, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, 14.0, INK);
    input.left_clicked && hover
}

/// Drops by monster, the most recent first; hover a monster for everything it dropped.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let (px, py, pw) = (PANEL_INNER_X, PANEL_Y + 6.0, PANEL_INNER_W);
    let gold = Color::new(1.0, 0.82, 0.3, 1.0);
    text("Loot Tracker", px, py + 16.0, 19.0, HIGHLIGHT);
    if small_button("Reset", Rect::new(px + pw - 60.0, py, 58.0, 22.0), input) {
        *action = Some(Command::ResetLootTracker);
    }
    text(
        &format!("Total: {} gp", commas(v.loot.total_value())),
        px,
        py + 40.0,
        15.0,
        gold,
    );
    if v.loot.sources.is_empty() {
        text("Kill something to start.", px, py + 64.0, 15.0, INK);
        return;
    }
    for (i, src) in v.loot.sources.iter().take(7).enumerate() {
        let y = py + 50.0 + i as f32 * 40.0;
        let r = Rect::new(px, y, pw, 37.0);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.18));
        text(
            &format!("{} x {}", src.name, src.kills),
            px + 4.0,
            y + 15.0,
            15.0,
            INK,
        );
        let value = format!("{} gp", commas(src.value()));
        let w = measure_text(&value, None, 14, 1.0).width;
        text(&value, px + pw - w - 4.0, y + 15.0, 14.0, gold);
        let items = src.by_value();
        let mut line = items
            .iter()
            .map(|s| format!("{} x {}", s.id.def().name, commas(s.amount as u64)))
            .collect::<Vec<_>>()
            .join(", ");
        if items.is_empty() {
            line = "Nothing".to_string();
        }
        // Cut the line to the panel width.
        let fits = |l: &str| measure_text(l, None, 13, 1.0).width <= pw - 8.0;
        if !fits(&line) {
            while !line.is_empty() && !fits(&format!("{line}...")) {
                line.pop();
            }
            line = format!("{}...", line.trim_end_matches([',', ' ']));
        }
        text(
            &line,
            px + 4.0,
            y + 31.0,
            13.0,
            Color::new(0.8, 0.78, 0.7, 1.0),
        );
        if r.contains(input.mouse) {
            let mut tip = format!("{} ({} kills)", src.name, src.kills);
            for s in items.iter().take(12) {
                let value = driftmoor_core::economy::TradingPost::value_of(std::slice::from_ref(s));
                tip.push_str(&format!(
                    "\n{} x {} ({} gp)",
                    s.id.def().name,
                    commas(s.amount as u64),
                    commas(value)
                ));
            }
            ui.hovered_item = Some(tip);
        }
    }
}
