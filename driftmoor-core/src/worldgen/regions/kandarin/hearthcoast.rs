//! Hearthcoast, the town whose counterpart is Catherby.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    unpave(b, 484, 420, 548, 450);
    // The beach.
    b.fill_ground(p(484, 449), p(548, 472), T::Sand);
    // Main street along the shore, joined to the pass road and the Seer's road.
    b.road(&[p(484, 441), p(546, 441)], 3);
    b.road(&[p(533, 416), p(533, 441)], 3);
    b.road(&[p(484, 441), p(482, 428), p(479, 423)], 3);

    // North side of the street.
    house(b, 486, 431, 494, 439, p(490, 439));
    b.object(p(488, 433), O::CookingRange);
    b.npc(N::Cook, p(491, 435));
    b.item_spawn(p(492, 433), I::Knife, 1, 200);
    bank(b, 496, 430, 506, 439);
    shop(
        b,
        508,
        432,
        514,
        439,
        p(511, 439),
        "Hearthcoast Fishing Supplies",
        &[
            (I::SmallFishingNet, 10),
            (I::Feather, 500),
            (I::RawShrimps, 20),
            (I::Tinderbox, 5),
        ],
    );
    shop(
        b,
        516,
        432,
        522,
        439,
        p(519, 439),
        "Hearthcoast Bowyer",
        &[(I::Shortbow, 6), (I::BronzeArrow, 1000), (I::Feather, 200)],
    );
    shop(
        b,
        524,
        432,
        530,
        439,
        p(527, 439),
        "Candles and Crafts",
        &[
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Knife, 5),
            (I::Wool, 20),
            (I::LeatherBody, 3),
            (I::Tinderbox, 10),
            (I::Cowhide, 10),
        ],
    );
    shop(
        b,
        536,
        431,
        545,
        439,
        p(540, 439),
        "Hearthcoast General Store",
        &[
            (I::Tinderbox, 10),
            (I::SmallFishingNet, 5),
            (I::BronzeAxe, 5),
            (I::BronzePickaxe, 5),
            (I::Hammer, 5),
            (I::Spade, 5),
            (I::PotOfFlour, 10),
            (I::BucketOfMilk, 10),
            (I::VialOfWater, 20),
        ],
    );
    // The herb patch behind the bank.
    b.fenced(p(498, 421), p(510, 427), p(504, 427), None);
    objects(
        b,
        &[(501, 424), (504, 424), (507, 424)],
        O::FarmingHerbPatch,
    );

    // Cottages between the street and the beach.
    for x0 in [486, 494, 512, 520, 528, 536] {
        house(b, x0, 443, x0 + 6, 448, p(x0 + 3, 443));
    }
    b.item_spawn(p(489, 446), I::SmallFishingNet, 1, 300);
    // The charter pier.
    b.fill(p(506, 449), p(508, 470), T::Bridge);
    b.fill(p(503, 468), p(511, 472), T::Bridge);
    for x in [505, 509] {
        door(b, p(x, 460));
    }
    shore_spots(b, 482, 446, 550, 475, 6);

    b.group(N::Man, p(515, 441), 3, 8);
    b.group(N::Woman, p(500, 445), 2, 6);
    b.creatures(Cr::Seagull, p(525, 455), 4, 8);
    b.label("Hearthcoast", p(515, 436), L::Town);
}
