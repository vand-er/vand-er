use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClueStep {
    pub hint: &'static str,
    /// The named anchor of the spot to dig (see `anchors`).
    pub spot: &'static str,
}

impl ClueStep {
    /// Where to dig.
    pub fn target(&self) -> TilePos {
        crate::anchors::anchor(self.spot)
    }
}

pub const CLUE_STEPS: [ClueStep; 5] = [
    ClueStep {
        hint: "Dig in the center of Millbrook Castle courtyard.",
        spot: "Millbrook courtyard dig spot",
    },
    ClueStep {
        hint: "Dig beside the Fenwick Village willow trees.",
        spot: "Fenwick willows dig spot",
    },
    ClueStep {
        hint: "Dig near the Ashford Square anvil.",
        spot: "Ashford anvil dig spot",
    },
    ClueStep {
        hint: "Dig in the Raiders' Camp longhouse.",
        spot: "Raiders' camp longhouse dig spot",
    },
    ClueStep {
        hint: "Dig near the Edgemere Bank booths.",
        spot: "Edgemere bank dig spot",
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
        CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()].target()
    }

    pub fn current_hint(&self) -> &'static str {
        CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()].hint
    }

    pub fn try_dig(&mut self, player_pos: TilePos, inv: &mut Inventory) -> String {
        if !inv.contains(ItemId::ClueScroll) {
            return "You dig a hole in the ground with your spade, but find nothing.".to_string();
        }
        let step = CLUE_STEPS[self.current_step_idx % CLUE_STEPS.len()];
        if player_pos.chebyshev_distance(step.target()) <= 2 {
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
