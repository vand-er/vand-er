//! Ardenmoor, the town whose counterpart is East and West Ardougne.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    ardenmoor_west(b);
    ardenmoor_east(b);
}

fn ardenmoor_west(b: &mut Builder) {
    let (x0, y0, x1, y1) = (262, 516, 336, 578);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(p(x0, y0), p(x1, y1), &[p(x1, 552), p(x0, 552), p(300, y1)]);
    b.street(&[p(x0, 552), p(x1, 552)], 3);
    b.street(&[p(300, y0 + 1), p(300, y1)], 3);
    // Cramped rows of houses with narrow lanes.
    let rows = [518, 526, 534, 542, 556, 564, 572];
    let cols = [264, 272, 280, 288, 304, 312, 320, 328];
    for &ry in &rows {
        let h = if ry == 572 { 4 } else { 5 };
        for &cx in &cols {
            // An open square where the lever stands.
            if ry == 542 && (cx == 312 || cx == 320) {
                continue;
            }
            house(b, cx, ry, cx + 5, ry + h, p(cx + 2, ry + h));
        }
    }
    // Muddy lanes everywhere else.
    b.fill_ground(p(x0 + 1, y0 + 1), p(x1 - 1, y1 - 1), T::DirtPath);
    b.npc(N::Guard, p(x1 - 2, 550));
    b.npc(N::Guard, p(x0 + 2, 550));
    b.group(N::Man, p(300, 545), 4, 20);
    b.group(N::Woman, p(290, 560), 3, 15);
    b.creatures(Cr::Mugger, p(316, 545), 3, 4);
    b.creatures(Cr::Rat, p(280, 538), 4, 18);
    b.item_spawn(p(318, 546), I::Bones, 1, 200);
    b.label("West Ardenmoor", p(300, 540), L::Area);
}

fn ardenmoor_east(b: &mut Builder) {
    let (x0, y0, x1, y1) = (350, 512, 414, 592);
    unpave(b, x0, y0, x1, y1);
    b.town_wall(
        p(x0, y0),
        p(x1, y1),
        &[p(x0, 552), p(386, y0), p(x1, 552), p(386, y1), p(x1, 579)],
    );
    // The bridge over the river into the west half.
    b.street(&[p(336, 552), p(x0, 552)], 3);
    b.street(&[p(x0, 552), p(x1, 552)], 3);
    b.street(&[p(386, y0), p(386, y1)], 3);
    b.road(&[p(416, 504), p(390, 507), p(386, y0)], 3);
    b.road(&[p(386, y1), p(388, 600)], 3);
    b.road(&[p(x1, 552), p(420, 556), p(432, 561), p(446, 564)], 3);

    // The market square: a loose ring of mixed stalls facing in, two of them silk.
    b.plaza(p(370, 542), p(402, 562));
    for (x, y, wares) in [
        (374, 543, Wares::Bread),
        (393, 543, Wares::Fruit),
        (372, 558, Wares::Pottery),
        (397, 560, Wares::Fish),
    ] {
        b.object(p(x, y), O::MarketStall(wares));
    }
    objects(b, &[(380, 543), (381, 561)], O::SilkStall);
    b.group(N::Guard, p(386, 552), 4, 9);
    b.group(N::Man, p(380, 550), 3, 8);
    b.group(N::Woman, p(394, 554), 3, 8);
    b.npc(N::MarketClerk, p(378, 552));

    // Shops round the square.
    shop(
        b,
        372,
        533,
        380,
        540,
        p(376, 540),
        "Ardenmoor General Store",
        &[
            (I::Tinderbox, 10),
            (I::BronzeAxe, 5),
            (I::BronzePickaxe, 5),
            (I::Hammer, 5),
            (I::Knife, 5),
            (I::Spade, 5),
            (I::VialOfWater, 20),
            (I::PotOfFlour, 10),
        ],
    );
    shop(
        b,
        390,
        533,
        398,
        540,
        p(394, 540),
        "Ardenmoor Bakery",
        &[
            (I::Baguette, 30),
            (I::Beer, 30),
            (I::Kebab, 10),
            (I::CookedMeat, 10),
        ],
    );
    shop(
        b,
        372,
        564,
        380,
        571,
        p(376, 564),
        "Ardenmoor Armoury",
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 3),
            (I::BronzePlatelegs, 3),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 2),
            (I::IronPlatelegs, 2),
            (I::IronKiteshield, 2),
            (I::WoodenShield, 5),
        ],
    );
    bank(b, 389, 564, 399, 572);

    // North-west: the north bank, the church and houses.
    bank(b, 354, 515, 366, 525);
    hall(b, 354, 529, 367, 540, &[p(367, 535)]);
    b.object(p(357, 534), O::Altar);
    b.npc(N::Man, p(362, 534));
    house(b, 370, 515, 378, 521, p(374, 521));
    house(b, 370, 524, 378, 530, p(374, 530));

    // North-east: the castle.
    b.ring(p(391, 514), p(412, 531), T::CastleWall, &|q| {
        (q.x - 401).abs() <= 1 && q.y == 531
    });
    door(b, p(401, 531));
    b.fill_ground(p(392, 515), p(411, 530), T::StoneFloor);
    hall(b, 395, 516, 408, 525, &[p(401, 525)]);
    b.group(N::Guard, p(401, 528), 3, 2);
    b.group(N::Guard, p(401, 520), 2, 3);

    // South-west: houses and the zoo.
    house(b, 353, 556, 360, 562, p(356, 556));
    house(b, 362, 556, 369, 562, p(365, 556));
    house(b, 353, 565, 360, 571, p(356, 565));
    house(b, 362, 565, 369, 571, p(365, 565));
    b.fenced(p(352, 575), p(361, 584), p(356, 584), None);
    b.fenced(p(363, 575), p(372, 584), p(367, 584), None);
    b.fenced(p(374, 575), p(383, 584), p(378, 584), None);
    b.creature(Cr::Unicorn, p(356, 579));
    b.creature(Cr::Bear, p(367, 579));
    b.creature(Cr::Monkey, p(377, 578));
    b.creature(Cr::Monkey, p(380, 580));
    b.npc(N::Sheep, p(370, 587));

    // South-east: houses, and the manhole down to the sewers.
    house(b, 402, 556, 410, 562, p(406, 556));
    house(b, 402, 565, 410, 572, p(406, 565));
    house(b, 391, 581, 399, 589, p(395, 581));
    b.label("Ardenmoor", p(386, 546), L::City);
    b.label("Ardenmoor Sewers", p(404, 580), L::Dungeon);

    // The harbour outside the east wall.
    b.fill(p(424, 571), p(447, 588), T::Water);
    b.fill(p(415, 566), p(423, 590), T::StoneFloor);
    b.fill(p(424, 578), p(438, 580), T::Bridge);
    b.label("Ardenmoor Harbour", p(420, 584), L::Area);
}
