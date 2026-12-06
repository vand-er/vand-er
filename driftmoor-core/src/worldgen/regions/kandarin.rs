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

const fn p(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    hearthcoast(b);
    seers_rest(b);
    camlorn(b);
    hemmerby_and_anglers(b);
    falls_of_baxa(b);
    north_coast(b);
    grand_treehold(b);
    ardenmoor_west(b);
    ardenmoor_east(b);
    witchhaven(b);
    battlefield(b);
    tree_hollow(b);
    khazmouth(b);
    yarrowfort(b);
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

/// Replace every tile of a kind inside a rectangle.
fn swap(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, from: T, to: T) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if b.get(p(x, y)) == Some(from) {
                b.set(p(x, y), to);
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

// ---------------------------------------------------------------------- Hearthcoast

fn hearthcoast(b: &mut Builder) {
    unpave(b, 484, 420, 548, 450);
    // The beach.
    b.fill_ground(p(484, 449), p(548, 472), T::Sand);
    // Main street along the shore, joined to the pass road and the Seer's road.
    b.road(&[p(484, 441), p(546, 441)], 3);
    b.road(&[p(533, 416), p(533, 441)], 3);
    b.road(&[p(484, 441), p(482, 428), p(479, 423)], 3);

    // North side of the street.
    house(b, 486, 431, 494, 439, p(490, 439));
    b.object(p(488, 433), O::CookingRange);
    b.npc(N::Cook, p(491, 435));
    b.item_spawn(p(492, 433), I::Knife, 1, 200);
    bank(b, 496, 430, 506, 439);
    shop(
        b,
        508,
        432,
        514,
        439,
        p(511, 439),
        "Hearthcoast Fishing Supplies",
        &[
            (I::SmallFishingNet, 10),
            (I::Feather, 500),
            (I::RawShrimps, 20),
            (I::Tinderbox, 5),
        ],
    );
    shop(
        b,
        516,
        432,
        522,
        439,
        p(519, 439),
        "Hearthcoast Bowyer",
        &[(I::Shortbow, 6), (I::BronzeArrow, 1000), (I::Feather, 200)],
    );
    shop(
        b,
        524,
        432,
        530,
        439,
        p(527, 439),
        "Candles and Crafts",
        &[
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Knife, 5),
            (I::Wool, 20),
            (I::LeatherBody, 3),
            (I::Tinderbox, 10),
            (I::Cowhide, 10),
        ],
    );
    shop(
        b,
        536,
        431,
        545,
        439,
        p(540, 439),
        "Hearthcoast General Store",
        &[
            (I::Tinderbox, 10),
            (I::SmallFishingNet, 5),
            (I::BronzeAxe, 5),
            (I::BronzePickaxe, 5),
            (I::Hammer, 5),
            (I::Spade, 5),
            (I::PotOfFlour, 10),
            (I::BucketOfMilk, 10),
            (I::VialOfWater, 20),
        ],
    );
    // The herb patch behind the bank.
    b.fenced(p(498, 421), p(510, 427), p(504, 427), None);
    objects(
        b,
        &[(501, 424), (504, 424), (507, 424)],
        O::FarmingHerbPatch,
    );

    // Cottages between the street and the beach.
    for x0 in [486, 494, 512, 520, 528, 536] {
        house(b, x0, 443, x0 + 6, 448, p(x0 + 3, 443));
    }
    b.item_spawn(p(489, 446), I::SmallFishingNet, 1, 300);
    // The charter pier.
    b.fill(p(506, 449), p(508, 470), T::Bridge);
    b.fill(p(503, 468), p(511, 472), T::Bridge);
    for x in [505, 509] {
        door(b, p(x, 460));
    }
    shore_spots(b, 482, 446, 550, 475, 6);

    b.group(N::Man, p(515, 441), 3, 8);
    b.group(N::Woman, p(500, 445), 2, 6);
    b.creatures(Cr::Seagull, p(525, 455), 4, 8);
    b.label("Hearthcoast", p(515, 436), L::Town);
}

// ---------------------------------------------------------------------- Seer's Rest

fn seers_rest(b: &mut Builder) {
    unpave(b, 410, 380, 470, 428);
    b.road(&[p(408, 402), p(418, 404), p(470, 404)], 3);
    b.road(&[p(441, 377), p(444, 384), p(444, 426), p(440, 431)], 3);
    b.road(&[p(472, 419), p(470, 412), p(470, 404)], 3);

    // North-west: the bank and two cottages.
    bank(b, 422, 392, 434, 400);
    house(b, 421, 383, 428, 389, p(424, 389));
    house(b, 431, 383, 438, 389, p(434, 389));
    // North-east: the pub and cottages.
    shop(
        b,
        448,
        391,
        458,
        401,
        p(453, 401),
        "The Woodsman's Rest",
        &[(I::Beer, 50), (I::CookedMeat, 20), (I::Kebab, 10)],
    );
    b.item_spawn(p(450, 393), I::Beer, 1, 150);
    house(b, 460, 392, 467, 400, p(463, 400));
    b.object(p(462, 394), O::CookingRange);
    house(b, 448, 382, 455, 388, p(451, 388));
    house(b, 458, 382, 465, 388, p(461, 388));
    // South-west: the courthouse, then the flax field.
    hall(b, 420, 407, 438, 417, &[p(429, 407)]);
    b.npc(N::Guard, p(429, 412));
    b.npc(N::Man, p(424, 414));
    b.fenced(p(412, 419), p(436, 437), p(436, 428), Some(T::Wheat));
    // South-east: the general store and cottages.
    shop(
        b,
        447,
        407,
        455,
        414,
        p(451, 407),
        "Seer's Rest General Store",
        &[
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::Knife, 5),
            (I::Hammer, 5),
            (I::PotOfFlour, 10),
            (I::VialOfWater, 20),
            (I::Spade, 3),
        ],
    );
    house(b, 458, 407, 466, 414, p(462, 407));
    house(b, 448, 417, 455, 424, p(451, 417));
    house(b, 458, 417, 466, 424, p(462, 417));

    b.group(N::Man, p(444, 404), 3, 8);
    b.group(N::Woman, p(440, 396), 2, 6);
    b.label("Seer's Rest", p(444, 398), L::Town);
}

// ---------------------------------------------------------------------- Camlorn Castle

fn camlorn(b: &mut Builder) {
    b.road(&[p(470, 406), p(478, 408), p(490, 408), p(490, 402)], 3);
    b.town_wall(p(474, 366), p(510, 402), &[p(490, 402)]);
    // The keep and its great hall.
    hall(b, 480, 370, 502, 386, &[p(491, 386)]);
    hall(b, 484, 372, 498, 380, &[p(491, 380)]);
    b.creatures(Cr::Paladin, p(491, 376), 3, 3);
    b.creatures(Cr::Paladin, p(486, 383), 2, 2);
    // Barracks and stables in the courtyard.
    hall(b, 476, 390, 486, 398, &[p(481, 390)]);
    house(b, 496, 390, 508, 398, p(502, 390));
    b.object(p(506, 396), O::Anvil);
    b.item_spawn(p(479, 393), I::IronFullHelm, 1, 600);
    b.creatures(Cr::WhiteKnight, p(491, 395), 6, 4);
    b.creatures(Cr::WhiteKnight, p(481, 395), 2, 2);
    b.npc(N::Guard, p(488, 404));
    b.npc(N::Guard, p(493, 404));
    b.label("Camlorn Castle", p(491, 384), L::Area);
}

// ---------------------------------------------------------------------- Hemmerby, Anglers' Guild

fn hemmerby_and_anglers(b: &mut Builder) {
    // Hemmerby, on the north shore of the contest lake.
    b.road(&[p(362, 434), p(402, 434), p(420, 440), p(437, 444)], 3);
    b.road(&[p(362, 434), p(362, 406)], 3);
    house(b, 368, 424, 375, 431, p(371, 431));
    b.object(p(370, 426), O::CookingRange);
    b.npc(N::Woman, p(373, 428));
    house(b, 378, 424, 385, 431, p(381, 431));
    shop(
        b,
        388,
        424,
        396,
        431,
        p(392, 431),
        "Hemmerby Bait and Tackle",
        &[
            (I::SmallFishingNet, 10),
            (I::Feather, 300),
            (I::RawShrimps, 10),
        ],
    );
    house(b, 400, 425, 406, 431, p(403, 431));
    // The fishing contest pier.
    b.fill(p(381, 436), p(383, 446), T::Bridge);
    b.fill(p(379, 445), p(385, 447), T::Bridge);
    objects(b, &[(379, 447), (385, 447)], O::FishingSpotNet);
    shore_spots(b, 366, 435, 400, 462, 6);
    b.group(N::Man, p(385, 434), 3, 5);
    b.label("Hemmerby", p(384, 426), L::Town);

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

// ---------------------------------------------------------------------- Grand Treehold

fn grand_treehold(b: &mut Builder) {
    // Winding paths through the wood.
    let lp = [
        p(272, 424),
        p(258, 430),
        p(248, 440),
        p(242, 450),
        p(236, 463),
        p(224, 466),
        p(210, 460),
        p(204, 448),
        p(206, 432),
        p(216, 424),
        p(228, 420),
        p(240, 424),
        p(248, 440),
    ];
    b.road(&lp, 2);
    b.road(&[p(240, 424), p(244, 410), p(243, 396), p(256, 400)], 2);
    b.road(&[p(210, 460), p(202, 470), p(210, 474)], 2);
    b.road(&[p(230, 459), p(230, 465)], 2);
    b.road(&[p(248, 440), p(258, 446)], 2);

    // The great tree, with the bank inside.
    hut(b, p(230, 452), 7, T::HouseWall, p(230, 459));
    b.bank_booths(
        &[p(226, 448), p(228, 448), p(232, 448), p(234, 448)],
        (0, -1),
    );
    b.npc(N::Guard, p(230, 456));
    // Gnome houses.
    hut(b, p(252, 453), 3, T::HouseWall, p(252, 450));
    hut(b, p(216, 440), 3, T::HouseWall, p(219, 440));
    hut(b, p(234, 476), 3, T::HouseWall, p(234, 473));
    hut(b, p(196, 432), 3, T::HouseWall, p(199, 432));
    hut(b, p(246, 471), 3, T::HouseWall, p(246, 468));
    hut(b, p(232, 410), 3, T::HouseWall, p(235, 410));
    // The general store.
    hut(b, p(262, 446), 4, T::HouseWall, p(258, 446));
    b.shop(
        "Treehold Provisions",
        p(263, 446),
        &[
            (I::Baguette, 20),
            (I::Beer, 20),
            (I::Egg, 10),
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::Knife, 5),
            (I::Spade, 3),
        ],
    );
    // The agility course.
    b.fenced(p(196, 476), p(226, 494), p(210, 476), None);
    objects(
        b,
        &[
            (200, 480),
            (206, 480),
            (212, 482),
            (218, 480),
            (222, 486),
            (216, 490),
            (206, 490),
            (200, 486),
        ],
        O::AgilityLogBalance,
    );

    b.creatures(Cr::Gnome, p(232, 440), 10, 16);
    b.creatures(Cr::Gnome, p(212, 484), 3, 5);
    b.label("Grand Treehold", p(232, 438), L::Town);
}

// ---------------------------------------------------------------------- Ardenmoor

fn ardenmoor_west(b: &mut Builder) {
    let (x0, y0, x1, y1) = (262, 516, 336, 578);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(p(x0, y0), p(x1, y1), &[p(x1, 552), p(x0, 552), p(300, y1)]);
    b.street(&[p(x0, 552), p(x1, 552)], 3);
    b.street(&[p(300, y0 + 1), p(300, y1)], 3);
    // Cramped rows of houses with narrow lanes.
    let rows = [518, 526, 534, 542, 556, 564, 572];
    let cols = [264, 272, 280, 288, 304, 312, 320, 328];
    for &ry in &rows {
        let h = if ry == 572 { 4 } else { 5 };
        for &cx in &cols {
            // An open square where the lever stands.
            if ry == 542 && (cx == 312 || cx == 320) {
                continue;
            }
            house(b, cx, ry, cx + 5, ry + h, p(cx + 2, ry + h));
        }
    }
    // Muddy lanes everywhere else.
    b.fill_ground(p(x0 + 1, y0 + 1), p(x1 - 1, y1 - 1), T::DirtPath);
    b.npc(N::Guard, p(x1 - 2, 550));
    b.npc(N::Guard, p(x0 + 2, 550));
    b.group(N::Man, p(300, 545), 4, 20);
    b.group(N::Woman, p(290, 560), 3, 15);
    b.creatures(Cr::Mugger, p(316, 545), 3, 4);
    b.creatures(Cr::Rat, p(280, 538), 4, 18);
    b.item_spawn(p(318, 546), I::Bones, 1, 200);
    b.label("West Ardenmoor", p(300, 540), L::Area);
}

fn ardenmoor_east(b: &mut Builder) {
    let (x0, y0, x1, y1) = (350, 512, 414, 592);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(
        p(x0, y0),
        p(x1, y1),
        &[p(x0, 552), p(386, y0), p(x1, 552), p(386, y1), p(x1, 579)],
    );
    // The bridge over the river into the west half.
    b.street(&[p(336, 552), p(x0, 552)], 3);
    b.street(&[p(x0, 552), p(x1, 552)], 3);
    b.street(&[p(386, y0), p(386, y1)], 3);
    b.road(&[p(416, 504), p(390, 507), p(386, y0)], 3);
    b.road(&[p(386, y1), p(388, 600)], 3);
    b.road(&[p(x1, 552), p(420, 556), p(432, 561), p(446, 564)], 3);

    // The market square: a loose ring of mixed stalls facing in, two of them silk.
    b.plaza(p(370, 542), p(402, 562));
    for (x, y, wares) in [
        (374, 543, Wares::Bread),
        (393, 543, Wares::Fruit),
        (372, 558, Wares::Pottery),
        (397, 560, Wares::Fish),
    ] {
        b.object(p(x, y), O::MarketStall(wares));
    }
    objects(b, &[(380, 543), (381, 561)], O::SilkStall);
    b.group(N::Guard, p(386, 552), 4, 9);
    b.group(N::Man, p(380, 550), 3, 8);
    b.group(N::Woman, p(394, 554), 3, 8);
    b.npc(N::MarketClerk, p(378, 552));

    // Shops round the square.
    shop(
        b,
        372,
        533,
        380,
        540,
        p(376, 540),
        "Ardenmoor General Store",
        &[
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::BronzePickaxe, 5),
            (I::Hammer, 5),
            (I::Knife, 5),
            (I::Spade, 5),
            (I::VialOfWater, 20),
            (I::PotOfFlour, 10),
        ],
    );
    shop(
        b,
        390,
        533,
        398,
        540,
        p(394, 540),
        "Ardenmoor Bakery",
        &[
            (I::Baguette, 30),
            (I::Beer, 30),
            (I::Kebab, 10),
            (I::CookedMeat, 10),
        ],
    );
    shop(
        b,
        372,
        564,
        380,
        571,
        p(376, 564),
        "Ardenmoor Armoury",
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 3),
            (I::BronzePlatelegs, 3),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 2),
            (I::IronPlatelegs, 2),
            (I::IronKiteshield, 2),
            (I::WoodenShield, 5),
        ],
    );
    bank(b, 389, 564, 399, 572);

    // North-west: the north bank, the church and houses.
    bank(b, 354, 515, 366, 525);
    hall(b, 354, 529, 367, 540, &[p(367, 535)]);
    b.object(p(357, 534), O::Altar);
    b.npc(N::Man, p(362, 534));
    house(b, 370, 515, 378, 521, p(374, 521));
    house(b, 370, 524, 378, 530, p(374, 530));

    // North-east: the castle.
    b.ring(p(391, 514), p(412, 531), T::CastleWall, &|q| {
        (q.x - 401).abs() <= 1 && q.y == 531
    });
    door(b, p(401, 531));
    b.fill_ground(p(392, 515), p(411, 530), T::StoneFloor);
    hall(b, 395, 516, 408, 525, &[p(401, 525)]);
    b.group(N::Guard, p(401, 528), 3, 2);
    b.group(N::Guard, p(401, 520), 2, 3);

    // South-west: houses and the zoo.
    house(b, 353, 556, 360, 562, p(356, 556));
    house(b, 362, 556, 369, 562, p(365, 556));
    house(b, 353, 565, 360, 571, p(356, 565));
    house(b, 362, 565, 369, 571, p(365, 565));
    b.fenced(p(352, 575), p(361, 584), p(356, 584), None);
    b.fenced(p(363, 575), p(372, 584), p(367, 584), None);
    b.fenced(p(374, 575), p(383, 584), p(378, 584), None);
    b.creature(Cr::Unicorn, p(356, 579));
    b.creature(Cr::Bear, p(367, 579));
    b.creature(Cr::Monkey, p(377, 578));
    b.creature(Cr::Monkey, p(380, 580));
    b.npc(N::Sheep, p(370, 587));

    // South-east: houses, and the manhole down to the sewers.
    house(b, 402, 556, 410, 562, p(406, 556));
    house(b, 402, 565, 410, 572, p(406, 565));
    house(b, 391, 581, 399, 589, p(395, 581));
    b.label("Ardenmoor", p(386, 546), L::City);
    b.label("Ardenmoor Sewers", p(404, 580), L::Dungeon);

    // The harbour outside the east wall.
    b.fill(p(424, 571), p(447, 588), T::Water);
    b.fill(p(415, 566), p(423, 590), T::StoneFloor);
    b.fill(p(424, 578), p(438, 580), T::Bridge);
    b.label("Ardenmoor Harbour", p(420, 584), L::Area);
}

fn witchhaven(b: &mut Builder) {
    house(b, 425, 540, 431, 546, p(428, 546));
    house(b, 434, 540, 440, 546, p(437, 546));
    house(b, 443, 543, 449, 549, p(446, 549));
    shop(
        b,
        425,
        530,
        432,
        536,
        p(428, 536),
        "Witchhaven Fish Stall",
        &[
            (I::RawShrimps, 20),
            (I::Shrimps, 10),
            (I::SmallFishingNet, 3),
        ],
    );
    b.road(&[p(428, 537), p(428, 552), p(424, 557)], 2);
    b.fill(p(452, 558), p(462, 559), T::Bridge);
    shore_spots(b, 440, 540, 470, 570, 5);
    b.group(N::Man, p(438, 555), 2, 4);
    b.label("Witchhaven", p(440, 551), L::Town);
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

// ---------------------------------------------------------------------- Tree Hollow

fn tree_hollow(b: &mut Builder) {
    let c = p(300, 656);
    // Three hedge rings, each with its gap on a different side, and baffles between.
    let rings = [(13, p(300, 643)), (16, p(300, 672)), (19, p(319, 656))];
    for (h, gap) in rings {
        b.ring(p(c.x - h, c.y - h), p(c.x + h, c.y + h), T::Fence, &|q| {
            (q.x - gap.x).abs() <= 1 && (q.y - gap.y).abs() <= 1
        });
    }
    for y in 658..=660 {
        b.block(p(317, y), T::Fence);
        b.block(p(318, y), T::Fence);
    }
    for x in 302..=303 {
        b.block(p(x, 670), T::Fence);
        b.block(p(x, 671), T::Fence);
    }
    b.road(&[p(320, 656), p(363, 656)], 2);
    // The village inside.
    hut(b, p(292, 649), 3, T::HouseWall, p(292, 652));
    hut(b, p(308, 649), 3, T::HouseWall, p(308, 652));
    hut(b, p(292, 663), 3, T::HouseWall, p(292, 660));
    hut(b, p(300, 664), 2, T::HouseWall, p(300, 662));
    b.creatures(Cr::Gnome, c, 6, 7);
    b.creatures(Cr::Gnome, p(300, 640), 2, 1);
    b.label("Tree Hollow", p(300, 652), L::Town);
}

// ---------------------------------------------------------------------- Khazmouth

fn khazmouth(b: &mut Builder) {
    unpave(b, 378, 644, 416, 678);
    b.road(&[p(400, 638), p(402, 656)], 3);
    b.street(&[p(378, 656), p(414, 656)], 3);
    b.street(&[p(403, 656), p(406, 672)], 2);
    // The lane out to the coast road and Tree Hollow.
    b.road(&[p(360, 656), p(377, 656)], 3);
    house(b, 381, 647, 388, 654, p(384, 654));
    house(b, 391, 647, 398, 654, p(394, 654));
    house(b, 406, 646, 413, 654, p(409, 654));
    house(b, 381, 658, 388, 663, p(384, 658));
    house(b, 391, 658, 398, 663, p(394, 658));
    shop(
        b,
        381,
        667,
        389,
        674,
        p(385, 667),
        "The Salty Gull",
        &[(I::Beer, 40), (I::Kebab, 10), (I::Shrimps, 20)],
    );
    shop(
        b,
        392,
        667,
        400,
        674,
        p(396, 667),
        "Khazmouth Chandlery",
        &[
            (I::SmallFishingNet, 5),
            (I::Tinderbox, 10),
            (I::Hammer, 5),
            (I::Plank, 20),
            (I::Knife, 5),
            (I::RawShrimps, 10),
        ],
    );
    // Docks.
    b.fill(p(404, 673), p(424, 676), T::Bridge);
    b.fill(p(418, 670), p(424, 679), T::Bridge);
    shore_spots(b, 400, 655, 430, 690, 4);
    b.group(N::Man, p(396, 656), 3, 6);
    b.label("Khazmouth", p(396, 652), L::Town);
    // The mine up the coast road.
    quarry(b, p(418, 622), 9, 7);
    b.mine(
        p(418, 622),
        &[(O::CopperRock, 4), (O::TinRock, 4), (O::IronRock, 4)],
    );
    b.label("Khazmouth Mine", p(418, 622), L::Area);
}

// ---------------------------------------------------------------------- Yarrowfort

fn yarrowfort(b: &mut Builder) {
    let (x0, y0, x1, y1) = (292, 692, 346, 736);
    swap(b, x0 - 2, y0 - 2, x1 + 1, y1 + 2, T::Water, T::Grass);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(p(x0, y0), p(x1, y1), &[p(318, y0), p(x0, 719), p(x1, 719)]);
    b.street(&[p(x0, 719), p(x1 + 2, 719)], 3);
    b.street(&[p(318, y0), p(318, y1 - 1)], 3);
    b.road(&[p(318, y0), p(328, 682), p(359, 676)], 3);
    // The city river runs on past the town into the bay; the coast road bridges it.
    b.river(&[p(350, 684), p(353, 692), p(358, 698), p(362, 701)], 3);
    b.road(&[p(360, 672), p(355, 713)], 3);
    // The sea gate: a shore walk up to the coast road, and a fishing pier.
    b.road(&[p(348, 719), p(348, 711), p(352, 704)], 2);
    b.fill(p(349, 718), p(357, 720), T::Bridge);
    objects(b, &[(357, 718), (357, 720)], O::FishingSpotNet);

    // North-west: the bank and cottages.
    bank(b, 296, 695, 308, 704);
    house(b, 296, 709, 303, 715, p(299, 709));
    house(b, 306, 709, 314, 715, p(310, 709));
    // North-east: the wizards' guild.
    b.tower(p(332, 704), 8, p(332, 712));
    door(b, p(332, 712));
    b.tower(p(332, 703), 3, p(332, 706));
    b.item_spawn(p(328, 700), I::AirRune, 5, 150);
    b.item_spawn(p(336, 700), I::MindRune, 5, 150);
    b.item_spawn(p(328, 708), I::WaterRune, 3, 200);
    b.npc(N::Man, p(337, 707));
    b.npc(N::Man, p(332, 698));
    // South-west: the pub and the rune shop.
    shop(
        b,
        294,
        722,
        303,
        730,
        p(298, 722),
        "The Dancing Ogre",
        &[(I::Beer, 40), (I::Kebab, 10), (I::CookedMeat, 10)],
    );
    shop(
        b,
        306,
        722,
        315,
        730,
        p(310, 722),
        "Yarrowfort Runes",
        &[
            (I::AirRune, 1000),
            (I::MindRune, 1000),
            (I::WaterRune, 500),
            (I::EarthRune, 500),
            (I::FireRune, 500),
        ],
    );
    // South-east: houses.
    house(b, 321, 722, 328, 729, p(324, 722));
    b.object(p(323, 727), O::CookingRange);
    house(b, 331, 722, 338, 729, p(334, 722));
    b.npc(N::Woman, p(335, 726));
    b.npc(N::Guard, p(318, 694));
    b.npc(N::Guard, p(294, 717));
    b.group(N::Man, p(318, 719), 3, 6);
    b.group(N::Woman, p(306, 719), 2, 4);
    b.label("Yarrowfort", p(318, 712), L::Town);
    b.label("Yarrowfort Agility Dungeon", p(285, 727), L::Dungeon);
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
