use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, Skill, SkillSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomEventKind {
    Genie,
    TravellingBaker,
    TipsyMiner,
}

/// Random events come 1 to 2 hours of play apart, as in OSRS.
/// https://oldschool.runescape.wiki/w/Random_events
pub const EVENT_GAP_MIN: u32 = 6000;
pub const EVENT_GAP_MAX: u32 = 12000;

pub struct RandomEventManager {
    pub ticks_until_next_roll: u32,
}

impl Default for RandomEventManager {
    fn default() -> Self {
        Self {
            // The first one an hour into play.
            ticks_until_next_roll: EVENT_GAP_MIN,
        }
    }
}

impl RandomEventManager {
    pub fn tick(&mut self, in_safe_zone: bool, inv: &mut Inventory) -> Option<String> {
        if !in_safe_zone {
            return None;
        }
        if self.ticks_until_next_roll > 0 {
            self.ticks_until_next_roll -= 1;
            return None;
        }
        self.ticks_until_next_roll = gen_range(EVENT_GAP_MIN, EVENT_GAP_MAX + 1);

        let kind = match gen_range(0, 3) {
            0 => RandomEventKind::Genie,
            1 => RandomEventKind::TravellingBaker,
            _ => RandomEventKind::TipsyMiner,
        };

        match kind {
            RandomEventKind::Genie => {
                if inv.add(ItemId::GenieLamp, 1) {
                    Some("Random Event - Genie: A mysterious Genie appears and hands you an Antique XP Lamp!".to_string())
                } else {
                    None
                }
            }
            RandomEventKind::TravellingBaker => {
                if inv.add(ItemId::Baguette, 1) {
                    Some(
                        "Random Event - Travelling Baker: 'Here, have a fresh Baguette on the house!'"
                            .to_string(),
                    )
                } else {
                    None
                }
            }
            RandomEventKind::TipsyMiner => {
                inv.add_or_overflow(ItemId::Kebab, 1);
                inv.add_or_overflow(ItemId::Beer, 1);
                Some("Random Event - Tipsy Miner: 'Oy matey! Have a Kebab and a Beer!'".to_string())
            }
        }
    }

    /// Rubbing a Genie Lamp grants `10 * current_level` XP in the player's lowest skill (authentic formula).
    pub fn rub_genie_lamp(skills: &mut SkillSet) -> (Skill, u32, String) {
        let lowest_skill = Skill::ALL
            .iter()
            .copied()
            .min_by_key(|&s| skills.get_xp(s))
            .unwrap_or(Skill::Slayer);
        let lvl = skills.get_level(lowest_skill);
        let xp_reward = lvl * 10;
        (
            lowest_skill,
            xp_reward,
            format!(
                "You rub the Genie's lamp and gain {} {} XP!",
                xp_reward,
                lowest_skill.name()
            ),
        )
    }
}
