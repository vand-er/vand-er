//! Asgarnia, the white kingdom: Whitehold the white walled city, the port of Saltmouth,
//! the cottages of Rimwick, the druid village of Druidmere and its deep dungeon,
//! Thornhold below the troll highlands, Frostpeak and the dwarven mine, Blackspire Fort,
//! Grubtown, the Crafters' Guild, the Mudflats, the Holy Isle and the Dragon's Isle.

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId as I, TilePos};
use crate::world::{ObjectKind as O, Terrain, TransportKind as K};
use crate::worldgen::{Builder, LabelKind as L, dungeon_area, hash};

mod druidmere;
mod grubtown;
mod rimwick;
mod saltmouth;
mod thornhold;
mod whitehold;

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    whitehold::build(b);
    rimwick::build(b);
    crafters_guild(b);
    saltmouth::build(b);
    mudflats(b);
    druidmere::build(b);
    thornhold::build(b);
    grubtown::build(b);
    frostpeak(b);
    blackspire(b);
    holy_isle(b);
    dragons_isle(b);
    roads_and_wilds(b);
    dungeons(b);
}

// ---------------------------------------------------------------------- helpers

/// A fishing spot on a water tile (objects normally need walkable ground).
fn fish(b: &mut Builder, p: TilePos) {
    if b.get(p) == Some(Terrain::Water) && !b.occupied(p) {
        b.set(p, Terrain::Sand);
        b.object(p, O::FishingSpotNet);
        b.set(p, Terrain::Water);
    }
}

/// A fishing spot on the nearest water tile next to the shore around `c`.
fn fish_near(b: &mut Builder, c: TilePos) {
    for r in 0i32..8 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let p = t(c.x + dx, c.y + dy);
                if b.get(p) != Some(Terrain::Water) || b.occupied(p) {
                    continue;
                }
                let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(ox, oy)| b.walkable(t(p.x + ox, p.y + oy)));
                if shore {
                    fish(b, p);
                    return;
                }
            }
        }
    }
}

/// A lived-in cottage: a timber house with a cooking range in the corner farthest
/// from the door.
pub(crate) fn cottage(b: &mut Builder, a: TilePos, c: TilePos, door: TilePos) {
    b.house(a, c, door);
    furnish(b, a, c, door, O::CookingRange);
}

/// Put `kind` in the interior corner of the rectangle `a`..`c` farthest from `door`.
pub(crate) fn furnish(b: &mut Builder, a: TilePos, c: TilePos, door: TilePos, kind: O) {
    let (x0, x1, y0, y1) = (
        a.x.min(c.x) + 1,
        a.x.max(c.x) - 1,
        a.y.min(c.y) + 1,
        a.y.max(c.y) - 1,
    );
    let corners = [t(x0, y0), t(x1, y0), t(x0, y1), t(x1, y1)];
    let far = corners
        .iter()
        .copied()
        .max_by_key(|p| (p.x - door.x).abs() + (p.y - door.y).abs())
        .unwrap();
    b.object(far, kind);
}

/// A shop counter: a booth one step from the shopkeeper towards the shop door.
pub(crate) fn counter(b: &mut Builder, keeper: TilePos, door: TilePos) {
    let (dx, dy) = (door.x - keeper.x, door.y - keeper.y);
    let p = if dx.abs() > dy.abs() {
        t(keeper.x + dx.signum(), keeper.y)
    } else {
        t(keeper.x, keeper.y + dy.signum())
    };
    b.object(p, O::MarketBooth);
}

/// An open-cast mine: a dirt floor in a ring of boulders, the ore rocks on the floor.
pub(crate) fn quarry(b: &mut Builder, c: TilePos, rx: i32, ry: i32, rocks: &[(O, u32)]) {
    b.ellipse_ground(c, rx, ry, Terrain::DirtPath);
    for y in c.y - ry - 2..=c.y + ry + 2 {
        for x in c.x - rx - 2..=c.x + rx + 2 {
            let d = ((x - c.x) as f32 / (rx + 1) as f32).powi(2)
                + ((y - c.y) as f32 / (ry + 1) as f32).powi(2);
            if d > 0.85 && d <= 1.25 && hash(x * 5, y * 3) % 3 == 0 {
                b.block(t(x, y), Terrain::Rock);
            }
        }
    }
    let mut k = 0;
    for &(kind, n) in rocks {
        let mut placed = 0;
        while placed < n && k < 600 {
            let h = hash(c.x * 29 + k, c.y * 13 - k * 7);
            k += 1;
            let p = t(
                c.x + (h % (2 * rx as u32 - 1)) as i32 - rx + 1,
                c.y + ((h >> 9) % (2 * ry as u32 - 1)) as i32 - ry + 1,
            );
            if b.get(p) != Some(Terrain::DirtPath) || b.occupied(p) || b.is_reserved(p) {
                continue;
            }
            let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|(dx, dy)| b.walkable(t(p.x + dx, p.y + dy)))
                .count();
            if open >= 3 {
                b.object(p, kind);
                placed += 1;
            }
        }
    }
}

/// Close one-tile notches in the cave walls of a dungeon rectangle (dead-end pockets
/// with rock on three sides), leaving anything protected or occupied alone.
pub(crate) fn smooth_caves(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    for _ in 0..6 {
        let mut notches = Vec::new();
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                let p = t(x, y);
                if b.get(p) != Some(Terrain::CaveFloor) {
                    continue;
                }
                let walls = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter(|(dx, dy)| b.get(t(x + dx, y + dy)).is_some_and(|g| !g.is_walkable()))
                    .count();
                if walls >= 3 {
                    notches.push(p);
                }
            }
        }
        for p in notches {
            b.block(p, Terrain::CaveWall);
            if b.get(p) != Some(Terrain::CaveFloor) {
                continue;
            }
            // Someone stands in the pocket: widen it into a bay instead.
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let open = b.walkable(t(p.x - dx, p.y - dy)) || b.walkable(t(p.x + dx, p.y + dy));
                let side = t(p.x + dy, p.y + dx);
                if open && b.get(side) == Some(Terrain::CaveWall) {
                    b.set(side, Terrain::CaveFloor);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------- the Crafters' Guild

fn crafters_guild(b: &mut Builder) {
    b.road(&[t(629, 564), t(642, 564)], 2);
    b.building(
        t(608, 556),
        t(628, 571),
        Terrain::CastleWall,
        Terrain::WoodFloor,
        &[t(628, 564)],
    );
    b.ring(t(608, 563), t(618, 563), Terrain::HouseWall, &|p| {
        (612..=614).contains(&p.x)
    });
    b.object(t(610, 558), O::Furnace);
    b.object(t(614, 558), O::Anvil);
    b.object(t(626, 558), O::SilkStall);
    b.group(NpcKind::Man, t(620, 566), 2, 3);
    b.npc(NpcKind::Woman, t(612, 567));
    b.item_spawn(t(616, 560), I::Needle, 1, 100);
    b.item_spawn(t(611, 568), I::Wool, 2, 80);
    b.item_spawn(t(624, 568), I::Hammer, 1, 120);
    b.npc(NpcKind::Guard, t(630, 562));
    // Its garden and a small seam of ore out the back.
    b.fenced(
        t(600, 556),
        t(606, 566),
        t(603, 566),
        Some(Terrain::DarkGrass),
    );
    b.object(t(603, 560), O::FarmingHerbPatch);
    quarry(
        b,
        t(603, 572),
        3,
        2,
        &[(O::IronRock, 1), (O::CopperRock, 1)],
    );
    b.label("Crafters' Guild", t(618, 564), L::Area);
}

// ---------------------------------------------------------------------- the mudflats

fn mudflats(b: &mut Builder) {
    b.road(&[t(666, 621), t(666, 650), t(668, 686), t(676, 688)], 2);
    b.blob(t(676, 668), 7, 10, Terrain::Swamp, true);
    b.blob(t(670, 692), 6, 4, Terrain::Sand, true);
    // Sandbanks along both shores, where the crabs bask.
    b.blob(t(663, 677), 3, 6, Terrain::Sand, true);
    b.blob(t(684, 658), 3, 4, Terrain::Sand, true);
    b.creatures(Cr::SandCrab, t(663, 677), 4, 2);
    b.creatures(Cr::SandCrab, t(684, 658), 3, 2);
    b.creatures(Cr::SandCrab, t(666, 695), 3, 3);
    b.creatures(Cr::Seagull, t(676, 660), 2, 4);
    for p in [t(662, 660), t(662, 685), t(686, 668), t(678, 703)] {
        fish_near(b, p);
    }
    b.label("the Mudflats", t(672, 672), L::Area);
    b.label("Frozen Dungeon", t(678, 690), L::Dungeon);
}

// ---------------------------------------------------------------------- the north

fn frostpeak(b: &mut Builder) {
    // A lone peak in the downs, snowy at the top, with grey crags round its flanks and
    // grass at its foot (OSRS Ice Mountain is snow-covered, with bare trees on its slopes).
    // https://oldschool.runescape.wiki/w/Ice_Mountain
    let summit = t(678, 401);
    b.peak(summit, 15.0, 14.0, 5.5);
    b.blob(summit, 10, 9, Terrain::Snow, true);
    for (x, y, rx, ry) in [
        (669, 395, 4, 2),
        (680, 391, 4, 2),
        (689, 396, 3, 3),
        (691, 405, 2, 4),
        (686, 411, 4, 2),
        (666, 405, 2, 4),
    ] {
        b.blob(t(x, y), rx, ry, Terrain::Rock, false);
    }
    // On the summit, the Frost Ring: a ring of standing stones round an old altar, open
    // to the south where the path comes up, with a hermit who keeps it.
    for (dx, dy) in [(-3, 0), (-2, -2), (0, -3), (2, -2), (3, 0), (-3, 2), (3, 2)] {
        b.block(t(summit.x + dx, summit.y + dy), Terrain::Rock);
    }
    b.object(summit, O::Altar);
    b.npc(NpcKind::Man, t(677, 403));
    b.road(
        &[
            t(678, 404),
            t(676, 410),
            t(672, 416),
            t(684, 424),
            t(690, 428),
        ],
        2,
    );
    // Bare, snow-dusted trees on the upper slopes, and a few green ones lower down.
    for (x, y) in [
        (672, 399),
        (684, 398),
        (673, 406),
        (684, 405),
        (671, 402),
        (687, 402),
        (664, 399),
        (692, 399),
    ] {
        b.scenery(t(x, y), O::Tree);
    }
    // The stairs down to the dwarven mine, at the mountain's foot.
    b.hall(t(662, 417), t(670, 423), &[t(670, 420)]);
    b.road(&[t(671, 420), t(674, 419)], 2);
    b.label("Frostpeak", t(678, 406), L::Area);
    b.label("Dwarven Mine", t(666, 420), L::Dungeon);
}

fn blackspire(b: &mut Builder) {
    // The fort stands on the open downs north of Whitehold, between Grubtown and
    // Frostpeak (it used to sit on top of the monastery further east).
    b.hall(
        t(622, 416),
        t(646, 433),
        &[t(633, 433), t(634, 433), t(635, 433), t(622, 425)],
    );
    b.hall(t(627, 419), t(641, 428), &[t(634, 428)]);
    b.tower(t(624, 418), 2, t(625, 420));
    b.tower(t(644, 418), 2, t(643, 420));
    // The keep's hall: a war table, a forge and the kitchen.
    for x in [632, 634, 636] {
        b.object(t(x, 423), O::MarketBooth);
    }
    b.object(t(629, 420), O::Anvil);
    b.object(t(630, 420), O::Furnace);
    b.object(t(640, 420), O::CookingRange);
    b.creatures(Cr::BlackKnight, t(634, 430), 3, 2);
    b.creatures(Cr::BlackKnight, t(634, 425), 4, 3);
    b.creature(Cr::BlackKnight, t(625, 425));
    b.creature(Cr::BlackKnight, t(640, 431));
    b.item_spawn(t(639, 421), I::IronFullHelm, 1, 200);
    b.road(&[t(634, 434), t(630, 448), t(623, 461)], 2);
    b.label("Blackspire Fort", t(634, 425), L::Area);
}

fn holy_isle(b: &mut Builder) {
    b.road(&[t(542, 522), t(540, 498)], 2);
    // The landing stage on the south beach.
    for y in 522..=528 {
        for x in 541..=543 {
            if b.get(t(x, y)) == Some(Terrain::Water) {
                b.set(t(x, y), Terrain::Bridge);
            }
        }
    }
    b.hall(t(530, 484), t(550, 497), &[t(540, 497)]);
    b.object(t(540, 487), O::Altar);
    b.object(t(532, 486), O::CookingRange);
    b.group(NpcKind::Man, t(540, 491), 4, 4);
    b.item_spawn(t(546, 487), I::VialOfWater, 1, 100);
    b.ring(t(528, 500), t(552, 514), Terrain::Fence, &|p| {
        (539..=541).contains(&p.x)
    });
    b.fill_ground(t(529, 501), t(551, 513), Terrain::DarkGrass);
    for (x, y) in [
        (531, 503),
        (535, 510),
        (548, 503),
        (545, 511),
        (531, 511),
        (550, 507),
    ] {
        b.object(t(x, y), O::OakTree);
    }
    b.object(t(534, 506), O::FarmingHerbPatch);
    b.object(t(546, 506), O::FarmingHerbPatch);
    b.group(NpcKind::Man, t(540, 507), 2, 4);
    b.label("the Holy Isle", t(540, 502), L::Area);
}

fn dragons_isle(b: &mut Builder) {
    // The ruined fort, its walls broken.
    b.ring(t(532, 562), t(552, 578), Terrain::CastleWall, &|p| {
        hash(p.x, p.y) % 4 == 0 || (541..=543).contains(&p.x)
    });
    b.ring(t(538, 566), t(546, 573), Terrain::CastleWall, &|p| {
        hash(p.x * 3, p.y) % 3 == 0 || p.y == 573 && p.x == 542
    });
    // A rough jetty for the ferry on the east beach.
    for y in 571..=572 {
        for x in 556..=569 {
            if b.get(t(x, y)) == Some(Terrain::Water) {
                b.set(t(x, y), Terrain::Bridge);
            }
        }
    }
    b.road(&[t(561, 572), t(552, 570)], 2);
    b.creatures(Cr::Skeleton, t(542, 570), 5, 6);
    b.creatures(Cr::GreenDragon, t(535, 584), 3, 4);
    b.creatures(Cr::GreenDragon, t(548, 558), 2, 4);
    b.group(NpcKind::LesserDemon, t(552, 582), 3, 4);
    b.item_spawn(t(542, 569), I::Bones, 1, 60);
    b.item_spawn(t(536, 565), I::BronzeArrow, 10, 100);
    b.label("the Dragon's Isle", t(544, 572), L::Area);
}

fn roads_and_wilds(b: &mut Builder) {
    // Grubtown east along the foot of Frostpeak, then down to Whitehold's east road.
    b.road(&[t(652, 389), t(690, 388), t(697, 398)], 2);
    b.road(&[t(697, 398), t(697, 412), t(691, 440), t(690, 477)], 2);
    // Highwaymen.
    b.creatures(Cr::Highwayman, t(642, 580), 2, 3);
    b.creatures(Cr::Highwayman, t(644, 545), 1, 2);
    b.creatures(Cr::Highwayman, t(696, 474), 2, 3);
    b.creatures(Cr::Highwayman, t(612, 455), 1, 2);
    // Farmland between Whitehold and Rimwick.
    b.fenced(t(650, 552), t(664, 566), t(650, 559), Some(Terrain::Wheat));
    b.fenced(t(620, 538), t(636, 550), t(636, 544), None);
    b.group(NpcKind::Cow, t(628, 544), 4, 4);
    b.fenced(t(651, 535), t(664, 545), t(651, 540), None);
    b.group(NpcKind::Sheep, t(657, 540), 3, 3);
}

// ---------------------------------------------------------------------- underground

fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("asgarnia");
    b.cave_rock(t(x0, y0), t(x1, y1));
    druidmere_dungeon(b);
    dwarven_mine(b);
    burrowmaw_lair(b);
    mining_guild_mine(b);
    frozen_dungeon(b);
    smooth_caves(b, x0, y0, x1, y1);
}

fn druidmere_dungeon(b: &mut Builder) {
    let entry = t(300, 1072);
    let skel = t(326, 1076);
    let druids = t(298, 1100);
    let spiders = t(330, 1102);
    let knights = t(362, 1078);
    let babies = t(374, 1108);
    let hounds = t(312, 1138);
    let blues = t(362, 1140);
    let demons = t(400, 1160);
    for (c, rx, ry) in [
        (entry, 7, 5),
        (skel, 9, 6),
        (druids, 9, 7),
        (spiders, 10, 7),
        (knights, 13, 7),
        (babies, 10, 8),
        (hounds, 16, 10),
        (blues, 14, 10),
        (demons, 16, 10),
    ] {
        b.cave_room(c, rx, ry);
    }
    for path in [
        vec![entry, skel],
        vec![entry, druids],
        vec![skel, knights],
        vec![druids, spiders],
        vec![spiders, babies],
        vec![knights, t(380, 1090), babies],
        vec![druids, t(300, 1122), hounds],
        vec![hounds, blues],
        vec![babies, t(368, 1125), blues],
        vec![blues, t(385, 1152), demons],
    ] {
        b.cave_tunnel(&path, 3);
    }
    // The black knights' outpost hall.
    b.hall(t(354, 1074), t(372, 1083), &[t(354, 1078), t(372, 1078)]);
    b.link(
        "asgarnia: Druidmere dungeon",
        K::LadderDown,
        t(584, 453),
        t(584, 452),
        "Druidmere dungeon",
        K::LadderUp,
        t(300, 1068),
        t(300, 1069),
        "Druidmere",
    );
    b.creatures(Cr::Skeleton, skel, 5, 6);
    b.creatures(Cr::ChaosDruid, druids, 6, 6);
    b.creatures(Cr::GiantSpider, spiders, 5, 6);
    b.creatures(Cr::BlackKnight, knights, 5, 5);
    b.creatures(Cr::BabyDragon, babies, 5, 6);
    b.creatures(Cr::Hellhound, hounds, 6, 10);
    b.creatures(Cr::BlueDragon, blues, 4, 9);
    b.creatures(Cr::BlackDemon, demons, 4, 10);
    b.item_spawn(t(320, 1078), I::Bones, 1, 50);
    b.item_spawn(t(294, 1102), I::AirRune, 10, 100);
    b.item_spawn(t(302, 1098), I::EarthRune, 10, 100);
    b.item_spawn(t(366, 1077), I::IronPlatelegs, 1, 300);
    b.item_spawn(t(360, 1144), I::DragonBones, 1, 300);
}

fn dwarven_mine(b: &mut Builder) {
    let entry = t(445, 1074);
    let hall = t(476, 1086);
    let ore = t(515, 1078);
    let pit = t(505, 1110);
    let village = t(452, 1108);
    for (c, rx, ry) in [
        (entry, 9, 7),
        (hall, 20, 11),
        (ore, 11, 9),
        (pit, 13, 8),
        (village, 14, 9),
    ] {
        b.cave_room(c, rx, ry);
    }
    for path in [
        vec![entry, hall],
        vec![hall, ore],
        vec![hall, pit],
        vec![hall, village],
        vec![village, pit],
    ] {
        b.cave_tunnel(&path, 3);
    }
    b.link(
        "asgarnia: Dwarven mine",
        K::StairsDown,
        t(665, 420),
        t(666, 420),
        "Dwarven mine",
        K::StairsUp,
        t(441, 1071),
        t(442, 1071),
        "Frostpeak",
    );
    // The pickaxe shop and the dwarves' forge.
    b.hall(t(443, 1101), t(453, 1109), &[t(448, 1109)]);
    b.shop(
        "Pickaxe Pete's",
        t(448, 1104),
        &[
            (I::BronzePickaxe, 10),
            (I::StarmetalPickaxe, 1),
            (I::Hammer, 5),
        ],
    );
    counter(b, t(448, 1104), t(448, 1109));
    b.creature(Cr::Dwarf, t(450, 1105));
    b.object(t(458, 1105), O::Anvil);
    b.object(t(462, 1105), O::Furnace);
    b.mine(
        hall,
        &[
            (O::CoalRock, 6),
            (O::IronRock, 6),
            (O::CopperRock, 6),
            (O::TinRock, 6),
        ],
    );
    b.mine(t(490, 1090), &[(O::CoalRock, 5), (O::IronRock, 4)]);
    b.mine(
        ore,
        &[
            (O::CoalRock, 6),
            (O::IronRock, 6),
            (O::CopperRock, 3),
            (O::TinRock, 3),
        ],
    );
    b.mine(t(462, 1082), &[(O::CopperRock, 4), (O::TinRock, 4)]);
    b.creatures(Cr::Dwarf, hall, 6, 10);
    b.creatures(Cr::Dwarf, village, 4, 8);
    b.creatures(Cr::Scorpion, pit, 6, 8);
    b.item_spawn(t(478, 1092), I::Coal, 1, 60);
    b.item_spawn(t(444, 1076), I::BronzePickaxe, 1, 150);
}

fn burrowmaw_lair(b: &mut Builder) {
    let west = t(440, 1138);
    let east = t(486, 1170);
    let lair = t(463, 1154);
    b.cave_room(west, 5, 4);
    b.cave_room(east, 5, 4);
    b.cave_room(lair, 15, 10);
    b.cave_room(t(478, 1138), 6, 4);
    b.cave_room(t(442, 1168), 5, 4);
    b.cave_tunnel(&[west, t(450, 1146), lair], 2);
    b.cave_tunnel(&[east, t(476, 1164), lair], 2);
    b.cave_tunnel(&[west, t(460, 1136), t(478, 1138), lair], 2);
    b.cave_tunnel(&[t(442, 1168), t(452, 1160)], 2);
    b.cave_tunnel(&[t(442, 1168), east], 2);
    b.link(
        "asgarnia: Burrowmaw lair (west hole)",
        K::CaveEntrance,
        t(653, 516),
        t(653, 517),
        "Hole in the park",
        K::CaveExit,
        t(438, 1137),
        t(439, 1138),
        "Whitehold Park",
    );
    b.link(
        "asgarnia: Burrowmaw lair (east hole)",
        K::CaveEntrance,
        t(674, 524),
        t(673, 524),
        "Hole in the park",
        K::CaveExit,
        t(488, 1171),
        t(487, 1170),
        "Whitehold Park",
    );
    b.creature(Cr::Burrowmaw, lair);
    b.label("Burrowmaw", lair, L::Boss);
    b.label("Burrowmaw lair", t(653, 516), L::Dungeon);
    b.creatures(Cr::GiantRat, t(478, 1138), 4, 4);
    b.creatures(Cr::GiantRat, t(442, 1168), 4, 4);
    b.creatures(Cr::GiantRat, lair, 4, 12);
    b.item_spawn(t(470, 1160), I::BigBones, 1, 100);
}

fn mining_guild_mine(b: &mut Builder) {
    let c = t(528, 1152);
    b.cave_room(c, 20, 13);
    b.link(
        "asgarnia: Mining Guild",
        K::StairsDown,
        t(633, 523),
        t(633, 522),
        "Mining Guild mine",
        K::StairsUp,
        t(512, 1152),
        t(513, 1152),
        "Mining Guild",
    );
    for (x, y) in [
        (522, 1146),
        (536, 1146),
        (524, 1158),
        (538, 1158),
        (530, 1152),
        (544, 1152),
    ] {
        b.mine(t(x, y), &[(O::CoalRock, 5), (O::IronRock, 3)]);
    }
    b.creatures(Cr::Dwarf, c, 3, 10);
    b.group(NpcKind::Man, c, 2, 10);
    b.object(t(515, 1146), O::Anvil);
    b.item_spawn(t(516, 1156), I::Coal, 1, 60);
}

fn frozen_dungeon(b: &mut Builder) {
    let entry = t(294, 1190);
    let giants = t(318, 1202);
    let warriors = t(344, 1212);
    b.cave_room(entry, 7, 5);
    b.cave_room(giants, 12, 8);
    b.cave_room(warriors, 12, 9);
    b.cave_tunnel(&[entry, giants, warriors], 3);
    b.link(
        "asgarnia: Frozen dungeon",
        K::CaveEntrance,
        t(677, 689),
        t(676, 688),
        "Frozen dungeon",
        K::CaveExit,
        t(292, 1187),
        t(292, 1188),
        "the Mudflats",
    );
    b.creatures(Cr::IceGiant, giants, 5, 8);
    b.creatures(Cr::IceWarrior, warriors, 6, 8);
    b.item_spawn(t(320, 1205), I::BigBones, 1, 100);
    b.item_spawn(t(290, 1192), I::WaterRune, 10, 100);
}
