//! Hollowmere, the town whose counterpart is Canifis.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The high street along the trunk road, and the lane south to the swamp road.
    b.plaza(t(1034, 399), t(1094, 405));
    b.street(&[t(1063, 405), t(1062, 426)], 3);
    // North side.
    b.bank(t(1039, 388), t(1050, 398));
    b.house(t(1053, 390), t(1060, 398), t(1056, 398));
    b.shop("Hollowmere General Store", t(1056, 393), GENERAL);
    b.house(t(1063, 387), t(1074, 398), t(1068, 398));
    b.shop(
        "The Howling Moon",
        t(1068, 391),
        &[(I::Beer, 30), (I::Kebab, 10), (I::CookedMeat, 10)],
    );
    b.object(t(1072, 389), O::CookingRange);
    b.item_spawn(t(1065, 389), I::Knife, 1, 200);
    b.house(t(1077, 390), t(1084, 398), t(1080, 398));
    b.house(t(1087, 391), t(1093, 398), t(1090, 398));
    // South side.
    b.house(t(1068, 406), t(1078, 414), t(1072, 406));
    b.shop(
        "Hollowmere Furs and Hides",
        t(1073, 411),
        &[
            (I::LeatherBody, 10),
            (I::Cowhide, 30),
            (I::Needle, 5),
            (I::Thread, 20),
        ],
    );
    b.house(t(1039, 406), t(1047, 413), t(1043, 406));
    b.house(t(1050, 406), t(1058, 413), t(1054, 406));
    b.house(t(1081, 406), t(1089, 413), t(1085, 406));
    b.item_spawn(t(1086, 410), I::RawBeef, 1, 150);
    // A fenced garden behind the south houses.
    b.fenced(
        t(1039, 415),
        t(1058, 422),
        t(1059, 418),
        Some(Terrain::Grass),
    );
    b.object(t(1045, 418), O::FarmingHerbPatch);
    b.creatures(Cr::Werewolf, t(1064, 402), 10, 14);
    b.label("Hollowmere", at(3493, 3500), L::Town);
}
