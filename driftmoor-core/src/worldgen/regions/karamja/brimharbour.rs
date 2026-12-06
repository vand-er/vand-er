//! Brimharbour, the town whose counterpart is Brimhaven.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The harbour basin, the quay and three piers.
    b.fill(t(479, 596), t(505, 608), Terrain::Water);
    planks(b, t(474, 609), t(506, 611));
    planks(b, t(476, 598), t(478, 608)); // charter pier
    planks(b, t(490, 600), t(492, 608)); // ship pier
    planks(b, t(499, 600), t(501, 608)); // fishing pier
    for y in [601, 604, 607] {
        b.object(t(501, y), O::FishingSpotNet);
    }

    // Streets: the waterfront high street, a back lane and the road south.
    b.street(&[t(469, 618), t(528, 618)], 3);
    b.street(&[t(469, 631), t(516, 631)], 3);
    b.street(&[t(491, 611), t(491, 650)], 3);

    // Houses between the quay and the high street.
    home(b, t(471, 612), t(476, 616), t(473, 616));
    home(b, t(480, 612), t(487, 616), t(483, 616));
    home(b, t(495, 612), t(502, 616), t(498, 616));
    home(b, t(506, 612), t(512, 616), t(509, 616));

    // The harbour warehouse.
    b.building(
        t(510, 601),
        t(522, 610),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(516, 610)],
    );
    b.item_spawn(t(512, 603), ItemId::Hammer, 1, 200);
    b.item_spawn(t(520, 608), ItemId::Plank, 2, 150);
    b.item_spawn(t(486, 610), ItemId::SmallFishingNet, 1, 200);

    // The Salted Gull, the harbour pub.
    b.house(t(470, 621), t(482, 629), t(476, 621));
    b.object(t(480, 627), O::CookingRange);
    b.shop(
        "The Salted Gull",
        t(473, 624),
        &[
            (ItemId::Beer, 20),
            (ItemId::CookedMeat, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.item_spawn(t(478, 623), ItemId::Beer, 1, 100);
    b.item_spawn(t(480, 628), ItemId::Knife, 1, 150);

    // Brimharbour Nets and Tackle.
    b.house(t(495, 621), t(503, 627), t(495, 624));
    b.shop(
        "Brimharbour Nets and Tackle",
        t(499, 624),
        &[
            (ItemId::SmallFishingNet, 10),
            (ItemId::Feather, 300),
            (ItemId::RawShrimps, 10),
            (ItemId::Shrimps, 10),
            (ItemId::Knife, 5),
        ],
    );

    // Brimharbour Blades, for those heading into the dungeon.
    b.hall(t(506, 621), t(514, 627), &[t(510, 621)]);
    b.shop(
        "Brimharbour Blades",
        t(510, 624),
        &[
            (ItemId::BronzeSword, 5),
            (ItemId::IronScimitar, 4),
            (ItemId::SteelScimitar, 2),
            (ItemId::WoodenShield, 5),
            (ItemId::IronKiteshield, 2),
            (ItemId::AntiDragonShield, 3),
            (ItemId::Antipoison, 5),
        ],
    );

    // The market square with a stall.
    b.plaza(t(517, 621), t(527, 629));
    b.object(t(521, 624), O::SilkStall);

    // Houses south of the back lane.
    home(b, t(471, 634), t(477, 640), t(474, 634));
    home(b, t(480, 634), t(487, 640), t(483, 634));
    home(b, t(495, 634), t(502, 640), t(498, 634));
    home(b, t(505, 634), t(512, 641), t(508, 634));
    home(b, t(471, 643), t(477, 648), t(474, 643));
    home(b, t(495, 643), t(502, 648), t(495, 646));
    b.item_spawn(t(498, 637), ItemId::Tinderbox, 1, 200);

    b.npc(NpcKind::Man, t(485, 618));
    b.npc(NpcKind::Woman, t(520, 627));
    b.npc(NpcKind::Man, t(500, 631));
    b.npc(NpcKind::Woman, t(483, 637));
    b.npc(NpcKind::Guard, t(491, 645));
    b.creatures(Cr::Seagull, t(488, 610), 3, 3);
    b.label("Brimharbour", t(494, 625), LabelKind::Town);

    // The rocky knoll south-west of town that hides the dungeon.
    b.blob(t(474, 665), 7, 4, Terrain::Rock, false);
    b.road(&[t(491, 650), t(485, 656), t(476, 659)], 2);
    b.label("Brimharbour Dungeon", t(475, 660), LabelKind::Dungeon);
}
