use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, Skill, SkillSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RandomEventKind {
    Genie,
    TravellingBaker,
    TipsyMiner,
}

/// A visitor stays this long (about a minute) unless talked to or dismissed.
pub const VISIT_TICKS: u64 = 100;

impl RandomEventKind {
    /// What the visitor says when they turn up.
    pub fn greeting(self) -> &'static str {
        match self {
            RandomEventKind::Genie => "Psst! I have something for you.",
            RandomEventKind::TravellingBaker => "Fresh bread! Free for you!",
            RandomEventKind::TipsyMiner => "Oy matey! Got a minute?",
        }
    }

    /// Talking to the visitor: their gift, or None (and nothing taken) with no room for it.
    pub fn gift(self, inv: &mut Inventory) -> Option<String> {
        let items: &[ItemId] = match self {
            RandomEventKind::Genie => &[ItemId::GenieLamp],
            RandomEventKind::TravellingBaker => &[ItemId::Baguette],
            RandomEventKind::TipsyMiner => &[ItemId::Kebab, ItemId::Beer],
        };
        if inv.free_slots() < items.len() {
            return None;
        }
        for &id in items {
            inv.add_or_overflow(id, 1);
        }
        Some(
            match self {
                RandomEventKind::Genie => "The genie hands you a lamp and vanishes.",
                RandomEventKind::TravellingBaker => {
                    "The baker hands you a fresh baguette and goes on her way."
                }
                RandomEventKind::TipsyMiner => {
                    "The miner gives you a kebab and a beer, and stumbles off."
                }
            }
            .to_string(),
        )
    }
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
    /// One tick of the event clock. Returns the visitor due to turn up beside the player.
    pub fn tick(&mut self, in_safe_zone: bool) -> Option<RandomEventKind> {
        if !in_safe_zone {
            return None;
        }
        if self.ticks_until_next_roll > 0 {
            self.ticks_until_next_roll -= 1;
            return None;
        }
        self.ticks_until_next_roll = gen_range(EVENT_GAP_MIN, EVENT_GAP_MAX + 1);
        Some(match gen_range(0, 3) {
            0 => RandomEventKind::Genie,
            1 => RandomEventKind::TravellingBaker,
            _ => RandomEventKind::TipsyMiner,
        })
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
