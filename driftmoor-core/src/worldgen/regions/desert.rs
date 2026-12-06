//! The desert past the toll gate: Sandport and its mine, the Sandring, the pass
//! outpost, Dunerest, Wellspring on the holy river, Sunhollow and its tombs, the Sunken
//! Pyramid, the Ruins of Kaldur, the brigand camp, oases, and the Hive caverns and the
//! Smoke Well below ground.

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId, TilePos};
use crate::world::{ObjectKind, Terrain, TransportKind};
use crate::worldgen::{Builder, LabelKind, hash};

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

/// The tile just outside a doorway of the rectangle (x0, y0)-(x1, y1).
fn outside(x0: i32, y0: i32, x1: i32, y1: i32, d: TilePos) -> TilePos {
    if d.y == y0 {
        t(d.x, d.y - 1)
    } else if d.y == y1 {
        t(d.x, d.y + 1)
    } else if d.x == x0 {
        t(d.x - 1, d.y)
    } else {
        let _ = x1;
        t(d.x + 1, d.y)
    }
}

/// A mud-brick house with one doorway; the spot in front of the door stays open.
fn hut(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, door: TilePos) {
    b.house(t(x0, y0), t(x1, y1), door);
    b.protect(outside(x0, y0, x1, y1, door));
}

/// A home's hearth: a cooking range in the inside corner farthest from the door.
pub(crate) fn furnish(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, door: TilePos) {
    let corners = [
        t(x0 + 1, y0 + 1),
        t(x1 - 1, y0 + 1),
        t(x0 + 1, y1 - 1),
        t(x1 - 1, y1 - 1),
    ];
    if let Some(&c) = corners
        .iter()
        .max_by_key(|c| (c.x - door.x).abs() + (c.y - door.y).abs())
    {
        b.object(c, ObjectKind::CookingRange);
    }
}

/// A lived-in hut: walls, a door and a hearth.
fn home(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, door: TilePos) {
    hut(b, x0, y0, x1, y1, door);
    furnish(b, x0, y0, x1, y1, door);
}

/// A sandstone hall with doorways; the spots in front of the doors stay open.
fn stone(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, doors: &[TilePos]) {
    b.hall(t(x0, y0), t(x1, y1), doors);
    for &d in doors {
        b.protect(outside(x0, y0, x1, y1, d));
    }
}

/// Rocky quarry ground (loose scree) over natural ground, for mines.
fn quarry(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    b.ellipse_ground(c, rx, ry, Terrain::CaveFloor);
}

/// Fill the 1-tile pockets that noisy cave chambers leave in their walls.
pub(crate) fn smooth_caves(b: &mut Builder, a: TilePos, c: TilePos) {
    for _ in 0..3 {
        for y in a.y + 1..c.y {
            for x in a.x + 1..c.x {
                let p = t(x, y);
                if b.get(p) != Some(Terrain::CaveFloor) || b.occupied(p) {
                    continue;
                }
                let walls = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter(|(dx, dy)| b.get(t(x + dx, y + dy)) == Some(Terrain::CaveWall))
                    .count();
                if walls >= 3 {
                    b.set(p, Terrain::CaveWall);
                }
            }
        }
    }
}

/// A small oasis: a pond ringed with trees.
fn oasis(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    b.blob(c, rx, ry, Terrain::Water, false);
    b.ellipse_ground(c, rx + 5, ry + 4, Terrain::Grass);
    b.forest(
        t(c.x - rx - 6, c.y - ry - 5),
        t(c.x + rx + 6, c.y + ry + 5),
        22,
        None,
        &[ObjectKind::Tree, ObjectKind::Tree, ObjectKind::OakTree],
    );
}

pub fn build(b: &mut Builder) {
    sandport(b);
    sandring(b);
    pass_outpost(b);
    hive_entrance(b);
    smoke_well(b);
    dunerest(b);
    bandit_camp(b);
    wellspring(b);
    sunken_pyramid(b);
    sunhollow(b);
    kaldur(b);
    wilds(b);
    tombs_dungeon(b);
    smoke_dungeon(b);
    hive_dungeon(b);
}

// ---------------------------------------------------------------- Sandport
fn sandport(b: &mut Builder) {
    // The toll gate in the border fence, and its guardhouse.
    for y in 609..=611 {
        b.object(t(886, y), ObjectKind::TollGate);
    }
    b.npc(NpcKind::Guard, t(888, 608));
    b.npc(NpcKind::Guard, t(888, 613));
    stone(b, 888, 598, 895, 605, &[t(891, 605)]);
    b.npc(NpcKind::Guard, t(891, 601));
    b.item_spawn(t(889, 599), ItemId::Coins, 10, 300);
    b.label("Toll gate", t(889, 611), LabelKind::Area);

    // The mine north of the city, in a fold of rock.
    quarry(b, t(904, 581), 12, 11);
    b.road(&[t(894, 618), t(898, 600), t(903, 590)], 2);
    for (cx, cy, rx, ry) in [
        (918, 578, 4, 9),
        (895, 566, 6, 3),
        (912, 563, 5, 3),
        (889, 578, 3, 6),
        (915, 593, 3, 2),
    ] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.mine(
        t(902, 577),
        &[(ObjectKind::CopperRock, 5), (ObjectKind::TinRock, 5)],
    );
    b.mine(
        t(906, 586),
        &[(ObjectKind::IronRock, 6), (ObjectKind::CoalRock, 5)],
    );
    b.creatures(Cr::Scorpion, t(905, 581), 6, 8);
    b.item_spawn(t(900, 594), ItemId::BronzePickaxe, 1, 200);
    b.label("Sandport mine", t(905, 580), LabelKind::Area);

    // Streets, then the city wall.
    b.street(
        &[
            t(900, 629),
            t(903, 640),
            t(907, 650),
            t(912, 660),
            t(914, 676),
            t(915, 691),
        ],
        3,
    );
    b.street(&[t(896, 660), t(944, 660)], 3);
    b.plaza(t(918, 663), t(931, 672));
    b.town_wall(
        t(894, 630),
        t(944, 692),
        &[t(900, 630), t(915, 692), t(944, 660)],
    );

    // The palace: a great hall with a throne room behind a partition.
    stone(b, 912, 633, 942, 645, &[t(912, 639)]);
    b.street(&[t(905, 639), t(911, 639)], 1);
    for y in 634..=644 {
        if !(638..=640).contains(&y) {
            b.block(t(932, y), Terrain::CastleWall);
        }
    }
    b.object(t(913, 634), ObjectKind::CookingRange);
    b.item_spawn(t(914, 634), ItemId::Knife, 1, 150);
    for p in [
        t(916, 637),
        t(924, 637),
        t(920, 642),
        t(930, 642),
        t(935, 636),
        t(935, 643),
    ] {
        b.npc(NpcKind::Guard, p);
    }
    b.npc(NpcKind::Man, t(939, 639));
    b.npc(NpcKind::Woman, t(915, 636)); // the palace cook

    // Bank, smithy and healer along the north side of the cross street.
    b.bank(t(913, 646), t(923, 655));
    b.protect(t(918, 656));
    stone(b, 925, 647, 933, 655, &[t(929, 655)]);
    b.object(t(927, 649), ObjectKind::Furnace);
    b.object(t(931, 649), ObjectKind::Furnace);
    b.object(t(930, 652), ObjectKind::Anvil);
    b.item_spawn(t(932, 654), ItemId::Hammer, 1, 150);
    b.npc(NpcKind::Man, t(927, 653));
    stone(b, 935, 647, 942, 655, &[t(938, 655)]);
    b.shop(
        "Sandport Healer",
        t(938, 651),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::AttackPotion, 5),
            (ItemId::VialOfWater, 20),
            (ItemId::CleanSagewort, 5),
        ],
    );
    b.npc(NpcKind::Woman, t(940, 649));
    home(b, 895, 645, 901, 652, t(901, 648));
    b.npc(NpcKind::Woman, t(898, 648));

    // Shops west of the main street.
    hut(b, 897, 663, 905, 669, t(901, 663));
    b.shop(
        "Sandport Scimitars",
        t(901, 666),
        &[
            (ItemId::IronScimitar, 10),
            (ItemId::SteelScimitar, 6),
            (ItemId::CobaltScimitar, 3),
            (ItemId::OrichalcumScimitar, 2),
        ],
    );
    hut(b, 897, 671, 905, 677, t(905, 674));
    b.shop(
        "Sandport Legguards",
        t(901, 674),
        &[(ItemId::BronzePlatelegs, 5), (ItemId::IronPlatelegs, 4)],
    );
    hut(b, 897, 680, 906, 688, t(906, 684));
    b.shop(
        "Sandport General Store",
        t(901, 684),
        &[
            (ItemId::VialOfWater, 20),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::Spade, 3),
            (ItemId::Needle, 3),
            (ItemId::Thread, 20),
            (ItemId::SmallFishingNet, 3),
        ],
    );

    // The market square and the kebab stall.
    for p in [t(920, 665), t(929, 665)] {
        b.object(p, ObjectKind::MarketBooth);
    }
    b.object(t(924, 670), ObjectKind::SilkStall);
    b.object(
        t(927, 671),
        ObjectKind::MarketStall(crate::stalls::Wares::Spice),
    );
    hut(b, 933, 663, 940, 669, t(933, 666));
    b.shop("Sandport Kebabs", t(937, 666), &[(ItemId::Kebab, 30)]);
    b.group(NpcKind::Man, t(924, 667), 3, 4);
    b.group(NpcKind::Woman, t(924, 667), 3, 4);

    // Houses in the south of the city.
    for (i, x0) in [918, 927, 936].into_iter().enumerate() {
        home(b, x0, 676, x0 + 6, 681, t(x0 + 3, 681));
        home(b, x0, 684, x0 + 6, 690, t(x0 + 3, 684));
        b.npc(
            if i % 2 == 0 {
                NpcKind::Man
            } else {
                NpcKind::Woman
            },
            t(x0 + 3, 678),
        );
        b.npc(
            if i % 2 == 0 {
                NpcKind::Woman
            } else {
                NpcKind::Man
            },
            t(x0 + 3, 687),
        );
    }
    b.object(t(919, 677), ObjectKind::CookingRange);
    b.item_spawn(t(922, 678), ItemId::Kebab, 1, 200);
    b.item_spawn(t(940, 688), ItemId::Needle, 1, 200);

    for p in [t(902, 632), t(915, 690), t(942, 660), t(910, 662)] {
        b.npc(NpcKind::Guard, p);
    }
    b.label("Sandport", t(918, 662), LabelKind::City);
}

// ---------------------------------------------------------------- the Sandring
fn sandring(b: &mut Builder) {
    b.road(&[t(945, 660), t(962, 645), t(966, 622)], 3);
    b.road(&[t(945, 601), t(920, 604), t(897, 618)], 2);
    b.fill(t(947, 585), t(985, 619), Terrain::StoneFloor);
    b.town_wall(t(946, 584), t(986, 620), &[t(946, 601), t(966, 620)]);
    // Three duelling pits, each ringed by timber stands.
    for (x0, y0, x1, y1, gate) in [
        (951, 588, 963, 598, t(957, 598)),
        (968, 588, 980, 598, t(974, 598)),
        (953, 605, 969, 614, t(961, 605)),
    ] {
        b.fill(t(x0 - 2, y0 - 2), t(x1 + 2, y1 + 2), Terrain::WoodFloor);
        b.fill(t(x0 + 1, y0 + 1), t(x1 - 1, y1 - 1), Terrain::Sand);
        b.ring(t(x0, y0), t(x1, y1), Terrain::Fence, &|p| {
            (p.x - gate.x).abs() <= 1 && p.y == gate.y
        });
    }
    // The infirmary.
    stone(b, 974, 603, 985, 613, &[t(974, 608)]);
    b.shop(
        "Sandring Infirmary",
        t(980, 608),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::AttackPotion, 5),
            (ItemId::Kebab, 10),
        ],
    );
    b.npc(NpcKind::Woman, t(982, 605));
    b.group(NpcKind::Man, t(957, 600), 4, 6);
    b.group(NpcKind::Woman, t(970, 601), 3, 6);
    b.npc(NpcKind::Guard, t(948, 601));
    b.npc(NpcKind::Guard, t(966, 618));
    b.item_spawn(t(957, 593), ItemId::Bones, 1, 100);
    b.label("the Sandring", t(966, 601), LabelKind::Area);
}

// ---------------------------------------------------------------- the pass outpost
fn pass_outpost(b: &mut Builder) {
    b.object(t(914, 698), ObjectKind::GateOpen);
    b.object(t(916, 698), ObjectKind::GateOpen);
    b.npc(NpcKind::Guard, t(913, 697));
    b.npc(NpcKind::Guard, t(917, 700));
    hut(b, 903, 700, 911, 707, t(911, 703));
    b.shop(
        "Desert Pass Outpost",
        t(907, 704),
        &[
            (ItemId::VialOfWater, 40),
            (ItemId::Kebab, 15),
            (ItemId::Baguette, 10),
            (ItemId::CookedMeat, 10),
            (ItemId::Antipoison, 5),
        ],
    );
    b.object(t(904, 701), ObjectKind::CookingRange);
    b.fenced(t(898, 709), t(911, 716), t(911, 712), None);
    b.object(t(904, 712), ObjectKind::Fire);
    b.npc(NpcKind::Man, t(902, 713));
    b.label("Desert pass outpost", t(907, 703), LabelKind::Area);
}

// ---------------------------------------------------------------- the Hive caverns (surface)
fn hive_entrance(b: &mut Builder) {
    // A rocky spit running out into the sea, with the cave mouth at its tip.
    b.blob(t(859, 706), 9, 6, Terrain::Sand, false);
    // A rocky headland at the spit's tip; the cave mouth opens east out of it.
    for y in 700..=710 {
        for x in 845..=854 {
            let (dx, dy) = ((x - 850) as f32 / 3.6, (y - 705) as f32 / 3.4);
            if dx * dx + dy * dy <= 1.0 && !(y == 705 && x >= 852) {
                b.set(t(x, y), Terrain::Rock);
            }
        }
    }
    b.creatures(Cr::KalphiteWorker, t(860, 706), 2, 3);
    b.label("the Hive caverns", t(855, 705), LabelKind::Dungeon);
}

// ---------------------------------------------------------------- the Smoke Well (surface)
fn smoke_well(b: &mut Builder) {
    b.plaza(t(920, 810), t(930, 820));
    stone(b, 922, 812, 928, 818, &[t(925, 818)]);
    b.label("the Smoke Well", t(925, 814), LabelKind::Dungeon);
}

// ---------------------------------------------------------------- Dunerest
fn dunerest(b: &mut Builder) {
    // The original town sits at x 948..967, y 812..821. A market spreads south of it.
    b.plaza(t(950, 824), t(967, 834));
    b.fill(t(957, 829), t(960, 831), Terrain::Water); // the spring-fed town pool
    for p in [t(952, 826), t(965, 826), t(952, 832), t(965, 832)] {
        b.object(p, ObjectKind::MarketBooth);
    }
    b.shop(
        "Dunerest Market",
        t(953, 827),
        &[
            (ItemId::Kebab, 20),
            (ItemId::Baguette, 10),
            (ItemId::Beer, 10),
            (ItemId::VialOfWater, 20),
        ],
    );
    b.shop(
        "Dunerest Silks and Sundries",
        t(964, 827),
        &[
            (ItemId::Needle, 5),
            (ItemId::Thread, 20),
            (ItemId::Knife, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::LeatherBody, 3),
            (ItemId::AmberAmulet, 2),
        ],
    );
    b.object(t(956, 833), ObjectKind::SilkStall);
    b.group(NpcKind::Man, t(958, 831), 3, 3);
    b.group(NpcKind::Woman, t(958, 831), 3, 3);

    hut(b, 970, 812, 978, 819, t(970, 815));
    b.shop(
        "Dunerest General Store",
        t(974, 815),
        &[
            (ItemId::VialOfWater, 20),
            (ItemId::Hammer, 5),
            (ItemId::Knife, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzePickaxe, 3),
        ],
    );
    for (x0, y0, x1, y1, door) in [
        (934, 816, 942, 823, t(942, 819)),
        (934, 826, 942, 833, t(942, 829)),
        (958, 798, 965, 805, t(958, 801)),
        (940, 795, 947, 802, t(947, 798)),
        (971, 800, 978, 807, t(971, 803)),
        (981, 812, 988, 819, t(981, 815)),
    ] {
        home(b, x0, y0, x1, y1, door);
        b.npc(
            if x0 % 2 == 0 {
                NpcKind::Man
            } else {
                NpcKind::Woman
            },
            t((x0 + x1) / 2, (y0 + y1) / 2),
        );
    }
    b.item_spawn(t(936, 828), ItemId::Kebab, 1, 200);
    b.item_spawn(t(960, 800), ItemId::VialOfWater, 1, 150);
    // Palm groves around the town.
    b.forest(t(968, 824), t(990, 842), 14, None, &[ObjectKind::Tree]);
    b.forest(t(960, 785), t(990, 797), 12, None, &[ObjectKind::Tree]);
    b.forest(t(932, 836), t(946, 848), 12, None, &[ObjectKind::Tree]);
    b.npc(NpcKind::Guard, t(958, 823));
    b.label("Dunerest", t(958, 816), LabelKind::Town);
}

// ---------------------------------------------------------------- the brigand camp
fn bandit_camp(b: &mut Builder) {
    b.road(&[t(947, 811), t(930, 806), t(890, 798), t(860, 791)], 2);
    b.fenced(t(830, 778), t(858, 804), t(858, 791), None);
    home(b, 833, 781, 840, 787, t(836, 787));
    hut(b, 846, 781, 853, 787, t(849, 787));
    hut(b, 833, 795, 840, 801, t(836, 795));
    home(b, 846, 795, 853, 801, t(849, 795));
    b.shop(
        "Brigand Camp Bar",
        t(849, 784),
        &[(ItemId::Beer, 20), (ItemId::Kebab, 10)],
    );
    b.shop(
        "Brigand Camp Trader",
        t(836, 798),
        &[
            (ItemId::VialOfWater, 10),
            (ItemId::Knife, 3),
            (ItemId::Tinderbox, 3),
            (ItemId::BronzeArrow, 100),
            (ItemId::Shortbow, 2),
        ],
    );
    b.object(t(844, 791), ObjectKind::Fire);
    b.item_spawn(t(835, 783), ItemId::Beer, 1, 150);
    b.item_spawn(t(851, 799), ItemId::Coins, 15, 300);
    b.creatures(Cr::Bandit, t(844, 791), 9, 9);
    b.label("Brigand camp", t(844, 791), LabelKind::Area);
}

// ---------------------------------------------------------------- Wellspring
fn wellspring(b: &mut Builder) {
    // A bridge carries the main street across the holy river.
    b.street(&[t(986, 876), t(1044, 876)], 3);
    b.plaza(t(988, 869), t(1006, 888));
    b.fountain(t(996, 881), 3, 2);
    b.bank(t(976, 858), t(985, 866));
    b.protect(t(980, 867));
    hut(b, 976, 869, 984, 874, t(984, 872));
    b.shop(
        "Wellspring General Store",
        t(980, 872),
        &[
            (ItemId::VialOfWater, 30),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::SmallFishingNet, 3),
            (ItemId::Spade, 3),
        ],
    );
    hut(b, 976, 879, 984, 886, t(984, 883));
    b.shop(
        "Wellspring Provisions",
        t(980, 883),
        &[
            (ItemId::Kebab, 20),
            (ItemId::Baguette, 10),
            (ItemId::CookedMeat, 10),
            (ItemId::Beer, 10),
        ],
    );
    stone(b, 988, 891, 1004, 902, &[t(996, 891)]);
    b.object(t(996, 899), ObjectKind::Altar);
    b.npc(NpcKind::Man, t(996, 896));
    b.item_spawn(t(990, 900), ItemId::VialOfWater, 1, 150);
    home(b, 976, 890, 984, 897, t(984, 893));
    home(b, 976, 900, 984, 907, t(984, 903));
    // East bank.
    home(b, 1024, 867, 1031, 873, t(1027, 873));
    hut(b, 1034, 867, 1041, 873, t(1037, 873));
    b.shop(
        "Wellspring Herbalist",
        t(1037, 870),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::CleanSagewort, 10),
            (ItemId::AttackPotion, 5),
            (ItemId::VialOfWater, 20),
        ],
    );
    home(b, 1024, 880, 1031, 886, t(1027, 880));
    home(b, 1034, 880, 1041, 886, t(1037, 880));
    for p in [
        t(980, 893),
        t(980, 903),
        t(1027, 870),
        t(1027, 883),
        t(1037, 883),
    ] {
        b.npc(
            if p.x % 2 == 0 {
                NpcKind::Woman
            } else {
                NpcKind::Man
            },
            p,
        );
    }
    b.group(NpcKind::Man, t(992, 879), 3, 4);
    b.group(NpcKind::Woman, t(1002, 873), 3, 4);
    b.forest(t(1030, 888), t(1046, 900), 15, None, &[ObjectKind::Tree]);
    // Crocodiles bask along the river above and below the town.
    b.creatures(Cr::Crocodile, t(1016, 912), 4, 5);
    b.creatures(Cr::Crocodile, t(1011, 845), 3, 5);
    b.creatures(Cr::Crocodile, t(1030, 945), 3, 5);
    b.label("Wellspring", t(998, 878), LabelKind::Town);
}

// ---------------------------------------------------------------- the Sunken Pyramid
fn sunken_pyramid(b: &mut Builder) {
    let c = t(963, 928);
    b.road(&[t(936, 868), t(945, 945), t(963, 945)], 2);
    b.fill_ground(
        t(c.x - 15, c.y - 15),
        t(c.x + 15, c.y + 15),
        Terrain::DirtPath,
    );
    b.fill(
        t(c.x - 12, c.y - 12),
        t(c.x + 12, c.y + 12),
        Terrain::StoneFloor,
    );
    // Four tiers; the way up spirals round, a log balance at each step.
    let gaps = [
        t(c.x, c.y + 12),
        t(c.x + 9, c.y),
        t(c.x, c.y - 6),
        t(c.x - 3, c.y),
    ];
    for (k, &g) in gaps.iter().enumerate() {
        let s = 12 - 3 * k as i32;
        b.ring(
            t(c.x - s, c.y - s),
            t(c.x + s, c.y + s),
            Terrain::CastleWall,
            &|p| p == g,
        );
        b.object(g, ObjectKind::AgilityLogBalance);
    }
    b.item_spawn(c, ItemId::Coins, 150, 600);
    b.creatures(Cr::Snake, t(c.x, c.y + 17), 2, 3);
    b.label("the Sunken Pyramid", t(c.x, c.y), LabelKind::Area);
}

// ---------------------------------------------------------------- Sunhollow
fn sunhollow(b: &mut Builder) {
    b.street(&[t(910, 940), t(910, 984)], 3);
    b.street(&[t(885, 965), t(932, 965)], 3);
    b.town_wall(t(884, 945), t(928, 986), &[t(910, 945), t(928, 965)]);
    // The east gate's road joins the pyramid road.
    b.road(&[t(932, 965), t(940, 957), t(945, 945)], 2);
    // The sun temple.
    stone(b, 887, 948, 905, 962, &[t(905, 955)]);
    b.object(t(895, 952), ObjectKind::Altar);
    b.npc(NpcKind::Man, t(895, 955));
    b.npc(NpcKind::Woman, t(900, 958));
    b.item_spawn(t(889, 950), ItemId::Bones, 1, 100);
    // The graveyard.
    b.fenced(t(913, 947), t(927, 962), t(913, 955), None);
    for x in (916..=925).step_by(3) {
        for y in (950..=960).step_by(3) {
            b.block(t(x, y), Terrain::Rock);
        }
    }
    b.item_spawn(t(917, 951), ItemId::Bones, 1, 80);
    b.item_spawn(t(923, 957), ItemId::Bones, 1, 80);
    b.creatures(Cr::Zombie, t(920, 955), 2, 4);
    // The mausoleum over the tombs.
    stone(b, 913, 968, 925, 980, &[t(913, 973)]);
    for y in [970, 978] {
        for x in [916, 922] {
            b.block(t(x, y), Terrain::CastleWall);
        }
    }
    b.npc(NpcKind::Guard, t(915, 975));
    // Houses.
    home(b, 887, 968, 895, 975, t(895, 971));
    hut(b, 898, 968, 906, 975, t(906, 971));
    b.shop(
        "Sunhollow General Store",
        t(902, 972),
        &[
            (ItemId::VialOfWater, 20),
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::Spade, 3),
            (ItemId::Kebab, 10),
        ],
    );
    home(b, 887, 977, 895, 984, t(891, 977));
    home(b, 898, 977, 906, 984, t(902, 977));
    b.npc(NpcKind::Woman, t(891, 971));
    b.npc(NpcKind::Man, t(891, 980));
    b.npc(NpcKind::Woman, t(902, 980));
    b.npc(NpcKind::Guard, t(908, 947));
    b.npc(NpcKind::Guard, t(926, 964));
    b.group(NpcKind::Man, t(910, 966), 2, 3);
    b.label("Sunhollow", t(906, 962), LabelKind::City);
}

// ---------------------------------------------------------------- the Ruins of Kaldur
fn kaldur(b: &mut Builder) {
    b.road(&[t(1044, 876), t(1052, 820), t(1058, 760), t(1062, 740)], 2);
    let rects = [
        (1046, 704, 1062, 716),
        (1066, 706, 1082, 720),
        (1050, 722, 1070, 738),
    ];
    for &(x0, y0, x1, y1) in &rects {
        for y in y0..=y1 {
            for x in x0..=x1 {
                if hash(x, y) % 4 != 0 {
                    b.ground(t(x, y), Terrain::StoneFloor);
                }
            }
        }
    }
    for &(x0, y0, x1, y1) in &rects {
        b.ring(t(x0, y0), t(x1, y1), Terrain::CastleWall, &|p| {
            hash(p.x * 3, p.y * 5) % 3 == 0
        });
    }
    b.tower(t(1078, 732), 4, t(1074, 732));
    b.protect(t(1073, 732));
    b.blob(t(1088, 712), 3, 2, Terrain::Rock, false);
    b.blob(t(1042, 728), 2, 3, Terrain::Rock, false);
    b.item_spawn(t(1078, 732), ItemId::Coins, 30, 300);
    b.item_spawn(t(1058, 730), ItemId::Bones, 1, 100);
    b.creatures(Cr::Skeleton, t(1062, 722), 5, 10);
    b.creatures(Cr::Ghost, t(1074, 713), 2, 4);
    b.label("Ruins of Kaldur", t(1064, 720), LabelKind::Area);
}

// ---------------------------------------------------------------- the open desert
fn wilds(b: &mut Builder) {
    oasis(b, t(985, 735), 4, 3);
    oasis(b, t(1075, 795), 5, 3);
    oasis(b, t(862, 865), 4, 4);
    oasis(b, t(880, 735), 3, 3);
    b.label("Oasis", t(985, 739), LabelKind::Area);
    // The holy river's mouth: a bay opening into the eastern sea.
    b.polygon(
        &[
            t(1026, 1040),
            t(1036, 1027),
            t(1052, 1019),
            t(1072, 1014),
            t(1100, 1008),
            t(1100, 1040),
        ],
        Terrain::Water,
    );
    b.label("Mouth of the holy river", t(1058, 1024), LabelKind::Area);
    // Names for the far south, so it doesn't borrow a dungeon's name.
    for p in [t(870, 1015), t(960, 1015), t(1010, 1000)] {
        b.region("Southern desert", p);
    }
    b.creatures(Cr::Scorpion, t(940, 722), 5, 10);
    b.creatures(Cr::Scorpion, t(960, 680), 4, 8);
    b.creatures(Cr::Snake, t(970, 775), 5, 10);
    b.creatures(Cr::Snake, t(880, 830), 5, 10);
    b.creatures(Cr::Snake, t(1060, 690), 3, 8);
    b.creatures(Cr::KingScorpion, t(900, 900), 5, 8);
    b.creatures(Cr::KingScorpion, t(1060, 860), 4, 8);
    b.creatures(Cr::KingScorpion, t(960, 1000), 4, 8);
    b.creatures(Cr::Scorpion, t(860, 1000), 4, 10);
    b.creatures(Cr::Bandit, t(880, 785), 3, 6);
    b.creatures(Cr::Bandit, t(990, 960), 3, 6);
}

// ---------------------------------------------------------------- underground
/// The tombs below Sunhollow: a stone-lined gallery of burial chambers.
fn tombs_dungeon(b: &mut Builder) {
    b.cave_rock(t(5, 1235), t(98, 1305));
    b.fill(t(10, 1240), t(24, 1250), Terrain::StoneFloor);
    b.fill(t(24, 1244), t(88, 1246), Terrain::StoneFloor);
    for i in 0..4 {
        let x0 = 28 + i * 15;
        b.fill(t(x0, 1237), t(x0 + 10, 1241), Terrain::StoneFloor);
        b.fill(t(x0 + 5, 1242), t(x0 + 5, 1243), Terrain::StoneFloor);
        b.fill(t(x0, 1249), t(x0 + 10, 1258), Terrain::StoneFloor);
        b.fill(t(x0 + 5, 1247), t(x0 + 5, 1248), Terrain::StoneFloor);
        // Sarcophagi.
        b.set(t(x0 + 2, 1253), Terrain::Rock);
        b.set(t(x0 + 8, 1253), Terrain::Rock);
        b.creatures(Cr::Zombie, t(x0 + 5, 1239), 2, 2);
        b.creatures(Cr::Skeleton, t(x0 + 5, 1255), 2, 3);
    }
    b.fill(t(80, 1246), t(82, 1270), Terrain::StoneFloor);
    b.fill(t(55, 1270), t(92, 1296), Terrain::StoneFloor);
    for x in (59..=88).step_by(6) {
        for y in [1276, 1284, 1292] {
            b.set(t(x, y), Terrain::Rock);
            b.set(t(x + 1, y), Terrain::Rock);
        }
    }
    b.creatures(Cr::Scorpion, t(70, 1282), 6, 10);
    b.creatures(Cr::Skeleton, t(80, 1288), 4, 8);
    b.item_spawn(t(30, 1238), ItemId::Bones, 1, 80);
    b.item_spawn(t(60, 1256), ItemId::Bones, 1, 80);
    b.item_spawn(t(91, 1295), ItemId::Coins, 80, 500);
    b.item_spawn(t(56, 1271), ItemId::ClueScroll, 1, 1500);
    b.link(
        "desert: Sunhollow tombs",
        TransportKind::StairsDown,
        t(919, 974),
        t(918, 974),
        "Sunhollow mausoleum",
        TransportKind::StairsUp,
        t(12, 1242),
        t(13, 1243),
        "Sunhollow tombs",
    );
}

/// The Smoke Well: smoky caves of restless ghosts, with fire giants deeper down.
fn smoke_dungeon(b: &mut Builder) {
    b.cave_rock(t(5, 1312), t(98, 1396));
    let rooms = [
        (20, 1325, 6, 5),
        (45, 1335, 8, 6),
        (25, 1362, 8, 7),
        (60, 1368, 10, 8),
        (82, 1340, 8, 8),
    ];
    for &(x, y, rx, ry) in &rooms {
        b.cave_room(t(x, y), rx, ry);
    }
    b.cave_tunnel(&[t(20, 1325), t(45, 1335)], 3);
    b.cave_tunnel(&[t(20, 1325), t(25, 1362)], 3);
    b.cave_tunnel(&[t(45, 1335), t(60, 1368)], 3);
    b.cave_tunnel(&[t(25, 1362), t(60, 1368)], 3);
    b.cave_tunnel(&[t(45, 1335), t(82, 1340)], 3);
    b.cave_tunnel(&[t(60, 1368), t(82, 1340)], 3);
    b.fill(t(16, 1322), t(22, 1327), Terrain::CaveFloor);
    smooth_caves(b, t(5, 1312), t(98, 1396));
    b.item_spawn(t(22, 1327), ItemId::Tinderbox, 1, 200);
    b.creatures(Cr::Ghost, t(45, 1335), 5, 6);
    b.creatures(Cr::Ghost, t(25, 1362), 5, 6);
    b.creatures(Cr::FireGiant, t(60, 1368), 4, 7);
    b.creatures(Cr::FireGiant, t(82, 1340), 4, 6);
    b.item_spawn(t(84, 1346), ItemId::FireRune, 10, 300);
    b.link(
        "desert: Smoke Well",
        TransportKind::LadderDown,
        t(925, 815),
        t(925, 816),
        "the Smoke Well",
        TransportKind::LadderUp,
        t(17, 1323),
        t(18, 1324),
        "Smoke Well cave",
    );
}

/// The Hive caverns: the giant insects' lair, the queen in the deepest chamber.
fn hive_dungeon(b: &mut Builder) {
    b.cave_rock(t(100, 1235), t(276, 1396));
    let rooms = [
        (115, 1250, 9, 7),   // A: the way in
        (155, 1262, 12, 8),  // B
        (200, 1250, 10, 7),  // C
        (160, 1300, 12, 9),  // D
        (215, 1312, 11, 8),  // E
        (130, 1342, 10, 8),  // G
        (245, 1365, 18, 14), // F: the queen's chamber
    ];
    for &(x, y, rx, ry) in &rooms {
        b.cave_room(t(x, y), rx, ry);
    }
    for (a, c) in [
        (0, 1),
        (1, 2),
        (1, 3),
        (2, 4),
        (3, 4),
        (3, 5),
        (4, 6),
        (5, 6),
    ] {
        let (ax, ay, _, _) = rooms[a];
        let (cx, cy, _, _) = rooms[c];
        b.cave_tunnel(&[t(ax, ay), t(cx, cy)], 3);
    }
    b.fill(t(107, 1248), t(112, 1252), Terrain::CaveFloor);
    smooth_caves(b, t(100, 1235), t(276, 1396));
    b.creatures(Cr::KalphiteWorker, t(118, 1250), 3, 5);
    b.creatures(Cr::KalphiteWorker, t(155, 1262), 6, 8);
    b.creatures(Cr::KalphiteWorker, t(200, 1250), 5, 6);
    b.creatures(Cr::KalphiteWorker, t(160, 1300), 4, 8);
    b.creatures(Cr::KalphiteSoldier, t(160, 1300), 2, 6);
    b.creatures(Cr::KalphiteSoldier, t(215, 1312), 4, 7);
    b.creatures(Cr::KalphiteWorker, t(130, 1342), 4, 6);
    b.creatures(Cr::KalphiteSoldier, t(130, 1342), 2, 6);
    b.creatures(Cr::KalphiteSoldier, t(235, 1360), 3, 6);
    let queen = t(252, 1370);
    b.creature(Cr::HiveQueen, queen);
    b.label("Hive Queen Kheth", queen, LabelKind::Boss);
    b.link(
        "desert: Hive caverns",
        TransportKind::CaveEntrance,
        t(852, 705),
        t(853, 705),
        "Hive caverns entrance",
        TransportKind::CaveExit,
        t(108, 1250),
        t(109, 1250),
        "Hive caverns exit",
    );
}
