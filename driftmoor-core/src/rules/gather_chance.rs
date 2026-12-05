//! The skilling success function: the chance that one gathering or cooking attempt succeeds.
//!
//! Each action has a `low` value (its odds at level 1) and a `high` value (its odds at level 99),
//! both out of 256, and the chance in between is a rounded linear interpolation:
//! `P(L) = (1 + floor(low * (99 - L) / 98 + high * (L - 1) / 98 + 0.5)) / 256`, clamped to 0..1.
//! https://oldschool.runescape.wiki/w/Skilling_success_rate

use crate::rng;

/// The `low` and `high` values of one action, as the wiki lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuccessCurve {
    pub low: u32,
    pub high: u32,
}

impl SuccessCurve {
    pub const fn new(low: u32, high: u32) -> Self {
        Self { low, high }
    }

    /// Successes out of 256 at `level` (clamped to 1..=99), from 0 to 256.
    pub fn out_of_256(self, level: u32) -> u32 {
        let l = level.clamp(1, 99);
        // floor(x / 98 + 0.5) is (x + 49) / 98 in integers.
        let scaled = (self.low * (99 - l) + self.high * (l - 1) + 49) / 98;
        (1 + scaled).min(256)
    }

    /// One attempt at `level`: true on success. Uses the game's seeded RNG.
    pub fn roll(self, level: u32) -> bool {
        rng::gen_range(0, 256) < self.out_of_256(level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_worked_examples() {
        // Monkfish, level 74: 80/256.
        assert_eq!(SuccessCurve::new(48, 90).out_of_256(74), 80);
        // Leaping sturgeon at 85: 57/256; leaping salmon at 85: 86/256.
        assert_eq!(SuccessCurve::new(8, 64).out_of_256(85), 57);
        assert_eq!(SuccessCurve::new(16, 96).out_of_256(85), 86);
    }

    #[test]
    fn ends_and_clamping() {
        let tree = SuccessCurve::new(64, 200);
        assert_eq!(tree.out_of_256(1), 65);
        assert_eq!(tree.out_of_256(99), 201);
        assert_eq!(tree.out_of_256(0), 65);
        assert_eq!(tree.out_of_256(120), 201);
        // Past 255 the chance is certain.
        assert_eq!(SuccessCurve::new(128, 512).out_of_256(99), 256);
    }

    #[test]
    fn certain_and_hopeless_rolls() {
        rng::seed(7);
        let sure = SuccessCurve::new(255, 255);
        assert!((0..500).all(|_| sure.roll(1)));
        let rate = SuccessCurve::new(64, 200);
        let low = (0..4000).filter(|_| rate.roll(1)).count();
        let high = (0..4000).filter(|_| rate.roll(99)).count();
        assert!(high > 2 * low, "99 should out-gather 1: {high} vs {low}");
    }
}
