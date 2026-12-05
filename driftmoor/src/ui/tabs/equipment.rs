//! Worn equipment and its combat bonuses.

use super::*;

/// Worn equipment and its combat bonuses.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let HudView {
        models, equipment, ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    let s = 44.0;
    let col0 = px + pw / 2.0 - s / 2.0;
    let slots = [
        (EquipSlot::Head, col0, 0.0),
        (EquipSlot::Cape, col0 - 56.0, 50.0),
        (EquipSlot::Neck, col0, 50.0),
        (EquipSlot::Ammo, col0 + 56.0, 50.0),
        (EquipSlot::Weapon, col0 - 70.0, 100.0),
        (EquipSlot::Body, col0, 100.0),
        (EquipSlot::Shield, col0 + 70.0, 100.0),
        (EquipSlot::Legs, col0, 150.0),
        (EquipSlot::Hands, col0 - 70.0, 200.0),
        (EquipSlot::Feet, col0, 200.0),
        (EquipSlot::Ring, col0 + 70.0, 200.0),
    ];
    for (slot, x, oy) in slots {
        let y = py + 6.0 + oy;
        let r = Rect::new(x, y, s, s);
        draw_rectangle(x, y, s, s, SLATE_DARK);
        draw_rectangle_lines(x, y, s, s, 1.5, BRASS_DARK);
        if let Some(item) = equipment.worn.get(&slot) {
            item_cell(models, *item, x + 3.0, y + 3.0, s - 6.0);
            if r.contains(mouse) {
                ui.hover_text = format!("Remove {}", item.id.def().name);
                ui.hovered_item = Some(item.id.def().name.to_string());
                if left_clicked {
                    *action = Some(Command::UnequipSlot(slot));
                }
            }
        } else {
            centered(
                &format!("{:?}", slot),
                x + s / 2.0,
                y + s / 2.0 + 4.0,
                12.0,
                Color::new(0.6, 0.62, 0.6, 1.0),
            );
        }
    }
    let b = equipment.total_bonuses();
    let y = py + 266.0;
    text("Attack bonus", px, y, 15.0, HIGHLIGHT);
    text(
        &format!(
            "Stab +{}  Slash +{}  Crush +{}",
            b.attack_stab, b.attack_slash, b.attack_crush
        ),
        px,
        y + 18.0,
        14.0,
        INK,
    );
    text("Defence bonus", px, y + 36.0, 15.0, HIGHLIGHT);
    text(
        &format!(
            "Stab +{}  Slash +{}  Crush +{}",
            b.defence_stab, b.defence_slash, b.defence_crush
        ),
        px,
        y + 54.0,
        14.0,
        INK,
    );
    text(
        &format!("Melee strength +{}", b.melee_strength),
        px,
        y + 74.0,
        14.0,
        INK,
    );
}
