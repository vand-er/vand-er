//! Accuracy: whether an attack hits. Both sides roll a uniform number from 0 to their maximum
//! roll; the attack lands when its roll beats the defence roll.
//! https://oldschool.runescape.wiki/w/Damage_per_second/Melee (steps four to seven)

use crate::rng;

/// A maximum roll: effective level times (equipment bonus + 64).
pub fn max_roll(effective_level: u32, bonus: i32) -> u32 {
    effective_level * (bonus + 64).max(0) as u32
}

/// Effective ranged attack: level, +3 on the accurate style, +8.
/// https://oldschool.runescape.wiki/w/Damage_per_second/Ranged
pub fn effective_ranged_attack(level: u32, accurate: bool) -> u32 {
    level + if accurate { 3 } else { 0 } + 8
}

/// The ranged max hit: effective ranged strength (level, +3 on Accurate, +8) times the
/// ammunition's ranged strength + 64, over 640, plus a half, rounded down.
/// https://oldschool.runescape.wiki/w/Maximum_ranged_hit
pub fn ranged_max_hit(level: u32, accurate: bool, ranged_strength: i32) -> u32 {
    let effective = effective_ranged_attack(level, accurate);
    (effective * (ranged_strength + 64).max(0) as u32 * 2 + 640) / 1280
}

/// Effective magic attack: level + 9. https://oldschool.runescape.wiki/w/Damage_per_second/Magic
pub fn effective_magic_attack(level: u32) -> u32 {
    level + 9
}

/// A monster's defence roll: (defence level + 9) times (defence bonus + 64).
pub fn npc_defence_roll(defence_level: u32, defence_bonus: i32) -> u32 {
    max_roll(defence_level + 9, defence_bonus)
}

/// The chance that `attack_roll` beats `defence_roll`, from the wiki's closed form.
pub fn hit_chance(attack_roll: u32, defence_roll: u32) -> f64 {
    let (a, d) = (attack_roll as f64, defence_roll as f64);
    if a > d {
        1.0 - (d + 2.0) / (2.0 * (a + 1.0))
    } else {
        a / (2.0 * (d + 1.0))
    }
}

/// One accuracy check with the game's seeded RNG.
pub fn roll_hit(attack_roll: u32, defence_roll: u32) -> bool {
    rng::gen_range(0, attack_roll + 1) > rng::gen_range(0, defence_roll + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bronze_arrows_max_hit() {
        // Level 1, not Accurate, bronze arrows (+7): (9 * 71 / 640 + 0.5) = 1.49 -> 1.
        assert_eq!(ranged_max_hit(1, false, 7), 1);
        // Level 99 Accurate: 110 * 71 / 640 + 0.5 = 12.7 -> 12.
        assert_eq!(ranged_max_hit(99, true, 7), 12);
    }

    #[test]
    fn closed_form_matches_counting_every_pair() {
        for (a, d) in [(0, 0), (3, 7), (7, 3), (10, 10), (25, 4), (4, 25)] {
            let wins = (0..=a)
                .flat_map(|x| (0..=d).map(move |y| (x, y)))
                .filter(|(x, y)| x > y)
                .count() as f64;
            let exact = wins / ((a + 1) * (d + 1)) as f64;
            assert!((hit_chance(a, d) - exact).abs() < 1e-9, "{a} vs {d}");
        }
    }

    #[test]
    fn rolls_follow_the_chance() {
        rng::seed(3);
        let (a, d) = (12_000, 4_000);
        let hits = (0..20_000).filter(|_| roll_hit(a, d)).count() as f64 / 20_000.0;
        assert!((hits - hit_chance(a, d)).abs() < 0.02, "{hits}");
        assert!(
            !(0..200).any(|_| roll_hit(0, 50)),
            "a zero attack roll never hits"
        );
    }

    #[test]
    fn effective_levels() {
        assert_eq!(effective_ranged_attack(60, true), 71);
        assert_eq!(effective_ranged_attack(60, false), 68);
        assert_eq!(effective_magic_attack(60), 69);
        assert_eq!(npc_defence_roll(1, 0), 640);
    }

    #[test]
    fn no_clamp_at_the_extremes() {
        // OSRS compares the raw rolls: no 2% floor or 98% ceiling.
        assert_eq!(hit_chance(0, 500), 0.0);
        assert!(hit_chance(100_000, 0) > 0.9999);
        crate::rng::seed(7);
        assert!(
            (0..2000).all(|_| !roll_hit(0, 500)),
            "a zero attack roll hit"
        );
    }
}
