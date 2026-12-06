//! Dunerest, the town whose counterpart is Pollnivneach.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The original town sits at x 948..967, y 812..821: still the old town's block of the
    // original map, not reserved (a rebuild drops this call). A market spreads south of it.
    crate::worldgen::legacy_stamp::stamp_town(b, "Dunerest");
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
