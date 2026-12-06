//! Hemmerby, the town whose counterpart is Hemenster.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // Hemmerby, on the north shore of the contest lake.
    b.road(&[p(362, 434), p(402, 434), p(420, 440), p(437, 444)], 3);
    b.road(&[p(362, 434), p(362, 406)], 3);
    house(b, 368, 424, 375, 431, p(371, 431));
    b.object(p(370, 426), O::CookingRange);
    b.npc(N::Woman, p(373, 428));
    house(b, 378, 424, 385, 431, p(381, 431));
    shop(
        b,
        388,
        424,
        396,
        431,
        p(392, 431),
        "Hemmerby Bait and Tackle",
        &[
            (I::SmallFishingNet, 10),
            (I::Feather, 300),
            (I::RawShrimps, 10),
        ],
    );
    house(b, 400, 425, 406, 431, p(403, 431));
    // The fishing contest pier.
    b.fill(p(381, 436), p(383, 446), T::Bridge);
    b.fill(p(379, 445), p(385, 447), T::Bridge);
    objects(b, &[(379, 447), (385, 447)], O::FishingSpotNet);
    shore_spots(b, 366, 435, 400, 462, 6);
    b.group(N::Man, p(385, 434), 3, 5);
    b.label("Hemmerby", p(384, 426), L::Town);
}
