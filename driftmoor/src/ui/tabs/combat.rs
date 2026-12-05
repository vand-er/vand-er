//! Attack styles, auto-retaliate and the special attack bar.

use super::*;

/// Attack styles, auto-retaliate and the special attack bar.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let HudView {
        skills,
        equipment,
        combat_style,
        spec_energy,
        spec_armed,
        special,
        settings,
        ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text(
        &format!("Combat level {}", skills.combat_level()),
        px,
        py + 16.0,
        19.0,
        HIGHLIGHT,
    );
    let weapon = equipment
        .worn
        .get(&EquipSlot::Weapon)
        .map(|w| w.id.def().name)
        .unwrap_or("Unarmed");
    text(weapon, px, py + 36.0, 15.0, INK);
    use crate::rules::attack_type::{
        effective_style, is_ranged_weapon, style_buttons, weapon_melee_type,
    };
    let weapon_id = equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
    let buttons = style_buttons(weapon_id);
    // A style the weapon lacks shows as the button it acts like.
    let shown = if buttons.iter().any(|b| b.0 == combat_style) {
        combat_style
    } else {
        let acts = effective_style(weapon_id, combat_style);
        buttons
            .iter()
            .find(|b| effective_style(weapon_id, b.0) == acts)
            .map_or(buttons[0].0, |b| b.0)
    };
    for (i, (style, name)) in buttons.iter().enumerate() {
        let x = px + (i % 2) as f32 * (pw / 2.0);
        let y = py + 50.0 + (i / 2) as f32 * 62.0;
        let r = frame::button(
            x,
            y,
            pw / 2.0 - 4.0,
            56.0,
            shown == *style,
            Rect::new(x, y, pw / 2.0 - 4.0, 56.0).contains(mouse),
        );
        centered(name, r.x + r.w / 2.0, r.y + 24.0, 17.0, INK);
        // The attack type, then the skill the style trains.
        let line = if is_ranged_weapon(weapon_id) {
            match style {
                CombatStyle::Defensive => "Ranged, Defence",
                _ => "Ranged",
            }
            .to_string()
        } else {
            let trains = match effective_style(weapon_id, *style) {
                CombatStyle::Accurate => "Attack",
                CombatStyle::Aggressive => "Strength",
                CombatStyle::Defensive => "Defence",
                CombatStyle::Controlled => "Shared",
            };
            format!(
                "{} - {}",
                weapon_melee_type(weapon_id, *style).name(),
                trains
            )
        };
        centered(&line, r.x + r.w / 2.0, r.y + 44.0, 13.0, HIGHLIGHT);
        if left_clicked && r.contains(mouse) {
            *action = Some(Command::SetCombatStyle(*style));
        }
    }
    // Special attack bar
    let y = py + 190.0;
    let r = Rect::new(px, y, pw, 30.0);
    draw_rectangle(r.x, r.y, r.w, r.h, SLATE_DARK);
    draw_rectangle(
        r.x + 2.0,
        r.y + 2.0,
        (r.w - 4.0) * spec_energy as f32 / 100.0,
        r.h - 4.0,
        if special.is_none() {
            Color::new(0.32, 0.34, 0.33, 1.0)
        } else if spec_armed {
            HIGHLIGHT
        } else {
            Color::new(0.2, 0.6, 0.5, 1.0)
        },
    );
    draw_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        2.0,
        if spec_armed { HIGHLIGHT } else { BRASS_DARK },
    );
    let label = match special {
        Some(_) => format!("Special attack: {}%", spec_energy),
        None => "No special attack".to_string(),
    };
    centered(
        &label,
        r.x + r.w / 2.0,
        r.y + 20.0,
        16.0,
        if spec_armed { BLACK } else { INK },
    );
    if r.contains(mouse) {
        ui.hovered_item = v.special_tip.map(str::to_string);
        ui.hover_text = match special {
            Some(spec) => format!("Use special attack: {spec}"),
            None => "This weapon has no special attack".to_string(),
        };
        if left_clicked && special.is_some() {
            *action = Some(Command::ToggleSpecialAttack);
        }
    }
    // Auto Retaliate, lit while on.
    let on = settings.auto_retaliate;
    let r = Rect::new(px, y + 44.0, pw, 40.0);
    frame::button(r.x, r.y, r.w, r.h, on, r.contains(mouse));
    let label = if on {
        "Auto Retaliate: on"
    } else {
        "Auto Retaliate: off"
    };
    centered(label, r.x + r.w / 2.0, r.y + 26.0, 18.0, INK);
    if left_clicked && r.contains(mouse) {
        *action = Some(Command::ToggleAutoRetaliate);
    }
}
