//! Whitehold, the town whose counterpart is Falador.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The old trunk road ran diagonally into the city; the walls and streets replace it.
    for y in 467..=478 {
        for x in 619..=636 {
            if b.get(t(x, y)) == Some(Terrain::DirtPath) {
                b.set(t(x, y), Terrain::Grass);
            }
        }
    }
    // The white walls, with gates on the trunk roads.
    b.town_wall(
        t(606, 466),
        t(680, 530),
        &[t(622, 466), t(680, 484), t(680, 510), t(644, 530)],
    );
    // Gatehouse towers.
    for (x, y) in [
        (617, 463),
        (627, 463),
        (683, 479),
        (683, 489),
        (683, 505),
        (683, 515),
        (639, 533),
        (649, 533),
    ] {
        b.tower(t(x, y), 2, t(x, y));
        b.set(t(x, y), Terrain::CastleWall);
    }

    // Streets.
    b.street(&[t(607, 485), t(684, 485)], 3);
    b.street(&[t(607, 510), t(684, 510)], 3);
    b.street(&[t(644, 485), t(644, 534)], 3);
    b.street(&[t(622, 462), t(622, 485)], 3);

    // North-west: cottages and the shield smith.
    cottage(b, t(608, 468), t(616, 473), t(612, 473));
    b.building(
        t(608, 475),
        t(618, 482),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(613, 482)],
    );
    b.shop(
        "Whitehold Shield Smith",
        t(613, 478),
        &[(I::WoodenShield, 10), (I::IronKiteshield, 5)],
    );
    counter(b, t(613, 478), t(613, 482));
    b.object(t(610, 477), O::Anvil);

    // The White Hart inn.
    b.building(
        t(625, 468),
        t(641, 482),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(633, 482)],
    );
    b.ring(t(625, 468), t(633, 474), Terrain::HouseWall, &|p| {
        p == t(629, 474) || p.y == 468 || p.x == 625
    });
    b.object(t(627, 470), O::CookingRange);
    b.npc(NpcKind::Cook, t(630, 471));
    b.item_spawn(t(631, 470), I::Knife, 1, 100);
    b.shop(
        "The White Hart",
        t(637, 471),
        &[(I::Beer, 30), (I::CookedMeat, 10), (I::Baguette, 10)],
    );
    // The bar counter and the tables of the taproom.
    b.object(t(637, 472), O::MarketBooth);
    b.object(t(636, 472), O::MarketBooth);
    b.object(t(629, 477), O::MarketBooth);
    b.object(t(637, 477), O::MarketBooth);
    b.item_spawn(t(628, 479), I::Beer, 1, 60);
    b.group(NpcKind::Man, t(636, 478), 2, 3);
    b.group(NpcKind::Woman, t(630, 478), 1, 2);

    // The castle of the White Knights.
    b.hall(
        t(646, 467),
        t(676, 481),
        &[t(661, 481), t(660, 481), t(662, 481)],
    );
    b.hall(t(654, 469), t(668, 476), &[t(661, 476)]);
    // Corner towers open onto the courtyard.
    for (x, y, door) in [
        (649, 470, (651, 470)),
        (673, 470, (671, 470)),
        (649, 478, (651, 478)),
        (673, 478, (671, 478)),
    ] {
        b.tower(t(x, y), 2, t(door.0, door.1));
    }
    // The chapel altar in the keep, the armoury and the kitchen in the towers.
    b.object(t(661, 470), O::Altar);
    b.object(t(648, 469), O::Anvil);
    b.object(t(674, 479), O::CookingRange);
    b.creatures(Cr::WhiteKnight, t(661, 479), 4, 3);
    b.creatures(Cr::WhiteKnight, t(661, 472), 3, 3);
    b.creature(Cr::WhiteKnight, t(651, 479));
    b.creature(Cr::WhiteKnight, t(671, 479));
    b.npc(NpcKind::Guard, t(659, 483));
    b.npc(NpcKind::Guard, t(663, 483));
    b.item_spawn(t(665, 471), I::IronFullHelm, 1, 200);

    // The general store, the west bank and the market square.
    b.house(t(608, 487), t(620, 495), t(614, 487));
    b.shop(
        "Whitehold General Store",
        t(614, 491),
        &[
            (I::Tinderbox, 5),
            (I::Spade, 5),
            (I::Hammer, 5),
            (I::Knife, 5),
            (I::BronzeAxe, 5),
            (I::BronzePickaxe, 5),
            (I::VialOfWater, 10),
            (I::PotOfFlour, 5),
            (I::BucketOfMilk, 5),
        ],
    );
    counter(b, t(614, 491), t(614, 487));
    b.bank(t(608, 497), t(622, 508));
    b.plaza(t(625, 488), t(641, 507));
    b.object(t(628, 491), O::SilkStall);
    b.object(t(638, 491), O::MarketBooth);
    b.object(t(628, 504), O::MarketBooth);
    b.object(t(638, 504), O::MarketBooth);
    // The fountain in the middle of the square.
    b.fountain(t(632, 497), 4, 2);
    b.group(NpcKind::Man, t(633, 495), 3, 5);
    b.group(NpcKind::Woman, t(633, 500), 3, 5);

    // The mace and armour shop, the east bank and the party hall.
    b.house(t(647, 487), t(658, 495), t(652, 487));
    b.shop(
        "Hammer and Mace Armoury",
        t(652, 491),
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 5),
            (I::BronzePlatelegs, 5),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 3),
            (I::IronPlatelegs, 3),
        ],
    );
    counter(b, t(652, 491), t(652, 487));
    b.object(t(656, 489), O::Anvil);
    b.bank(t(647, 497), t(659, 508));
    b.building(
        t(662, 488),
        t(678, 507),
        Terrain::CastleWall,
        Terrain::WoodFloor,
        &[t(669, 507), t(670, 507), t(671, 507)],
    );
    b.group(NpcKind::Man, t(670, 497), 3, 5);
    b.group(NpcKind::Woman, t(670, 497), 3, 5);
    b.object(t(664, 490), O::CookingRange);
    for x in [666, 670, 674] {
        b.object(t(x, 493), O::MarketBooth);
    }
    b.item_spawn(t(665, 491), I::Beer, 1, 60);
    b.item_spawn(t(675, 491), I::Baguette, 1, 80);
    b.label("Party Hall", t(670, 497), L::Area);

    // South-west: cottages and the Mining Guild.
    cottage(b, t(608, 513), t(615, 519), t(611, 513));
    cottage(b, t(617, 513), t(623, 519), t(620, 513));
    cottage(b, t(608, 521), t(615, 528), t(615, 524));
    cottage(b, t(617, 521), t(623, 528), t(620, 521));
    b.hall(t(626, 513), t(641, 527), &[t(633, 513)]);
    b.ring(t(626, 518), t(641, 518), Terrain::CastleWall, &|p| {
        (632..=634).contains(&p.x)
    });
    b.object(t(628, 515), O::Anvil);
    b.object(t(639, 515), O::Furnace);
    b.creature(Cr::Dwarf, t(630, 515));
    b.npc(NpcKind::Guard, t(636, 515));
    b.label("Mining Guild", t(633, 520), L::Area);

    // The park: a fountain, trees and the holes of the Burrowmaw.
    b.ring(t(648, 513), t(678, 528), Terrain::Fence, &|p| {
        (p.x == 648 && (519..=522).contains(&p.y)) || (p.y == 513 && (662..=665).contains(&p.x))
    });
    // The old pond becomes a paved pool: clear its ragged edges first.
    for y in 514..=527 {
        for x in 649..=677 {
            if b.get(t(x, y)) == Some(Terrain::Water) {
                b.set(t(x, y), Terrain::Grass);
            }
        }
    }
    b.ellipse(t(663, 521), 6, 4, Terrain::StoneFloor);
    b.ellipse(t(663, 521), 3, 2, Terrain::Water);
    for (a, c) in [
        ((650, 515), (676, 515)),
        ((650, 526), (676, 526)),
        ((676, 516), (676, 525)),
    ] {
        tree_row(b, t(a.0, a.1), t(c.0, c.1), 3, O::Tree);
    }
    for p in [t(653, 519), t(672, 519), t(671, 523), t(654, 523)] {
        b.object(p, O::OakTree);
    }
    b.label("Whitehold Park", t(663, 520), L::Area);
    b.npc(NpcKind::Woman, t(660, 517));
    b.npc(NpcKind::Man, t(667, 525));

    b.label("Whitehold", t(644, 497), L::City);
    for p in [t(622, 469), t(677, 482), t(677, 512), t(641, 528)] {
        b.npc(NpcKind::Guard, p);
    }
}

/// Trees dotted around the edge of a rectangle (park borders, gardens).
fn tree_row(b: &mut Builder, a: TilePos, c: TilePos, step: i32, kind: O) {
    let steps = (c.x - a.x).abs().max((c.y - a.y).abs()).max(1);
    let mut s = 0;
    while s <= steps {
        let p = t(a.x + (c.x - a.x) * s / steps, a.y + (c.y - a.y) * s / steps);
        if b.walkable(p) {
            b.object(p, kind);
        }
        s += step;
    }
}
