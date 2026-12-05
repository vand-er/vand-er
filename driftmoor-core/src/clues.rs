use crate::items::Inventory;
use crate::legacy::legacy;
use crate::rng::gen_range;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClueStep {
    pub hint: &'static str,
    pub target: TilePos,
}

pub const CLUE_STEPS: [ClueStep; 5] = [
    ClueStep {
        hint: "Dig in the center of Millbrook Castle courtyard.",
        target: legacy(34, 107),
    },
    ClueStep {
        hint: "Dig beside the Fenwick Village willow trees.",
        target: legacy(20, 136),
    },
    ClueStep {
        hint: "Dig near the Ashford Square anvil.",
        target: legacy(84, 65),
    },
    ClueStep {
        hint: "Dig in the Raiders' Camp longhouse.",
        target: legacy(29, 60),
    },
    ClueStep {
        hint: "Dig near the Edgemere Bank booths.",
        target: legacy(33, 33),
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClueState {
    pub current_step_idx: usize,
    pub steps_remaining: u8,
}

impl Default for ClueState {
    fn default() -> Self {
        Self {
            current_step_idx: 0,
            steps_remaining: 2,
        }
    }
}

impl ClueState {
    /// Where the current clue says to dig.
    pub fn current_target(&self) -> TilePos {
        CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()].target
    }

    pub fn current_hint(&self) -> &'static str {
        CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()].hint
    }

    pub fn try_dig(&mut self, player_pos: TilePos, inv: &mut Inventory) -> String {
        if !inv.contains(ItemId::ClueScroll) {
            return "You dig a hole in the ground with your spade, but find nothing.".to_string();
        }
        let step = CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()];
        if player_pos.chebyshev_distance(step.target) <= 2 {
            if self.steps_remaining > 1 {
                self.steps_remaining -= 1;
                self.current_step_idx = (self.current_step_idx + 1) % CLUE_STEPS.len();
                format!(
                    "You found another Clue Scroll! New clue: {}",
                    self.current_hint()
                )
            } else {
                inv.remove_amount(ItemId::ClueScroll, 1);
                inv.add_or_overflow(ItemId::RewardCasket, 1);
                self.steps_remaining = 2;
                self.current_step_idx = (self.current_step_idx + 1) % CLUE_STEPS.len();
                "Congratulations! You dug up a Treasure Trail Reward Casket!".to_string()
            }
        } else {
            format!("Nothing interesting happens here. Clue hint: {}", step.hint)
        }
    }

    pub fn open_casket(inv: &mut Inventory) -> String {
        let roll = gen_range(0, 100);
        let reward = if roll < 25 {
            ItemId::StarmetalPlatebodyG
        } else if roll < 50 {
            ItemId::StarmetalPlatelegsG
        } else if roll < 75 {
            ItemId::StarmetalFullHelmG
        } else {
            ItemId::StarmetalScimitar
        };
        let coins = gen_range(1500, 6500);
        inv.add_or_overflow(reward, 1);
        inv.add_or_overflow(ItemId::Coins, coins);
        format!(
            "Treasure Trail Reward: 1x {} and {} coins!",
            reward.def().name,
            coins
        )
    }
}
