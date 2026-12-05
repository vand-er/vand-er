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

fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

/// A walled room: the floor is laid first (so it also works on cave floor), then
/// walls and doorways.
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
    for y in y0 + 1..y1 {
        for x in x0 + 1..x1 {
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

/// A dwarven stone hall with a wooden floor.
fn dwarf_hall(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, doors: &[TilePos]) {
    room(
        b,
        x0,
        y0,
        x1,
        y1,
        Terrain::CastleWall,
        Terrain::WoodFloor,
        doors,
    );
}

/// A row of dwarf homes between x0 and x1, each `w` tiles wide, doors north or south.
fn home_row(b: &mut Builder, x0: i32, x1: i32, y0: i32, y1: i32, w: i32, door_north: bool) {
    let mut x = x0;
    while x + w <= x1 {
        let dy = if door_north { y0 } else { y1 };
        dwarf_hall(b, x, y0, x + w, y1, &[t(x + w / 2, dy)]);
        x += w + 3;
    }
}

/// Pave a street through the cavern: cave floor becomes stone, water becomes a bridge.
fn pave(b: &mut Builder, pts: &[TilePos], width: i32) {
    let r = width / 2;
    for seg in pts.windows(2) {
        let (a, c) = (seg[0], seg[1]);
        let steps = (c.x - a.x).abs().max((c.y - a.y).abs()).max(1);
        for s in 0..=steps {
            let x = a.x + (c.x - a.x) * s / steps;
            let y = a.y + (c.y - a.y) * s / steps;
            for dy in -r..=width - 1 - r {
                for dx in -r..=width - 1 - r {
                    let p = t(x + dx, y + dy);
                    match b.get(p) {
                        Some(Terrain::CaveFloor) => b.set(p, Terrain::StoneFloor),
                        Some(Terrain::Water) => b.set(p, Terrain::Bridge),
                        _ => {}
                    }
                }
            }
        }
    }
}

/// Pave a rectangle (squares, platforms) over cave floor.
fn square(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if b.get(t(x, y)) == Some(Terrain::CaveFloor) {
                b.set(t(x, y), Terrain::StoneFloor);
            }
        }
    }
}

/// A big, almost rectangular cavern with a rough edge (a superellipse).
fn cavern(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    for y in c.y - ry - 1..=c.y + ry + 1 {
        for x in c.x - rx - 1..=c.x + rx + 1 {
            let n = (hash(x, y) % 100) as f32 / 100.0;
            let d = ((x - c.x) as f32 / rx as f32).powi(4) + ((y - c.y) as f32 / ry as f32).powi(4);
            if d + n * 0.15 < 1.0 {
                b.set(t(x, y), Terrain::CaveFloor);
            }
        }
    }
}

pub fn build(b: &mut Builder) {
    let (ax0, ay0, ax1, ay1) = dungeon_area("underworld");
    // Solid rock first, so nothing can leak out of the rectangle.
    b.cave_rock(t(ax0, ay0), t(ax1, ay1));
    deephammer(b);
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

// ---------------------------------------------------------------------- Deephammer

fn deephammer(b: &mut Builder) {
    // The great cavern: x 1124..1296, y 1238..1390.
    cavern(b, t(1210, 1314), 86, 76);

    // A few rock pillars holding up the roof.
    for &(x, y) in &[
        (1130, 1245),
        (1290, 1245),
        (1130, 1384),
        (1290, 1384),
        (1200, 1244),
        (1220, 1386),
    ] {
        for dy in -2..=2 {
            for dx in -2..=2 {
                if dx * dx + dy * dy <= 5 {
                    b.set(t(x + dx, y + dy), Terrain::CaveWall);
                }
            }
        }
    }

    // The Hammerflow, an underground river splitting the city in two, ending in a lake.
    b.river(
        &[
            t(1206, 1246),
            t(1204, 1280),
            t(1208, 1314),
            t(1205, 1350),
            t(1209, 1366),
            t(1214, 1374),
        ],
        5,
    );
    // It wells up from a spring pool under the north wall and drains into the
    // Deepmere, the lake by the south quay.
    b.blob(t(1206, 1245), 6, 3, Terrain::Water, false);
    b.ellipse(t(1226, 1377), 21, 10, Terrain::Water);

    // Streets: three avenues across the river (bridges) and two long north-south streets.
    pave(b, &[t(1127, 1280), t(1294, 1280)], 3);
    pave(b, &[t(1125, 1314), t(1296, 1314)], 5);
    pave(b, &[t(1127, 1350), t(1294, 1350)], 3);
    pave(b, &[t(1160, 1242), t(1160, 1388)], 3);
    pave(b, &[t(1256, 1242), t(1256, 1388)], 3);
    // Quays along the river.
    pave(b, &[t(1200, 1283), t(1200, 1346)], 1);
    pave(b, &[t(1214, 1283), t(1214, 1346)], 1);

    // ---- north-west: the old mine and homes.
    b.mine(
        t(1143, 1251),
        &[
            (ObjectKind::CopperRock, 4),
            (ObjectKind::TinRock, 4),
            (ObjectKind::IronRock, 2),
        ],
    );
    home_row(b, 1132, 1157, 1263, 1277, 10, false);
    // Guard barracks.
    dwarf_hall(b, 1164, 1246, 1198, 1259, &[t(1181, 1259)]);
    b.group(NpcKind::Guard, t(1181, 1252), 4, 3);
    home_row(b, 1164, 1199, 1264, 1277, 9, false);

    // ---- the Great Forge.
    room(
        b,
        1130,
        1284,
        1157,
        1310,
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(1143, 1310), t(1157, 1297)],
    );
    for x in [1133, 1137, 1141, 1145, 1149, 1153] {
        b.object(t(x, 1286), ObjectKind::Furnace);
    }
    for (x, y) in [
        (1135, 1295),
        (1140, 1295),
        (1145, 1295),
        (1150, 1295),
        (1135, 1302),
        (1140, 1302),
        (1145, 1302),
        (1150, 1302),
    ] {
        b.object(t(x, y), ObjectKind::Anvil);
    }
    b.item_spawn(t(1153, 1306), ItemId::Hammer, 1, 100);
    b.creatures(Cr::Dwarf, t(1143, 1299), 4, 5);

    // ---- brewery, tavern and bank.
    dwarf_hall(b, 1164, 1283, 1180, 1296, &[t(1164, 1289), t(1172, 1283)]);
    b.shop("Stonebarrel Brewery", t(1172, 1290), &[(ItemId::Beer, 60)]);
    b.item_spawn(t(1167, 1294), ItemId::Beer, 1, 60);
    dwarf_hall(b, 1183, 1283, 1199, 1296, &[t(1191, 1296), t(1191, 1283)]);
    b.item_spawn(t(1186, 1286), ItemId::Beer, 1, 60);
    b.creatures(Cr::Dwarf, t(1191, 1289), 3, 3);
    b.npc(NpcKind::Cook, t(1196, 1286));
    square(b, 1164, 1298, 1186, 1310);
    b.bank(t(1164, 1298), t(1186, 1310));
    b.npc(NpcKind::Guard, t(1173, 1311));
    b.npc(NpcKind::Guard, t(1178, 1311));

    // ---- west market: tools, food, armour, ore and the general store.
    dwarf_hall(b, 1130, 1319, 1142, 1331, &[t(1136, 1319)]);
    b.shop(
        "Pickforge Tools",
        t(1136, 1325),
        &[
            (ItemId::BronzePickaxe, 10),
            (ItemId::StarmetalPickaxe, 2),
            (ItemId::Hammer, 5),
        ],
    );
    dwarf_hall(b, 1145, 1319, 1157, 1331, &[t(1151, 1319)]);
    b.shop(
        "Mossbread Pantry",
        t(1151, 1325),
        &[
            (ItemId::Baguette, 20),
            (ItemId::CookedMeat, 20),
            (ItemId::Kebab, 10),
            (ItemId::Shrimps, 15),
        ],
    );
    room(
        b,
        1130,
        1334,
        1157,
        1346,
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(1157, 1340), t(1143, 1334)],
    );
    b.shop(
        "Ironbeard Armoury",
        t(1143, 1341),
        &[
            (ItemId::BronzeFullHelm, 5),
            (ItemId::BronzePlatebody, 5),
            (ItemId::BronzePlatelegs, 5),
            (ItemId::IronFullHelm, 3),
            (ItemId::IronPlatebody, 3),
            (ItemId::IronPlatelegs, 3),
        ],
    );
    b.object(t(1133, 1337), ObjectKind::Anvil);
    dwarf_hall(b, 1164, 1319, 1179, 1331, &[t(1171, 1319)]);
    b.shop(
        "Deepvein Ore Exchange",
        t(1171, 1325),
        &[
            (ItemId::CopperOre, 40),
            (ItemId::TinOre, 40),
            (ItemId::IronOre, 25),
            (ItemId::Coal, 40),
        ],
    );
    dwarf_hall(b, 1182, 1319, 1198, 1331, &[t(1190, 1319)]);
    b.shop(
        "Underhill General Goods",
        t(1190, 1325),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Hammer, 5),
            (ItemId::Knife, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzePickaxe, 5),
            (ItemId::VialOfWater, 10),
            (ItemId::Coal, 20),
        ],
    );
    // Market square below the shops.
    square(b, 1163, 1334, 1199, 1346);
    b.creatures(Cr::Dwarf, t(1181, 1340), 6, 6);

    // ---- south-west: the deep mine and more homes.
    b.mine(
        t(1140, 1362),
        &[
            (ObjectKind::CopperRock, 4),
            (ObjectKind::TinRock, 4),
            (ObjectKind::IronRock, 5),
        ],
    );
    b.mine(
        t(1143, 1376),
        &[(ObjectKind::CoalRock, 6), (ObjectKind::IronRock, 3)],
    );
    b.item_spawn(t(1153, 1370), ItemId::BronzePickaxe, 1, 200);
    b.item_spawn(t(1135, 1369), ItemId::Coal, 1, 60);
    b.creatures(Cr::Dwarf, t(1142, 1368), 5, 7);
    home_row(b, 1164, 1199, 1354, 1365, 10, true);
    home_row(b, 1164, 1199, 1370, 1382, 10, true);

    // ---- north-east: the King's Hall and the engineers.
    room(
        b,
        1216,
        1246,
        1252,
        1277,
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(1234, 1277)],
    );
    // An inner throne room at the back.
    room(
        b,
        1224,
        1247,
        1244,
        1258,
        Terrain::CastleWall,
        Terrain::WoodFloor,
        &[t(1234, 1258)],
    );
    for (x, y) in [
        (1231, 1274),
        (1237, 1274),
        (1220, 1262),
        (1248, 1262),
        (1234, 1260),
    ] {
        b.npc(NpcKind::Guard, t(x, y));
    }
    b.creatures(Cr::Dwarf, t(1234, 1252), 2, 2);
    dwarf_hall(b, 1260, 1250, 1284, 1259, &[t(1272, 1259)]);
    b.creatures(Cr::Dwarf, t(1272, 1254), 3, 3);
    home_row(b, 1260, 1290, 1263, 1277, 10, false);

    // ---- east bank, middle: homes and the council hall.
    dwarf_hall(b, 1217, 1283, 1231, 1296, &[t(1224, 1296)]);
    dwarf_hall(b, 1235, 1283, 1252, 1296, &[t(1243, 1296)]);
    room(
        b,
        1217,
        1299,
        1252,
        1310,
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(1234, 1310), t(1217, 1305)],
    );
    b.creatures(Cr::Dwarf, t(1234, 1304), 3, 4);

    // ---- the minecart station.
    square(b, 1259, 1283, 1292, 1310);
    for x in (1262..=1290).step_by(4) {
        b.block(t(x, 1284), Terrain::CaveWall);
    }
    b.station(
        TransportKind::Minecart,
        t(1276, 1296),
        t(1276, 1297),
        "Deephammer",
        "Minecarts",
        20,
    );
    b.npc(NpcKind::Guard, t(1272, 1300));
    b.npc(NpcKind::Guard, t(1280, 1300));

    // ---- east bank, south: homes.
    home_row(b, 1217, 1253, 1319, 1331, 9, true);
    home_row(b, 1217, 1253, 1334, 1346, 9, false);
    home_row(b, 1259, 1291, 1319, 1331, 9, true);
    home_row(b, 1259, 1291, 1334, 1346, 9, false);
    home_row(b, 1259, 1291, 1354, 1366, 9, true);
    home_row(b, 1259, 1291, 1370, 1382, 9, true);
    // A fishing quay on the lake shore.
    square(b, 1236, 1366, 1252, 1386);
    for y in [1370, 1376, 1382] {
        if let Some(x) = (1236..=1252).find(|&x| b.get(t(x, y)) == Some(Terrain::StoneFloor)) {
            b.object(t(x, y), ObjectKind::FishingSpotNet);
        }
    }

    // Dwarves walking the streets.
    for (x, y) in [
        (1150, 1314),
        (1185, 1314),
        (1235, 1314),
        (1275, 1314),
        (1160, 1265),
        (1256, 1265),
        (1160, 1365),
        (1256, 1365),
        (1220, 1280),
        (1230, 1350),
    ] {
        b.creatures(Cr::Dwarf, t(x, y), 2, 3);
    }
    b.npc(NpcKind::Guard, t(1206, 1312));
    b.npc(NpcKind::Guard, t(1208, 1316));

    b.label("Deephammer", t(1210, 1300), LabelKind::City);
    b.label("Deephammer Mine", t(1142, 1370), LabelKind::Area);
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
