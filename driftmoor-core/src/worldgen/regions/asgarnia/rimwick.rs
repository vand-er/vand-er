//! Rimwick, the town whose counterpart is Rimmington.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.road(&[t(640, 620), t(610, 620)], 2);
    b.road(&[t(640, 620), t(640, 612)], 3);
    b.road(&[t(611, 620), t(611, 606), t(614, 602)], 2);
    // Cottages along the lane.
    cottage(b, t(614, 623), t(621, 630), t(617, 623));
    cottage(b, t(624, 623), t(631, 630), t(627, 623));
    cottage(b, t(614, 610), t(621, 617), t(617, 617));
    cottage(b, t(624, 610), t(631, 617), t(627, 617));
    cottage(b, t(645, 608), t(652, 616), t(648, 616));
    b.house(t(634, 623), t(643, 631), t(638, 623));
    b.shop(
        "Rimwick Crafting Supplies",
        t(638, 627),
        &[
            (I::Needle, 10),
            (I::Thread, 20),
            (I::Knife, 5),
            (I::Hammer, 5),
            (I::Wool, 20),
        ],
    );
    counter(b, t(638, 627), t(638, 623));
    b.npc(NpcKind::Woman, t(618, 627));
    b.npc(NpcKind::Man, t(628, 613));
    // A chicken run.
    b.fenced(t(597, 606), t(607, 616), t(607, 611), None);
    b.group(NpcKind::Chicken, t(602, 611), 4, 3);
    b.item_spawn(t(600, 609), I::Egg, 1, 80);
    b.item_spawn(t(604, 614), I::Feather, 5, 80);
    // The mine north-west of the village.
    quarry(
        b,
        t(615, 597),
        7,
        5,
        &[
            (O::CopperRock, 5),
            (O::TinRock, 5),
            (O::IronRock, 4),
            (O::CoalRock, 3),
        ],
    );
    b.label("Rimwick mine", t(615, 597), L::Area);
    b.label("Rimwick", t(628, 620), L::Town);
    fish_near(b, t(612, 633));
    fish_near(b, t(622, 638));
}
