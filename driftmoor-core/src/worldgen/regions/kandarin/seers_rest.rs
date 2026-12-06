//! Seer's Rest, the town whose counterpart is Seers' Village.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    unpave(b, 410, 380, 470, 428);
    b.road(&[p(408, 402), p(418, 404), p(470, 404)], 3);
    b.road(&[p(441, 377), p(444, 384), p(444, 426), p(440, 431)], 3);
    b.road(&[p(472, 419), p(470, 412), p(470, 404)], 3);

    // North-west: the bank and two cottages.
    bank(b, 422, 392, 434, 400);
    house(b, 421, 383, 428, 389, p(424, 389));
    house(b, 431, 383, 438, 389, p(434, 389));
    // North-east: the pub and cottages.
    shop(
        b,
        448,
        391,
        458,
        401,
        p(453, 401),
        "The Woodsman's Rest",
        &[(I::Beer, 50), (I::CookedMeat, 20), (I::Kebab, 10)],
    );
    b.item_spawn(p(450, 393), I::Beer, 1, 150);
    house(b, 460, 392, 467, 400, p(463, 400));
    b.object(p(462, 394), O::CookingRange);
    house(b, 448, 382, 455, 388, p(451, 388));
    house(b, 458, 382, 465, 388, p(461, 388));
    // South-west: the courthouse, then the flax field.
    hall(b, 420, 407, 438, 417, &[p(429, 407)]);
    b.npc(N::Guard, p(429, 412));
    b.npc(N::Man, p(424, 414));
    b.fenced(p(412, 419), p(436, 437), p(436, 428), Some(T::Wheat));
    // South-east: the general store and cottages.
    shop(
        b,
        447,
        407,
        455,
        414,
        p(451, 407),
        "Seer's Rest General Store",
        &[
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::Knife, 5),
            (I::Hammer, 5),
            (I::PotOfFlour, 10),
            (I::VialOfWater, 20),
            (I::Spade, 3),
        ],
    );
    house(b, 458, 407, 466, 414, p(462, 407));
    house(b, 448, 417, 455, 424, p(451, 417));
    house(b, 458, 417, 466, 424, p(462, 417));

    b.group(N::Man, p(444, 404), 3, 8);
    b.group(N::Woman, p(440, 396), 2, 6);
    b.label("Seer's Rest", p(444, 398), L::Town);
}
