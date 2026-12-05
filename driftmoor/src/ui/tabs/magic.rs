//! The spellbook.

use super::*;

/// The spellbook.
pub(super) fn draw(ui: &mut UiState, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text("Spellbook", px, py + 16.0, 19.0, HIGHLIGHT);
    let spells: [(&str, &str, Color, Command); 5] = [
        (
            "Home Teleport",
            "Free",
            Color::new(0.55, 0.8, 1.0, 1.0),
            Command::CastHomeTeleport,
        ),
        ("Gust Bolt", "1 Air, 1 Mind", INK, Command::CastGustBolt),
        (
            "Flame Bolt",
            "3 Fire, 2 Air, 1 Mind",
            Color::new(1.0, 0.6, 0.25, 1.0),
            Command::CastFlameBolt,
        ),
        (
            "Frost Storm",
            "4 Death, 2 Blood, 6 Water",
            Color::new(0.6, 0.9, 1.0, 1.0),
            Command::CastFrostStorm,
        ),
        (
            "Crimson Drain",
            "2 Death, 4 Blood",
            Color::new(1.0, 0.35, 0.35, 1.0),
            Command::CastCrimsonDrain,
        ),
    ];
    // Combat spells and teleports in a grid of buttons; hover for the rune cost.
    let teleports = crate::spells::TELEPORTS.iter().enumerate().map(|(i, t)| {
        (
            t.name,
            t.rune_text(),
            Color::new(0.75, 0.6, 1.0, 1.0),
            Command::CastTeleport(i),
        )
    });
    let all: Vec<(&str, String, Color, Command)> = spells
        .into_iter()
        .map(|(n, c, col, a)| (n, c.to_string(), col, a))
        .chain(teleports)
        .collect();
    let (cw, ch) = (pw / 3.0, 74.0);
    for (i, (name, cost, col, act)) in all.into_iter().enumerate() {
        let x = px + (i % 3) as f32 * cw;
        let y = py + 26.0 + (i / 3) as f32 * (ch + 4.0);
        let hover = Rect::new(x, y, cw - 4.0, ch).contains(mouse);
        let r = frame::button(x, y, cw - 4.0, ch, false, hover);
        let words: Vec<&str> = name.split_whitespace().collect();
        for (k, w) in words.iter().enumerate() {
            centered(w, x + cw / 2.0 - 2.0, y + 24.0 + k as f32 * 16.0, 15.0, col);
        }
        if r.contains(mouse) {
            ui.hover_text = format!("Cast {} ({})", name, cost);
            if left_clicked {
                *action = Some(act);
            }
        }
    }
}
