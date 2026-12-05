//! Worn equipment, and the full equipment stats behind a button.
//! https://oldschool.runescape.wiki/w/Equipment_Stats

use super::loot::small_button;
use super::*;
use driftmoor_core::items::EquipmentBonus;

/// The faint outline drawn in an empty slot.
const SILHOUETTE: Color = Color::new(0.34, 0.29, 0.23, 1.0);

/// Worn equipment, or its stats when the stats page is open.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    if ui.equipment_stats {
        draw_stats(ui, v, input);
    } else {
        draw_slots(ui, v, input, action);
    }
}

/// The eleven slots; click a worn item to take it off.
fn draw_slots(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let HudView {
        models, equipment, ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (px, py) = panel_origin();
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
            silhouette(slot, x + s / 2.0, y + s / 2.0);
        }
    }
    let r = Rect::new(px + pw / 2.0 - 70.0, py + 262.0, 140.0, 26.0);
    if small_button("Equipment stats", r, input) {
        ui.equipment_stats = true;
    }
}

/// Every bonus the worn items add up to, in three groups, and a button back to the slots.
fn draw_stats(ui: &mut UiState, v: &HudView, input: &Input) {
    let (px, py) = panel_origin();
    let pw = PANEL_INNER_W;
    centered("Equipment Stats", px + pw / 2.0, py + 16.0, 18.0, HIGHLIGHT);
    let [attack, defence, other] = stat_sections(&v.equipment.total_bonuses());
    let row = 17.0;
    let column = |(title, rows): &(&str, Vec<(&str, String)>), x: f32, y: f32, w: f32| {
        text(title, x, y, 15.0, HIGHLIGHT);
        for (i, (name, value)) in rows.iter().enumerate() {
            let ry = y + row * (i + 1) as f32;
            text(name, x, ry, 14.0, INK);
            let col = if value.starts_with('-') {
                Color::new(0.95, 0.45, 0.35, 1.0)
            } else {
                INK
            };
            text(value, x + w - measure(value, 14.0), ry, 14.0, col);
        }
    };
    let half = pw / 2.0;
    column(&attack, px, py + 44.0, half - 10.0);
    column(&defence, px + half + 4.0, py + 44.0, half - 6.0);
    column(&other, px, py + 160.0, pw - 2.0);
    let r = Rect::new(px + pw / 2.0 - 50.0, py + 262.0, 100.0, 26.0);
    if small_button("Back", r, input) {
        ui.equipment_stats = false;
    }
}

/// A bonus with its sign always shown: +0, +12, -5.
fn signed(n: i32) -> String {
    format!("{n:+}")
}

/// The equipment stats in the wiki's order: attack bonuses, defence bonuses, then the
/// rest (strength, magic damage and prayer).
fn stat_sections(b: &EquipmentBonus) -> [(&'static str, Vec<(&'static str, String)>); 3] {
    let five = |stab, slash, crush, magic, ranged| {
        vec![
            ("Stab", signed(stab)),
            ("Slash", signed(slash)),
            ("Crush", signed(crush)),
            ("Magic", signed(magic)),
            ("Ranged", signed(ranged)),
        ]
    };
    [
        (
            "Attack bonus",
            five(
                b.attack_stab,
                b.attack_slash,
                b.attack_crush,
                b.attack_magic,
                b.attack_ranged,
            ),
        ),
        (
            "Defence bonus",
            five(
                b.defence_stab,
                b.defence_slash,
                b.defence_crush,
                b.defence_magic,
                b.defence_ranged,
            ),
        ),
        (
            "Other bonuses",
            vec![
                ("Melee strength", signed(b.melee_strength)),
                ("Ranged strength", signed(b.ranged_strength)),
                ("Magic damage", format!("{}%", signed(b.magic_damage))),
                ("Prayer", signed(b.prayer_bonus)),
            ],
        ),
    ]
}

/// A faint outline of what goes in an empty slot, centred on (cx, cy).
fn silhouette(slot: EquipSlot, cx: f32, cy: f32) {
    let c = SILHOUETTE;
    let bg = SLATE_DARK;
    let rect = |x: f32, y: f32, w: f32, h: f32| draw_rectangle(cx + x, cy + y, w, h, c);
    let tri = |a: (f32, f32), b: (f32, f32), d: (f32, f32)| {
        draw_triangle(
            vec2(cx + a.0, cy + a.1),
            vec2(cx + b.0, cy + b.1),
            vec2(cx + d.0, cy + d.1),
            c,
        )
    };
    match slot {
        EquipSlot::Head => {
            // A round helm with a nose guard and a visor slit.
            draw_circle(cx, cy - 2.0, 11.0, c);
            rect(-11.0, -2.0, 22.0, 11.0);
            draw_rectangle(cx - 8.0, cy + 1.0, 16.0, 3.0, bg);
            rect(-1.5, 1.0, 3.0, 8.0);
        }
        EquipSlot::Cape => {
            // A cloak flaring out from a narrow collar.
            tri((-6.0, -12.0), (6.0, -12.0), (-12.0, 12.0));
            tri((6.0, -12.0), (12.0, 12.0), (-12.0, 12.0));
            draw_line(cx - 7.0, cy - 10.0, cx + 7.0, cy - 10.0, 2.0, bg);
        }
        EquipSlot::Neck => {
            // A chain with a pendant.
            draw_poly_lines(cx, cy - 4.0, 24, 9.0, 0.0, 2.0, c);
            draw_rectangle(cx - 10.0, cy - 14.0, 20.0, 9.0, bg);
            draw_circle(cx, cy + 8.0, 4.5, c);
        }
        EquipSlot::Ammo => {
            // Three arrows leaning together.
            for dx in [-6.0f32, 0.0, 6.0] {
                draw_line(cx + dx, cy + 12.0, cx + dx, cy - 6.0, 2.0, c);
                tri((dx - 3.0, -6.0), (dx + 3.0, -6.0), (dx, -12.0));
                draw_line(cx + dx - 2.5, cy + 12.0, cx + dx, cy + 8.0, 1.5, c);
                draw_line(cx + dx + 2.5, cy + 12.0, cx + dx, cy + 8.0, 1.5, c);
            }
        }
        EquipSlot::Weapon => {
            // A sword, point up and to the right.
            draw_line(cx - 6.0, cy + 6.0, cx + 11.0, cy - 11.0, 4.0, c);
            draw_line(cx - 11.0, cy + 1.0, cx - 1.0, cy + 11.0, 3.0, c);
            draw_line(cx - 6.0, cy + 6.0, cx - 11.0, cy + 11.0, 3.0, c);
            draw_circle(cx - 12.0, cy + 12.0, 2.5, c);
        }
        EquipSlot::Body => {
            // A tunic: shoulders, sleeves and a body.
            rect(-8.0, -11.0, 16.0, 22.0);
            tri((-8.0, -11.0), (-14.0, -6.0), (-8.0, -2.0));
            rect(-14.0, -6.0, 5.0, 10.0);
            tri((8.0, -11.0), (14.0, -6.0), (8.0, -2.0));
            rect(9.0, -6.0, 5.0, 10.0);
            draw_triangle(
                vec2(cx - 4.0, cy - 11.0),
                vec2(cx + 4.0, cy - 11.0),
                vec2(cx, cy - 6.0),
                bg,
            );
        }
        EquipSlot::Shield => {
            // A kite shield with a boss.
            rect(-10.0, -12.0, 20.0, 12.0);
            tri((-10.0, 0.0), (10.0, 0.0), (0.0, 13.0));
            draw_circle(cx, cy - 3.0, 3.0, bg);
        }
        EquipSlot::Legs => {
            // Trousers: a waistband and two legs.
            rect(-9.0, -12.0, 18.0, 6.0);
            rect(-9.0, -6.0, 8.0, 18.0);
            rect(1.0, -6.0, 8.0, 18.0);
        }
        EquipSlot::Hands => {
            // An open glove: palm, four fingers and a thumb.
            rect(-6.0, -1.0, 12.0, 11.0);
            for i in 0..4 {
                rect(-6.0 + i as f32 * 3.2, -11.0, 2.4, 10.0);
            }
            draw_line(cx - 6.0, cy + 3.0, cx - 11.0, cy - 3.0, 3.0, c);
            rect(-5.0, 10.0, 10.0, 3.0);
        }
        EquipSlot::Feet => {
            // A boot: shaft and foot.
            rect(-7.0, -12.0, 9.0, 18.0);
            rect(-7.0, 4.0, 17.0, 7.0);
            draw_circle(cx + 10.0, cy + 7.5, 3.5, c);
        }
        EquipSlot::Ring => {
            // A band with a set stone.
            draw_poly_lines(cx, cy + 3.0, 24, 8.0, 0.0, 3.0, c);
            draw_circle(cx, cy - 7.0, 4.5, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_list_every_bonus_with_its_sign() {
        let b = EquipmentBonus {
            attack_stab: 12,
            attack_magic: -5,
            defence_ranged: -1,
            magic_damage: 15,
            prayer_bonus: 3,
            ..Default::default()
        };
        let [attack, defence, other] = stat_sections(&b);
        assert_eq!(attack.1.len(), 5);
        assert_eq!(defence.1.len(), 5);
        assert_eq!(other.1.len(), 4);
        assert_eq!(attack.1[0], ("Stab", "+12".to_string()));
        assert_eq!(attack.1[1].1, "+0");
        assert_eq!(attack.1[3], ("Magic", "-5".to_string()));
        assert_eq!(defence.1[4], ("Ranged", "-1".to_string()));
        assert_eq!(other.1[2], ("Magic damage", "+15%".to_string()));
        assert_eq!(other.1[3], ("Prayer", "+3".to_string()));
    }
}
