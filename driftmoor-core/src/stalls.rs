//! Market stalls: what each one sells, and which way its counter faces.
//!
//! A stall is a counter under a cloth canopy, open to the street on one side.
//! https://oldschool.runescape.wiki/w/Market_stall
//!
//! The silk stall (`ObjectKind::SilkStall`) is the one you can steal from; the others
//! (`ObjectKind::MarketStall`) are town dressing you can browse. Names and lines here are
//! Driftmoor's own.

use crate::types::TilePos;
use crate::world::{Terrain, World};

/// What a stall has out on its counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wares {
    Silk,
    Bread,
    Fruit,
    Fish,
    Pottery,
    Spice,
    Furs,
}

impl Wares {
    pub const ALL: [Wares; 7] = [
        Wares::Silk,
        Wares::Bread,
        Wares::Fruit,
        Wares::Fish,
        Wares::Pottery,
        Wares::Spice,
        Wares::Furs,
    ];

    /// The stall's name in menus and examine text.
    pub fn stall_name(self) -> &'static str {
        match self {
            Wares::Silk => "Silk stall",
            Wares::Bread => "Baker's stall",
            Wares::Fruit => "Fruit stall",
            Wares::Fish => "Fishmonger's stall",
            Wares::Pottery => "Potter's stall",
            Wares::Spice => "Spice stall",
            Wares::Furs => "Fur stall",
        }
    }

    /// What you hear and see when you browse the stall.
    pub fn browse_line(self) -> &'static str {
        match self {
            Wares::Silk => "Bolts of dyed silk, folded tight. The trader watches your hands.",
            Wares::Bread => "Round loaves, still warm. The baker's sold out of seed buns.",
            Wares::Fruit => "Apples, pears and a crate of something yellow and knobbly.",
            Wares::Fish => "This morning's catch on wet straw. It smells like it.",
            Wares::Pottery => "Jugs and bowls, a few with a thumbprint in the glaze.",
            Wares::Spice => "Little sacks of red and gold powder. Your eyes water.",
            Wares::Furs => "Pelts hung to air. The trader swears they're all rabbit.",
        }
    }
}

/// The four sides of a tile. North is towards lower y.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    /// One tile step in this direction.
    pub fn offset(self) -> (i32, i32) {
        match self {
            Side::North => (0, -1),
            Side::East => (1, 0),
            Side::South => (0, 1),
            Side::West => (-1, 0),
        }
    }
}

/// How far around a stall we look to see where the street is.
const LOOK: i32 = 4;

/// Which way a stall's counter faces: towards the paved, open ground around it (a square
/// or a street), away from walls, water and grass verges. Only terrain counts, so the
/// answer never changes while the game runs.
pub fn front(world: &World, pos: TilePos) -> Side {
    front_by(pos, |p| match world.get_terrain(p) {
        t if !t.is_walkable() => 0,
        Terrain::StoneFloor | Terrain::DirtPath | Terrain::Sand | Terrain::Bridge => 2,
        _ => 1,
    })
}

/// `front` over any map: `weight` says how inviting a tile is to stand on (0 = can't).
/// The stall faces the side with the most weight; on a tie the earlier of south, east,
/// west, north wins, and a stall with nothing to go on faces south.
pub fn front_by(pos: TilePos, weight: impl Fn(TilePos) -> i32) -> Side {
    let (mut sx, mut sy) = (0i32, 0i32);
    for dy in -LOOK..=LOOK {
        for dx in -LOOK..=LOOK {
            if (dx, dy) == (0, 0) {
                continue;
            }
            let w = weight(TilePos::new(pos.x + dx, pos.y + dy));
            sx += w * dx.signum();
            sy += w * dy.signum();
        }
    }
    // A side with no room right in front of it is never the front.
    let open = |s: Side| {
        let (dx, dy) = s.offset();
        weight(TilePos::new(pos.x + dx, pos.y + dy)) > 0
    };
    let score = |s: Side| match s {
        Side::North => -sy,
        Side::South => sy,
        Side::East => sx,
        Side::West => -sx,
    };
    [Side::South, Side::East, Side::West, Side::North]
        .into_iter()
        .filter(|&s| open(s))
        .max_by_key(|&s| {
            (
                score(s),
                match s {
                    Side::South => 3,
                    Side::East => 2,
                    Side::West => 1,
                    Side::North => 0,
                },
            )
        })
        .unwrap_or(Side::South)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of paving from (0,0) to (10,10) with grass round it and a wall at y = -2.
    fn square(p: TilePos) -> i32 {
        if p.y <= -2 {
            0
        } else if (0..=10).contains(&p.x) && (0..=10).contains(&p.y) {
            2
        } else {
            1
        }
    }

    #[test]
    fn stalls_on_the_edge_of_a_square_face_into_it() {
        assert_eq!(front_by(TilePos::new(5, 0), square), Side::South);
        assert_eq!(front_by(TilePos::new(5, 10), square), Side::North);
        assert_eq!(front_by(TilePos::new(0, 5), square), Side::East);
        assert_eq!(front_by(TilePos::new(10, 5), square), Side::West);
    }

    #[test]
    fn a_stall_never_faces_a_wall_right_in_front() {
        // Paving only to the north, but a wall on that side: it turns away.
        let walled = |p: TilePos| {
            if p.y == 4 {
                0
            } else if p.y < 5 {
                2
            } else {
                1
            }
        };
        assert_ne!(front_by(TilePos::new(0, 5), walled), Side::North);
        // Nowhere to stand at all: south by default.
        assert_eq!(front_by(TilePos::new(0, 0), |_| 0), Side::South);
    }

    #[test]
    fn every_wares_has_its_own_name_and_line() {
        let names: std::collections::HashSet<_> =
            Wares::ALL.iter().map(|w| w.stall_name()).collect();
        assert_eq!(names.len(), Wares::ALL.len());
        for w in Wares::ALL {
            assert!(w.stall_name().ends_with("stall"));
            assert!(w.browse_line().ends_with('.'));
        }
    }
}
