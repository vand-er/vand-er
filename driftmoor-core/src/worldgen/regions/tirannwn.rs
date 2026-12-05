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

const fn p(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    crystalspire(b);
    leafhaven(b);
    thornguard(b);
    isafdar(b);
    poison_waste(b);
    serpents_shrine(b);
    dungeons(b);
}

/// A timber house leaning against a living oak (`trunk` stands just outside a wall).
fn treehouse(b: &mut Builder, a: TilePos, c: TilePos, door: TilePos, trunk: TilePos) {
    b.house(a, c, door);
    b.object(trunk, O::OakTree);
}

fn elf(b: &mut Builder, at: TilePos) {
    b.creature(Cr::ElfWarrior, at);
}

// ---------------------------------------------------------------------- Crystalspire
fn crystalspire(b: &mut Builder) {
    let (x0, y0, x1, y1) = (36, 508, 110, 568);
    // Elven gardens inside the walls.
    for y in y0..=y1 {
        for x in x0..=x1 {
            b.ground(p(x, y), Terrain::Grass);
        }
    }
    // The river runs through the city as a straight canal between paved quays.
    b.fill(p(72, y0 + 1), p(74, y1 - 1), Terrain::StoneFloor);
    b.fill(p(79, y0 + 1), p(83, y1 - 1), Terrain::StoneFloor);
    b.fill(p(75, y0 + 1), p(78, y1 - 1), Terrain::Water);

    // Streets: the grand avenue, two cross streets, two north-south streets.
    b.street(&[p(x0, 538), p(x1, 538)], 5);
    b.street(&[p(x0 + 1, 522), p(x1 - 1, 522)], 3);
    b.street(&[p(x0 + 1, 554), p(x1 - 1, 554)], 3);
    b.street(&[p(54, y0), p(54, y1)], 3);
    b.street(&[p(97, y0 + 1), p(97, y1)], 3);
    // Quays connect along the inside of the north and south walls.
    b.street(&[p(56, 509), p(71, 509)], 1);

    b.town_wall(
        p(x0, y0),
        p(x1, y1),
        &[p(x0, 538), p(x1, 538), p(54, y0), p(54, y1), p(97, y1)],
    );
    // Gate towers.
    for g in [p(x0, 538), p(x1, 538)] {
        for dy in [-4, 4] {
            b.block(p(g.x, g.y + dy), Terrain::CastleWall);
        }
    }

    // Roads out of the gates: east to the Arandar pass, north to the fishing pier,
    // south-west to the poison waste, south-east to Leafhaven.
    b.road(&[p(x1 + 1, 538), p(122, 550), p(126, 573)], 3);
    b.road(&[p(54, y0 - 1), p(54, 484)], 3);
    b.road(&[p(54, y1 + 1), p(52, 620), p(48, 680), p(44, 738)], 3);
    b.road(&[p(97, y1 + 1), p(92, 598), p(100, 622), p(104, 630)], 3);
    // The fishing pier on the north shore.
    for y in 470..=484 {
        for x in 52..=56 {
            match b.get(p(x, y)) {
                Some(Terrain::Water) => b.set(p(x, y), Terrain::Bridge),
                Some(t) if crate::worldgen::is_soft(t) => b.set(p(x, y), Terrain::DirtPath),
                _ => {}
            }
        }
    }
    for s in [p(52, 472), p(56, 472), p(52, 475), p(56, 475)] {
        b.object(s, O::FishingSpotNet);
    }
    // Fishing off the quays.
    for s in [p(74, 512), p(74, 515), p(79, 562), p(79, 565)] {
        b.object(s, O::FishingSpotNet);
    }

    // --- West quarter
    // North-west: the first bank.
    b.bank(p(38, 510), p(51, 520));
    // Rune shop (a mage's hall) and the herbalist.
    b.hall(p(38, 524), p(45, 533), &[p(41, 524)]);
    b.shop(
        "Spirewright Runes",
        p(42, 530),
        &[
            (ItemId::AirRune, 2000),
            (ItemId::MindRune, 2000),
            (ItemId::WaterRune, 1000),
            (ItemId::EarthRune, 1000),
            (ItemId::FireRune, 1000),
            (ItemId::DeathRune, 150),
            (ItemId::BloodRune, 80),
        ],
    );
    b.item_spawn(p(39, 532), ItemId::MindRune, 5, 100);
    b.house(p(47, 524), p(52, 533), p(49, 524));
    b.shop(
        "Glade Herbalist",
        p(49, 530),
        &[
            (ItemId::GrimySagewort, 20),
            (ItemId::CleanSagewort, 10),
            (ItemId::SagewortSeed, 30),
            (ItemId::VialOfWater, 50),
            (ItemId::MarshBeetle, 30),
            (ItemId::AttackPotion, 5),
            (ItemId::Antipoison, 10),
        ],
    );
    // South-west: the armoury and the smithy.
    b.hall(p(38, 541), p(46, 551), &[p(42, 541)]);
    b.shop(
        "Crystalspire Armoury",
        p(42, 547),
        &[
            (ItemId::BronzeFullHelm, 5),
            (ItemId::BronzePlatebody, 5),
            (ItemId::BronzePlatelegs, 5),
            (ItemId::IronFullHelm, 4),
            (ItemId::IronPlatebody, 3),
            (ItemId::IronPlatelegs, 3),
            (ItemId::IronKiteshield, 3),
            (ItemId::WoodenShield, 5),
            (ItemId::IronScimitar, 3),
            (ItemId::SteelScimitar, 2),
        ],
    );
    b.hall(p(47, 541), p(52, 550), &[p(49, 541)]);
    b.object(p(48, 548), O::Furnace);
    b.object(p(51, 546), O::Anvil);
    b.item_spawn(p(51, 548), ItemId::Hammer, 1, 200);
    b.house(p(38, 556), p(44, 566), p(41, 556));
    b.house(p(46, 556), p(52, 566), p(49, 556));
    b.object(p(39, 565), O::CookingRange);
    b.npc(crate::combat::NpcKind::Woman, p(42, 561));

    // North of the spire: the Hall of Song, a library of the elders.
    b.hall(p(57, 510), p(70, 520), &[p(63, 520)]);
    b.item_spawn(p(59, 512), ItemId::AirRune, 8, 100);
    b.item_spawn(p(68, 512), ItemId::ResearchNotes, 1, 300);
    b.npc(crate::combat::NpcKind::Man, p(64, 515));
    // The grand plaza with the crystal spire in its middle.
    b.plaza(p(56, 524), p(71, 552));
    for t in [p(57, 525), p(70, 525), p(57, 551), p(70, 551)] {
        b.object(t, O::OakTree);
    }
    b.tower(p(64, 538), 6, p(58, 538));
    b.tower(p(64, 538), 3, p(61, 538));
    // South: provisions and the general store.
    b.house(p(57, 556), p(63, 566), p(60, 556));
    b.shop(
        "Silverleaf Provisions",
        p(60, 561),
        &[
            (ItemId::CookedMeat, 20),
            (ItemId::Shrimps, 20),
            (ItemId::Baguette, 10),
            (ItemId::Kebab, 10),
            (ItemId::Beer, 10),
            (ItemId::Egg, 10),
            (ItemId::PotOfFlour, 10),
            (ItemId::BucketOfMilk, 10),
        ],
    );
    b.house(p(65, 556), p(71, 566), p(68, 556));
    b.shop(
        "Crystalspire General Store",
        p(68, 561),
        &[
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::SmallFishingNet, 5),
            (ItemId::Needle, 5),
            (ItemId::Thread, 20),
            (ItemId::VialOfWater, 20),
            (ItemId::BoxTrap, 5),
        ],
    );

    // --- East quarter
    b.bank(p(84, 510), p(95, 520));
    b.house(p(84, 524), p(94, 534), p(89, 524));
    b.shop(
        "Starbough Fletchery",
        p(89, 530),
        &[
            (ItemId::Shortbow, 5),
            (ItemId::BronzeArrow, 1000),
            (ItemId::Feather, 500),
            (ItemId::Logs, 50),
        ],
    );
    // The market square with a fountain and stalls.
    b.plaza(p(84, 541), p(109, 552));
    b.fountain(p(90, 545), 2, 2);
    b.object(p(86, 543), O::SilkStall);
    b.object(p(86, 550), O::MarketStall(crate::stalls::Wares::Fruit));
    b.object(p(103, 543), O::MarketStall(crate::stalls::Wares::Pottery));
    b.object(p(103, 550), O::SilkStall);
    b.npc(crate::combat::NpcKind::Man, p(88, 548));
    b.npc(crate::combat::NpcKind::Woman, p(101, 546));
    b.house(p(84, 556), p(94, 566), p(89, 556));
    b.npc(crate::combat::NpcKind::Man, p(88, 561));
    // The guard barracks and the temple.
    b.hall(p(99, 510), p(109, 520), &[p(104, 520)]);
    b.item_spawn(p(101, 512), ItemId::BronzeArrow, 15, 100);
    elf(b, p(103, 514));
    elf(b, p(106, 516));
    b.hall(p(99, 524), p(109, 534), &[p(104, 524)]);
    b.object(p(104, 530), O::Altar);
    b.house(p(99, 556), p(109, 566), p(104, 556));
    b.object(p(107, 564), O::CookingRange);
    b.item_spawn(p(101, 564), ItemId::Knife, 1, 150);

    // Elven guards on the gates, the avenue and the quays.
    for g in [
        p(38, 536),
        p(38, 540),
        p(108, 536),
        p(108, 540),
        p(52, 510),
        p(56, 566),
        p(95, 566),
        p(81, 538),
        p(73, 530),
        p(80, 548),
        p(66, 530),
    ] {
        elf(b, g);
    }

    b.label("Crystalspire", p(64, 530), LabelKind::City);
    b.label("Crystal Caverns", p(64, 541), LabelKind::Dungeon);
    // A small mine on stony ground in the foothills north-east of the city.
    b.blob(p(126, 500), 8, 6, Terrain::CaveFloor, true);
    b.mine(
        p(126, 500),
        &[
            (O::IronRock, 5),
            (O::CoalRock, 4),
            (O::CopperRock, 3),
            (O::TinRock, 3),
        ],
    );
}

// ---------------------------------------------------------------------- Leafhaven
fn leafhaven(b: &mut Builder) {
    // The road from the pass ends at the hidden town's north gate.
    b.road(&[p(104, 630), p(102, 642), p(102, 650)], 3);
    // The green with the great tree, ringed by a path.
    b.ellipse_ground(p(111, 656), 9, 7, Terrain::Grass);
    b.road(
        &[
            p(102, 649),
            p(121, 649),
            p(121, 665),
            p(102, 665),
            p(102, 649),
        ],
        2,
    );
    b.object(p(111, 656), O::OakTree);
    // West road over the river to the swamp road.
    b.road(&[p(101, 657), p(80, 662), p(60, 668), p(48, 676)], 3);
    // South trail into Isafdar.
    b.road(
        &[
            p(112, 665),
            p(112, 678),
            p(118, 700),
            p(108, 730),
            p(114, 768),
        ],
        2,
    );
    b.road(&[p(108, 730), p(86, 742)], 2);

    // The bank.
    b.bank(p(105, 639), p(117, 647));
    // Treehouses: general store, bowyer, larder and homes.
    treehouse(b, p(123, 643), p(130, 652), p(123, 648), p(131, 647));
    b.shop(
        "Leafhaven Stores",
        p(126, 646),
        &[
            (ItemId::Knife, 5),
            (ItemId::Hammer, 3),
            (ItemId::Tinderbox, 5),
            (ItemId::Spade, 2),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 3),
            (ItemId::SmallFishingNet, 3),
            (ItemId::VialOfWater, 20),
        ],
    );
    treehouse(b, p(123, 657), p(130, 666), p(123, 661), p(131, 662));
    b.shop(
        "Greenstring Bowyer",
        p(126, 659),
        &[
            (ItemId::Shortbow, 8),
            (ItemId::BronzeArrow, 1500),
            (ItemId::Feather, 300),
            (ItemId::Logs, 30),
        ],
    );
    treehouse(b, p(113, 668), p(120, 676), p(116, 668), p(118, 677));
    b.shop(
        "Leafhaven Larder",
        p(116, 672),
        &[
            (ItemId::CookedMeat, 15),
            (ItemId::Shrimps, 15),
            (ItemId::Baguette, 8),
            (ItemId::Beer, 8),
        ],
    );
    b.object(p(119, 675), O::CookingRange);
    b.item_spawn(p(114, 675), ItemId::Knife, 1, 150);
    treehouse(b, p(102, 668), p(109, 676), p(105, 668), p(107, 677));
    b.npc(crate::combat::NpcKind::Woman, p(104, 671));
    treehouse(b, p(91, 647), p(98, 655), p(98, 651), p(90, 651));
    b.npc(crate::combat::NpcKind::Man, p(96, 649));
    treehouse(b, p(91, 659), p(98, 667), p(98, 663), p(90, 663));
    // A herb garden.
    b.fenced(p(90, 669), p(99, 677), p(99, 673), Some(Terrain::Grass));
    for h in [p(92, 671), p(92, 675), p(96, 671)] {
        b.object(h, O::FarmingHerbPatch);
    }
    for g in [
        p(101, 636),
        p(105, 636),
        p(107, 662),
        p(120, 656),
        p(112, 679),
    ] {
        elf(b, g);
    }
    // The hiding trees all around the town.
    let kinds = [O::OakTree, O::Tree, O::Tree];
    b.forest(p(84, 624), p(136, 637), 60, None, &kinds);
    b.forest(p(84, 678), p(136, 686), 60, None, &kinds);
    b.forest(p(82, 638), p(89, 678), 60, None, &kinds);
    b.forest(p(132, 638), p(136, 678), 60, None, &kinds);
    b.label("Leafhaven", p(111, 652), LabelKind::Town);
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
