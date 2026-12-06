//! Grand Treehold, the town whose counterpart is the Tree Gnome Stronghold.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // Winding paths through the wood.
    let lp = [
        p(272, 424),
        p(258, 430),
        p(248, 440),
        p(242, 450),
        p(236, 463),
        p(224, 466),
        p(210, 460),
        p(204, 448),
        p(206, 432),
        p(216, 424),
        p(228, 420),
        p(240, 424),
        p(248, 440),
    ];
    b.road(&lp, 2);
    b.road(&[p(240, 424), p(244, 410), p(243, 396), p(256, 400)], 2);
    b.road(&[p(210, 460), p(202, 470), p(210, 474)], 2);
    b.road(&[p(230, 459), p(230, 465)], 2);
    b.road(&[p(248, 440), p(258, 446)], 2);

    // The great tree, with the bank inside.
    hut(b, p(230, 452), 7, T::HouseWall, p(230, 459));
    b.bank_booths(
        &[p(226, 448), p(228, 448), p(232, 448), p(234, 448)],
        (0, -1),
    );
    b.npc(N::Guard, p(230, 456));
    // Gnome houses.
    hut(b, p(252, 453), 3, T::HouseWall, p(252, 450));
    hut(b, p(216, 440), 3, T::HouseWall, p(219, 440));
    hut(b, p(234, 476), 3, T::HouseWall, p(234, 473));
    hut(b, p(196, 432), 3, T::HouseWall, p(199, 432));
    hut(b, p(246, 471), 3, T::HouseWall, p(246, 468));
    hut(b, p(232, 410), 3, T::HouseWall, p(235, 410));
    // The general store.
    hut(b, p(262, 446), 4, T::HouseWall, p(258, 446));
    b.shop(
        "Treehold Provisions",
        p(263, 446),
        &[
            (I::Baguette, 20),
            (I::Beer, 20),
            (I::Egg, 10),
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::Knife, 5),
            (I::Spade, 3),
        ],
    );
    // The agility course.
    b.fenced(p(196, 476), p(226, 494), p(210, 476), None);
    objects(
        b,
        &[
            (200, 480),
            (206, 480),
            (212, 482),
            (218, 480),
            (222, 486),
            (216, 490),
            (206, 490),
            (200, 486),
        ],
        O::AgilityLogBalance,
    );

    b.creatures(Cr::Gnome, p(232, 440), 10, 16);
    b.creatures(Cr::Gnome, p(212, 484), 3, 5);
    b.label("Grand Treehold", p(232, 438), L::Town);
}
