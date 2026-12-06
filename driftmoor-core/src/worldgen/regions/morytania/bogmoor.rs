//! Bogmoor, the town whose counterpart is Mort'ton.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.plaza(t(1056, 556), t(1072, 566));
    ruin(b, t(1044, 547), t(1053, 555), Terrain::WoodFloor);
    ruin(b, t(1069, 546), t(1078, 554), Terrain::WoodFloor);
    ruin(b, t(1043, 566), t(1053, 574), Terrain::WoodFloor);
    ruin(b, t(1072, 567), t(1081, 575), Terrain::WoodFloor);
    // The broken chapel.
    ruin(b, t(1046, 579), t(1059, 592), Terrain::StoneFloor);
    b.object(t(1052, 581), O::Altar);
    // The one shop still trading.
    b.house(t(1069, 580), t(1077, 587), t(1069, 583));
    b.shop(
        "Bogmoor Survivors' Supplies",
        t(1073, 583),
        &[
            (I::Antipoison, 10),
            (I::Tinderbox, 5),
            (I::Hammer, 5),
            (I::Plank, 20),
            (I::VialOfWater, 10),
        ],
    );
    b.item_spawn(t(1048, 572), I::Bones, 1, 100);
    b.creatures(Cr::Zombie, t(1062, 560), 8, 16);
    b.creatures(Cr::Ghoul, t(1040, 585), 3, 6);
    b.creatures(Cr::Ghoul, t(1085, 545), 3, 6);
    b.label("Bogmoor", at(3489, 3300), L::Town);
}
