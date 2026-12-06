//! Saltmouth, the town whose counterpart is Port Sarim.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The harbour basin, opening onto the sea.
    b.fill(t(698, 609), t(718, 652), Terrain::Water);
    // Quays and streets.
    b.street(&[t(646, 619), t(697, 619)], 3);
    b.street(&[t(696, 603), t(696, 646)], 3);
    b.street(&[t(695, 606), t(722, 606)], 3);
    b.street(&[t(721, 603), t(721, 641)], 3);
    b.road(&[t(722, 603), t(728, 601)], 3);
    // Piers.
    b.fill(t(700, 608), t(701, 642), Terrain::Bridge);
    b.fill(t(709, 608), t(710, 628), Terrain::Bridge);
    b.fill(t(704, 634), t(719, 635), Terrain::Bridge);
    for p in [
        t(699, 616),
        t(702, 622),
        t(699, 630),
        t(702, 638),
        t(708, 616),
        t(711, 622),
        t(708, 627),
        t(713, 633),
    ] {
        fish(b, p);
    }

    // North side of the main street: the weapon shop and the pub.
    b.house(t(668, 607), t(677, 616), t(672, 616));
    b.shop(
        "Saltmouth Blades",
        t(672, 611),
        &[
            (I::BronzeSword, 10),
            (I::IronScimitar, 5),
            (I::SteelScimitar, 2),
            (I::Shortbow, 3),
            (I::BronzeArrow, 200),
        ],
    );
    counter(b, t(672, 611), t(672, 616));
    b.building(
        t(680, 607),
        t(692, 616),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(686, 616)],
    );
    b.shop(
        "The Rusty Anchor",
        t(689, 610),
        &[(I::Beer, 30), (I::Kebab, 10)],
    );
    b.object(t(689, 611), O::MarketBooth);
    b.object(t(688, 611), O::MarketBooth);
    b.object(t(682, 609), O::CookingRange);
    b.item_spawn(t(684, 613), I::Beer, 1, 60);
    b.group(NpcKind::Man, t(685, 612), 2, 2);
    // South side: the fishing shop, the food store and cottages.
    b.house(t(684, 622), t(693, 629), t(693, 625));
    b.shop(
        "Saltmouth Fishing Supplies",
        t(688, 625),
        &[
            (I::SmallFishingNet, 10),
            (I::Feather, 500),
            (I::RawShrimps, 20),
        ],
    );
    counter(b, t(688, 625), t(693, 625));
    b.house(t(684, 631), t(693, 639), t(693, 635));
    b.shop(
        "Harbour Provisions",
        t(688, 635),
        &[
            (I::Shrimps, 20),
            (I::Baguette, 10),
            (I::Kebab, 10),
            (I::CookedMeat, 10),
            (I::BucketOfMilk, 5),
        ],
    );
    counter(b, t(688, 635), t(693, 635));
    b.item_spawn(t(686, 637), I::Knife, 1, 100);
    cottage(b, t(672, 622), t(680, 629), t(676, 622));
    cottage(b, t(655, 622), t(663, 629), t(659, 622));
    cottage(b, t(655, 609), t(664, 616), t(659, 616));
    // The jail, with two cells.
    b.hall(t(700, 592), t(716, 603), &[t(708, 603)]);
    b.hall(t(700, 592), t(708, 597), &[t(704, 597)]);
    b.hall(t(708, 592), t(716, 597), &[t(712, 597)]);
    b.npc(NpcKind::Man, t(704, 594));
    b.npc(NpcKind::Man, t(712, 594));
    b.npc(NpcKind::Guard, t(708, 600));
    b.npc(NpcKind::Guard, t(703, 600));
    b.label("Saltmouth Jail", t(708, 598), L::Area);
    // East quay cottages.
    cottage(b, t(724, 608), t(732, 616), t(724, 612));
    cottage(b, t(724, 620), t(732, 628), t(724, 624));
    b.group(NpcKind::Man, t(697, 625), 3, 4);
    b.group(NpcKind::Woman, t(680, 619), 2, 4);
    b.creatures(Cr::Seagull, t(705, 640), 3, 3);
    b.item_spawn(t(719, 632), I::SmallFishingNet, 1, 150);

    // The ferry to the Dragon's Isle.
    b.link(
        "asgarnia: Dragon's Isle ferry",
        K::Gangplank,
        t(705, 635),
        t(706, 634),
        "Saltmouth ferry",
        K::Gangplank,
        t(568, 572),
        t(567, 572),
        "Dragon's Isle beach",
    );
    b.label("Saltmouth", t(690, 612), L::Town);
}
