//! Which building and ground style a place has. Each kingdom builds and grows in its own way
//! (OSRS's regions look distinct: the swamps, the sandstone desert, the fjords, the
//! Wilderness; https://oldschool.runescape.wiki/w/Morytania). Core only names the style;
//! `render::palette` turns it into wall, roof and ground colours.

use super::DUNGEON_Y;
use super::base::{BLIGHT, DESERT, ELVEN, HAUNTED_LANDS, JUNGLE_ISLE};
use crate::types::TilePos;

/// A region's look: how its houses are built and how its ground is tinted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// The green middle kingdom: plaster walls under red tiles.
    Heartland,
    /// The white kingdom: pale stone under slate.
    WhiteKingdom,
    /// The western kingdom: timber and thatch on lush grass.
    Westland,
    /// The frozen north: dark log halls under turf.
    Fjord,
    /// The desert: sandstone with flat roofs on warm ground.
    Desert,
    /// The haunted lands: weathered grey walls on dull, grey-green ground.
    Haunted,
    /// The elven woods: pale stone under green-blue roofs.
    Elven,
    /// The jungle isles: bamboo and palm thatch.
    Jungle,
    /// The Blightlands: sooty stone.
    Blight,
    /// The dwarven city under the mountains (Deephammer's cavern).
    Dwarven,
    /// Below the surface.
    Underground,
}

/// Deephammer's great cavern (x0, y0, x1, y1), where the dwarves build in their own style
/// (`regions::underworld::deephammer`).
const DWARF_CAVERN: (i32, i32, i32, i32) = (1124, 1238, 1296, 1390);

/// The style of the place at `pos`. The borders are the kingdoms' drawn lines; the ground
/// tint is smoothed across them when drawn.
pub fn style_at(pos: TilePos) -> Style {
    if pos.y >= DUNGEON_Y {
        let (x0, y0, x1, y1) = DWARF_CAVERN;
        let dwarven = (x0..=x1).contains(&pos.x) && (y0..=y1).contains(&pos.y);
        return if dwarven {
            Style::Dwarven
        } else {
            Style::Underground
        };
    }
    // Back to atlas coordinates (see `worldgen::at`).
    let ax = (pos.x as f32 + 0.5) * 1.25 + 2160.0;
    let ay = 3990.0 - (pos.y as f32 + 0.5) * 1.25;
    let (bx0, by0, bx1, by1) = BLIGHT;
    let inside = |pts: &[(i32, i32)]| inside_atlas(pts, ax, ay);
    if (bx0 as f32..=bx1 as f32).contains(&ax) && (by0 as f32..=by1 as f32).contains(&ay) {
        Style::Blight
    } else if ax < 2946.0 && ay >= 3580.0 {
        Style::Fjord
    } else if inside(&HAUNTED_LANDS) {
        Style::Haunted
    } else if inside(DESERT) || (ax > 3150.0 && ay < 2900.0) {
        Style::Desert
    } else if inside(ELVEN) {
        Style::Elven
    } else if inside(JUNGLE_ISLE) || (ax - 2760.0).hypot(ay - 2745.0) < 60.0 {
        // The jungle isle and the monkey atoll.
        Style::Jungle
    } else if ax < 2745.0 {
        Style::Westland
    } else if ax < 3100.0 {
        Style::WhiteKingdom
    } else {
        Style::Heartland
    }
}

/// Whether the atlas point (ax, ay) lies inside the atlas polygon `pts` (even-odd rule).
fn inside_atlas(pts: &[(i32, i32)], ax: f32, ay: f32) -> bool {
    let mut inside = false;
    for i in 0..pts.len() {
        let (a, c) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ay0, ay1) = (a.1 as f32, c.1 as f32);
        if (ay0 <= ay && ay1 > ay) || (ay1 <= ay && ay0 > ay) {
            let x = a.0 as f32 + (ay - ay0) / (ay1 - ay0) * (c.0 - a.0) as f32;
            if ax < x {
                inside = !inside;
            }
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::{Style, style_at};
    use crate::types::TilePos;

    #[test]
    fn each_kingdoms_towns_have_its_own_style() {
        for (town, x, y, style) in [
            ("Millbrook", 812, 600, Style::Heartland),
            ("Ashford", 842, 482, Style::Heartland),
            ("Whitehold", 644, 497, Style::WhiteKingdom),
            ("Rimwick", 628, 620, Style::WhiteKingdom),
            ("Ardenmoor", 386, 546, Style::Westland),
            ("Seer's Rest", 444, 398, Style::Westland),
            ("Skjoldvik", 400, 258, Style::Fjord),
            ("Dunerest", 958, 816, Style::Desert),
            ("Wellspring", 998, 878, Style::Desert),
            ("Leafhaven", 111, 652, Style::Elven),
            ("Brimharbour", 494, 625, Style::Jungle),
            ("Monkey Atoll", 481, 999, Style::Jungle),
            ("Ashwatch Refuge", 774, 279, Style::Blight),
            ("Deephammer", 1210, 1314, Style::Dwarven),
            ("a dungeon", 40, 1095, Style::Underground),
        ] {
            assert_eq!(style_at(TilePos::new(x, y)), style, "{town}");
        }
    }

    #[test]
    fn every_kingdom_builds_in_its_own_style() {
        use Style::*;
        let world = crate::world::World::template();
        for style in [
            Heartland,
            WhiteKingdom,
            Westland,
            Fjord,
            Desert,
            Haunted,
            Elven,
            Jungle,
            Blight,
            Dwarven,
        ] {
            let built = world.buildings.iter().filter(|b| b.style == style);
            assert!(built.count() >= 3, "no {style:?} buildings");
        }
    }

    #[test]
    fn the_haunted_lands_are_their_own_style() {
        let haunted = (0..1400)
            .step_by(7)
            .flat_map(|x| (0..1040).step_by(7).map(move |y| TilePos::new(x, y)))
            .filter(|&p| crate::worldgen::base::in_haunted_lands(p))
            .collect::<Vec<_>>();
        assert!(haunted.len() > 100);
        // The same polygon, give or take a tile of rounding along its edge.
        let other = haunted.iter().filter(|&&p| style_at(p) != Style::Haunted);
        assert!(other.count() * 50 < haunted.len());
    }
}
