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

    /// A lamp gives 10 XP per level of the skill the player picks.
    /// https://oldschool.runescape.wiki/w/Lamp
    pub fn rub_genie_lamp(skills: &SkillSet, skill: Skill) -> (u32, String) {
        let xp = skills.get_level(skill) * 10;
        (
            xp,
            format!("You rub the lamp and gain {} {} XP!", xp, skill.name()),
        )
    }
}
