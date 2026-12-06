//! The underworld: Deephammer, the dwarven city under the mountains, and the
//! Shimmering Glade, a fairy realm hidden in a cavern of its own.
//!
//! Both live in the underworld rectangle of the dungeon band. Deephammer is reached
//! by the minecart network, the Glade by the fairy rings.

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId, MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{ObjectKind, Terrain, TransportKind};
use crate::worldgen::{Builder, DUNGEON_Y, LabelKind, dungeon_area, hash};

mod deephammer;

fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

/// A walled room: the floor is laid first, its border included (so it also works on cave
/// floor, where `Builder::building` would put no walls), then walls and doorways.
fn room(
    b: &mut Builder,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    wall: Terrain,
    floor: Terrain,
    doors: &[TilePos],
) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if b.get(t(x, y)).is_some_and(|c| c != Terrain::Water) {
                b.set(t(x, y), floor);
            }
        }
    }
    for &d in doors {
        if b.get(d) == Some(Terrain::CaveWall) {
            b.set(d, floor);
        }
    }
    b.building(t(x0, y0), t(x1, y1), wall, floor, doors);
}

/// A dwarven house: walls, roof and doors in the dwarves' own style (`Style::Dwarven`),
/// over a wooden floor.
fn dwarf_hall(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, doors: &[TilePos]) {
    room(
        b,
        x0,
        y0,
        x1,
        y1,
        Terrain::HouseWall,
        Terrain::WoodFloor,
        doors,
    );
}

pub fn build(b: &mut Builder) {
    let (ax0, ay0, ax1, ay1) = dungeon_area("underworld");
    // Solid rock first, so nothing can leak out of the rectangle.
    b.cave_rock(t(ax0, ay0), t(ax1, ay1));
    deephammer::build(b);
    glade(b);
    // This pass runs after every kingdom has dug its dungeons, so it can tidy the
    // whole underground band at once.
    seal_band(b);
    smooth_caves(b);
}

// ---------------------------------------------------------------------- the whole band

/// Water down here that touches no floor at all is left-over sea between the dungeon
/// rectangles (it showed as blue borders around the desert dungeons): make it rock.
fn seal_band(b: &mut Builder) {
    let w = MAP_WIDTH as usize;
    let idx = |x: i32, y: i32| (y - DUNGEON_Y) as usize * w + x as usize;
    let h = (MAP_HEIGHT - DUNGEON_Y) as usize;
    let mut seen = vec![false; w * h];
    let water =
        |b: &Builder, x: i32, y: i32| y >= DUNGEON_Y && b.get(t(x, y)) == Some(Terrain::Water);
    for y0 in DUNGEON_Y..MAP_HEIGHT {
        for x0 in 0..MAP_WIDTH {
            if seen[idx(x0, y0)] || !water(b, x0, y0) {
                continue;
            }
            seen[idx(x0, y0)] = true;
            let mut comp = vec![t(x0, y0)];
            let mut i = 0;
            let mut shore = false;
            while i < comp.len() {
                let p = comp[i];
                i += 1;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (x, y) = (p.x + dx, p.y + dy);
                    if water(b, x, y) {
                        if !seen[idx(x, y)] {
                            seen[idx(x, y)] = true;
                            comp.push(t(x, y));
                        }
                    } else if b.get(t(x, y)).is_some_and(|c| c.is_walkable()) {
                        shore = true;
                    }
                }
            }
            if !shore {
                for p in comp {
                    b.set(p, Terrain::CaveWall);
                }
            }
        }
    }
}

/// Fill the one-tile notches that rough cave edges leave behind (they read as
/// doorways into solid rock), repeatedly, so dead-end slivers close up too. A tile is
/// only filled when everything walkable around it lies on its one open side, so no
/// passage is ever cut; occupied and protected tiles (ladders, landings, spawns) stay.
fn smooth_caves(b: &mut Builder) {
    let ground = |c: Terrain| {
        matches!(
            c,
            Terrain::CaveFloor | Terrain::StoneFloor | Terrain::Grass | Terrain::DarkGrass
        )
    };
    for _ in 0..40 {
        let mut fill = Vec::new();
        for y in DUNGEON_Y + 1..MAP_HEIGHT - 1 {
            for x in 1..MAP_WIDTH - 1 {
                let p = t(x, y);
                if !b.get(p).is_some_and(ground)
                    || b.occupied(p)
                    || b.is_protected(p)
                    || b.is_reserved(p)
                {
                    continue;
                }
                let rock = |dx: i32, dy: i32| b.get(t(x + dx, y + dy)) == Some(Terrain::CaveWall);
                let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                let open: Vec<(i32, i32)> = sides
                    .iter()
                    .copied()
                    .filter(|&(dx, dy)| !rock(dx, dy))
                    .collect();
                let lonely = match open[..] {
                    // A notch: everything passable around it must touch its open side.
                    [(ox, oy)] => (-1..=1).all(|dy: i32| {
                        (-1..=1).all(|dx: i32| {
                            let on_open_side = (ox != 0 && dx == ox) || (oy != 0 && dy == oy);
                            (dx == 0 && dy == 0) || on_open_side || !b.walkable(t(x + dx, y + dy))
                        })
                    }),
                    // A speck hanging on by at most one corner.
                    [] => {
                        (-1..=1)
                            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                            .filter(|&(dx, dy)| b.walkable(t(x + dx, y + dy)))
                            .count()
                            <= 2
                    }
                    _ => false,
                };
                if lonely {
                    fill.push(p);
                }
            }
        }
        if fill.is_empty() {
            break;
        }
        for p in fill {
            b.set(p, Terrain::CaveWall);
        }
    }
}

// ---------------------------------------------------------------------- the Glade

fn glade(b: &mut Builder) {
    let c = t(1350, 1316);
    b.cave_room(c, 40, 70);
    // Grass and dark grass where the cave was.
    for y in c.y - 72..=c.y + 72 {
        for x in c.x - 42..=c.x + 42 {
            if b.get(t(x, y)) == Some(Terrain::CaveFloor) {
                let g = if hash(x / 4, y / 4) % 3 == 0 {
                    Terrain::DarkGrass
                } else {
                    Terrain::Grass
                };
                b.set(t(x, y), g);
            }
        }
    }
    // A moonlit pond.
    b.blob(t(1366, 1290), 6, 4, Terrain::Water, false);

    // Fairy houses (doors toward the ring).
    let homes = [
        (1330, 1266, 1338, 1273, t(1334, 1273)),
        (1360, 1268, 1368, 1275, t(1364, 1275)),
        (1325, 1340, 1333, 1347, t(1329, 1340)),
        (1368, 1340, 1376, 1347, t(1372, 1340)),
        (1340, 1360, 1348, 1367, t(1344, 1360)),
    ];
    for &(x0, y0, x1, y1, d) in &homes {
        b.house(t(x0, y0), t(x1, y1), d);
    }
    b.house(t(1320, 1300), t(1330, 1308), t(1330, 1304));
    b.house(t(1370, 1300), t(1380, 1308), t(1370, 1304));

    // Paths from the ring to every door.
    let doors = [
        t(1334, 1274),
        t(1364, 1276),
        t(1329, 1339),
        t(1372, 1339),
        t(1344, 1359),
        t(1331, 1304),
        t(1369, 1304),
    ];
    for d in doors {
        b.road(&[c, t(d.x, c.y), d], 1);
    }

    // The ring itself, in a clearing of dark grass.
    for y in -3..=3 {
        for x in -3..=3 {
            if x * x + y * y <= 10 {
                b.set(t(c.x + x, c.y + y), Terrain::DarkGrass);
            }
        }
    }
    b.station(
        TransportKind::FairyRing,
        c,
        t(c.x, c.y + 1),
        "Ring of the Shimmering Glade",
        "Fairy rings",
        0,
    );

    b.shop(
        "Glimmerwing Sundries",
        t(1325, 1304),
        &[
            (ItemId::VialOfWater, 10),
            (ItemId::Tinderbox, 3),
            (ItemId::Knife, 3),
            (ItemId::Egg, 10),
            (ItemId::BucketOfMilk, 5),
            (ItemId::Baguette, 10),
            (ItemId::GlimmerStaff, 3),
        ],
    );
    b.shop(
        "The Dewdrop Runery",
        t(1375, 1304),
        &[
            (ItemId::AirRune, 500),
            (ItemId::MindRune, 500),
            (ItemId::WaterRune, 300),
            (ItemId::EarthRune, 300),
            (ItemId::FireRune, 300),
            (ItemId::DeathRune, 50),
            (ItemId::BloodRune, 25),
        ],
    );
    b.item_spawn(t(1377, 1302), ItemId::MindRune, 3, 100);
    b.item_spawn(t(1334, 1269), ItemId::AirRune, 5, 100);
    b.item_spawn(t(1344, 1364), ItemId::Egg, 1, 60);

    // Fairy folk.
    for (x, y) in [(1340, 1290), (1360, 1330), (1350, 1350), (1335, 1320)] {
        b.npc(NpcKind::Woman, t(x, y));
    }
    b.npc(NpcKind::Man, t(1365, 1310));

    // Glowing trees everywhere else.
    for y in c.y - 70..=c.y + 70 {
        for x in c.x - 40..=c.x + 40 {
            let p = t(x, y);
            let far = (x - c.x).pow(2) + (y - c.y).pow(2) > 49;
            if far && hash(x * 3 + 1, y * 5 + 2) % 100 < 14 {
                b.scenery(p, ObjectKind::Tree);
            }
        }
    }
    // A circle of trees around the clearing.
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        let p = t(
            c.x + (a.cos() * 6.0).round() as i32,
            c.y + (a.sin() * 6.0).round() as i32,
        );
        b.scenery(p, ObjectKind::Tree);
    }

    b.label("Shimmering Glade", t(1350, 1300), LabelKind::Area);
}
