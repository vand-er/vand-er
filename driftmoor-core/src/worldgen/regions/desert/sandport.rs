//! Sandport, the town whose counterpart is Al Kharid.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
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

/// Rocky quarry ground (loose scree) over natural ground, for mines.
fn quarry(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    b.ellipse_ground(c, rx, ry, Terrain::CaveFloor);
}
