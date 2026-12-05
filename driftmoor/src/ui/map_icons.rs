//! Map icon sprites (original designs drawn from shapes) for the minimap, the world map and
//! its Key. Where they go comes from `driftmoor_core::map_icons`.

use driftmoor_core::map_icons::{IconKind, MapIcon};
use driftmoor_core::quests::QuestStatus;
use macroquad::prelude::*;

/// The world's fixed icons, worked out once.
pub(crate) fn cached<'a>(
    slot: &'a mut Option<Vec<MapIcon>>,
    world: &crate::world::World,
) -> &'a [MapIcon] {
    slot.get_or_insert_with(|| driftmoor_core::map_icons::world_icons(world))
}

/// The quest-start icons over the quest givers in the world now.
pub(crate) fn quest_icons(v: &super::HudView) -> Vec<MapIcon> {
    let npcs = v.npcs.iter().map(|n| (n.kind, n.pos));
    driftmoor_core::map_icons::quest_icons(npcs, v.quests)
}

fn badge_colour(kind: IconKind, quest: Option<QuestStatus>) -> Color {
    match kind {
        IconKind::Bank => Color::new(0.85, 0.68, 0.18, 1.0),
        IconKind::Shop => Color::new(0.25, 0.45, 0.85, 1.0),
        IconKind::Altar => Color::new(0.92, 0.92, 0.95, 1.0),
        IconKind::Anvil => Color::new(0.5, 0.52, 0.56, 1.0),
        IconKind::Furnace => Color::new(0.35, 0.2, 0.15, 1.0),
        IconKind::Range => Color::new(0.7, 0.25, 0.2, 1.0),
        IconKind::Transport => Color::new(0.2, 0.62, 0.6, 1.0),
        IconKind::Dungeon => Color::new(0.45, 0.33, 0.22, 1.0),
        IconKind::Water => Color::new(0.62, 0.84, 0.96, 1.0),
        IconKind::Quest => match quest {
            Some(QuestStatus::Completed) => Color::new(0.25, 0.7, 0.25, 1.0),
            Some(QuestStatus::InProgress) => Color::new(0.9, 0.8, 0.2, 1.0),
            _ => Color::new(0.85, 0.25, 0.2, 1.0),
        },
    }
}

/// One icon centred on `c`, `r` pixels across from the middle: a dark-rimmed badge with a
/// small picture on it.
pub(crate) fn draw_icon(kind: IconKind, quest: Option<QuestStatus>, c: Vec2, r: f32) {
    let (x, y) = (c.x.round(), c.y.round());
    draw_circle(x, y, r + 1.2, Color::new(0.0, 0.0, 0.0, 0.85));
    draw_circle(x, y, r, badge_colour(kind, quest));
    let s = r / 6.0;
    let dark = Color::new(0.1, 0.08, 0.06, 1.0);
    let light = Color::new(1.0, 0.95, 0.75, 1.0);
    match kind {
        // A stack of three coins.
        IconKind::Bank => {
            for k in 0..3 {
                let cy = y + 2.0 * s - k as f32 * 1.8 * s;
                draw_rectangle(x - 3.0 * s, cy - s, 6.0 * s, 2.0 * s, light);
                draw_rectangle_lines(x - 3.0 * s, cy - s, 6.0 * s, 2.0 * s, 1.0, dark);
            }
        }
        // A sack tied at the neck.
        IconKind::Shop => {
            draw_circle(x, y + 1.2 * s, 2.8 * s, light);
            draw_triangle(
                vec2(x - 1.6 * s, y - 3.2 * s),
                vec2(x + 1.6 * s, y - 3.2 * s),
                vec2(x, y - 0.8 * s),
                light,
            );
        }
        // A four-pointed star.
        IconKind::Altar => {
            let col = Color::new(0.35, 0.3, 0.6, 1.0);
            draw_triangle(vec2(x, y - 4.0 * s), vec2(x - s, y), vec2(x + s, y), col);
            draw_triangle(vec2(x, y + 4.0 * s), vec2(x - s, y), vec2(x + s, y), col);
            draw_triangle(vec2(x - 4.0 * s, y), vec2(x, y - s), vec2(x, y + s), col);
            draw_triangle(vec2(x + 4.0 * s, y), vec2(x, y - s), vec2(x, y + s), col);
        }
        // An anvil: a wide top, a waist and a foot.
        IconKind::Anvil => {
            draw_rectangle(x - 3.5 * s, y - 2.0 * s, 7.0 * s, 1.8 * s, dark);
            draw_rectangle(x - 1.0 * s, y - 0.4 * s, 2.0 * s, 2.0 * s, dark);
            draw_rectangle(x - 2.5 * s, y + 1.5 * s, 5.0 * s, 1.3 * s, dark);
        }
        // A flame.
        IconKind::Furnace => {
            let flame = Color::new(1.0, 0.6, 0.15, 1.0);
            draw_circle(x, y + 1.2 * s, 2.2 * s, flame);
            draw_triangle(
                vec2(x - 2.2 * s, y + 1.2 * s),
                vec2(x + 2.2 * s, y + 1.2 * s),
                vec2(x + 0.4 * s, y - 4.0 * s),
                flame,
            );
            draw_circle(x, y + 1.8 * s, 1.0 * s, Color::new(1.0, 0.9, 0.4, 1.0));
        }
        // A pot with a lid knob.
        IconKind::Range => {
            draw_rectangle(x - 3.0 * s, y - 1.0 * s, 6.0 * s, 3.5 * s, dark);
            draw_rectangle(x - 3.6 * s, y - 1.8 * s, 7.2 * s, 1.0 * s, dark);
            draw_circle(x, y - 2.4 * s, 0.8 * s, dark);
        }
        // A right-pointing arrow.
        IconKind::Transport => {
            draw_rectangle(x - 3.5 * s, y - 0.9 * s, 4.0 * s, 1.8 * s, light);
            draw_triangle(
                vec2(x + 3.8 * s, y),
                vec2(x + 0.5 * s, y - 2.8 * s),
                vec2(x + 0.5 * s, y + 2.8 * s),
                light,
            );
        }
        // A dark doorway in a hillside.
        IconKind::Dungeon => {
            draw_circle(x, y - 0.4 * s, 2.4 * s, dark);
            draw_rectangle(x - 2.4 * s, y - 0.4 * s, 4.8 * s, 3.2 * s, dark);
        }
        // A falling drop.
        IconKind::Water => {
            let drop = Color::new(0.1, 0.32, 0.66, 1.0);
            draw_circle(x, y + 1.0 * s, 2.2 * s, drop);
            draw_triangle(
                vec2(x, y - 3.8 * s),
                vec2(x - 2.1 * s, y + 0.6 * s),
                vec2(x + 2.1 * s, y + 0.6 * s),
                drop,
            );
        }
        // An exclamation mark.
        IconKind::Quest => {
            let col = if quest == Some(QuestStatus::InProgress) {
                dark
            } else {
                WHITE
            };
            draw_rectangle(x - 0.9 * s, y - 3.8 * s, 1.8 * s, 4.6 * s, col);
            draw_rectangle(x - 0.9 * s, y + 1.8 * s, 1.8 * s, 1.8 * s, col);
        }
    }
}
