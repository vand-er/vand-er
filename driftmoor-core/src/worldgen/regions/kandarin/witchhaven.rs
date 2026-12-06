//! Witchhaven, the town whose counterpart is Witchaven.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    house(b, 425, 540, 431, 546, p(428, 546));
    house(b, 434, 540, 440, 546, p(437, 546));
    house(b, 443, 543, 449, 549, p(446, 549));
    shop(
        b,
        425,
        530,
        432,
        536,
        p(428, 536),
        "Witchhaven Fish Stall",
        &[
            (I::RawShrimps, 20),
            (I::Shrimps, 10),
            (I::SmallFishingNet, 3),
        ],
    );
    b.road(&[p(428, 537), p(428, 552), p(424, 557)], 2);
    b.fill(p(452, 558), p(462, 559), T::Bridge);
    shore_spots(b, 440, 540, 470, 570, 5);
    b.group(N::Man, p(438, 555), 2, 4);
    b.label("Witchhaven", p(440, 551), L::Town);
}
