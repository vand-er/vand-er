//! Herb patches. A sagewort seed is planted with a seed dibber at Farming 9 (11 XP), grows
//! through 4 stages of 20 minutes, and is picked with a spade. A grown patch has 3 harvest
//! lives; each herb picked may use one up, with a chance to save it that rises with
//! Farming level (about 10% at 1 to 32% at 99). Each herb gives 12.5 XP.
//! https://oldschool.runescape.wiki/w/Herb_patch
//! https://oldschool.runescape.wiki/w/Guam_seed
//! https://oldschool.runescape.wiki/w/Farming#Variable_crop_yield

use crate::rng::gen_range;
use crate::types::TilePos;
use serde::{Deserialize, Serialize};

pub const PLANT_LEVEL: u32 = 9;
pub const PLANT_XP: u32 = 11;
/// XP per herb picked, in tenths.
pub const HARVEST_XP_TENTHS: u32 = 125;
/// Growth stages, and ticks in each (20 minutes).
pub const STAGES: u32 = 4;
pub const STAGE_TICKS: u32 = 2000;
pub const LIVES: u8 = 3;

/// A patch with something growing in it (or grown).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HerbPatch {
    pub at: TilePos,
    /// Ticks it has been growing.
    pub grown: u32,
    /// Harvest lives left once grown.
    pub lives: u8,
}

impl HerbPatch {
    pub fn planted(at: TilePos) -> Self {
        HerbPatch {
            at,
            grown: 0,
            lives: LIVES,
        }
    }

    /// Which stage it is in, 0 (just planted) to `STAGES` (ready to pick).
    pub fn stage(&self) -> u32 {
        (self.grown / STAGE_TICKS).min(STAGES)
    }

    pub fn ready(&self) -> bool {
        self.stage() == STAGES
    }

    pub fn grow(&mut self) {
        if !self.ready() {
            self.grown += 1;
        }
    }
}

/// The chance, out of 256, that picking a herb doesn't use up a harvest life.
pub fn save_chance(level: u32) -> u32 {
    let level = level.clamp(1, 99);
    1 + (25 * (99 - level) + 80 * (level - 1)) / 98
}

/// Picks one herb: true when the patch keeps its life.
pub fn keeps_life(level: u32) -> bool {
    gen_range(0, 256) < save_chance(level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_chance_runs_from_10_to_32_percent() {
        assert_eq!(save_chance(1), 26); // 10.2%
        assert_eq!(save_chance(99), 81); // 31.6%
    }

    #[test]
    fn four_stages_of_twenty_minutes() {
        let mut p = HerbPatch::planted(TilePos::new(0, 0));
        for _ in 0..STAGES * STAGE_TICKS - 1 {
            p.grow();
        }
        assert!(!p.ready());
        p.grow();
        assert!(p.ready());
    }
}
