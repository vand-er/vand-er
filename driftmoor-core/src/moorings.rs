//! Moorings: where the ship at a gangplank lies.
//!
//! In OSRS a ship route leaves from a dock with a ship tied up alongside it, and you walk
//! up the gangplank to board. https://oldschool.runescape.wiki/w/Charter_ship
//!
//! Driftmoor's gangplanks are placed on the nearest free tile to their stop, usually the end
//! or the edge of a pier. A ship is moored broadside to the quay on the side with the most
//! open water, a plank's walk from the gangplank. Berths are worked out once, when the world
//! is made (`World::moorings`), so ships never shift while the game runs and nothing is
//! saved. Fishing spots keep out from under the hulls. The ship's look is Driftmoor's own.

use crate::stalls::Side;
use crate::types::TilePos;
use crate::world::{ObjectKind, Terrain, TransportKind, World};
use std::collections::HashSet;

/// The water a moored hull covers: this many tiles out from the quay...
pub const BEAM: i32 = 3;
/// ...and this many either side of its middle, along the quay: a ship, or where there's
/// no room for one, a smaller cutter.
pub const SHIP_HALF_LENGTH: i32 = 3;
pub const CUTTER_HALF_LENGTH: i32 = 2;
/// At most this many tiles of quay between a gangplank and the water.
pub const MAX_GAP: i32 = 3;

/// Whether `wet` of a hull's `tiles` is enough to float it: six in seven, so a reed bed or
/// a rock may poke through, a beach may not.
fn floats(wet: usize, tiles: usize) -> bool {
    wet * 7 >= tiles * 6
}

/// Where a gangplank's ship lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Berth {
    /// The side of the gangplank the ship is on.
    pub side: Side,
    /// Tiles of quay between the gangplank and the water (the ramp crosses them).
    pub gap: i32,
    /// How far the hull's middle sits along the quay from the gangplank, in tiles, towards
    /// the side turned a quarter clockwise from `side` (`along`).
    pub slide: i32,
    /// Tiles either side of the hull's middle: `SHIP_HALF_LENGTH` or `CUTTER_HALF_LENGTH`.
    pub half_length: i32,
}

impl Berth {
    /// One tile along the quay: the side turned a quarter clockwise (north -> east).
    pub fn along(self) -> (i32, i32) {
        let (dx, dy) = self.side.offset();
        (-dy, dx)
    }

    /// The tile under the middle of the hull.
    pub fn hull_centre(self, plank: TilePos) -> TilePos {
        let (dx, dy) = self.side.offset();
        let (ax, ay) = self.along();
        let out = self.gap + 1 + BEAM / 2;
        TilePos::new(
            plank.x + dx * out + ax * self.slide,
            plank.y + dy * out + ay * self.slide,
        )
    }

    /// Every tile the hull covers.
    pub fn hull_tiles(self, plank: TilePos) -> impl Iterator<Item = TilePos> {
        let (dx, dy) = self.side.offset();
        let (ax, ay) = self.along();
        (1..=BEAM).flat_map(move |d| {
            (-self.half_length..=self.half_length).map(move |a| {
                let (out, a) = (self.gap + d, a + self.slide);
                TilePos::new(plank.x + dx * out + ax * a, plank.y + dy * out + ay * a)
            })
        })
    }
}

/// The berth of the ship at the gangplank on `plank`, or `None` where there's no open
/// water near enough to float one (a landing with no ship in).
pub fn berth(world: &World, plank: TilePos) -> Option<Berth> {
    world
        .moorings
        .iter()
        .find(|(p, _)| *p == plank)
        .map(|&(_, b)| b)
}

/// Whether a moored hull covers `p` (fishing spots keep out from under them).
pub fn under_hull(world: &World, p: TilePos) -> bool {
    world
        .moorings
        .iter()
        .any(|&(plank, b)| b.hull_tiles(plank).any(|t| t == p))
}

/// Every gangplank's berth, worked out once when the world is made. A hull floats on open
/// water with nothing on it (fishing spots stay clear), and never on another hull.
pub fn moor_all(world: &World) -> Vec<(TilePos, Berth)> {
    let gangplank = ObjectKind::Transport(TransportKind::Gangplank);
    let taken: HashSet<TilePos> = world.objects.iter().map(|o| o.pos).collect();
    let mut hulls: HashSet<TilePos> = HashSet::new();
    let mut out = Vec::new();
    for o in world.objects.iter().filter(|o| o.kind == gangplank) {
        let water = |p: TilePos| {
            world.get_terrain(p) == Terrain::Water && !taken.contains(&p) && !hulls.contains(&p)
        };
        if let Some(b) = berth_by(o.pos, water) {
            hulls.extend(b.hull_tiles(o.pos));
            out.push((o.pos, b));
        }
    }
    out
}

/// `berth` over any map: `water(p)` says whether a hull can float on `p`. Each side looks
/// past the quay (at most `MAX_GAP` tiles) for the first water, then counts the water under
/// a hull there, slid along the quay to find room (never so far that the ramp misses the
/// straight of its side, so at most `half_length - 1` tiles). A ship beats a cutter; then
/// the most water wins, then the shorter walk, then the smaller slide, then south, east,
/// west, north.
pub fn berth_by(plank: TilePos, water: impl Fn(TilePos) -> bool) -> Option<Berth> {
    let water = &water;
    let slides = [0, 1, -1, 2, -2];
    let mut best: Option<((i32, usize, i32, i32, bool, i32), Berth)> = None;
    for (rank, side) in [Side::South, Side::East, Side::West, Side::North]
        .into_iter()
        .enumerate()
    {
        let (dx, dy) = side.offset();
        let Some(gap) = (0..=MAX_GAP)
            .find(|&g| water(TilePos::new(plank.x + dx * (g + 1), plank.y + dy * (g + 1))))
        else {
            continue;
        };
        for half_length in [SHIP_HALF_LENGTH, CUTTER_HALF_LENGTH] {
            for slide in slides.into_iter().filter(|s: &i32| s.abs() < half_length) {
                let berth = Berth {
                    side,
                    gap,
                    slide,
                    half_length,
                };
                let (mut wet, mut tiles) = (0, 0);
                for p in berth.hull_tiles(plank) {
                    tiles += 1;
                    wet += water(p) as usize;
                }
                let order = (
                    half_length,
                    wet,
                    -gap,
                    -slide.abs(),
                    slide > 0,
                    -(rank as i32),
                );
                if floats(wet, tiles) && best.is_none_or(|(o, _)| order > o) {
                    best = Some((order, berth));
                }
            }
        }
    }
    best.map(|(_, berth)| berth)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pier three tiles wide (x 0..=2) running north into the sea from a beach at y >= 10.
    fn pier(p: TilePos) -> bool {
        let on_pier = (0..=2).contains(&p.x) && (0..10).contains(&p.y);
        !on_pier && p.y < 10
    }

    #[test]
    fn a_ship_lies_alongside_the_pier_on_the_gangplanks_side() {
        // A gangplank on the east edge of the pier: the ship is straight off it.
        let b = berth_by(TilePos::new(2, 4), pier).unwrap();
        assert_eq!(
            b,
            Berth {
                side: Side::East,
                gap: 0,
                slide: 0,
                half_length: SHIP_HALF_LENGTH
            }
        );
        assert_eq!(b.hull_centre(TilePos::new(2, 4)), TilePos::new(4, 4));
        // In the middle of the pier, a tile of planking to cross on either side: east wins
        // the tie with west.
        let b = berth_by(TilePos::new(1, 4), pier).unwrap();
        assert_eq!(
            b,
            Berth {
                side: Side::East,
                gap: 1,
                slide: 0,
                half_length: SHIP_HALF_LENGTH
            }
        );
    }

    #[test]
    fn the_ship_takes_the_side_with_the_most_water() {
        // At the very end of the pier the sea is straight off the north edge: no planks
        // to cross, so north beats east and west.
        let b = berth_by(TilePos::new(1, 0), pier).unwrap();
        assert_eq!(
            b,
            Berth {
                side: Side::North,
                gap: 0,
                slide: 0,
                half_length: SHIP_HALF_LENGTH
            }
        );
        assert!(b.hull_tiles(TilePos::new(1, 0)).all(pier));
        // A landing stage in open water with two rocks off its south side: the ship ties
        // up east, where nothing pokes through the hull.
        let rocks = |p: TilePos| p != TilePos::new(0, 0) && !(p.x == 0 && (2..=3).contains(&p.y));
        assert_eq!(
            berth_by(TilePos::new(0, 0), rocks).unwrap().side,
            Side::East
        );
        // By the beach a hull straight off the pier would run aground: it slides out to sea.
        let b = berth_by(TilePos::new(1, 9), pier).unwrap();
        assert_eq!((b.gap, b.slide.abs()), (1, 2));
        assert!(b.hull_centre(TilePos::new(1, 9)).y < 9);
    }

    #[test]
    fn a_cutter_ties_up_where_a_ship_has_no_room() {
        // Open water south of the quay only between x = 4 and x = 8, past a beach strip.
        let cove = |p: TilePos| p.y >= 2 && (4..=8).contains(&p.x);
        let b = berth_by(TilePos::new(5, 0), cove).unwrap();
        assert_eq!(
            (b.side, b.gap, b.half_length),
            (Side::South, 1, CUTTER_HALF_LENGTH)
        );
        assert!(b.hull_tiles(TilePos::new(5, 0)).all(cove));
        // The hull slides one tile east (South's quarter-clockwise is west, so -1).
        assert_eq!(b.slide, -1);
    }

    #[test]
    fn no_ship_without_open_water() {
        assert_eq!(berth_by(TilePos::new(5, 5), |_| false), None);
        // A pond too small for a hull.
        let pond = |p: TilePos| (6..=7).contains(&p.x) && (4..=6).contains(&p.y);
        assert_eq!(berth_by(TilePos::new(5, 5), pond), None);
        // Water too far past the quay.
        let far = |p: TilePos| p.x >= 10;
        assert_eq!(berth_by(TilePos::new(5, 5), far), None);
    }

    #[test]
    fn a_hull_covers_beam_by_length_tiles_past_the_gap() {
        let b = Berth {
            side: Side::North,
            gap: 2,
            slide: 0,
            half_length: SHIP_HALF_LENGTH,
        };
        let tiles: Vec<_> = b.hull_tiles(TilePos::new(0, 0)).collect();
        assert_eq!(tiles.len(), (BEAM * (2 * SHIP_HALF_LENGTH + 1)) as usize);
        assert!(
            tiles
                .iter()
                .all(|p| (-5..=-3).contains(&p.y) && p.x.abs() <= SHIP_HALF_LENGTH)
        );
        assert_eq!(b.hull_centre(TilePos::new(0, 0)), TilePos::new(0, -4));
    }
}
