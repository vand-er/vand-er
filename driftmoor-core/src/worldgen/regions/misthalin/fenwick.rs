//! Fenwick, the town whose counterpart is Draynor Village.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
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
