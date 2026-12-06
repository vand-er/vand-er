//! Khazmouth, the town whose counterpart is Port Khazard.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    unpave(b, 378, 644, 416, 678);
    b.road(&[p(400, 638), p(402, 656)], 3);
    b.street(&[p(378, 656), p(414, 656)], 3);
    b.street(&[p(403, 656), p(406, 672)], 2);
    // The lane out to the coast road and Tree Hollow.
    b.road(&[p(360, 656), p(377, 656)], 3);
    house(b, 381, 647, 388, 654, p(384, 654));
    house(b, 391, 647, 398, 654, p(394, 654));
    house(b, 406, 646, 413, 654, p(409, 654));
    house(b, 381, 658, 388, 663, p(384, 658));
    house(b, 391, 658, 398, 663, p(394, 658));
    shop(
        b,
        381,
        667,
        389,
        674,
        p(385, 667),
        "The Salty Gull",
        &[(I::Beer, 40), (I::Kebab, 10), (I::Shrimps, 20)],
    );
    shop(
        b,
        392,
        667,
        400,
        674,
        p(396, 667),
        "Khazmouth Chandlery",
        &[
            (I::SmallFishingNet, 5),
            (I::Tinderbox, 10),
            (I::Hammer, 5),
            (I::Plank, 20),
            (I::Knife, 5),
            (I::RawShrimps, 10),
        ],
    );
    // Docks.
    b.fill(p(404, 673), p(424, 676), T::Bridge);
    b.fill(p(418, 670), p(424, 679), T::Bridge);
    shore_spots(b, 400, 655, 430, 690, 4);
    b.group(N::Man, p(396, 656), 3, 6);
    b.label("Khazmouth", p(396, 652), L::Town);
    // The mine up the coast road.
    quarry(b, p(418, 622), 9, 7);
    b.mine(
        p(418, 622),
        &[(O::CopperRock, 4), (O::TinRock, 4), (O::IronRock, 4)],
    );
    b.label("Khazmouth Mine", p(418, 622), L::Area);
}
