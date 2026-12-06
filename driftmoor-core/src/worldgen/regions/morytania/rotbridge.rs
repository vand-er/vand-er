//! Rotbridge, the town whose counterpart is Burgh de Rott.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // A rotten palisade with gates north and east.
    b.ring(t(1050, 611), t(1096, 643), Terrain::Fence, &|p| {
        (p.y == 611 && (p.x - 1070).abs() <= 2)
            || (p.x == 1096 && (p.y - 627).abs() <= 2)
            || (p.y == 643 && (p.x - 1070).abs() <= 2)
    });
    b.street(&[t(1070, 612), t(1070, 642)], 3);
    b.street(&[t(1051, 626), t(1095, 626)], 3);
    b.bank(t(1074, 613), t(1088, 624));
    b.house(t(1054, 614), t(1065, 624), t(1060, 624));
    b.shop(
        "Rotbridge Stores",
        t(1060, 618),
        &[
            (I::Stake, 20),
            (I::Hammer, 5),
            (I::Tinderbox, 5),
            (I::Knife, 5),
            (I::Shrimps, 10),
        ],
    );
    b.house(t(1074, 629), t(1082, 637), t(1078, 629));
    b.shop(
        "The Leaking Tankard",
        t(1078, 633),
        &[(I::Beer, 20), (I::Baguette, 10)],
    );
    ruin(b, t(1054, 629), t(1064, 637), Terrain::WoodFloor);
    ruin(b, t(1085, 629), t(1094, 637), Terrain::WoodFloor);
    ruin(b, t(1054, 639), t(1064, 642), Terrain::WoodFloor);
    b.item_spawn(t(1058, 633), I::Stake, 1, 200);
    for (i, p) in [
        t(1068, 620),
        t(1072, 627),
        t(1062, 627),
        t(1084, 627),
        t(1070, 638),
        t(1057, 626),
    ]
    .into_iter()
    .enumerate()
    {
        b.npc(
            if i % 2 == 0 {
                NpcKind::Man
            } else {
                NpcKind::Woman
            },
            p,
        );
    }
    b.label("Rotbridge", at(3500, 3222), L::Town);
}
