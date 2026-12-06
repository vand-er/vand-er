//! Palmreach, the town whose counterpart is Musa Point.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The jetty: a boardwalk and a pier out into the sea.
    planks(b, t(628, 671), t(641, 674));
    planks(b, t(642, 671), t(652, 673));
    b.street(&[t(596, 665), t(626, 665), t(630, 670)], 3);
    home(b, t(630, 677), t(636, 682), t(633, 677));
    b.item_spawn(t(634, 680), ItemId::SmallFishingNet, 1, 200);

    // Palmreach Supplies.
    b.house(t(598, 655), t(606, 662), t(602, 662));
    b.shop(
        "Palmreach Supplies",
        t(602, 658),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::SmallFishingNet, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 3),
            (ItemId::Hammer, 3),
            (ItemId::VialOfWater, 10),
            (ItemId::Baguette, 10),
        ],
    );

    // The Driftwood Tap.
    b.house(t(614, 655), t(624, 662), t(619, 662));
    b.object(t(622, 657), O::CookingRange);
    b.shop(
        "The Driftwood Tap",
        t(617, 658),
        &[
            (ItemId::Beer, 20),
            (ItemId::Kebab, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.item_spawn(t(620, 657), ItemId::Beer, 1, 100);

    // Cottages south of the street.
    home(b, t(598, 668), t(604, 674), t(601, 668));
    home(b, t(615, 668), t(621, 674), t(618, 668));
    home(b, t(622, 676), t(627, 681), t(624, 676));

    // The banana plantation: rows of trees inside a fence.
    b.street(&[t(596, 667), t(596, 677)], 2);
    b.fenced(t(584, 678), t(608, 700), t(596, 678), Some(Terrain::Grass));
    for x in (588..=605).step_by(3) {
        for y in (681..=697).step_by(2) {
            b.object(t(x, y), O::Tree);
        }
    }
    b.item_spawn(t(586, 680), ItemId::Spade, 1, 200);
    b.npc(NpcKind::Man, t(590, 690));
    b.npc(NpcKind::Woman, t(599, 694));
    b.label("Palmreach plantation", t(596, 689), LabelKind::Area);

    // Fishing off the south beach.
    shore_spots(b, t(626, 680), t(646, 702), 3, 5);

    b.npc(NpcKind::Man, t(610, 665));
    b.npc(NpcKind::Woman, t(625, 666));
    b.creatures(Cr::Seagull, t(645, 672), 2, 3);
    b.label("Palmreach", t(612, 665), LabelKind::Town);
    b.region("Palmreach jetty", t(646, 672));
}
