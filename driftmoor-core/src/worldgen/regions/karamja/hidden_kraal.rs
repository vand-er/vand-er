//! Hidden Kraal, the town whose counterpart is Shilo Village.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The river runs from the volcano's skirts to the south coast, through the kraal.
    b.blob(t(539, 690), 4, 3, Terrain::Water, false);
    b.river(
        &[
            t(540, 692),
            t(546, 740),
            t(552, 780),
            t(558, 806),
            t(560, 830),
            t(563, 852),
            t(570, 875),
            t(576, 892),
        ],
        3,
    );
    b.ellipse_ground(t(557, 829), 24, 22, Terrain::Grass);
    b.town_wall(
        t(532, 806),
        t(582, 852),
        &[t(532, 829), t(582, 829), t(545, 852)],
    );
    // The main street crosses the river on a bridge.
    b.street(&[t(533, 829), t(581, 829)], 3);

    // Bank, west of the river.
    b.bank(t(535, 811), t(547, 820));
    b.fill_ground(t(540, 821), t(542, 827), Terrain::DirtPath);
    // Kraal Trading Post and a hut, east of the river.
    b.house(t(567, 812), t(575, 819), t(571, 819));
    b.shop(
        "Kraal Trading Post",
        t(571, 815),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::BronzeAxe, 5),
            (ItemId::VialOfWater, 10),
            (ItemId::Baguette, 10),
            (ItemId::Spade, 3),
        ],
    );
    home(b, t(576, 811), t(580, 817), t(578, 817));
    b.item_spawn(t(578, 813), ItemId::Egg, 1, 100);

    // South of the street: herbalist, tackle hut, smithy and huts.
    b.house(t(536, 836), t(543, 842), t(539, 836));
    b.shop(
        "Kraal Herbalist",
        t(539, 839),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::VialOfWater, 20),
            (ItemId::GrimySagewort, 5),
            (ItemId::SagewortSeed, 5),
            (ItemId::AttackPotion, 3),
        ],
    );
    b.house(t(546, 836), t(552, 842), t(549, 836));
    b.shop(
        "Riverside Tackle",
        t(549, 839),
        &[
            (ItemId::SmallFishingNet, 10),
            (ItemId::Feather, 300),
            (ItemId::RawShrimps, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.house(t(536, 845), t(542, 850), t(539, 845));
    b.object(t(540, 848), O::CookingRange);
    b.item_spawn(t(537, 847), ItemId::Knife, 1, 150);
    b.hall(t(567, 836), t(575, 842), &[t(571, 836)]);
    b.object(t(569, 839), O::Anvil);
    b.object(t(573, 839), O::Furnace);
    b.item_spawn(t(571, 840), ItemId::Hammer, 1, 150);
    home(b, t(576, 836), t(580, 842), t(578, 836));
    home(b, t(567, 845), t(573, 850), t(570, 845));
    home(b, t(534, 822), t(538, 826), t(536, 826));

    // Fly fishing on the river banks.
    shore_spots(b, t(552, 832), t(568, 850), 4, 5);

    b.npc(NpcKind::Guard, t(535, 828));
    b.npc(NpcKind::Guard, t(579, 830));
    b.npc(NpcKind::Guard, t(545, 849));
    b.npc(NpcKind::Man, t(552, 829));
    b.npc(NpcKind::Woman, t(570, 826));
    b.npc(NpcKind::Man, t(577, 833));
    b.label("Hidden Kraal", t(557, 829), LabelKind::Town);

    // Rocks north-west of the kraal, with a track to the west-gate road.
    quarry(b, t(512, 830), 10, 7);
    for (cx, cy, rx, ry) in [(503, 825, 2, 2), (520, 836, 2, 1), (508, 837, 2, 1)] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.road(&[t(519, 830), t(530, 827)], 2);
    b.mine(
        t(512, 830),
        &[
            (O::IronRock, 3),
            (O::CoalRock, 4),
            (O::TinRock, 2),
            (O::CopperRock, 2),
        ],
    );
}
