//! The spellbook: a level-ordered grid of spell icons. Spells the player lacks the level
//! or runes for are darkened (or hidden by the filter), and the tooltip lists the level,
//! each rune against what the player holds, and the max hit.

use super::*;
use crate::assets::glyphs::Glyph;
use crate::types::ItemId;
use crate::ui::menu::{TIP_BAD, TIP_GOOD};
use driftmoor_core::spells::{CombatSpell, TELEPORTS, has_runes};

/// One spell in the book.
struct Spell {
    name: &'static str,
    glyph: Glyph,
    level: u32,
    runes: &'static [(ItemId, u32)],
    max_hit: Option<u32>,
    /// The combat spell it arms, for the armed outline.
    combat: Option<CombatSpell>,
    act: Command,
}

/// Every spell, ordered by level as in OSRS.
/// https://oldschool.runescape.wiki/w/Standard_spellbook
fn spells() -> Vec<Spell> {
    let mut all = vec![
        Spell {
            name: "Home Teleport",
            glyph: Glyph::HomeTeleport,
            level: 0,
            runes: &[],
            max_hit: None,
            combat: None,
            act: Command::CastHomeTeleport,
        },
        Spell {
            name: "Minigame Teleport",
            glyph: Glyph::MinigameTeleport,
            level: 0,
            runes: &[],
            max_hit: None,
            combat: None,
            // Opens the list of minigames (see below).
            act: Command::CastMinigameTeleport(0),
        },
    ];
    all.extend(CombatSpell::ALL.iter().map(|&spell| Spell {
        name: spell.name(),
        glyph: Glyph::Combat(spell),
        level: spell.level(),
        runes: spell.runes(),
        max_hit: Some(spell.max_hit()),
        combat: Some(spell),
        act: Command::ArmSpell(Some(spell)),
    }));
    all.extend(TELEPORTS.iter().enumerate().map(|(i, t)| Spell {
        name: t.name,
        glyph: Glyph::Teleport(i),
        level: t.level,
        runes: t.runes,
        max_hit: None,
        combat: None,
        act: Command::CastTeleport(i),
    }));
    all.sort_by_key(|s| s.level);
    all
}

/// The spell's tooltip: name, level, each rune as held/needed (green when there are
/// enough, red when not) and the max hit.
fn tooltip(spell: &Spell, magic: u32, inv: &Inventory) -> String {
    let mark = |ok: bool| if ok { TIP_GOOD } else { TIP_BAD };
    let mut lines = vec![spell.name.to_string()];
    if spell.level > 0 {
        lines.push(format!(
            "{}Level {} Magic",
            mark(magic >= spell.level),
            spell.level
        ));
    }
    if spell.runes.is_empty() {
        lines.push("No runes needed".to_string());
    }
    for &(id, n) in spell.runes {
        let have = inv.count(id);
        lines.push(format!(
            "{}{}: {}/{}",
            mark(have >= n),
            id.def().name,
            have,
            n
        ));
    }
    if let Some(max) = spell.max_hit {
        lines.push(format!("Max hit: {max}"));
    }
    lines.join("\n")
}

/// The spellbook. A combat spell is picked here and cast at the next thing clicked.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (px, py) = panel_origin();
    let pw = PANEL_INNER_W;
    text("Spellbook", px, py + 16.0, 19.0, HIGHLIGHT);
    // The filter hides the spells that can't be cast yet.
    let filter = v.settings.spell_filter;
    let fb = Rect::new(px + pw - 78.0, py, 74.0, 22.0);
    frame::button(fb.x, fb.y, fb.w, fb.h, filter, fb.contains(mouse));
    centered(
        if filter { "Filter: on" } else { "Filter: off" },
        fb.x + fb.w / 2.0,
        fb.y + 16.0,
        14.0,
        INK,
    );
    if fb.contains(mouse) {
        ui.hover_text = if filter {
            "Show every spell".to_string()
        } else {
            "Hide spells you can't cast".to_string()
        };
        if left_clicked {
            *action = Some(Command::ToggleSpellFilter);
        }
    }
    let magic = v.skills.get_level(Skill::Magic);
    let castable = |s: &Spell| magic >= s.level && has_runes(s.runes, v.inventory);
    let shown: Vec<Spell> = spells()
        .into_iter()
        .filter(|s| !filter || castable(s))
        .collect();
    let (cw, ch) = (pw / 4.0, 58.0);
    for (i, spell) in shown.into_iter().enumerate() {
        let r = Rect::new(
            px + (i % 4) as f32 * cw,
            py + 30.0 + (i / 4) as f32 * (ch + 2.0),
            cw - 2.0,
            ch,
        );
        let hover = r.contains(mouse);
        let armed = spell.combat.is_some() && ui.armed_spell == spell.combat;
        if hover {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.06));
        }
        if armed {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, BRASS);
        }
        // Darkened when the level or runes are short.
        let tint = if castable(&spell) {
            WHITE
        } else {
            Color::new(0.3, 0.3, 0.3, 1.0)
        };
        v.models.draw_glyph(
            spell.glyph,
            r.x + (r.w - 48.0) / 2.0,
            r.y + (r.h - 48.0) / 2.0,
            48.0,
            tint,
        );
        if hover {
            ui.hover_text = if spell.combat.is_some() {
                format!("Cast {} -> (pick a target)", spell.name)
            } else {
                format!("Cast {}", spell.name)
            };
            ui.hovered_item = Some(tooltip(&spell, magic, v.inventory));
            let picks_place = matches!(spell.act, Command::CastMinigameTeleport(_));
            if picks_place && (left_clicked || (input.right_clicked && !input.menu_open)) {
                minigame_menu(ui, input);
            } else if left_clicked {
                // Clicking the armed spell again puts it away.
                *action = Some(if armed {
                    Command::ArmSpell(None)
                } else {
                    spell.act
                });
            }
        }
    }
}

/// Minigame Teleport's list of places, as a menu at the mouse.
fn minigame_menu(ui: &mut UiState, input: &Input) {
    let options = driftmoor_core::rules::teleport::minigames()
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
