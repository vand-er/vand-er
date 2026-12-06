//! Tirannwn: the elven lands west of the Arandar range.
//!
//! - Crystalspire, the great walled elven city on both banks of the elven river,
//!   with its central spire and the crystal caverns beneath it.
//! - Leafhaven, the hidden elf town of treehouses in the forest.
//! - The Thornguard camp by the Arandar pass, guarding the underground pass.
//! - The Isafdar forest, the poison waste swamp and the Serpent's Shrine islet.

use crate::creatures::Cr;
use crate::types::{ItemId, TilePos};
use crate::world::{ObjectKind as O, Terrain, TransportKind as K};
use crate::worldgen::{Builder, LabelKind, dungeon_area};

mod crystalspire;
mod leafhaven;

const fn p(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    crystalspire::build(b);
    leafhaven::build(b);
    thornguard(b);
    isafdar(b);
    poison_waste(b);
    serpents_shrine(b);
    dungeons(b);
}

fn elf(b: &mut Builder, at: TilePos) {
    b.creature(Cr::ElfWarrior, at);
}

// ---------------------------------------------------------------------- Thornguard camp
fn thornguard(b: &mut Builder) {
    let (a, c) = (p(116, 584), p(136, 604));
    b.fenced(a, c, p(124, 584), Some(Terrain::DirtPath));
    b.road(&[p(124, 585), p(124, 575)], 3);
    // Tents.
    b.house(p(118, 587), p(123, 592), p(121, 592));
    b.house(p(118, 597), p(123, 602), p(121, 597));
    b.house(p(127, 597), p(132, 602), p(129, 597));
    b.object(p(128, 590), O::Fire);
    b.object(p(131, 588), O::Anvil);
    b.item_spawn(p(130, 600), ItemId::BronzeArrow, 20, 100);
    b.item_spawn(p(120, 589), ItemId::Logs, 2, 100);
    for g in [
        p(125, 588),
        p(126, 594),
        p(133, 590),
        p(119, 595),
        p(130, 594),
        p(124, 582),
    ] {
        elf(b, g);
    }
    b.label("Thornguard Camp", p(126, 594), LabelKind::Area);
    b.label("Underground Pass", p(134, 596), LabelKind::Dungeon);
}

// ---------------------------------------------------------------------- Isafdar
fn isafdar(b: &mut Builder) {
    let kinds = [O::Tree, O::OakTree, O::Tree, O::Tree];
    b.forest(p(84, 687), p(136, 778), 70, None, &kinds);
    // West of the river, between the city and the swamp.
    b.forest(p(6, 575), p(64, 700), 30, None, &kinds);
    b.forest(p(84, 575), p(134, 622), 25, None, &kinds);
    b.creatures(Cr::Wolf, p(120, 740), 4, 10);
    b.creatures(Cr::Bear, p(95, 715), 3, 8);
    b.creatures(Cr::ElfWarrior, p(110, 728), 3, 4);
    b.item_spawn(p(86, 741), ItemId::BronzeArrow, 8, 150);
    b.label("Isafdar", p(110, 720), LabelKind::Area);
}

// ---------------------------------------------------------------------- the poison waste
fn poison_waste(b: &mut Builder) {
    for (c, rx, ry) in [
        (p(34, 724), 3, 2),
        (p(57, 733), 3, 2),
        (p(28, 739), 3, 2),
        (p(55, 715), 3, 2),
    ] {
        b.blob(c, rx, ry, Terrain::Water, false);
    }
    // A ruined hut.
    b.house(p(24, 712), p(30, 718), p(27, 718));
    b.item_spawn(p(26, 714), ItemId::Antipoison, 1, 300);
    // The swamp jetty for the ferry to the shrine.
    b.fill(p(40, 742), p(47, 746), Terrain::WoodFloor);
    b.fill(p(38, 747), p(49, 751), Terrain::Water);
    b.fill(p(43, 747), p(44, 751), Terrain::Bridge);
    // The ferry's creek winds from the jetty pool down to the sea.
    b.river(&[p(44, 751), p(45, 762), p(47, 772), p(48, 782)], 3);
    b.creatures(Cr::Snake, p(46, 724), 10, 16);
    b.creatures(Cr::Turoth, p(30, 732), 8, 10);
    b.item_spawn(p(60, 726), ItemId::Bones, 1, 100);
    b.label("Poison Waste", p(44, 722), LabelKind::Area);
}

// ---------------------------------------------------------------------- the Serpent's Shrine
fn serpents_shrine(b: &mut Builder) {
    let (a, c) = (p(15, 800), p(33, 812));
    // Keep the arena floor clear of the swamp's willows.
    for y in a.y + 1..c.y {
        for x in a.x + 1..c.x {
            b.protect(p(x, y));
        }
    }
    b.ring(a, c, Terrain::CastleWall, &|t| {
        t == p(24, 800) || t == p(25, 800)
    });
    // Four stone pillars hold up the shrine roof.
    for (x, y) in [(19, 804), (29, 804), (19, 809), (29, 809)] {
        b.set(p(x, y), Terrain::CastleWall);
    }
    // Path from the landing to the shrine door.
    for t in [p(24, 799), p(25, 799), p(26, 799), p(26, 798), p(27, 798)] {
        if b.get(t).is_some_and(|t| t.is_walkable()) {
            b.set(t, Terrain::DirtPath);
        }
    }
    b.creature(Cr::Venomcoil, p(24, 806));
    b.item_spawn(p(31, 810), ItemId::Bones, 1, 100);
    b.label("Serpent's Shrine", p(24, 796), LabelKind::Area);
    b.label("Venomcoil", p(24, 806), LabelKind::Boss);
}

// ---------------------------------------------------------------------- dungeons
fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("tirannwn");
    b.cave_rock(p(x0, y0), p(x1, y1));

    // --- The underground pass: from the Thornguard camp deep under the Arandar range.
    b.cave_room(p(868, 1250), 6, 4);
    b.cave_room(p(905, 1262), 12, 8);
    b.cave_room(p(950, 1245), 13, 9);
    b.cave_room(p(1005, 1275), 14, 10);
    b.cave_room(p(1050, 1250), 12, 8);
    b.cave_room(p(1090, 1290), 15, 12);
    // Side chambers: a bone crypt, a spider nest and an ogre den.
    b.cave_room(p(925, 1298), 10, 7);
    b.cave_tunnel(&[p(905, 1268), p(915, 1285), p(925, 1296)], 3);
    b.cave_room(p(965, 1300), 11, 8);
    b.cave_tunnel(&[p(950, 1252), p(956, 1280), p(962, 1298)], 3);
    b.cave_tunnel(&[p(932, 1300), p(958, 1300)], 2);
    b.cave_room(p(1040, 1302), 11, 7);
    b.cave_tunnel(&[p(1012, 1280), p(1030, 1298), p(1040, 1302)], 3);
    b.cave_tunnel(&[p(872, 1250), p(885, 1256), p(898, 1262)], 3);
    b.cave_tunnel(&[p(913, 1260), p(930, 1248), p(942, 1245)], 3);
    b.cave_tunnel(&[p(958, 1250), p(966, 1258), p(992, 1258), p(998, 1270)], 3);
    b.cave_tunnel(&[p(1015, 1270), p(1030, 1255), p(1042, 1250)], 3);
    b.cave_tunnel(&[p(1058, 1254), p(1075, 1270), p(1085, 1280)], 3);
    // A chasm of fire crossed by a rope bridge.
    for y in 1250..=1266 {
        for x in 970..=988 {
            let d = ((x - 979) as f32 / 8.0).powi(2) + ((y - 1258) as f32 / 7.0).powi(2);
            if d < 1.0 {
                b.set(p(x, y), Terrain::Lava);
            }
        }
    }
    b.fill(p(970, 1257), p(988, 1259), Terrain::Bridge);
    b.link(
        "tirannwn: Underground Pass",
        K::CaveEntrance,
        p(134, 594),
        p(133, 594),
        "Underground pass entrance",
        K::CaveExit,
        p(864, 1250),
        p(865, 1250),
        "Thornguard camp",
    );
    b.creatures(Cr::Skeleton, p(905, 1262), 7, 7);
    b.creatures(Cr::Skeleton, p(925, 1298), 5, 6);
    b.item_spawn(p(922, 1300), ItemId::Bones, 1, 60);
    b.creatures(Cr::GiantSpider, p(965, 1300), 6, 7);
    b.creatures(Cr::Ogre, p(1040, 1302), 5, 7);
    b.item_spawn(p(1044, 1304), ItemId::BigBones, 1, 120);
    b.item_spawn(p(898, 1260), ItemId::Bones, 1, 60);
    b.item_spawn(p(912, 1265), ItemId::Bones, 1, 60);
    b.creatures(Cr::GiantSpider, p(950, 1245), 7, 8);
    b.creatures(Cr::Ogre, p(1005, 1275), 6, 8);
    b.item_spawn(p(1000, 1272), ItemId::BigBones, 1, 120);
    b.creatures(Cr::Skeleton, p(1050, 1250), 3, 6);
    b.creatures(Cr::GiantSpider, p(1050, 1250), 3, 6);
    b.creatures(Cr::Hellhound, p(1090, 1288), 6, 9);
    b.item_spawn(p(1098, 1294), ItemId::Coins, 150, 300);

    // --- The crystal caverns under Crystalspire.
    b.cave_room(p(880, 1350), 8, 6);
    b.cave_room(p(930, 1365), 14, 11);
    b.cave_room(p(985, 1345), 12, 10);
    b.cave_room(p(1040, 1370), 15, 12);
    b.cave_room(p(1090, 1345), 12, 10);
    // Side grottoes.
    b.cave_room(p(960, 1388), 9, 6);
    b.cave_tunnel(&[p(935, 1372), p(950, 1386), p(960, 1388)], 3);
    b.cave_room(p(1015, 1335), 8, 6);
    b.cave_tunnel(&[p(990, 1340), p(1015, 1335)], 3);
    b.fill(p(957, 1387), p(962, 1389), Terrain::Water);
    b.cave_tunnel(&[p(886, 1352), p(905, 1360), p(920, 1365)], 3);
    b.cave_tunnel(&[p(940, 1360), p(960, 1350), p(977, 1345)], 3);
    b.cave_tunnel(&[p(993, 1350), p(1015, 1365), p(1029, 1370)], 3);
    b.cave_tunnel(&[p(1051, 1365), p(1070, 1352), p(1082, 1345)], 3);
    // A still crystal lake.
    b.fill(p(984, 1340), p(989, 1342), Terrain::Water);
    b.link(
        "tirannwn: Crystal Caverns",
        K::StairsDown,
        p(64, 538),
        p(65, 538),
        "Crystal spire stairs",
        K::StairsUp,
        p(875, 1350),
        p(876, 1350),
        "Crystal caverns",
    );
    b.mine(p(930, 1365), &[(O::IronRock, 4), (O::CoalRock, 4)]);
    b.creatures(Cr::ElfWarrior, p(930, 1365), 5, 8);
    b.creatures(Cr::ElfWarrior, p(985, 1348), 5, 6);
    b.creatures(Cr::Hellhound, p(1040, 1370), 5, 9);
    b.creatures(Cr::Hellhound, p(1090, 1345), 4, 7);
    b.creatures(Cr::ElfWarrior, p(1015, 1335), 3, 4);
    b.item_spawn(p(1015, 1337), ItemId::Coins, 80, 200);
    b.item_spawn(p(1094, 1340), ItemId::DeathRune, 5, 300);
    b.item_spawn(p(1086, 1350), ItemId::BloodRune, 3, 300);
}
