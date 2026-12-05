//! The spellbook.

use super::*;
use driftmoor_core::spells::CombatSpell;

/// The spellbook. A combat spell is picked here and cast at the next thing clicked.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text("Spellbook", px, py + 16.0, 19.0, HIGHLIGHT);
    let magic = v.skills.get_level(Skill::Magic);
    let combat = |spell: CombatSpell, cost: &str, col: Color| {
        (
            spell.name(),
            format!("level {}: {}", spell.level(), cost),
            col,
            spell.level(),
            Some(spell),
            Command::ArmSpell(Some(spell)),
        )
    };
    let mut all: Vec<(&str, String, Color, u32, Option<CombatSpell>, Command)> = vec![
        (
            "Home Teleport",
            "Free".to_string(),
            Color::new(0.55, 0.8, 1.0, 1.0),
            0,
            None,
            Command::CastHomeTeleport,
        ),
        (
            "Minigame Teleport",
            "Free".to_string(),
            Color::new(0.55, 0.8, 1.0, 1.0),
            0,
            None,
            // Opens the list of minigames (see below).
            Command::CastMinigameTeleport(0),
        ),
        combat(CombatSpell::GustBolt, "1 Air, 1 Mind", INK),
        combat(
            CombatSpell::FlameBolt,
            "3 Fire, 2 Air, 1 Mind",
            Color::new(1.0, 0.6, 0.25, 1.0),
        ),
        combat(
            CombatSpell::FrostStorm,
            "4 Death, 2 Blood, 6 Water",
            Color::new(0.6, 0.9, 1.0, 1.0),
        ),
        combat(
            CombatSpell::CrimsonDrain,
            "2 Death, 4 Blood",
            Color::new(1.0, 0.35, 0.35, 1.0),
        ),
    ];
    all.extend(crate::spells::TELEPORTS.iter().enumerate().map(|(i, t)| {
        (
            t.name,
            format!("level {}: {}", t.level, t.rune_text()),
            Color::new(0.75, 0.6, 1.0, 1.0),
            t.level,
            None,
            Command::CastTeleport(i),
        )
    }));
    // Spells in a grid of buttons; hover for the level and rune cost. Spells above the
    // player's Magic level are dimmed.
    // Rows shrink to keep every spell inside the panel.
    let rows = all.len().div_ceil(3) as f32;
    let room = PANEL_Y + PANEL_H - (py + 26.0) - 6.0;
    let (cw, ch) = (pw / 3.0, (room / rows - 4.0).min(74.0));
    for (i, (name, cost, col, level, spell, act)) in all.into_iter().enumerate() {
        let x = px + (i % 3) as f32 * cw;
        let y = py + 26.0 + (i / 3) as f32 * (ch + 4.0);
        let hover = Rect::new(x, y, cw - 4.0, ch).contains(mouse);
        let armed = spell.is_some() && ui.armed_spell == spell;
        let r = frame::button(x, y, cw - 4.0, ch, armed, hover);
        let col = if magic < level {
            Color::new(col.r * 0.4, col.g * 0.4, col.b * 0.4, 1.0)
        } else {
            col
        };
        let words: Vec<&str> = name.split_whitespace().collect();
        for (k, w) in words.iter().enumerate() {
            let top = y + ch / 2.0 - 8.0 * words.len() as f32 + 12.0;
            centered(w, x + cw / 2.0 - 2.0, top + k as f32 * 16.0, 15.0, col);
        }
        if r.contains(mouse) {
            ui.hover_text = if spell.is_some() {
                format!("Cast {} -> (pick a target) ({})", name, cost)
            } else {
                format!("Cast {} ({})", name, cost)
            };
            let picks_place = matches!(act, Command::CastMinigameTeleport(_));
            if picks_place && (left_clicked || (input.right_clicked && !input.menu_open)) {
                minigame_menu(ui, input);
            } else if left_clicked {
                // Clicking the armed spell again puts it away.
                *action = Some(if armed { Command::ArmSpell(None) } else { act });
            }
        }
    }
}

/// Minigame Teleport's list of places, as a menu at the mouse.
fn minigame_menu(ui: &mut UiState, input: &Input) {
    let options = driftmoor_core::rules::teleport::MINIGAMES
        .iter()
        .enumerate()
        .map(|(i, (name, _))| MenuOption {
            label: "Teleport to ".to_string(),
            target_name: name.to_string(),
            target_color: Color::new(0.55, 0.8, 1.0, 1.0),
            target_level: None,
            action: Command::CastMinigameTeleport(i),
        })
        .collect();
    super::quantity::open_menu(ui, input, options);
}
