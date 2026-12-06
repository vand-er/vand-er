//! Millbrook, the town whose counterpart is Lumbridge.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    castle(b);
    castle_river(b);
    millbrook(b);
}

/// The castle, its courtyard and the chapel south of it: still the old town's block of
/// the original map (`old_town`, not reserved), with the named places in it.
fn castle(b: &mut Builder) {
    use crate::data::loop_sheets::MILLBROOK_CASTLE_RANGE;
    old_town(b, "Millbrook");
    b.anchor_on(MILLBROOK_CASTLE_RANGE, t(834, 624), O::CookingRange);
    // Quest givers, the clue spot and the Banner Clash lobby.
    b.anchor("Millbrook Aldwin", t(844, 615));
    b.anchor("Millbrook Banner Clash lobby", t(845, 617));
    b.anchor("Millbrook Elsie", t(850, 621));
    b.anchor("Millbrook Pell", t(845, 616));
    b.anchor("Millbrook cook", t(835, 623));
    b.anchor("Millbrook courtyard dig spot", t(848, 618));
    b.anchor("Millbrook guildmaster", t(847, 615));
    // Magus Hollis, by the air altar south of the courtyard (`essence_mine`).
    b.anchor("Millbrook Hollis", t(851, 624));
    // Where new players start, the home teleport lands and the dead respawn.
    b.anchor("Millbrook home teleport", t(846, 618));
    b.anchor("Millbrook respawn", t(839, 618));
    b.anchor("Millbrook start", t(848, 618));
    // The bots standing about the courtyard.
    b.anchor("Millbrook MillbrookGuide's spot", t(845, 618));
    b.anchor("Millbrook buying_wyrmbones's spot", t(849, 618));
    // Townsfolk the game's own NPC list puts here (`GameState`).
    b.anchor("Millbrook man 1", t(848, 616));
    b.anchor("Millbrook man 2", t(852, 614));
    b.anchor("Millbrook shopkeeper", t(850, 615));
    b.anchor("Millbrook tailor", t(845, 620));
    b.anchor("Millbrook woman", t(850, 620));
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
