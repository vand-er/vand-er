//! Misthalin, the heartland: Millbrook and its castle, the marsh, Fenwick market,
//! Gloomwood Manor, the great walled city of Ashford, Edgemere by the ditch, the
//! Raiders' Camp, Champions' Hall and the Stonereach Dig, plus their dungeons.
//!
//! The original towns (Millbrook, Fenwick, Ashford's core, Edgemere, ...) are legacy
//! sites: their tiles are reserved, so everything here is built around them.

use crate::combat::NpcKind as N;
use crate::creatures::Cr;
use crate::types::{ItemId as I, TilePos};
use crate::world::{ObjectKind as O, Terrain as T, TransportKind as K};
use crate::worldgen::{Builder, LabelKind as L, is_soft};

pub fn build(b: &mut Builder) {
    castle_river(b);
    millbrook(b);
    marsh(b);
    fenwick(b);
    gloomwood(b);
    ashford(b);
    champions_and_dig(b);
    edgemere(b);
    raiders(b);
    countryside(b);
    dungeons(b);
}

// ---------------------------------------------------------------------- helpers

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

fn tiles(pts: &[(i32, i32)]) -> Vec<TilePos> {
    pts.iter().map(|&(x, y)| t(x, y)).collect()
}

fn path(b: &mut Builder, pts: &[(i32, i32)], w: i32) {
    b.road(&tiles(pts), w);
}

fn street(b: &mut Builder, pts: &[(i32, i32)], w: i32) {
    b.street(&tiles(pts), w);
}

/// The tile just outside a doorway in the wall of the rectangle (x0, y0)-(x1, y1).
fn outside(x0: i32, y0: i32, x1: i32, y1: i32, d: (i32, i32)) -> TilePos {
    let (x0, y0, y1) = (x0.min(x1), y0.min(y1), y0.max(y1));
    if d.1 == y0 {
        t(d.0, d.1 - 1)
    } else if d.1 == y1 {
        t(d.0, d.1 + 1)
    } else if d.0 == x0 {
        t(d.0 - 1, d.1)
    } else {
        t(d.0 + 1, d.1)
    }
}

/// Keep the ground in front of a door open (a little dirt step, no trees).
fn doorstep(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, d: (i32, i32)) {
    let o = outside(x0, y0, x1, y1, d);
    if b.get(o).is_some_and(is_soft) && !b.is_reserved(o) {
        b.set(o, T::DirtPath);
    }
    b.protect(o);
}

fn house(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, door: (i32, i32)) {
    b.house(t(x0, y0), t(x1, y1), t(door.0, door.1));
    doorstep(b, x0, y0, x1, y1, door);
}

fn hall(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, doors: &[(i32, i32)]) {
    b.hall(t(x0, y0), t(x1, y1), &tiles(doors));
    for &d in doors {
        doorstep(b, x0, y0, x1, y1, d);
    }
}

/// A house with a shopkeeper standing in the middle of it.
#[allow(clippy::too_many_arguments)]
fn shop_house(
    b: &mut Builder,
    name: &str,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    door: (i32, i32),
    stock: &[(I, u32)],
) {
    house(b, x0, y0, x1, y1, door);
    let (kx, ky) = ((x0 + x1) / 2, (y0 + y1) / 2);
    b.shop(name, t(kx, ky), stock);
    // A short wooden counter between the shopkeeper and the door.
    let (dx, dy) = ((door.0 - kx).signum(), (door.1 - ky).signum());
    if door.1 == y0 || door.1 == y1 {
        for x in kx - 1..=kx + 1 {
            b.block(t(x, ky + dy), T::Fence);
        }
    } else {
        for y in ky - 1..=ky + 1 {
            b.block(t(kx + dx, y), T::Fence);
        }
    }
}

fn bank(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    b.bank(t(x0, y0), t(x1, y1));
    doorstep(b, x0, y0, x1, y1, ((x0 + x1) / 2, y1));
}

/// A horizontal inner wall with gaps. It runs on to meet the building's outer walls
/// (which stand on the edges of the tiles at its ends).
fn wall_h(b: &mut Builder, y: i32, x0: i32, x1: i32, gaps: &[i32], w: T) {
    let x0 = if b.has_walls(t(x0 - 1, y)) {
        x0 - 1
    } else {
        x0
    };
    let x1 = if b.has_walls(t(x1 + 1, y)) {
        x1 + 1
    } else {
        x1
    };
    for x in x0..=x1 {
        if !gaps.contains(&x) {
            b.block(t(x, y), w);
        }
    }
}

/// A vertical inner wall with gaps, running on to meet the outer walls (see `wall_h`).
fn wall_v(b: &mut Builder, x: i32, y0: i32, y1: i32, gaps: &[i32], w: T) {
    let y0 = if b.has_walls(t(x, y0 - 1)) {
        y0 - 1
    } else {
        y0
    };
    let y1 = if b.has_walls(t(x, y1 + 1)) {
        y1 + 1
    } else {
        y1
    };
    for y in y0..=y1 {
        if !gaps.contains(&y) {
            b.block(t(x, y), w);
        }
    }
}

/// Net fishing spots on the shore tiles of a small box.
fn fishing(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, n: u32) {
    let mut placed = 0;
    for y in y0..=y1 {
        for x in x0..=x1 {
            if placed >= n || (x + y) % 4 != 0 {
                continue;
            }
            let p = t(x, y);
            if !b.walkable(p) || b.is_reserved(p) || b.get(p) == Some(T::Bridge) {
                continue;
            }
            let wet = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| b.get(t(x + dx, y + dy)) == Some(T::Water));
            if wet && b.object(p, O::FishingSpotNet).is_some() {
                placed += 1;
            }
        }
    }
}

/// A fenced field whose gateway is kept clear of trees on both sides.
fn field(b: &mut Builder, a: TilePos, c: TilePos, gate: TilePos, inside: Option<T>) {
    b.fenced(a, c, gate, inside);
    for dy in -1..=1 {
        for dx in -1..=1 {
            b.protect(t(gate.x + dx, gate.y + dy));
        }
    }
}

fn spawn(b: &mut Builder, x: i32, y: i32, item: I, amount: u32, respawn: u32) {
    b.item_spawn(t(x, y), item, amount, respawn);
}

/// Paint a 4-wide band of water along a polyline, even through reserved tiles (but
/// never over walls or objects).
fn channel(b: &mut Builder, pts: &[(i32, i32)]) {
    for seg in pts.windows(2) {
        let ((ax, ay), (bx, by)) = (seg[0], seg[1]);
        let steps = (bx - ax).abs().max((by - ay).abs()).max(1);
        for s in 0..=steps {
            let (x, y) = (ax + (bx - ax) * s / steps, ay + (by - ay) * s / steps);
            for dy in -2..=1 {
                for dx in -2..=1 {
                    let p = t(x + dx, y + dy);
                    if b.get(p).is_some_and(|g| is_soft(g) || g == T::DirtPath) && !b.occupied(p) {
                        b.set_raw(p, T::Water);
                    }
                }
            }
        }
    }
}

/// Bridge tiles with no water anywhere around them become plain road.
fn dry_bridges(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if b.get(t(x, y)) != Some(T::Bridge) {
                continue;
            }
            let wet =
                (-1..=1).any(|dy| (-1..=1).any(|dx| b.get(t(x + dx, y + dy)) == Some(T::Water)));
            if !wet {
                b.set_raw(t(x, y), T::DirtPath);
            }
        }
    }
}

/// The castle river after the old towns were stamped in: it bends around the west
/// side of the cow field instead of vanishing under it, and the old town's stray
/// moat beside the castle (and its bridge over dry land) are filled in.
fn castle_river(b: &mut Builder) {
    // The cow field gets a wooden fence instead of castle walls.
    for y in 561..=579 {
        for x in 866..=888 {
            if (x == 866 || x == 888 || y == 561 || y == 579)
                && b.get(t(x, y)) == Some(T::CastleWall)
            {
                b.set_raw(t(x, y), T::Fence);
            }
        }
    }
    // (The farm road laid in `millbrook` bridges the new bend.)
    channel(b, &[(868, 553), (862, 561), (862, 577), (867, 586)]);
    // The old moat east of the castle courtyard ran nowhere.
    for y in 605..=632 {
        if b.get(t(857, y)) == Some(T::Water) {
            b.set_raw(t(857, y), T::Grass);
        }
    }
    dry_bridges(b, 850, 600, 885, 620);
}

// ---------------------------------------------------------------------- Millbrook

fn millbrook(b: &mut Builder) {
    b.label("Millbrook", t(840, 612), L::Town);
    // The castle (the old town's walled keep) is roofed as a keep: tall walls, corner
    // towers and a gatehouse over its east gate, two floors above (`floors`).
    b.roof(crate::roofs::Roof::new(
        t(830, 609),
        t(846, 627),
        crate::roofs::RoofStyle::Keep,
    ));

    // ---- west quarter, along the road to Fenwick
    shop_house(
        b,
        "Millbrook Tools",
        798,
        592,
        807,
        601,
        (802, 601),
        &[
            (I::BronzeAxe, 10),
            (I::BronzePickaxe, 10),
            (I::SmallFishingNet, 10),
            (I::Tinderbox, 10),
            (I::Hammer, 10),
            (I::Knife, 5),
            (I::Spade, 5),
            (I::Plank, 20),
            (I::Nails, 300),
        ],
    );
    shop_house(
        b,
        "Millbrook General Store",
        811,
        593,
        821,
        602,
        (816, 602),
        &[
            (I::PotOfFlour, 10),
            (I::BucketOfMilk, 5),
            (I::Egg, 5),
            (I::Knife, 5),
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Tinderbox, 5),
            (I::Hammer, 5),
            (I::Shrimps, 10),
            (I::VialOfWater, 10),
            (I::Bucket, 5),
        ],
    );
    house(b, 788, 595, 795, 602, (791, 602));
    // The town bank, by the general store and a short walk from the castle.
    b.bank(t(822, 589), t(829, 598));
    b.anchor_object("Millbrook bank", t(825, 591), O::BankBooth);
    house(b, 797, 614, 805, 621, (801, 614));
    house(b, 809, 616, 817, 623, (813, 616));
    house(b, 819, 619, 825, 626, (822, 619));
    house(b, 797, 626, 803, 633, (800, 626));
    // The lane south to the well and the marsh.
    path(b, &[(806, 609), (806, 636), (806, 654)], 2);
    // The well, with a bucket left on its paving.
    b.plaza(t(808, 627), t(812, 631));
    b.well(t(810, 629));
    spawn(b, 811, 631, I::Bucket, 1, 100);
    // Gardens.
    field(b, t(785, 611), t(794, 622), t(790, 611), Some(T::DarkGrass));
    b.object(t(788, 615), O::FarmingHerbPatch);
    b.object(t(791, 618), O::OakTree);
    field(b, t(814, 629), t(823, 637), t(818, 629), Some(T::DarkGrass));
    b.object(t(817, 633), O::FarmingHerbPatch);
    b.object(t(821, 634), O::Tree);

    // ---- north quarter: the castle storehouse (cellar trapdoor) and cottages
    hall(b, 831, 593, 840, 603, &[(840, 598)]);
    spawn(b, 833, 601, I::Logs, 1, 100);
    spawn(b, 838, 595, I::Hammer, 1, 200);
    path(b, &[(841, 598), (852, 598)], 1);
    // The builder's yard beside it: plots to build furniture on (Construction).
    b.plaza(t(842, 600), t(852, 604));
    for x in [844, 847, 850] {
        b.object(t(x, 602), O::BuildingPlot);
    }
    spawn(b, 852, 600, I::Plank, 2, 100);
    b.region("Millbrook builder's yard", t(847, 602));
    house(b, 843, 584, 849, 591, (849, 588));
    house(b, 856, 586, 862, 593, (856, 590));
    path(b, &[(850, 588), (852, 588)], 1);

    // ---- the chicken coop
    field(b, t(814, 574), t(828, 586), t(821, 586), None);
    house(b, 816, 576, 820, 580, (818, 580));
    spawn(b, 817, 578, I::Egg, 1, 60);
    spawn(b, 823, 579, I::Egg, 1, 60);
    spawn(b, 825, 583, I::Feather, 5, 60);
    spawn(b, 818, 583, I::Feather, 5, 60);
    b.group(N::Chicken, t(823, 581), 6, 4);
    path(b, &[(821, 588), (809, 589), (809, 606)], 2);

    // ---- roads to the wheat field, the cow field and the farm strip
    path(b, &[(853, 580), (835, 572), (815, 556)], 2);
    path(b, &[(855, 582), (874, 582), (874, 580)], 2);
    path(b, &[(876, 580), (876, 594)], 2);

    // ---- a footbridge over the castle river to the goblin fields
    path(b, &[(858, 619), (858, 636), (884, 636)], 2);
    // ... and the lane from the courtyard road to the farm-strip bridge.
    path(b, &[(854, 611), (862, 611)], 2);
    house(b, 874, 646, 881, 652, (877, 646));
    spawn(b, 878, 649, I::GoblinMail, 1, 300);
    b.group(N::Goblin, t(877, 634), 8, 8);
    b.group(N::Goblin, t(878, 656), 3, 4);
    b.label("Goblin fields", t(877, 640), L::Area);

    // ---- spring meadow farm, north of town
    house(b, 832, 527, 840, 535, (836, 535));
    spawn(b, 834, 530, I::BucketOfMilk, 1, 120);
    field(b, t(822, 538), t(848, 556), t(848, 547), None);
    path(b, &[(849, 547), (855, 547)], 1);
    b.group(N::Sheep, t(835, 547), 8, 9);
    spawn(b, 828, 542, I::Wool, 1, 100);
    b.label("Spring meadow", t(838, 545), L::Area);

    // ---- townsfolk (and a name for the west quarter, which is nearer Fenwick's
    // sewer label than the town's own)
    b.region("Millbrook", t(812, 600));
    b.group(N::Man, t(810, 607), 3, 8);
    b.group(N::Woman, t(805, 612), 3, 8);
    b.group(N::Man, t(852, 594), 1, 4);
}

// ---------------------------------------------------------------------- the marsh

fn marsh(b: &mut Builder) {
    b.label("Millbrook Marsh", t(835, 655), L::Area);
    b.blob(t(812, 652), 14, 10, T::Swamp, true);
    b.forest(t(796, 640), t(824, 670), 6, None, &[O::WillowTree]);
    b.group(N::GiantFrog, t(812, 650), 5, 8);
    b.group(N::GiantFrog, t(857, 656), 3, 5);
    fishing(b, 790, 662, 826, 684, 4);
    // The marsh end of Millbrook's fishing loop (`data::loop_sheets`): the spot nearest town.
    b.anchor_object(
        crate::data::loop_sheets::MILLBROOK_MARSH_FISHING_SPOT,
        t(826, 662),
        O::FishingSpotNet,
    );
    fishing(b, 846, 660, 863, 684, 3);
    b.label("Marsh caverns", t(806, 656), L::Dungeon);
}

// ---------------------------------------------------------------------- Fenwick

fn fenwick(b: &mut Builder) {
    b.label("Fenwick", t(745, 598), L::Town);

    // ---- the market square east of the old village
    b.plaza(t(760, 579), t(786, 596));
    b.object(t(764, 584), O::SilkStall);
    b.object(t(769, 585), O::MarketStall(crate::stalls::Wares::Fruit));
    b.object(t(774, 583), O::MarketStall(crate::stalls::Wares::Bread));
    shop_house(
        b,
        "Fenwick Seeds and Tools",
        759,
        569,
        768,
        578,
        (764, 578),
        &[
            (I::Spade, 10),
            (I::SeedDibber, 10),
            (I::SagewortSeed, 25),
            (I::BucketOfMilk, 5),
            (I::PotOfFlour, 5),
        ],
    );
    shop_house(
        b,
        "Fenwick General Store",
        771,
        569,
        782,
        578,
        (776, 578),
        &[
            (I::Knife, 5),
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Tinderbox, 5),
            (I::Hammer, 5),
            (I::VialOfWater, 10),
            (I::Shrimps, 10),
            (I::Logs, 10),
        ],
    );
    shop_house(
        b,
        "The Drowsy Heron",
        787,
        580,
        797,
        591,
        (787, 586),
        &[(I::Beer, 30), (I::Baguette, 10), (I::CookedMeat, 10)],
    );
    b.npc(N::Cook, t(794, 582));
    spawn(b, 795, 589, I::Beer, 1, 100);

    // ---- the jail
    hall(b, 763, 604, 777, 614, &[(770, 604)]);
    wall_h(b, 609, 764, 776, &[765, 769, 773], T::CastleWall);
    wall_v(b, 767, 610, 613, &[], T::CastleWall);
    wall_v(b, 771, 610, 613, &[], T::CastleWall);
    b.npc(N::Guard, t(766, 606));
    b.npc(N::Guard, t(774, 606));
    b.npc(N::Man, t(769, 612));
    b.region("Fenwick jail", t(770, 608));

    // ---- houses around the village
    house(b, 781, 606, 788, 613, (784, 606));
    house(b, 721, 585, 728, 592, (724, 592));
    house(b, 744, 574, 751, 581, (747, 581));

    // ---- sewers trapdoor in the corner of the square
    b.label("Fenwick sewers", t(783, 590), L::Dungeon);

    // ---- roads: south to Tidewatch Tower, north to Gloomwood Manor
    path(b, &[(748, 617), (752, 640), (768, 656), (767, 664)], 2);
    path(b, &[(753, 585), (756, 560), (760, 531)], 2);
    b.label("Tidewatch Tower", t(759, 665), L::Area);

    // ---- the willow grove by the water
    b.forest(
        t(735, 626),
        t(760, 646),
        22,
        Some(T::Swamp),
        &[O::WillowTree],
    );
    b.label("Willow grove", t(742, 636), L::Area);
    fishing(b, 716, 632, 760, 662, 3);

    b.region("Fenwick market", t(773, 590));
    b.group(N::Man, t(772, 588), 3, 8);
    b.group(N::Woman, t(770, 590), 3, 8);
}

// ---------------------------------------------------------------------- Gloomwood Manor

fn gloomwood(b: &mut Builder) {
    b.fill_ground(t(742, 494), t(778, 530), T::DarkGrass);
    field(b, t(742, 494), t(778, 530), t(760, 530), None);
    b.building(
        t(748, 500),
        t(772, 518),
        T::HouseWall,
        T::WoodFloor,
        &[t(760, 518)],
    );
    doorstep(b, 748, 500, 772, 518, (760, 518));
    // Rooms either side of the great hall.
    wall_v(b, 756, 501, 517, &[504, 513], T::HouseWall);
    wall_v(b, 764, 501, 517, &[504, 513], T::HouseWall);
    wall_h(b, 509, 749, 755, &[752], T::HouseWall);
    wall_h(b, 509, 765, 771, &[768], T::HouseWall);
    // Library (north-west), kitchen (south-west), dining room and parlour (east).
    spawn(b, 751, 503, I::MindRune, 5, 150);
    spawn(b, 754, 506, I::AirRune, 8, 150);
    b.object(t(750, 516), O::CookingRange);
    spawn(b, 751, 515, I::Knife, 1, 150);
    spawn(b, 754, 512, I::Bones, 1, 100);
    spawn(b, 768, 503, I::Coins, 25, 200);
    spawn(b, 769, 515, I::Beer, 1, 150);
    spawn(b, 760, 502, I::Tinderbox, 1, 200);
    b.creatures(Cr::Ghost, t(760, 509), 6, 9);
    // The graveyard in the grounds.
    for x in (746..=756).step_by(2) {
        b.block(t(x, 523), T::Rock);
        b.block(t(x, 526), T::Rock);
    }
    spawn(b, 749, 524, I::Bones, 1, 80);
    spawn(b, 753, 525, I::Bones, 1, 80);
    b.creatures(Cr::Skeleton, t(751, 525), 3, 4);
    b.creatures(Cr::Ghost, t(770, 525), 2, 4);
    b.forest(t(743, 495), t(777, 529), 6, None, &[O::Tree]);
    b.label("Gloomwood Manor", t(760, 509), L::Area);
}

// ---------------------------------------------------------------------- Ashford

fn ashford(b: &mut Builder) {
    b.label("Ashford", t(842, 450), L::City);
    // The square's fountain, where the old town had a plain pool.
    b.fountain(t(841, 454), 3, 2);

    // ---- streets first, so walls and houses leave them open
    street(b, &[(806, 447), (828, 447)], 3);
    street(b, &[(858, 448), (908, 448)], 3);
    street(b, &[(813, 424), (903, 424)], 3);
    street(b, &[(806, 417), (819, 417), (819, 424)], 3);
    street(b, &[(842, 424), (842, 438)], 3);
    street(b, &[(842, 462), (842, 496)], 3);
    street(b, &[(876, 424), (876, 490)], 3);
    street(b, &[(886, 384), (886, 424)], 3);
    street(b, &[(813, 477), (903, 477)], 3);
    b.town_wall(
        t(812, 388),
        t(904, 492),
        &[
            t(812, 447),
            t(812, 417),
            t(904, 448),
            t(842, 492),
            t(886, 388),
        ],
    );

    // ---- the palace
    hall(b, 830, 391, 872, 420, &[(851, 420)]);
    wall_h(b, 404, 831, 871, &[850, 851, 852], T::CastleWall);
    wall_v(b, 840, 392, 403, &[398], T::CastleWall);
    wall_v(b, 862, 392, 403, &[398], T::CastleWall);
    b.fill(t(849, 410), t(853, 413), T::Water);
    b.group(N::Guard, t(851, 414), 6, 5);
    b.group(N::Guard, t(851, 397), 3, 5);
    spawn(b, 834, 394, I::Coins, 30, 300);
    spawn(b, 868, 394, I::ClueScroll, 1, 600);
    b.label("Ashford Palace", t(851, 405), L::Area);

    // ---- north-east: rune shop, church, north gate
    b.tower(t(879, 397), 5, t(884, 397));
    b.protect(t(885, 397));
    b.shop(
        "Ashford Runes",
        t(879, 397),
        &[
            (I::AirRune, 500),
            (I::MindRune, 500),
            (I::WaterRune, 300),
            (I::EarthRune, 300),
            (I::FireRune, 300),
            (I::DeathRune, 50),
            (I::BloodRune, 30),
        ],
    );
    hall(b, 890, 391, 902, 412, &[(890, 402)]);
    b.object(t(899, 394), O::Altar);
    b.npc(N::Man, t(895, 402));
    b.region("Ashford church", t(896, 402));
    house(b, 875, 406, 883, 414, (883, 410));
    house(b, 875, 416, 883, 421, (879, 421));
    house(b, 890, 414, 902, 421, (896, 421));

    // ---- north-west: archery shop and the pub
    shop_house(
        b,
        "Ashford Archery",
        814,
        390,
        826,
        399,
        (820, 399),
        &[
            (I::Shortbow, 10),
            (I::BronzeArrow, 1000),
            (I::Feather, 200),
            (I::BronzeArrowtips, 300),
            (I::Bowstring, 20),
        ],
    );
    shop_house(
        b,
        "The Rusty Tankard",
        814,
        402,
        827,
        413,
        (827, 408),
        &[(I::Beer, 40), (I::Kebab, 10), (I::Baguette, 10)],
    );
    b.npc(N::Cook, t(816, 404));
    spawn(b, 825, 411, I::Beer, 1, 100);
    house(b, 822, 415, 828, 421, (822, 418));

    // ---- west: swords, general store, armour, clothes
    shop_house(
        b,
        "Ashford Swords",
        814,
        426,
        824,
        435,
        (819, 426),
        &[
            (I::BronzeSword, 10),
            (I::IronScimitar, 5),
            (I::SteelScimitar, 3),
            (I::CobaltScimitar, 2),
            (I::Knife, 5),
        ],
    );
    shop_house(
        b,
        "Ashford General Store",
        814,
        437,
        824,
        445,
        (819, 445),
        &[
            (I::PotOfFlour, 10),
            (I::BucketOfMilk, 5),
            (I::Knife, 5),
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Tinderbox, 10),
            (I::Hammer, 10),
            (I::BronzePickaxe, 5),
            (I::BronzeAxe, 5),
            (I::Shrimps, 20),
        ],
    );
    shop_house(
        b,
        "Ashford Armoury",
        814,
        450,
        824,
        459,
        (819, 450),
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 5),
            (I::BronzePlatelegs, 5),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 3),
            (I::IronPlatelegs, 3),
            (I::WoodenShield, 5),
            (I::IronKiteshield, 3),
        ],
    );
    shop_house(
        b,
        "Ashford Clothes and Leather",
        814,
        465,
        824,
        475,
        (819, 475),
        &[
            (I::LeatherBody, 5),
            (I::LeatherGloves, 5),
            (I::LeatherBoots, 5),
            (I::Needle, 10),
            (I::Thread, 50),
            (I::Wool, 20),
            (I::Cowhide, 10),
        ],
    );
    // The tanner works by the leather counter.
    b.npc(N::Tanner, t(816, 472));

    // ---- middle east: the apothecary and houses
    shop_house(
        b,
        "Ashford Apothecary",
        861,
        426,
        873,
        435,
        (867, 426),
        &[
            (I::VialOfWater, 20),
            (I::MarshBeetle, 20),
            (I::Antipoison, 5),
            (I::AttackPotion, 5),
        ],
    );
    spawn(b, 871, 433, I::VialOfWater, 1, 120);
    house(b, 861, 437, 873, 445, (867, 445));

    // ---- east: the second bank and houses
    bank(b, 880, 436, 896, 446);
    house(b, 879, 426, 889, 433, (884, 426));
    house(b, 892, 426, 902, 433, (897, 426));

    // ---- south-east: the museum
    hall(b, 880, 451, 902, 474, &[(891, 451)]);
    wall_h(b, 462, 881, 901, &[890, 891, 892], T::CastleWall);
    for x in (883..=899).step_by(4) {
        b.block(t(x, 456), T::Fence);
        b.block(t(x, 469), T::Fence);
    }
    b.npc(N::Man, t(891, 458));
    b.npc(N::Woman, t(888, 467));
    spawn(b, 895, 470, I::Bones, 1, 200);
    b.region("Ashford museum", t(891, 462));
    house(b, 861, 451, 872, 459, (866, 451));
    house(b, 861, 463, 872, 473, (866, 473));

    // ---- south of the square: houses and the sewer manhole
    house(b, 826, 465, 838, 474, (832, 474));
    house(b, 848, 465, 857, 474, (852, 474));
    b.label("Ashford sewers", t(845, 469), L::Dungeon);
    b.region("Ashford", t(842, 482));
    for (x0, x1, d) in [
        (814, 822, 818),
        (826, 837, 831),
        (847, 856, 851),
        (860, 872, 866),
        (880, 890, 885),
        (893, 902, 897),
    ] {
        house(b, x0, 480, x1, 489, (d, 480));
    }

    // ---- people: townsfolk, guards on patrol, muggers and thieves
    b.group(N::Man, t(842, 450), 4, 14);
    b.group(N::Woman, t(842, 450), 4, 14);
    b.group(N::Man, t(880, 448), 2, 6);
    b.group(N::Woman, t(830, 477), 2, 8);
    b.group(N::Guard, t(842, 470), 3, 5);
    b.group(N::Guard, t(870, 448), 3, 6);
    b.group(N::Guard, t(819, 440), 2, 5);
    b.group(N::Guard, t(886, 424), 2, 5);
    b.group(N::Guard, t(842, 489), 2, 2);
    b.creatures(Cr::Mugger, t(820, 478), 3, 6);
    b.creatures(Cr::Thief, t(872, 477), 3, 6);
    b.creatures(Cr::Thief, t(842, 430), 2, 4);

    // ---- the south-west mine, outside the walls
    path(b, &[(810, 449), (802, 460), (800, 476)], 2);
    b.ellipse_ground(t(800, 484), 9, 6, T::DirtPath);
    b.mine(
        t(800, 484),
        &[
            (O::CopperRock, 5),
            (O::TinRock, 5),
            (O::IronRock, 4),
            (O::CoalRock, 4),
        ],
    );
    b.label("Ashford south-west mine", t(800, 484), L::Area);

    // ---- roads out of the gates
    path(b, &[(886, 384), (886, 378)], 3);
    path(b, &[(806, 417), (812, 417)], 3);
}

// ---------------------------------------------------------------------- Champions' Hall, Stonereach Dig

fn champions_and_dig(b: &mut Builder) {
    // Champions' Hall, south of Ashford.
    hall(b, 812, 497, 834, 510, &[(834, 503)]);
    path(b, &[(835, 503), (847, 503)], 2);
    wall_v(b, 826, 498, 509, &[503, 504], T::CastleWall);
    b.shop(
        "Champions' Armoury",
        t(820, 503),
        &[
            (I::IronKiteshield, 5),
            (I::IronFullHelm, 5),
            (I::IronPlatebody, 3),
            (I::SteelScimitar, 3),
        ],
    );
    b.object(t(816, 500), O::Anvil);
    b.npc(N::Guard, t(830, 500));
    b.npc(N::Guard, t(830, 507));
    b.label("Champions' Hall", t(823, 503), L::Area);

    // Stonereach Dig, east of Ashford.
    b.blob(t(960, 467), 16, 11, T::Sand, true);
    field(b, t(942, 454), t(978, 480), t(960, 454), None);
    path(b, &[(960, 453), (955, 425)], 2);
    for (x0, y0, x1, y1) in [
        (946, 458, 953, 464),
        (963, 457, 972, 463),
        (950, 470, 958, 476),
    ] {
        b.fill(t(x0, y0), t(x1, y1), T::DirtPath);
    }
    for (x, y) in [(945, 467), (960, 467), (975, 457), (944, 477)] {
        b.block(t(x, y), T::Rock);
    }
    house(b, 966, 468, 973, 475, (966, 471));
    spawn(b, 950, 461, I::Spade, 1, 120);
    spawn(b, 968, 460, I::Hammer, 1, 120);
    spawn(b, 954, 473, I::Bones, 1, 80);
    spawn(b, 970, 471, I::Coins, 15, 200);
    spawn(b, 948, 475, I::BronzeArrow, 5, 150);
    b.group(N::Man, t(960, 466), 4, 10);
    b.label("Stonereach Dig", t(960, 466), L::Area);
}

// ---------------------------------------------------------------------- Edgemere

fn edgemere(b: &mut Builder) {
    b.label("Edgemere", t(744, 400), L::Town);
    shop_house(
        b,
        "Edgemere General Store",
        758,
        389,
        767,
        397,
        (762, 397),
        &[
            (I::Knife, 5),
            (I::Tinderbox, 5),
            (I::Hammer, 5),
            (I::BronzePickaxe, 5),
            (I::BronzeAxe, 5),
            (I::Shrimps, 20),
            (I::VialOfWater, 10),
            (I::Needle, 5),
            (I::Thread, 20),
        ],
    );
    house(b, 770, 389, 778, 397, (774, 397));
    house(b, 758, 404, 766, 411, (762, 404));
    // The ruined house over the dungeon trapdoor.
    house(b, 757, 414, 765, 421, (761, 414));
    b.label("Edgemere dungeon", t(761, 418), L::Dungeon);
    b.region("Edgemere", t(768, 404));

    // The monastery to the north-west of the village, east of Frostpeak (Blackspire
    // Fort stands further west, past the mountain, north of Whitehold).
    hall(b, 721, 377, 737, 389, &[(729, 389)]);
    path(b, &[(729, 390), (733, 390)], 2);
    // West to the Grubtown road at the foot of Frostpeak, and down to the herb garden gate.
    path(b, &[(728, 391), (712, 393), (698, 396)], 2);
    path(b, &[(726, 391), (726, 394)], 1);
    wall_h(b, 383, 722, 736, &[728, 729, 730], T::CastleWall);
    b.object(t(729, 379), O::Altar);
    b.group(N::Man, t(729, 386), 4, 3);
    spawn(b, 723, 379, I::Bones, 1, 100);
    field(b, t(720, 395), t(732, 406), t(726, 395), Some(T::DarkGrass));
    b.object(t(725, 400), O::FarmingHerbPatch);
    b.label("Monastery", t(729, 385), L::Area);

    // The Blightlands track crosses the ditch and ends at the bank's north door.
    path(b, &[(745, 376), (746, 389)], 2);
    b.group(N::Man, t(765, 401), 2, 5);
    b.group(N::Woman, t(765, 401), 2, 5);
}

// ---------------------------------------------------------------------- Raiders' Camp

fn raiders(b: &mut Builder) {
    b.label("Raiders' Camp", t(738, 456), L::Area);
    b.label("Vault of Safeguards", t(738, 469), L::Dungeon);
}

// ---------------------------------------------------------------------- the countryside

fn countryside(b: &mut Builder) {
    b.label("Trading Post", t(796, 400), L::Area);
    b.creatures(Cr::Imp, t(800, 572), 3, 12);
    b.creatures(Cr::Imp, t(780, 520), 3, 12);
    b.creatures(Cr::Imp, t(866, 540), 2, 8);
    b.creatures(Cr::Imp, t(790, 470), 2, 10);
    b.group(N::Man, t(790, 540), 2, 10);
    b.group(N::Woman, t(820, 520), 2, 10);
    // A small pasture north of the wheat, with a lane down to the farm road.
    field(b, t(788, 522), t(806, 536), t(797, 536), None);
    path(b, &[(797, 538), (816, 540), (816, 556)], 2);
    b.group(N::Cow, t(797, 529), 3, 5);
    b.region("Millbrook pasture", t(797, 529));
}

// ---------------------------------------------------------------------- dungeons

fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = crate::worldgen::dungeon_area("misthalin");
    b.cave_rock(t(x0, y0), t(x1, y1));
    edgemere_dungeon(b);
    ashford_sewers(b);
    vault_of_safeguards(b);
    fenwick_sewers(b);
    marsh_caverns(b);
    castle_cellar(b);
    essence_cavern(b);
}

/// The essence cavern: one round cave with an outcrop of essence in each quarter and the
/// way-out portal in the middle. No ladder reaches it; Magus Hollis teleports you in.
/// https://oldschool.runescape.wiki/w/Rune_essence_mine
fn essence_cavern(b: &mut Builder) {
    use crate::essence_mine as ess;
    let c = ess::CENTER;
    b.cave_room(c, 13, 10);
    for p in ess::rock_tiles() {
        b.object(p, O::EssenceRock);
    }
    b.object(ess::PORTAL, O::EssencePortal);
    b.region("Essence cavern", c);
}

/// A stone sewer corridor with a channel of water down the middle and a footbridge
/// every few tiles.
fn sewer(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32) {
    b.fill(t(x0, y0), t(x1, y1), T::StoneFloor);
    if x1 - x0 >= y1 - y0 {
        let y = (y0 + y1) / 2;
        for x in x0 + 2..=x1 - 2 {
            b.set(
                t(x, y),
                if (x - x0) % 8 == 4 {
                    T::Bridge
                } else {
                    T::Water
                },
            );
        }
    } else {
        let x = (x0 + x1) / 2;
        for y in y0 + 2..=y1 - 2 {
            b.set(
                t(x, y),
                if (y - y0) % 8 == 4 {
                    T::Bridge
                } else {
                    T::Water
                },
            );
        }
    }
}

fn edgemere_dungeon(b: &mut Builder) {
    b.cave_room(t(12, 1068), 6, 4);
    b.cave_room(t(15, 1098), 8, 7);
    b.cave_room(t(38, 1122), 9, 6);
    b.cave_room(t(50, 1085), 13, 10);
    b.cave_room(t(80, 1070), 10, 6);
    b.cave_room(t(90, 1124), 12, 9);
    b.cave_tunnel(&tiles(&[(12, 1068), (15, 1098)]), 3);
    b.cave_tunnel(&tiles(&[(15, 1098), (38, 1122)]), 3);
    b.cave_tunnel(&tiles(&[(15, 1098), (50, 1085)]), 3);
    b.cave_tunnel(&tiles(&[(38, 1122), (50, 1085)]), 3);
    b.cave_tunnel(&tiles(&[(50, 1085), (80, 1070)]), 3);
    b.cave_tunnel(&tiles(&[(80, 1070), (84, 1090)]), 3);
    b.cave_tunnel(&tiles(&[(84, 1104), (90, 1124)]), 3);
    // The gate room before the Hill Lord's lair.
    b.fill(t(77, 1091), t(91, 1103), T::CaveFloor);
    b.ring(t(76, 1090), t(92, 1104), T::CastleWall, &|p| {
        p == t(84, 1090) || p == t(84, 1104)
    });
    b.set(t(84, 1090), T::CaveFloor);
    b.set(t(84, 1104), T::CaveFloor);
    b.object(t(84, 1090), O::GateOpen);
    b.object(t(84, 1104), O::GateOpen);

    b.link(
        "misthalin: Edgemere dungeon",
        K::Trapdoor,
        t(761, 418),
        t(761, 417),
        "Edgemere trapdoor",
        K::LadderUp,
        t(10, 1067),
        t(11, 1067),
        "Edgemere dungeon ladder",
    );
    b.region("Edgemere dungeon", t(40, 1095));
    b.creatures(Cr::Skeleton, t(15, 1098), 5, 6);
    b.creatures(Cr::ChaosDruid, t(38, 1122), 5, 6);
    b.creatures(Cr::HillGiant, t(50, 1085), 7, 10);
    b.creatures(Cr::EarthWarrior, t(80, 1070), 5, 7);
    b.creatures(Cr::Skeleton, t(84, 1097), 2, 5);
    b.creature(Cr::Gorrumb, t(91, 1126));
    b.label("Gorrumb the Hill Lord", t(91, 1126), L::Boss);
    b.region("The Hill Lord's lair", t(90, 1124));
    spawn(b, 18, 1100, I::Bones, 1, 80);
    spawn(b, 44, 1090, I::BigBones, 1, 120);
    spawn(b, 40, 1124, I::CleanSagewort, 1, 200);
    spawn(b, 36, 1120, I::MindRune, 6, 150);
    spawn(b, 86, 1072, I::Coal, 1, 150);
}

fn ashford_sewers(b: &mut Builder) {
    sewer(b, 116, 1064, 196, 1070);
    sewer(b, 120, 1071, 126, 1135);
    sewer(b, 188, 1071, 194, 1105);
    sewer(b, 127, 1130, 172, 1136);
    // Rat chambers off the west tunnel.
    b.fill(t(131, 1076), t(146, 1090), T::StoneFloor);
    b.fill(t(127, 1080), t(130, 1083), T::StoneFloor);
    // The skeleton hall off the main tunnel.
    b.fill(t(150, 1078), t(172, 1095), T::StoneFloor);
    b.fill(t(158, 1071), t(161, 1077), T::StoneFloor);
    // The moss giants' cavern, a cave broken into the sewers.
    b.cave_room(t(160, 1114), 14, 9);
    b.cave_tunnel(&tiles(&[(160, 1114), (160, 1130)]), 3);
    b.cave_tunnel(&tiles(&[(160, 1105), (160, 1096)]), 3);
    // Mossheart's chamber, gated, at the end of the east tunnel.
    b.fill(t(183, 1110), t(198, 1136), T::StoneFloor);
    b.fill(t(190, 1106), t(192, 1110), T::StoneFloor);
    b.ring(t(182, 1110), t(199, 1137), T::CastleWall, &|p| {
        p == t(191, 1110)
    });
    b.object(t(191, 1110), O::GateOpen);

    b.link(
        "misthalin: Ashford sewers",
        K::Trapdoor,
        t(845, 469),
        t(844, 469),
        "Ashford manhole",
        K::LadderUp,
        t(116, 1064),
        t(117, 1064),
        "Ashford sewer ladder",
    );
    b.region("Ashford sewers", t(150, 1067));
    b.creatures(Cr::Rat, t(138, 1083), 5, 6);
    b.creatures(Cr::GiantRat, t(138, 1083), 4, 6);
    b.creatures(Cr::GiantRat, t(123, 1110), 3, 3);
    b.creatures(Cr::Skeleton, t(161, 1086), 6, 8);
    b.creatures(Cr::MossGiant, t(160, 1114), 6, 10);
    b.creature(Cr::Mossheart, t(190, 1126));
    b.label("Mossheart", t(190, 1126), L::Boss);
    b.region("Mossheart's chamber", t(190, 1124));
    spawn(b, 133, 1088, I::Bones, 1, 80);
    spawn(b, 170, 1080, I::IronFullHelm, 1, 300);
    spawn(b, 152, 1110, I::BigBones, 1, 120);
    spawn(b, 194, 1068, I::Coins, 12, 150);
}

fn vault_of_safeguards(b: &mut Builder) {
    const FLOORS: [&str; 4] = [
        "Vault: Hall of Strife",
        "Vault: Den of Hunger",
        "Vault: Pit of Rot",
        "Vault: Crypt of Bones",
    ];
    const DOWN: [&str; 3] = [
        "misthalin: Vault floors 1-2",
        "misthalin: Vault floors 2-3",
        "misthalin: Vault floors 3-4",
    ];
    for k in 0..4 {
        let base = 1062 + k * 42;
        b.cave_room(t(212, base + 6), 6, 4);
        b.cave_room(t(236, base + 20), 11, 8);
        b.cave_room(t(262, base + 10), 8, 5);
        b.cave_room(t(266, base + 30), 6, 4);
        b.cave_tunnel(&tiles(&[(212, base + 6), (236, base + 20)]), 3);
        b.cave_tunnel(&tiles(&[(236, base + 20), (262, base + 10)]), 3);
        b.cave_tunnel(&tiles(&[(262, base + 10), (266, base + 30)]), 3);
        b.cave_tunnel(&tiles(&[(236, base + 20), (266, base + 30)]), 2);
        b.region(FLOORS[k as usize], t(236, base + 20));
        let c = t(236, base + 20);
        match k {
            0 => {
                b.group(N::Goblin, c, 8, 9);
                b.group(N::Goblin, t(262, base + 10), 3, 5);
            }
            1 => {
                b.creatures(Cr::GiantRat, c, 8, 9);
                b.creatures(Cr::GiantRat, t(262, base + 10), 3, 5);
            }
            2 => {
                b.creatures(Cr::Zombie, c, 8, 9);
                b.creatures(Cr::Zombie, t(262, base + 10), 3, 5);
            }
            _ => {
                b.creatures(Cr::Skeleton, c, 8, 9);
                b.creatures(Cr::Skeleton, t(262, base + 10), 3, 5);
                // The safeguarded hoard at the bottom.
                spawn(b, 268, base + 31, I::Coins, 60, 300);
                spawn(b, 264, base + 29, I::IronScimitar, 1, 400);
                spawn(b, 270, base + 29, I::RewardCasket, 1, 1500);
            }
        }
        spawn(b, 240, base + 22, I::Bones, 1, 80);
        if k < 3 {
            b.link(
                DOWN[k as usize],
                K::LadderDown,
                t(267, base + 30),
                t(266, base + 30),
                "Vault ladder down",
                K::LadderUp,
                t(210, base + 42 + 6),
                t(211, base + 42 + 6),
                "Vault ladder up",
            );
        }
    }
    b.link(
        "misthalin: Vault of Safeguards",
        K::CaveEntrance,
        t(738, 469),
        t(738, 468),
        "Vault hole",
        K::LadderUp,
        t(210, 1066),
        t(211, 1066),
        "Vault rope",
    );
}

fn fenwick_sewers(b: &mut Builder) {
    sewer(b, 3, 1149, 56, 1155);
    sewer(b, 27, 1156, 33, 1214);
    sewer(b, 3, 1215, 56, 1221);
    // Rat room, zombie rooms and the crypt.
    b.fill(t(8, 1160), t(20, 1172), T::StoneFloor);
    b.fill(t(10, 1156), t(12, 1159), T::StoneFloor);
    b.fill(t(40, 1163), t(54, 1180), T::StoneFloor);
    b.fill(t(44, 1156), t(46, 1162), T::StoneFloor);
    b.fill(t(6, 1190), t(22, 1208), T::StoneFloor);
    b.fill(t(23, 1197), t(26, 1199), T::StoneFloor);
    b.fill(t(40, 1194), t(54, 1210), T::StoneFloor);
    b.fill(t(46, 1211), t(48, 1214), T::StoneFloor);
    for y in (1192..=1206).step_by(4) {
        b.block(t(10, y), T::Rock);
        b.block(t(18, y), T::Rock);
    }

    b.link(
        "misthalin: Fenwick sewers",
        K::Trapdoor,
        t(783, 590),
        t(782, 590),
        "Fenwick sewer trapdoor",
        K::LadderUp,
        t(4, 1149),
        t(5, 1149),
        "Fenwick sewer ladder",
    );
    b.region("Fenwick sewers", t(30, 1152));
    b.creatures(Cr::Rat, t(14, 1166), 6, 5);
    b.creatures(Cr::GiantRat, t(14, 1166), 2, 5);
    b.creatures(Cr::Zombie, t(47, 1171), 5, 6);
    b.creatures(Cr::Skeleton, t(14, 1199), 5, 7);
    b.creatures(Cr::Zombie, t(47, 1202), 4, 6);
    spawn(b, 19, 1171, I::Bones, 1, 80);
    spawn(b, 14, 1207, I::Bones, 1, 80);
    spawn(b, 53, 1179, I::Coins, 10, 150);
    spawn(b, 41, 1209, I::Knife, 1, 200);
}

fn marsh_caverns(b: &mut Builder) {
    b.cave_room(t(75, 1155), 6, 5);
    b.cave_room(t(100, 1160), 10, 7);
    b.cave_room(t(80, 1190), 9, 8);
    b.cave_room(t(115, 1202), 12, 10);
    b.cave_tunnel(&tiles(&[(75, 1155), (100, 1160)]), 3);
    b.cave_tunnel(&tiles(&[(75, 1155), (80, 1190)]), 3);
    b.cave_tunnel(&tiles(&[(80, 1190), (115, 1202)]), 3);
    b.cave_tunnel(&tiles(&[(100, 1160), (115, 1202)]), 2);
    // A dark pool in the crawlers' grotto.
    b.ellipse(t(121, 1206), 3, 2, T::Water);

    b.link(
        "misthalin: Marsh caverns",
        K::CaveEntrance,
        t(806, 656),
        t(807, 656),
        "Marsh cave",
        K::CaveExit,
        t(73, 1155),
        t(74, 1155),
        "Marsh cave exit",
    );
    b.region("Marsh caverns", t(90, 1175));
    b.creatures(Cr::Bat, t(100, 1160), 6, 8);
    b.creatures(Cr::GiantRat, t(80, 1190), 6, 7);
    b.creatures(Cr::Turoth, t(113, 1200), 6, 9);
    spawn(b, 104, 1163, I::Bones, 1, 80);
    spawn(b, 110, 1198, I::Coins, 8, 150);
    spawn(b, 84, 1194, I::Tinderbox, 1, 200);
}

fn castle_cellar(b: &mut Builder) {
    b.fill(t(144, 1150), t(156, 1160), T::StoneFloor);
    b.fill(t(160, 1150), t(172, 1160), T::StoneFloor);
    b.fill(t(144, 1166), t(172, 1176), T::StoneFloor);
    b.fill(t(157, 1154), t(159, 1156), T::StoneFloor);
    b.fill(t(150, 1161), t(152, 1165), T::StoneFloor);
    b.fill(t(166, 1161), t(168, 1165), T::StoneFloor);

    b.link(
        "misthalin: Millbrook cellar",
        K::Trapdoor,
        t(835, 597),
        t(836, 597),
        "Storehouse trapdoor",
        K::LadderUp,
        t(146, 1152),
        t(147, 1152),
        "Cellar ladder",
    );
    b.region("Millbrook castle cellar", t(158, 1163));
    b.creatures(Cr::Spider, t(166, 1155), 4, 4);
    b.creatures(Cr::GiantRat, t(158, 1171), 5, 6);
    spawn(b, 170, 1174, I::Bones, 1, 80);
    spawn(b, 146, 1174, I::Coins, 8, 150);
    spawn(b, 170, 1152, I::Knife, 1, 200);
    spawn(b, 150, 1170, I::Logs, 1, 100);
    spawn(b, 154, 1158, I::Tinderbox, 1, 200);
}
