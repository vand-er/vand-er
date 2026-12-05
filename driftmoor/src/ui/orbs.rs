//! The status orbs beside the minimap.

use super::*;

/// Hitpoints, prayer, run energy and special attack orbs beside the minimap.
pub(super) fn draw_orbs(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    running: &mut bool,
) {
    let HudView {
        skills,
        current_hp,
        prayer_points,
        run_energy,
        active_prayers,
        spec_energy,
        spec_armed,
        hp_regen,
        spec_regen,
        special,
        poisoned,
        ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let max_hp = skills.get_level(Skill::Hitpoints).max(1);
    let max_pray = skills.get_level(Skill::Prayer).max(1);
    let run_col = if *running {
        Color::new(0.85, 0.7, 0.2, 1.0)
    } else {
        Color::new(0.45, 0.4, 0.3, 1.0)
    };
    let orbs = [
        (
            vec2(744.0, 78.0),
            current_hp as f32 / max_hp as f32,
            if poisoned {
                Color::new(0.2, 0.65, 0.15, 1.0)
            } else {
                Color::new(0.75, 0.12, 0.12, 1.0)
            },
            OrbGlyph::Heart,
            current_hp,
            false,
            "Hitpoints",
        ),
        (
            vec2(744.0, 120.0),
            prayer_points / max_pray as f32,
            Color::new(0.2, 0.55, 0.9, 1.0),
            OrbGlyph::Star,
            prayer_points.ceil() as u32,
            !active_prayers.is_empty(),
            "Prayer",
        ),
        (
            vec2(758.0, 162.0),
            run_energy / 100.0,
            run_col,
            OrbGlyph::Boot,
            run_energy as u32,
            *running,
            "Toggle run",
        ),
        (
            vec2(784.0, 200.0),
            spec_energy as f32 / 100.0,
            if special.is_some() {
                Color::new(0.2, 0.65, 0.55, 1.0)
            } else {
                Color::new(0.32, 0.34, 0.33, 1.0)
            },
            OrbGlyph::Blade,
            spec_energy as u32,
            spec_armed,
            "Use special attack",
        ),
    ];
    let regen = [hp_regen, None, None, spec_regen];
    for (i, (c, fill, col, glyph, value, lit, name)) in orbs.into_iter().enumerate() {
        frame::orb(c.x, c.y, fill, col, glyph, &value.to_string(), lit);
        // Timer to the next restore: a thin arc clockwise from the top of the rim.
        if let Some(p) = regen[i].filter(|p| *p > 0.0) {
            draw_arc(c.x, c.y, 48, 17.0, -90.0, 2.0, 360.0 * p, col);
        }
        if (mouse - c).length() < 18.0 {
            if i == 3 {
                ui.hovered_item = v.special_tip.map(str::to_string);
            }
            ui.hover_text = match (i, special) {
                (0, _) if poisoned => "Cure poison".to_string(),
                (3, Some(spec)) => format!("Use special attack: {spec}"),
                (3, None) => "No special attack".to_string(),
                (1, _) if active_prayers.is_empty() => "Activate Quick-prayers".to_string(),
                (1, _) => "Deactivate prayers".to_string(),
                _ => name.to_string(),
            };
            if left_clicked && i == 0 && poisoned {
                *action = Some(Command::CurePoison);
            } else if left_clicked && i == 1 {
                *action = Some(Command::ToggleQuickPrayers);
            } else if input.right_clicked && i == 1 {
                let option = |label: &str, action| MenuOption {
                    label: label.to_string(),
                    target_name: String::new(),
                    target_color: INK,
                    target_level: None,
                    action,
                };
                let options = vec![
                    option("Activate Quick-prayers", Command::ToggleQuickPrayers),
                    option("Setup Quick-prayers", Command::SetupQuickPrayers),
                ];
                super::quantity::open_menu(ui, input, options);
            } else if left_clicked && i == 2 {
                *action = Some(Command::ToggleRun);
            } else if left_clicked && i == 3 && special.is_some() {
                *action = Some(Command::ToggleSpecialAttack);
            }
        }
    }
}
