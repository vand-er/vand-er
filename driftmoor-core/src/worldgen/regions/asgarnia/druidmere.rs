//! Druidmere, the town whose counterpart is Taverley.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.plaza(t(586, 432), t(596, 440));
    b.house(t(596, 424), t(604, 431), t(596, 428));
    furnish(b, t(596, 424), t(604, 431), t(596, 428), O::CookingRange);
    b.shop(
        "Druidmere Herbalist",
        t(600, 427),
        &[
            (I::VialOfWater, 20),
            (I::MarshBeetle, 15),
            (I::SagewortSeed, 10),
            (I::CleanSagewort, 5),
            (I::AttackPotion, 3),
            (I::Antipoison, 3),
        ],
    );
    counter(b, t(600, 427), t(596, 428));
    b.item_spawn(t(602, 429), I::VialOfWater, 1, 80);
    cottage(b, t(596, 414), t(603, 421), t(596, 418));
    cottage(b, t(581, 410), t(588, 417), t(588, 414));
    b.building(
        t(574, 438),
        t(586, 447),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(586, 442)],
    );
    b.object(t(576, 440), O::CookingRange);
    cottage(b, t(604, 432), t(610, 438), t(604, 435));
    b.fenced(
        t(564, 418),
        t(572, 426),
        t(572, 422),
        Some(Terrain::DarkGrass),
    );
    b.object(t(567, 421), O::FarmingHerbPatch);
    b.object(t(569, 423), O::FarmingHerbPatch);
    // The stone circle.
    stone_circle(b, t(608, 410), 5);
    b.label("Druidmere stone circle", t(608, 410), L::Area);
    b.road(&[t(593, 420), t(602, 412)], 2);
    b.creatures(Cr::Druid, t(608, 410), 4, 4);
    b.creatures(Cr::Druid, t(592, 433), 2, 3);
    b.npc(NpcKind::Man, t(580, 443));
    b.label("Druidmere", t(592, 430), L::Town);
    // The way down into the Druidmere dungeon.
    b.road(&[t(588, 446), t(584, 452)], 2);
    b.fill_ground(t(582, 451), t(586, 455), Terrain::DirtPath);
    b.label("Druidmere Dungeon", t(584, 453), L::Dungeon);
}

/// A ring of standing stones around an altar.
fn stone_circle(b: &mut Builder, c: TilePos, r: i32) {
    b.ellipse_ground(c, r + 2, r + 2, Terrain::DirtPath);
    for i in 0..10 {
        let a = i as f32 * std::f32::consts::TAU / 10.0;
        let p = t(
            c.x + (a.cos() * r as f32).round() as i32,
            c.y + (a.sin() * r as f32).round() as i32,
        );
        b.set(p, Terrain::Rock);
    }
    b.object(c, O::Altar);
}
