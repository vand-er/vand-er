//! Yarrowfort, the town whose counterpart is Yanille.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    let (x0, y0, x1, y1) = (292, 692, 346, 736);
    swap(b, x0 - 2, y0 - 2, x1 + 1, y1 + 2, T::Water, T::Grass);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(p(x0, y0), p(x1, y1), &[p(318, y0), p(x0, 719), p(x1, 719)]);
    b.street(&[p(x0, 719), p(x1 + 2, 719)], 3);
    b.street(&[p(318, y0), p(318, y1 - 1)], 3);
    b.road(&[p(318, y0), p(328, 682), p(359, 676)], 3);
    // The city river runs on past the town into the bay; the coast road bridges it.
    b.river(&[p(350, 684), p(353, 692), p(358, 698), p(362, 701)], 3);
    b.road(&[p(360, 672), p(355, 713)], 3);
    // The sea gate: a shore walk up to the coast road, and a fishing pier.
    b.road(&[p(348, 719), p(348, 711), p(352, 704)], 2);
    b.fill(p(349, 718), p(357, 720), T::Bridge);
    objects(b, &[(357, 718), (357, 720)], O::FishingSpotNet);

    // North-west: the bank and cottages.
    bank(b, 296, 695, 308, 704);
    house(b, 296, 709, 303, 715, p(299, 709));
    house(b, 306, 709, 314, 715, p(310, 709));
    // North-east: the wizards' guild.
    b.tower(p(332, 704), 8, p(332, 712));
    door(b, p(332, 712));
    b.tower(p(332, 703), 3, p(332, 706));
    b.item_spawn(p(328, 700), I::AirRune, 5, 150);
    b.item_spawn(p(336, 700), I::MindRune, 5, 150);
    b.item_spawn(p(328, 708), I::WaterRune, 3, 200);
    b.npc(N::Man, p(337, 707));
    b.npc(N::Man, p(332, 698));
    // South-west: the pub and the rune shop.
    shop(
        b,
        294,
        722,
        303,
        730,
        p(298, 722),
        "The Dancing Ogre",
        &[(I::Beer, 40), (I::Kebab, 10), (I::CookedMeat, 10)],
    );
    shop(
        b,
        306,
        722,
        315,
        730,
        p(310, 722),
        "Yarrowfort Runes",
        &[
            (I::AirRune, 1000),
            (I::MindRune, 1000),
            (I::WaterRune, 500),
            (I::EarthRune, 500),
            (I::FireRune, 500),
        ],
    );
    // South-east: houses.
    house(b, 321, 722, 328, 729, p(324, 722));
    b.object(p(323, 727), O::CookingRange);
    house(b, 331, 722, 338, 729, p(334, 722));
    b.npc(N::Woman, p(335, 726));
    b.npc(N::Guard, p(318, 694));
    b.npc(N::Guard, p(294, 717));
    b.group(N::Man, p(318, 719), 3, 6);
    b.group(N::Woman, p(306, 719), 2, 4);
    b.label("Yarrowfort", p(318, 712), L::Town);
    b.label("Yarrowfort Agility Dungeon", p(285, 727), L::Dungeon);
}

/// Replace every tile of a kind inside a rectangle.
fn swap(b: &mut Builder, x0: i32, y0: i32, x1: i32, y1: i32, from: T, to: T) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if b.get(p(x, y)) == Some(from) {
                b.set(p(x, y), to);
            }
        }
    }
}
