//! Builds the upper floors of `crate::floors::FLOORS`: each floor's room in the
//! underground band over its building's footprint, the staircases and ladders that
//! join the floors one plane at a time, and who lives up there.
//!
//! Runs after every kingdom pass, so the band is dug and the buildings stand.
//! https://oldschool.runescape.wiki/w/Staircase

use super::Builder;
use crate::creatures::Cr;
use crate::floors::{Climb, FLOORS, UpperFloor, on_plane};
use crate::types::{ItemId as I, TilePos};
use crate::world::{ObjectKind, Terrain, TransportKind};

fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

#[derive(Clone, Copy)]
enum Kind {
    Stairs,
    Ladder,
}

pub fn build(b: &mut Builder) {
    for f in FLOORS {
        room(b, f);
    }
    // Tower of Torment: the keep's staircase to the first floor, then a ladder by the
    // south wall on up to the top.
    column(
        b,
        "Tower of Torment",
        Kind::Stairs,
        t(1016, 353),
        t(1016, 354),
        0,
        1,
    );
    column(
        b,
        "Tower of Torment",
        Kind::Ladder,
        t(1016, 368),
        t(1016, 367),
        1,
        3,
    );
    // Millbrook Castle: one staircase in the north-east corner, ground to second floor.
    column(
        b,
        "Millbrook Castle",
        Kind::Stairs,
        t(844, 611),
        t(843, 611),
        0,
        2,
    );

    // The tower's floors keep their monsters, worse the higher you climb.
    let tower = |plane: u8, x: i32, y: i32| on_plane("Tower of Torment", t(x, y), plane).unwrap();
    b.creatures(Cr::CrawlingHand, tower(1, 1010, 362), 4, 3);
    b.creatures(Cr::Banshee, tower(1, 1022, 362), 4, 3);
    b.creatures(Cr::Bloodveld, tower(2, 1010, 360), 3, 3);
    b.creatures(Cr::Gargoyle, tower(2, 1022, 360), 3, 3);
    b.creatures(Cr::Nechryael, tower(3, 1010, 360), 3, 3);
    b.creatures(Cr::AbyssalDemon, tower(3, 1022, 360), 3, 3);
    b.item_spawn(tower(1, 1016, 357), I::Bones, 1, 100);
    b.item_spawn(tower(3, 1016, 358), I::DeathRune, 5, 400);
    // The castle's upper rooms: a guard on the first floor, a quiet store above.
    let castle = |plane: u8, x: i32, y: i32| on_plane("Millbrook Castle", t(x, y), plane).unwrap();
    b.npc(crate::combat::NpcKind::Guard, castle(1, 836, 618));
    b.item_spawn(castle(2, 833, 624), I::Logs, 1, 100);
}

/// The floor's room: paving inside the footprint, a wall round it (doors and all are
/// closed up here), and rock (drawn as nothing) outside.
fn room(b: &mut Builder, f: &UpperFloor) {
    for gy in f.ground_min.y..=f.ground_max.y {
        for gx in f.ground_min.x..=f.ground_max.x {
            let g = t(gx, gy);
            let p = f.from_ground(g);
            b.remove_object(p);
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| f.inside(t(gx + dx, gy + dy)));
            let terrain = if f.inside(g) {
                match f.shape {
                    crate::floors::Shape::Rect => Terrain::WoodFloor,
                    crate::floors::Shape::Round => Terrain::StoneFloor,
                }
            } else if near {
                Terrain::CastleWall
            } else {
                Terrain::CaveWall
            };
            b.set_raw(p, terrain);
            // Later tidying of the caves leaves the room alone.
            b.reserve(p);
        }
    }
}

/// A staircase or ladder at surface tile `at` on each plane from `lo` to `hi` of
/// `building`, landing on `land` (beside it) on the plane it leads to. The lowest one
/// leads up, the highest down, and those between go both ways.
fn column(b: &mut Builder, building: &str, kind: Kind, at: TilePos, land: TilePos, lo: u8, hi: u8) {
    let spot = |k: u8, g: TilePos| on_plane(building, g, k).expect("a floor for every plane");
    for k in lo..=hi {
        let p = spot(k, at);
        let up = (k < hi).then(|| spot(k + 1, land));
        let down = (k > lo).then(|| spot(k - 1, land));
        let tk = match (kind, up.is_some()) {
            (Kind::Stairs, true) => TransportKind::StairsUp,
            (Kind::Stairs, false) => TransportKind::StairsDown,
            (Kind::Ladder, true) => TransportKind::LadderUp,
            (Kind::Ladder, false) => TransportKind::LadderDown,
        };
        b.remove_object(p);
        if !b.get(p).is_some_and(|t| t.is_walkable()) {
            b.set_raw(p, Terrain::StoneFloor);
        }
        b.protect(spot(k, land));
        if let Some(object_id) = b.object(p, ObjectKind::Transport(tk)) {
            b.climbs.push(Climb {
                object_id,
                pos: p,
                up,
                down,
            });
        }
    }
}
