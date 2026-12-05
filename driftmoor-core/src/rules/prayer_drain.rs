//! Prayer drain: each active prayer adds its drain effect to a counter every tick, and each
//! time the counter passes the player's drain resistance (60, plus 2 per point of prayer
//! bonus) one prayer point goes.
//! https://oldschool.runescape.wiki/w/Prayer#Prayer_drain_mechanics

use crate::types::Prayer;

/// What a prayer adds to the drain counter each tick: 1 for the first tier, 6 for the
/// second and 12 for the Wards (OSRS: Thick Skin, Rock Skin, Protect from Melee).
pub fn drain_effect(p: Prayer) -> u32 {
    match p {
        Prayer::HardyHide | Prayer::SurgeOfMight | Prayer::KeenMind => 1,
        Prayer::StoneHide | Prayer::TitansMight | Prayer::QuickenedMind => 6,
        Prayer::WardMagic | Prayer::WardMissiles | Prayer::WardMelee => 12,
    }
}

/// The counter value a point of prayer costs.
pub fn resistance(prayer_bonus: i32) -> u32 {
    (60 + 2 * prayer_bonus).max(1) as u32
}

/// Adds one tick of `effect` to `counter`; returns the prayer points it drains.
pub fn tick(counter: &mut u32, effect: u32, resistance: u32) -> u32 {
    *counter += effect;
    let mut points = 0;
    while *counter > resistance {
        *counter -= resistance;
        points += 1;
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ticks until the first point goes.
    fn ticks_per_point(effect: u32, bonus: i32) -> u32 {
        let mut counter = 0;
        (1..)
            .find(|_| tick(&mut counter, effect, resistance(bonus)) > 0)
            .unwrap()
    }

    #[test]
    fn wards_drain_a_point_every_6_seconds_and_bonus_slows_it() {
        // 60 / 12: the counter passes 60 on the 6th tick.
        assert_eq!(ticks_per_point(12, 0), 6);
        assert_eq!(ticks_per_point(1, 0), 61);
        // +15 prayer bonus: resistance 90, about half as slow again.
        assert_eq!(resistance(15), 90);
        assert_eq!(ticks_per_point(12, 15), 8);
    }
}
