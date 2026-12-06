//! Morytania: the haunted lands east of the holy river.
//!
//! The temple on the bridge, the werewolf village of Hollowmere, the Tower of Torment,
//! the ghost port of Ghostharbour, the swamp towns of Bogmoor and Rotbridge, the
//! fenced graveyard around the Crypts, the walled vampyre city of Nightspire,
//! Gravelock castle and its experiments cave, the swamps, and the two islands off the
//! coast: Corsair Isle and Fossil Isle (with the sea caves of the Deep Kraken).

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId as I, TilePos};
use crate::walls::Side;
use crate::world::{ObjectKind as O, Terrain, TransportKind as K};
use crate::worldgen::{Builder, LabelKind as L, at, dungeon_area, hash};

mod bogmoor;
mod ghostharbour;
mod hollowmere;
mod nightspire;
mod rotbridge;

fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

const GENERAL: &[(I, u32)] = &[
    (I::Knife, 5),
    (I::Tinderbox, 5),
    (I::Hammer, 5),
    (I::Spade, 3),
    (I::Needle, 5),
    (I::Thread, 20),
    (I::BronzePickaxe, 3),
    (I::BronzeAxe, 3),
    (I::VialOfWater, 20),
    (I::SmallFishingNet, 3),
];

pub fn build(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("morytania");
    b.cave_rock(t(x0, y0), t(x1, y1));
    holy_river(b);
    temple(b);
    hollowmere::build(b);
    tower_of_torment(b);
    ghostharbour::build(b);
    bogmoor::build(b);
    crypts(b);
    rotbridge::build(b);
    nightspire::build(b);
    gravelock(b);
    swamps(b);
    roads(b);
    corsair_isle(b);
    fossil_isle(b);
}

/// A building left to rot: walls with holes knocked in them.
fn ruin(b: &mut Builder, a: TilePos, c: TilePos, floor: Terrain) {
    b.building(a, c, Terrain::HouseWall, floor, &[]);
    for y in a.y..=c.y {
        for x in a.x..=c.x {
            let edge = x == a.x || x == c.x || y == a.y || y == c.y;
            let corner = (x == a.x || x == c.x) && (y == a.y || y == c.y);
            let p = t(x, y);
            if edge && !corner && hash(x * 3 + 1, y * 5 + 2) % 3 == 0 && b.get(p) == Some(floor) {
                let outer = [
                    (y == a.y, Side::N),
                    (x == c.x, Side::E),
                    (y == c.y, Side::S),
                    (x == a.x, Side::W),
                ];
                for (on, side) in outer {
                    if on {
                        b.clear_wall_edge(p, side);
                    }
                }
                b.set(p, Terrain::DarkGrass);
            }
        }
    }
}

/// Rows of headstones in a rectangle, skipping a path row.
fn headstones(b: &mut Builder, a: TilePos, c: TilePos, path_y: i32) {
    for y in (a.y..=c.y).step_by(3) {
        if (y - path_y).abs() <= 1 {
            continue;
        }
        for x in (a.x..=c.x).step_by(2) {
            b.block(t(x, y), Terrain::Rock);
        }
    }
}

/// A rectangular tower floor in the underground band: walls, stone floor, and a
/// central chamber with an opening in each side.
// ---------------------------------------------------------------------------- the holy river
fn holy_river(b: &mut Builder) {
    // The river used to start out of nowhere at the edge of the haunted lands; carry
    // it on north to the sea, so it cuts the kingdom off from the west end to end and
    // the temple bridge is the way across.
    b.river(
        &[
            t(990, 318),
            t(990, 302),
            t(996, 288),
            t(1006, 276),
            t(1016, 266),
            t(1024, 258),
        ],
        5,
    );
}

// ---------------------------------------------------------------------------- the temple
fn temple(b: &mut Builder) {
    // The temple hall on the east bank, its door on the road off the bridge.
    b.hall(t(1006, 385), t(1022, 398), &[t(1014, 398)]);
    b.ring(t(1007, 386), t(1021, 389), Terrain::CastleWall, &|p| {
        p.y == 389 && (1012..=1016).contains(&p.x)
    });
    b.object(t(1014, 387), O::Altar);
    b.plaza(t(1011, 399), t(1017, 400));
    for p in [t(1010, 392), t(1018, 394), t(1013, 395)] {
        b.creature(Cr::Druid, p);
    }
    b.item_spawn(t(1008, 396), I::VialOfWater, 1, 100);
    b.label("Temple of the Holy River", at(3412, 3496), L::Area);
}

// ---------------------------------------------------------------------------- Tower of Torment
fn tower_of_torment(b: &mut Builder) {
    let c = t(1016, 360);
    b.tower(c, 11, t(1016, 371));
    b.road(&[t(1016, 372), t(1016, 399)], 3);
    b.ring(t(1011, 351), t(1021, 356), Terrain::CastleWall, &|p| {
        p.y == 356 && (1015..=1017).contains(&p.x)
    });
    b.npc(NpcKind::Guard, t(1014, 368));
    b.label("Tower of Torment", t(1016, 346), L::Dungeon);

    // Its staircase and upper floors, with their monsters, are built by
    // `worldgen::floors` once the underground band is dug.
}

// ---------------------------------------------------------------------------- the Crypts
fn crypts(b: &mut Builder) {
    b.road(&[t(1066, 561), t(1116, 561)], 3);
    b.fenced(t(1108, 548), t(1141, 575), t(1108, 561), None);
    headstones(b, t(1110, 550), t(1114, 573), 561);
    headstones(b, t(1136, 550), t(1139, 573), 561);
    for x in (1116..=1134).step_by(2) {
        b.block(t(x, 550), Terrain::Rock);
        b.block(t(x, 573), Terrain::Rock);
    }
    b.item_spawn(t(1111, 559), I::Bones, 1, 80);
    b.item_spawn(t(1138, 563), I::Bones, 1, 80);
    b.label("the Crypts", at(3565, 3302), L::Area);
}

// ---------------------------------------------------------------------------- Gravelock castle
fn gravelock(b: &mut Builder) {
    b.road(&[t(1086, 399), t(1098, 378), t(1113, 362)], 3);
    b.hall(t(1100, 334), t(1126, 357), &[t(1113, 357)]);
    // Inner rooms: the great hall and the laboratory.
    b.ring(t(1100, 334), t(1126, 346), Terrain::CastleWall, &|p| {
        p.y == 346 && (p.x == 1106 || p.x == 1120)
    });
    b.ring(t(1113, 334), t(1113, 346), Terrain::CastleWall, &|p| {
        p.y == 340
    });
    for c in [t(1100, 334), t(1126, 334), t(1100, 357), t(1126, 357)] {
        b.tower(c, 3, c);
        b.block(c, Terrain::CastleWall);
    }
    b.object(t(1117, 337), O::Anvil);
    b.object(t(1103, 337), O::CookingRange);
    b.item_spawn(t(1104, 343), I::Needle, 1, 200);
    // The graveyard beside the castle.
    b.fenced(t(1076, 334), t(1092, 356), t(1084, 356), None);
    headstones(b, t(1078, 336), t(1090, 353), 345);
    b.item_spawn(t(1084, 354), I::Bones, 1, 80);
    b.creatures(Cr::Zombie, t(1084, 345), 3, 5);
    b.label("Gravelock Castle", t(1113, 328), L::Area);

    // The experiments cave beneath.
    let (x0, y0, _, _) = dungeon_area("morytania");
    let (ox, oy) = (x0 + 10, y0 + 60);
    b.cave_room(t(ox + 8, oy + 6), 6, 4);
    b.cave_room(t(ox + 35, oy + 18), 11, 7);
    b.cave_room(t(ox + 70, oy + 30), 13, 9);
    b.cave_room(t(ox + 30, oy + 45), 9, 6);
    b.cave_tunnel(
        &[t(ox + 8, oy + 6), t(ox + 35, oy + 18), t(ox + 70, oy + 30)],
        3,
    );
    b.cave_tunnel(&[t(ox + 35, oy + 18), t(ox + 30, oy + 45)], 2);
    b.link(
        "morytania: Gravelock experiments cave",
        K::Trapdoor,
        t(1120, 338),
        t(1121, 338),
        "Gravelock Castle laboratory",
        K::LadderUp,
        t(ox + 6, oy + 5),
        t(ox + 7, oy + 6),
        "Experiments cave",
    );
    b.label("Experiments cave", t(1120, 341), L::Dungeon);
    b.region("Experiments cave", t(ox + 35, oy + 18));
    b.region("Experiments cave", t(ox + 70, oy + 30));
    b.creatures(Cr::Zombie, t(ox + 35, oy + 18), 6, 6);
    b.creatures(Cr::Ghoul, t(ox + 70, oy + 30), 7, 8);
    b.creatures(Cr::Zombie, t(ox + 30, oy + 45), 4, 5);
    b.item_spawn(t(ox + 74, oy + 34), I::ResearchNotes, 1, 600);
}

// ---------------------------------------------------------------------------- the swamps
fn swamps(b: &mut Builder) {
    // Black pools in the Mournfen.
    for (x, y, rx, ry) in [
        (1035, 455, 4, 3),
        (1042, 492, 5, 3),
        (1034, 518, 3, 3),
        (1078, 470, 4, 3),
    ] {
        b.blob(t(x, y), rx, ry, Terrain::Water, false);
    }
    // The Rotmarsh drains west through a sluggish creek into the holy river; the swamp
    // road crosses it on the old rotten bridge that gave Rotbridge its name.
    b.blob(t(1100, 597), 6, 4, Terrain::Water, false);
    b.river(
        &[
            t(1096, 599),
            t(1080, 601),
            t(1060, 602),
            t(1040, 603),
            t(1022, 603),
        ],
        3,
    );
    b.road(&[t(1066, 588), t(1069, 612)], 3);
    for (x, y, rx, ry) in [(1128, 640, 5, 3), (1140, 618, 3, 3)] {
        b.blob(t(x, y), rx, ry, Terrain::Water, false);
    }
    b.creatures(Cr::Ghost, t(1033, 466), 6, 10);
    b.creatures(Cr::Ghoul, t(1040, 500), 4, 8);
    b.creatures(Cr::Ghoul, t(1115, 618), 5, 8);
    b.creatures(Cr::Ghost, t(1120, 630), 4, 8);
    b.item_spawn(t(1030, 480), I::GrimySagewort, 1, 300);
    b.label("the Mournfen", t(1030, 470), L::Area);
    b.label("the Rotmarsh", t(1115, 612), L::Area);
}

// ---------------------------------------------------------------------------- roads
fn roads(b: &mut Builder) {
    // Hollowmere east to Nightspire's north gate.
    b.road(&[t(1110, 401), t(1140, 440), t(1153, 476)], 3);
    // Nightspire's west gate down to the Crypts road.
    b.road(&[t(1126, 513), t(1104, 540), t(1104, 561)], 3);
    // Nightspire's south gate to Rotbridge's east gate.
    b.road(&[t(1153, 525), t(1140, 580), t(1110, 627), t(1097, 627)], 3);
    // Ghostharbour's north gate to the castle.
    b.road(&[t(1212, 372), t(1180, 350), t(1128, 350)], 3);
}

// ---------------------------------------------------------------------------- Corsair Isle
fn corsair_isle(b: &mut Builder) {
    b.street(&[t(1208, 807), t(1262, 807)], 3);
    b.road(&[t(1222, 808), t(1222, 838)], 3);
    b.road(&[t(1233, 808), t(1233, 828)], 2);
    b.house(t(1211, 794), t(1221, 805), t(1216, 805));
    b.shop(
        "The Rusty Hook",
        t(1216, 799),
        &[(I::Beer, 30), (I::Kebab, 10), (I::Shrimps, 10)],
    );
    b.item_spawn(t(1213, 796), I::Beer, 1, 100);
    b.house(t(1224, 796), t(1232, 805), t(1228, 805));
    b.shop(
        "Corsair Chandlery",
        t(1228, 800),
        &[
            (I::IronScimitar, 5),
            (I::Shortbow, 3),
            (I::BronzeArrow, 200),
            (I::Plank, 20),
            (I::Hammer, 5),
            (I::Tinderbox, 5),
        ],
    );
    b.house(t(1235, 796), t(1242, 805), t(1238, 805));
    b.house(t(1245, 796), t(1252, 805), t(1248, 805));
    b.house(t(1244, 809), t(1252, 815), t(1248, 809));
    b.street(&[t(1254, 806), t(1262, 775)], 3);
    // The east pier is a fishing jetty: a dirt path down to the shore, planks beyond.
    for y in 808..=830 {
        for x in 1232..=1234 {
            let p = t(x, y);
            let wet = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| b.get(t(x + dx, y + dy)) == Some(Terrain::Water));
            if b.get(p) == Some(Terrain::Bridge) && !wet {
                b.set(p, Terrain::DirtPath);
            }
        }
    }
    b.object(t(1233, 828), O::FishingSpotNet);
    b.creatures(Cr::Pirate, t(1235, 795), 10, 16);
    b.label("Corsair Isle", t(1235, 788), L::Town);

    // The cave in the island's hill.
    b.blob(t(1266, 766), 8, 6, Terrain::Rock, false);
    let (x0, y0, _, _) = dungeon_area("morytania");
    let (ox, oy) = (x0 + 130, y0 + 65);
    b.cave_room(t(ox + 6, oy + 5), 5, 4);
    b.cave_room(t(ox + 28, oy + 15), 10, 6);
    b.cave_room(t(ox + 50, oy + 30), 8, 7);
    b.cave_tunnel(
        &[t(ox + 6, oy + 5), t(ox + 28, oy + 15), t(ox + 50, oy + 30)],
        2,
    );
    b.link(
        "morytania: Corsair Isle cave",
        K::CaveEntrance,
        t(1262, 774),
        t(1262, 775),
        "Corsair Isle cave",
        K::CaveExit,
        t(ox + 4, oy + 4),
        t(ox + 5, oy + 5),
        "Corsair Isle cave exit",
    );
    b.label("Corsair cave", t(1262, 772), L::Dungeon);
    b.region("Corsair cave", t(ox + 28, oy + 15));
    b.creatures(Cr::GiantBat, t(ox + 28, oy + 15), 5, 6);
    b.creatures(Cr::Skeleton, t(ox + 50, oy + 30), 5, 5);
    b.item_spawn(t(ox + 52, oy + 33), I::Coins, 50, 300);
}

// ---------------------------------------------------------------------------- Fossil Isle
fn fossil_isle(b: &mut Builder) {
    // The camp and quay on the west shore.
    b.road(&[t(1222, 150), t(1262, 150)], 3);
    b.plaza(t(1250, 144), t(1264, 156));
    b.house(t(1252, 135), t(1260, 143), t(1256, 143));
    b.shop(
        "Fossil Isle Camp Stores",
        t(1256, 139),
        &[
            (I::BronzePickaxe, 5),
            (I::Hammer, 5),
            (I::Spade, 5),
            (I::Shrimps, 20),
            (I::VialOfWater, 10),
        ],
    );
    b.house(t(1252, 157), t(1260, 164), t(1256, 157));
    b.object(t(1263, 145), O::Furnace);
    b.object(t(1263, 155), O::Anvil);
    b.label("Fossil Isle", at(3765, 3815), L::Area);

    // The volcano in the north-east, with its mine on the slopes.
    let v = t(1305, 112);
    b.blob(v, 11, 9, Terrain::Rock, false);
    b.ellipse(v, 3, 3, Terrain::Lava);
    b.road(&[t(1264, 150), t(1295, 128), t(1305, 125)], 2);
    b.mine(t(1300, 128), &[(O::CoalRock, 7), (O::IronRock, 5)]);
    b.mine(t(1316, 130), &[(O::CoalRock, 5), (O::IronRock, 4)]);
    // A lone puddle the noisy coast left on the east slope.
    for y in 118..=130 {
        for x in 1314..=1330 {
            let wet = |dx: i32, dy: i32| b.get(t(x + dx, y + dy)) == Some(Terrain::Water);
            if wet(0, 0) && !wet(1, 0) && !wet(-1, 0) && !wet(0, 1) && !wet(0, -1) {
                b.set(t(x, y), Terrain::Grass);
            }
        }
    }
    b.label("the Fossil Isle volcano", t(1305, 100), L::Area);

    // The mushroom forest in the south, home to baby dragons.
    b.blob(t(1285, 198), 36, 17, Terrain::DarkGrass, true);
    for y in 178..=218 {
        for x in 1246..=1324 {
            let h = hash(x * 7 + 3, y * 11 + 5);
            if b.get(t(x, y)) == Some(Terrain::DarkGrass) && h % 100 < 28 {
                b.scenery(
                    t(x, y),
                    if (h / 100) % 2 == 0 {
                        O::Tree
                    } else {
                        O::OakTree
                    },
                );
            }
        }
    }
    b.creatures(Cr::BabyDragon, t(1290, 198), 7, 14);
    b.label("the Mushroom forest", t(1285, 190), L::Area);

    // The sea caves under the south shore.
    b.road(&[t(1262, 156), t(1280, 200), t(1285, 220)], 2);
    let (x0, y0, _, _) = dungeon_area("morytania");
    let (ox, oy) = (x0 + 200, y0 + 10);
    b.cave_room(t(ox + 10, oy + 8), 7, 5);
    b.cave_room(t(ox + 40, oy + 35), 14, 9);
    b.cave_room(t(ox + 20, oy + 75), 12, 8);
    b.cave_room(t(ox + 45, oy + 120), 20, 14);
    b.cave_tunnel(
        &[
            t(ox + 10, oy + 8),
            t(ox + 40, oy + 35),
            t(ox + 20, oy + 75),
            t(ox + 45, oy + 120),
        ],
        3,
    );
    b.ellipse(t(ox + 40, oy + 35), 4, 2, Terrain::Water);
    b.ellipse(t(ox + 50, oy + 125), 9, 5, Terrain::Water);
    b.link(
        "morytania: Fossil Isle sea caves",
        K::CaveEntrance,
        t(1285, 222),
        t(1285, 221),
        "Fossil Isle sea caves",
        K::CaveExit,
        t(ox + 8, oy + 7),
        t(ox + 9, oy + 8),
        "Sea caves exit",
    );
    b.label("Fossil Isle sea caves", t(1285, 218), L::Dungeon);
    b.region("Fossil Isle sea caves", t(ox + 40, oy + 35));
    b.region("Fossil Isle sea caves", t(ox + 20, oy + 75));
    b.region("the Deep Kraken's pool", t(ox + 45, oy + 120));
    b.creatures(Cr::RockCrab, t(ox + 40, oy + 35), 7, 10);
    b.creatures(Cr::Dagannoth, t(ox + 20, oy + 75), 6, 8);
    b.creature(Cr::DeepKraken, t(ox + 50, oy + 116));
    b.label("Deep Kraken", t(ox + 50, oy + 116), L::Boss);
    b.item_spawn(t(ox + 30, oy + 118), I::RawShrimps, 3, 200);
}
