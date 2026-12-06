//! Kandarin: the western kingdom past the white wolf range. The bay town of
//! Hearthcoast, Seer's Rest and Camlorn Castle, the great twin city of Ardenmoor,
//! walled Yarrowfort in the south, the gnome lands, the ogre hills and the dungeons
//! beneath them.

use crate::combat::NpcKind as N;
use crate::creatures::Cr;
use crate::stalls::Wares;
use crate::types::{ItemId as I, TilePos};
use crate::world::{ObjectKind as O, Terrain as T, TransportKind as K};
use crate::worldgen::{Builder, LabelKind as L, is_soft};

mod ardenmoor;
mod camlorn;
mod grand_treehold;
mod hearthcoast;
mod hemmerby;
mod khazmouth;
mod seers_rest;
mod tree_hollow;
mod witchhaven;
mod yarrowfort;

const fn p(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    hearthcoast::build(b);
    seers_rest::build(b);
    camlorn::build(b);
    hemmerby::build(b);
    anglers_guild(b);
    falls_of_baxa(b);
    north_coast(b);
    grand_treehold::build(b);
    ardenmoor::build(b);
    witchhaven::build(b);
    battlefield(b);
    tree_hollow::build(b);
    khazmouth::build(b);
    yarrowfort::build(b);
    castle_of_war(b);
    ogre_hills(b);
    wilds(b);
    dungeons(b);
}

// ---------------------------------------------------------------------- helpers

/// Keep a doorway and the tiles around it clear of scenery.
fn door(b: &mut Builder, d: TilePos) {
    b.protect(d);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        b.protect(p(d.x + dx, d.y + dy));
    }
}

/// Turn dirt roads inside a rectangle back into grass (a town relays its own streets).
fn unpave(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let q = p(x, y);
            if b.get(q) == Some(T::DirtPath) && !b.is_reserved(q) {
                b.set(q, T::Grass);
            }
        }
    }
}

fn house(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, d: TilePos) {
    b.house(p(x0, y0), p(x1, y1), d);
    door(b, d);
}

fn hall(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, doors: &[TilePos]) {
    b.hall(p(x0, y0), p(x1, y1), doors);
    for &d in doors {
        door(b, d);
    }
}

/// A timber shop with its keeper in the middle of the room.
fn shop(
    b: &mut Builder,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    d: TilePos,
    name: &str,
    stock: &[(I, u32)],
) {
    house(b, x0, y0, x1, y1, d);
    b.shop(name, p((x0 + x1) / 2, (y0 + y1) / 2), stock);
}

/// A bank hall (door on the south side).
fn bank(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    b.bank(p(x0, y0), p(x1, y1));
    door(b, p((x0 + x1) / 2, y1));
    door(b, p((x0 + x1) / 2, y1 + 1));
}

/// A round hut (gnome houses, the great tree): `door` must lie on the rim.
fn hut(b: &mut Builder, c: TilePos, r: i32, wall: T, d: TilePos) {
    for y in c.y - r..=c.y + r {
        for x in c.x - r..=c.x + r {
            let q = p(x, y);
            let dist = (((x - c.x).pow(2) + (y - c.y).pow(2)) as f32).sqrt();
            if dist < r as f32 - 0.5 {
                if b.get(q).is_some_and(|t| is_soft(t) || t == T::DirtPath) {
                    b.set(q, T::WoodFloor);
                }
            } else if dist < r as f32 + 0.5 && q != d {
                b.block(q, wall);
            }
        }
    }
    b.set(d, T::WoodFloor);
    door(b, d);
}

/// Fishing spots on the shore tiles of a rectangle (every `step`-th one).
fn shore_spots(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, step: u32) {
    let mut k = 0u32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let q = p(x, y);
            if b.is_reserved(q)
                || !b.walkable(q)
                || !matches!(b.get(q), Some(T::Sand | T::Grass | T::DarkGrass))
            {
                continue;
            }
            let near = |dx: i32, dy: i32| b.get(p(x + dx, y + dy));
            let wet = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| near(dx, dy) == Some(T::Water));
            let dry = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|&&(dx, dy)| {
                    b.walkable(p(x + dx, y + dy)) && near(dx, dy) != Some(T::Water)
                })
                .count();
            if wet && dry >= 2 {
                k += 1;
                if k % step == 0 {
                    b.object(q, O::FishingSpotNet);
                }
            }
        }
    }
}

/// Rocky ground for a mine: bare stony earth with a few boulders round the rim.
fn quarry(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    for y in c.y - ry - 1..=c.y + ry + 1 {
        for x in c.x - rx - 1..=c.x + rx + 1 {
            let q = p(x, y);
            let n = (crate::worldgen::hash(x, y) % 100) as f32 / 100.0;
            let d = ((x - c.x) as f32 / rx as f32).powi(2) + ((y - c.y) as f32 / ry as f32).powi(2);
            if d + n * 0.25 < 1.0 && b.get(q).is_some_and(is_soft) && !b.is_reserved(q) {
                b.set(q, T::CaveFloor);
            }
        }
    }
    // Boulders: single rocks just outside the stony ground, well spaced.
    for k in 0..7 {
        let a = k as f32 * 0.9 + 0.3;
        let q = p(
            c.x + ((rx + 1) as f32 * a.cos()).round() as i32,
            c.y + ((ry + 1) as f32 * a.sin()).round() as i32,
        );
        b.block(q, T::Rock);
    }
}

/// A row of objects.
fn objects(b: &mut Builder, pts: &[(i32, i32)], kind: O) {
    for &(x, y) in pts {
        b.object(p(x, y), kind);
    }
}

// ---------------------------------------------------------------------- Anglers' Guild

fn anglers_guild(b: &mut Builder) {
    // The Anglers' Guild compound, down the lane from Hemmerby.
    b.road(&[p(366, 435), p(366, 464)], 3);
    b.fenced(p(348, 464), p(384, 495), p(366, 464), None);
    b.ellipse(p(363, 474), 8, 4, T::Water);
    b.ellipse(p(377, 472), 3, 3, T::Water);
    bank(b, 369, 483, 381, 491);
    house(b, 350, 484, 358, 491, p(354, 484));
    b.object(p(352, 487), O::CookingRange);
    b.npc(N::Cook, p(356, 488));
    shore_spots(b, 349, 465, 383, 482, 6);
    b.group(N::Man, p(366, 481), 2, 3);
    b.label("Anglers' Guild", p(366, 468), L::Area);
}

// ---------------------------------------------------------------------- the Falls of Baxa

fn falls_of_baxa(b: &mut Builder) {
    // A gorge of cliffs round the plunge pool; the stream runs down to the city river.
    b.ridge(
        &[p(270, 410), p(270, 391), p(294, 391), p(294, 410)],
        3,
        &[],
    );
    b.blob(p(283, 400), 5, 4, T::Water, false);
    b.river(&[p(285, 406), p(300, 420), p(325, 436), p(342, 449)], 3);
    // The ledge path behind the falls.
    b.fill(p(273, 393), p(276, 410), T::DirtPath);
    b.fill(p(273, 393), p(290, 394), T::DirtPath);
    // The gnome road bridges the stream again.
    b.road(&[p(272, 424), p(352, 408)], 3);
    b.label("Falls of Baxa", p(283, 414), L::Area);
    b.label("Baxa caverns", p(284, 393), L::Dungeon);
}

// ---------------------------------------------------------------------- the north coast

fn north_coast(b: &mut Builder) {
    // Roads: the gnome stronghold to the outpost, the outpost to the fjord road,
    // and out to the kraken cove.
    b.road(&[p(250, 392), p(278, 372), p(289, 347)], 3);
    b.road(&[p(306, 340), p(370, 344), p(433, 348)], 3);
    b.road(&[p(272, 334), p(200, 336), p(136, 337)], 3);

    // The Barbarian outpost.
    b.fenced(p(272, 320), p(306, 346), p(289, 346), None);
    house(b, 276, 323, 292, 331, p(284, 331));
    b.object(p(279, 326), O::CookingRange);
    objects(
        b,
        &[(298, 324), (298, 328), (298, 332), (302, 336), (296, 340)],
        O::AgilityLogBalance,
    );
    b.creatures(Cr::Barbarian, p(286, 338), 5, 5);
    b.creatures(Cr::Barbarian, p(284, 327), 2, 2);
    shore_spots(b, 266, 290, 330, 319, 3);
    b.label("Barbarian Outpost", p(289, 334), L::Area);

    // The kraken cove, a sea cave in the headland.
    b.blob(p(130, 327), 6, 4, T::Rock, false);
    b.label("Kraken Cove", p(131, 335), L::Dungeon);
    b.creatures(Cr::RockCrab, p(140, 340), 4, 6);

    // The Mirror Altar cave in its outcrop north of the coal mine.
    b.blob(p(400, 330), 6, 4, T::Rock, false);
    b.road(&[p(400, 337), p(400, 345)], 3);
    b.label("Mirror Altar Cave", p(400, 338), L::Dungeon);

    // The coal mine on the gnome road.
    quarry(b, p(380, 392), 9, 7);
    b.mine(p(380, 392), &[(O::CoalRock, 9), (O::IronRock, 3)]);
    b.label("Coalcart Mine", p(380, 392), L::Area);
}

// ---------------------------------------------------------------------- the battlefield

fn battlefield(b: &mut Builder) {
    b.road(&[p(300, 578), p(300, 586), p(312, 600), p(330, 620)], 2);
    // Trenches and barricades.
    b.ridge(&[p(292, 596), p(304, 594)], 1, &[]);
    b.ridge(&[p(318, 606), p(332, 604)], 1, &[]);
    b.ridge(&[p(296, 612), p(308, 614)], 1, &[]);
    for (x0, y0, x1) in [(306, 590, 312), (322, 596, 328), (312, 616, 318)] {
        for x in x0..=x1 {
            b.block(p(x, y0), T::Fence);
        }
    }
    b.creatures(Cr::Thief, p(305, 596), 6, 9);
    b.creatures(Cr::Gnome, p(322, 610), 6, 9);
    b.item_spawn(p(310, 602), I::Bones, 1, 150);
    b.item_spawn(p(326, 612), I::BronzeArrow, 5, 200);
    b.label("The Battlefield", p(312, 600), L::Area);
}

// ---------------------------------------------------------------------- the Castle of War

fn castle_of_war(b: &mut Builder) {
    // The arena itself is the original Banner arena (reserved); build around it.
    hall(b, 242, 696, 258, 706, &[p(250, 706)]);
    b.group(N::Man, p(250, 701), 3, 4);
    bank(b, 262, 696, 272, 706);
    // The arena field, fenced; the trunk road comes in through the east side.
    b.ring(p(211, 709), p(237, 731), T::Fence, &|_| false);
    // The two banner castles: a paved courtyard and a keep inside each curtain wall,
    // the azure one north-west of the field and the crimson one south-east of it.
    b.town_wall(p(190, 690), p(208, 708), &[p(208, 700)]);
    b.fill_ground(p(191, 691), p(207, 707), T::StoneFloor);
    hall(b, 193, 693, 203, 705, &[p(203, 699)]);
    b.object(p(195, 695), O::Anvil);
    b.item_spawn(p(196, 703), I::BronzeArrow, 10, 200);
    b.npc(N::Guard, p(199, 699));
    b.npc(N::Guard, p(206, 698));
    b.npc(N::Guard, p(206, 702));
    b.town_wall(p(240, 734), p(258, 752), &[p(240, 742)]);
    b.fill_ground(p(241, 735), p(257, 751), T::StoneFloor);
    hall(b, 245, 737, 255, 749, &[p(245, 743)]);
    b.object(p(253, 739), O::Anvil);
    b.item_spawn(p(252, 747), I::BronzeArrow, 10, 200);
    b.npc(N::Guard, p(250, 743));
    b.npc(N::Guard, p(242, 740));
    b.npc(N::Guard, p(242, 745));
    b.road(&[p(241, 719), p(240, 712), p(232, 690), p(224, 672)], 2);
    b.road(&[p(209, 700), p(235, 698)], 2);
    b.road(&[p(238, 742), p(239, 732), p(240, 722)], 2);
    b.label("Castle of War", p(232, 700), L::Area);

    // The Stargazer Observatory.
    b.tower(p(224, 664), 7, p(224, 671));
    door(b, p(224, 671));
    b.tower(p(224, 663), 2, p(224, 665));
    b.npc(N::Man, p(220, 666));
    b.label("Stargazer Observatory", p(224, 656), L::Area);
}

// ---------------------------------------------------------------------- the ogre hills

fn ogre_hills(b: &mut Builder) {
    b.road(&[p(282, 720), p(272, 745), p(271, 772)], 3);
    b.road(&[p(292, 790), p(306, 812)], 2);
    b.road(&[p(271, 806), p(264, 868)], 2);
    // Grukgar, walled with heaped stone.
    let gates = [p(271, 772), p(292, 790), p(271, 806)];
    b.ring(p(250, 772), p(292, 806), T::Rock, &|q| {
        gates
            .iter()
            .any(|g| (g.x - q.x).abs() <= 2 && (g.y - q.y).abs() <= 2)
    });
    b.ring(p(251, 773), p(291, 805), T::Rock, &|q| {
        gates
            .iter()
            .any(|g| (g.x - q.x).abs() <= 2 && (g.y - q.y).abs() <= 2)
    });
    house(b, 255, 777, 264, 785, p(260, 785));
    house(b, 278, 777, 287, 785, p(282, 785));
    house(b, 255, 793, 264, 801, p(260, 793));
    house(b, 278, 794, 287, 802, p(282, 794));
    b.fill_ground(p(252, 774), p(290, 804), T::DirtPath);
    // Cook-fires in the ogre huts.
    objects(
        b,
        &[(259, 780), (283, 780), (259, 797), (283, 798)],
        O::Fire,
    );
    b.creatures(Cr::Ogre, p(271, 789), 6, 6);
    b.item_spawn(p(259, 781), I::BigBones, 1, 300);
    b.label("Grukgar", p(271, 786), L::Town);

    b.creatures(Cr::Ogre, p(320, 840), 6, 12);
    b.creatures(Cr::Ogre, p(300, 760), 3, 8);
    b.creatures(Cr::Jogre, p(250, 850), 4, 9);
    b.creatures(Cr::Jogre, p(340, 800), 3, 8);
    b.label("The Ogre Hills", p(310, 830), L::Area);
}

// ---------------------------------------------------------------------- woods and the pass

fn wilds(b: &mut Builder) {
    // Camlorn woods: unicorns and bears.
    b.forest(
        p(444, 462),
        p(474, 506),
        16,
        Some(T::DarkGrass),
        &[O::Tree, O::OakTree, O::Tree],
    );
    b.creatures(Cr::Unicorn, p(456, 478), 4, 9);
    b.creatures(Cr::Bear, p(462, 494), 3, 8);
    b.label("Camlorn Woods", p(458, 484), L::Area);
    // More bears in the gnome woods.
    b.creatures(Cr::Bear, p(205, 410), 2, 8);
    b.creatures(Cr::Unicorn, p(270, 470), 3, 8);
    // Wolves along the white wolf pass.
    b.creatures(Cr::WhiteWolf, p(545, 404), 4, 5);
    b.creatures(Cr::Wolf, p(538, 414), 3, 4);
    b.label("White Wolf Pass", p(546, 398), L::Area);
}

// ---------------------------------------------------------------------- dungeons

fn dungeons(b: &mut Builder) {
    let (dx0, dy0, dx1, dy1) = crate::worldgen::dungeon_area("kandarin");
    b.cave_rock(p(dx0, dy0), p(dx1, dy1));

    // Ardenmoor sewers: straight brick-lined tunnels.
    b.cave_tunnel(&[p(570, 1075), p(650, 1075)], 3);
    b.cave_tunnel(&[p(580, 1075), p(580, 1118), p(648, 1118)], 3);
    b.cave_tunnel(&[p(610, 1075), p(610, 1118)], 3);
    b.cave_tunnel(&[p(640, 1075), p(640, 1118)], 3);
    b.cave_room(p(594, 1096), 6, 4);
    b.cave_room(p(625, 1098), 7, 5);
    b.cave_room(p(645, 1116), 6, 5);
    b.cave_tunnel(&[p(580, 1096), p(640, 1098)], 3);
    b.link(
        "Kandarin: Ardenmoor sewers",
        K::Trapdoor,
        p(404, 579),
        p(404, 578),
        "Ardenmoor manhole",
        K::LadderUp,
        p(571, 1075),
        p(572, 1075),
        "Sewer ladder",
    );
    b.creatures(Cr::GiantRat, p(592, 1080), 8, 10);
    b.creatures(Cr::Rat, p(594, 1096), 4, 4);
    b.creatures(Cr::GiantSpider, p(625, 1098), 5, 5);
    b.creatures(Cr::Skeleton, p(645, 1116), 5, 4);
    b.item_spawn(p(612, 1090), I::Bones, 1, 150);

    // Yarrowfort agility dungeon.
    b.cave_room(p(672, 1074), 5, 4);
    b.cave_tunnel(&[p(672, 1074), p(700, 1074)], 2);
    b.cave_room(p(704, 1076), 7, 5);
    b.cave_tunnel(&[p(704, 1076), p(728, 1094)], 2);
    b.cave_room(p(730, 1098), 9, 7);
    b.cave_tunnel(&[p(730, 1098), p(690, 1112)], 2);
    b.cave_room(p(690, 1112), 8, 6);
    objects(
        b,
        &[(684, 1074), (690, 1074), (716, 1085), (714, 1106)],
        O::AgilityLogBalance,
    );
    b.link(
        "Kandarin: Yarrowfort agility dungeon",
        K::LadderDown,
        p(285, 728),
        p(285, 727),
        "Yarrowfort dungeon ladder",
        K::LadderUp,
        p(670, 1072),
        p(671, 1073),
        "Agility dungeon ladder",
    );
    b.creatures(Cr::Skeleton, p(704, 1076), 5, 5);
    b.creatures(Cr::Ogre, p(730, 1098), 5, 6);
    b.creatures(Cr::ChaosDruid, p(690, 1112), 6, 5);
    b.item_spawn(p(692, 1114), I::GrimySagewort, 1, 300);

    // The caverns behind the Falls of Baxa.
    b.cave_room(p(765, 1074), 5, 4);
    b.cave_tunnel(&[p(765, 1074), p(790, 1080)], 3);
    b.cave_room(p(790, 1080), 8, 6);
    b.cave_tunnel(&[p(790, 1080), p(770, 1108)], 2);
    b.cave_room(p(770, 1110), 7, 6);
    b.cave_tunnel(&[p(790, 1080), p(815, 1104)], 3);
    b.cave_room(p(815, 1106), 11, 8);
    b.link(
        "Kandarin: Falls of Baxa caverns",
        K::CaveEntrance,
        p(284, 393),
        p(284, 394),
        "Behind the falls",
        K::CaveExit,
        p(764, 1072),
        p(764, 1073),
        "Falls cavern exit",
    );
    b.creatures(Cr::Skeleton, p(790, 1080), 4, 5);
    b.creatures(Cr::Skeleton, p(770, 1110), 4, 4);
    b.creatures(Cr::FireGiant, p(815, 1106), 6, 7);
    b.item_spawn(p(772, 1112), I::Bones, 1, 150);

    // The Mirror Altar cave.
    b.cave_room(p(576, 1146), 6, 5);
    b.cave_tunnel(&[p(576, 1146), p(600, 1170)], 3);
    b.cave_room(p(600, 1170), 10, 8);
    b.cave_tunnel(&[p(600, 1170), p(632, 1150)], 2);
    b.cave_room(p(632, 1150), 8, 6);
    b.cave_tunnel(&[p(600, 1170), p(625, 1204)], 2);
    b.cave_room(p(625, 1205), 7, 6);
    b.object(p(625, 1203), O::Altar);
    b.link(
        "Kandarin: Mirror Altar cave",
        K::CaveEntrance,
        p(400, 335),
        p(400, 336),
        "Mirror Altar cave",
        K::CaveExit,
        p(574, 1144),
        p(575, 1145),
        "Mirror cave exit",
    );
    b.creatures(Cr::Turoth, p(600, 1170), 8, 7);
    b.creatures(Cr::Turoth, p(632, 1150), 4, 5);
    b.creatures(Cr::GiantBat, p(576, 1150), 3, 4);
    b.item_spawn(p(627, 1207), I::GrimySagewort, 1, 400);

    // Kraken cove: a flooded sea cave.
    b.cave_room(p(675, 1145), 5, 4);
    b.cave_tunnel(&[p(675, 1145), p(705, 1176), p(708, 1186)], 3);
    b.cave_room(p(710, 1192), 20, 14);
    b.ellipse(p(710, 1196), 11, 6, T::Water);
    b.link(
        "Kandarin: Kraken cove",
        K::CaveEntrance,
        p(131, 331),
        p(131, 332),
        "Kraken cove",
        K::CaveExit,
        p(674, 1143),
        p(675, 1144),
        "Cove exit",
    );
    b.creatures(Cr::RockCrab, p(680, 1150), 4, 4);
    b.creature(Cr::DeepKraken, p(710, 1185));
    b.label("Deep Kraken", p(710, 1185), L::Boss);
}
