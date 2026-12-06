//! Nightspire, the town whose counterpart is Darkmeyer.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.town_wall(
        t(1128, 478),
        t(1178, 523),
        &[t(1153, 478), t(1153, 523), t(1128, 513)],
    );
    b.street(&[t(1153, 479), t(1153, 522)], 4);
    b.street(&[t(1129, 513), t(1177, 513)], 4);
    b.plaza(t(1146, 506), t(1160, 515));
    // The keep of the vampyre lords.
    b.hall(t(1159, 481), t(1176, 504), &[t(1159, 493)]);
    b.ring(t(1164, 484), t(1173, 501), Terrain::CastleWall, &|p| {
        p.x == 1164 && (p.y - 493).abs() <= 1
    });
    for c in [t(1159, 481), t(1176, 481), t(1159, 504), t(1176, 504)] {
        b.tower(c, 2, c);
        b.block(c, Terrain::CastleWall);
    }
    b.object(t(1170, 492), O::Altar);
    b.creatures(Cr::Vampyre, t(1168, 493), 3, 3);
    // The bank and the houses of the city.
    b.bank(t(1131, 498), t(1145, 509));
    b.house(t(1131, 481), t(1140, 489), t(1140, 485));
    b.house(t(1142, 481), t(1149, 489), t(1145, 489));
    b.house(t(1131, 490), t(1139, 496), t(1139, 493));
    b.house(t(1141, 491), t(1149, 496), t(1145, 496));
    b.house(t(1131, 516), t(1139, 522), t(1135, 516));
    b.house(t(1141, 516), t(1149, 522), t(1145, 516));
    b.shop(
        "Nightspire Provisioner",
        t(1145, 519),
        &[
            (I::IronScimitar, 5),
            (I::SteelScimitar, 3),
            (I::IronKiteshield, 3),
            (I::Antipoison, 5),
        ],
    );
    b.house(t(1158, 516), t(1166, 522), t(1162, 516));
    b.house(t(1168, 516), t(1176, 522), t(1172, 516));
    // The houses along the south wall share their party walls (no blind slots).
    for x in [1140, 1167] {
        b.fill(t(x, 516), t(x, 522), Terrain::HouseWall);
    }
    b.house(t(1162, 507), t(1176, 511), t(1166, 511));
    b.creatures(Cr::Vampyre, t(1153, 500), 8, 18);
    b.item_spawn(t(1172, 519), I::BloodRune, 2, 300);
    b.label("Nightspire", at(3600, 3380), L::City);
}
