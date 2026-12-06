//! Ashford, the town whose counterpart is Varrock.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    core(b);
    b.label("Ashford", t(842, 450), L::City);
    // The square's fountain, where the old town had a plain pool.
    b.fountain(t(841, 454), 3, 2);

    // ---- streets first, so walls and houses leave them open
    street(b, &[(806, 447), (828, 447)], 3);
    street(b, &[(858, 448), (908, 448)], 3);
    street(b, &[(813, 424), (903, 424)], 3);
    street(b, &[(806, 417), (819, 417), (819, 424)], 3);
    street(b, &[(842, 424), (842, 438)], 3);
    street(b, &[(842, 462), (842, 496)], 3);
    street(b, &[(876, 424), (876, 490)], 3);
    street(b, &[(886, 384), (886, 424)], 3);
    street(b, &[(813, 477), (903, 477)], 3);
    b.town_wall(
        t(812, 388),
        t(904, 492),
        &[
            t(812, 447),
            t(812, 417),
            t(904, 448),
            t(842, 492),
            t(886, 388),
        ],
    );

    // ---- the palace
    hall(b, 830, 391, 872, 420, &[(851, 420)]);
    wall_h(b, 404, 831, 871, &[850, 851, 852], T::CastleWall);
    wall_v(b, 840, 392, 403, &[398], T::CastleWall);
    wall_v(b, 862, 392, 403, &[398], T::CastleWall);
    b.fill(t(849, 410), t(853, 413), T::Water);
    b.group(N::Guard, t(851, 414), 6, 5);
    b.group(N::Guard, t(851, 397), 3, 5);
    spawn(b, 834, 394, I::Coins, 30, 300);
    spawn(b, 868, 394, I::ClueScroll, 1, 600);
    b.label("Ashford Palace", t(851, 405), L::Area);

    // ---- north-east: rune shop, church, north gate
    b.tower(t(879, 397), 5, t(884, 397));
    b.protect(t(885, 397));
    b.shop(
        "Ashford Runes",
        t(879, 397),
        &[
            (I::AirRune, 500),
            (I::MindRune, 500),
            (I::WaterRune, 300),
            (I::EarthRune, 300),
            (I::FireRune, 300),
            (I::DeathRune, 50),
            (I::BloodRune, 30),
        ],
    );
    hall(b, 890, 391, 902, 412, &[(890, 402)]);
    b.object(t(899, 394), O::Altar);
    b.npc(N::Man, t(895, 402));
    b.region("Ashford church", t(896, 402));
    house(b, 875, 406, 883, 414, (883, 410));
    house(b, 875, 416, 883, 421, (879, 421));
    house(b, 890, 414, 902, 421, (896, 421));

    // ---- north-west: archery shop and the pub
    shop_house(
        b,
        "Ashford Archery",
        814,
        390,
        826,
        399,
        (820, 399),
        &[
            (I::Shortbow, 10),
            (I::BronzeArrow, 1000),
            (I::Feather, 200),
            (I::BronzeArrowtips, 300),
            (I::Bowstring, 20),
        ],
    );
    shop_house(
        b,
        "The Rusty Tankard",
        814,
        402,
        827,
        413,
        (827, 408),
        &[(I::Beer, 40), (I::Kebab, 10), (I::Baguette, 10)],
    );
    b.npc(N::Cook, t(816, 404));
    spawn(b, 825, 411, I::Beer, 1, 100);
    house(b, 822, 415, 828, 421, (822, 418));

    // ---- west: swords, general store, armour, clothes
    shop_house(
        b,
        "Ashford Swords",
        814,
        426,
        824,
        435,
        (819, 426),
        &[
            (I::BronzeSword, 10),
            (I::IronScimitar, 5),
            (I::SteelScimitar, 3),
            (I::CobaltScimitar, 2),
            (I::Knife, 5),
        ],
    );
    shop_house(
        b,
        "Ashford General Store",
        814,
        437,
        824,
        445,
        (819, 445),
        &[
            (I::PotOfFlour, 10),
            (I::BucketOfMilk, 5),
            (I::Knife, 5),
            (I::Needle, 5),
            (I::Thread, 20),
            (I::Tinderbox, 10),
            (I::Hammer, 10),
            (I::BronzePickaxe, 5),
            (I::BronzeAxe, 5),
            (I::Shrimps, 20),
        ],
    );
    shop_house(
        b,
        "Ashford Armoury",
        814,
        450,
        824,
        459,
        (819, 450),
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 5),
            (I::BronzePlatelegs, 5),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 3),
            (I::IronPlatelegs, 3),
            (I::WoodenShield, 5),
            (I::IronKiteshield, 3),
        ],
    );
    shop_house(
        b,
        "Ashford Clothes and Leather",
        814,
        465,
        824,
        475,
        (819, 475),
        &[
            (I::LeatherBody, 5),
            (I::LeatherGloves, 5),
            (I::LeatherBoots, 5),
            (I::Needle, 10),
            (I::Thread, 50),
            (I::Wool, 20),
            (I::Cowhide, 10),
        ],
    );
    // The tanner works by the leather counter.
    b.npc(N::Tanner, t(816, 472));

    // ---- middle east: the apothecary and houses
    shop_house(
        b,
        "Ashford Apothecary",
        861,
        426,
        873,
        435,
        (867, 426),
        &[
            (I::VialOfWater, 20),
            (I::MarshBeetle, 20),
            (I::Antipoison, 5),
            (I::AttackPotion, 5),
        ],
    );
    spawn(b, 871, 433, I::VialOfWater, 1, 120);
    house(b, 861, 437, 873, 445, (867, 445));

    // ---- east: the second bank and houses
    bank(b, 880, 436, 896, 446);
    house(b, 879, 426, 889, 433, (884, 426));
    house(b, 892, 426, 902, 433, (897, 426));

    // ---- south-east: the museum
    hall(b, 880, 451, 902, 474, &[(891, 451)]);
    wall_h(b, 462, 881, 901, &[890, 891, 892], T::CastleWall);
    for x in (883..=899).step_by(4) {
        b.block(t(x, 456), T::Fence);
        b.block(t(x, 469), T::Fence);
    }
    b.npc(N::Man, t(891, 458));
    b.npc(N::Woman, t(888, 467));
    spawn(b, 895, 470, I::Bones, 1, 200);
    b.region("Ashford museum", t(891, 462));
    house(b, 861, 451, 872, 459, (866, 451));
    house(b, 861, 463, 872, 473, (866, 473));

    // ---- south of the square: houses and the sewer manhole
    house(b, 826, 465, 838, 474, (832, 474));
    house(b, 848, 465, 857, 474, (852, 474));
    b.label("Ashford sewers", t(845, 469), L::Dungeon);
    b.region("Ashford", t(842, 482));
    for (x0, x1, d) in [
        (814, 822, 818),
        (826, 837, 831),
        (847, 856, 851),
        (860, 872, 866),
        (880, 890, 885),
        (893, 902, 897),
    ] {
        house(b, x0, 480, x1, 489, (d, 480));
    }

    // ---- people: townsfolk, guards on patrol, muggers and thieves
    b.group(N::Man, t(842, 450), 4, 14);
    b.group(N::Woman, t(842, 450), 4, 14);
    b.group(N::Man, t(880, 448), 2, 6);
    b.group(N::Woman, t(830, 477), 2, 8);
    b.group(N::Guard, t(842, 470), 3, 5);
    b.group(N::Guard, t(870, 448), 3, 6);
    b.group(N::Guard, t(819, 440), 2, 5);
    b.group(N::Guard, t(886, 424), 2, 5);
    b.group(N::Guard, t(842, 489), 2, 2);
    b.creatures(Cr::Mugger, t(820, 478), 3, 6);
    b.creatures(Cr::Thief, t(872, 477), 3, 6);
    b.creatures(Cr::Thief, t(842, 430), 2, 4);

    // ---- the south-west mine, outside the walls
    path(b, &[(810, 449), (802, 460), (800, 476)], 2);
    b.ellipse_ground(t(800, 484), 9, 6, T::DirtPath);
    b.mine(
        t(800, 484),
        &[
            (O::CopperRock, 5),
            (O::TinRock, 5),
            (O::IronRock, 4),
            (O::CoalRock, 4),
        ],
    );
    b.label("Ashford south-west mine", t(800, 484), L::Area);

    // ---- roads out of the gates
    path(b, &[(886, 384), (886, 378)], 3);
    path(b, &[(806, 417), (812, 417)], 3);
}

/// The square and the west bank at the city's heart: still the old town's block of the
/// original map (`old_town`, not reserved), with the named places in it.
fn core(b: &mut Builder) {
    old_town(b, "Ashford");
    open_air_bank(b, 829, 835, 442);
    b.anchor_on("Ashford west bank", t(832, 442), O::BankBooth);
    b.anchor("Ashford square", t(837, 446));
    b.anchor("Ashford respawn", t(836, 451));
    // Quest givers and the clue spot.
    b.anchor("Ashford Mirela", t(844, 450));
    b.anchor("Ashford Tomas", t(840, 446));
    b.anchor("Ashford anvil dig spot", t(836, 451));
    // The bots in the square.
    b.anchor("Ashford AshfordKing99's spot", t(837, 446));
    b.anchor("Ashford TrimmingStars's spot", t(832, 444));
    // NPCs the game's own NPC list puts here (`GameState`).
    b.anchor("Ashford dark wizard", t(837, 460));
    b.anchor("Ashford square guard 1", t(834, 446));
    b.anchor("Ashford square guard 2", t(844, 448));
    b.anchor("Ashford square guard 3", t(848, 444));
}
