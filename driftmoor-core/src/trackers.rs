//! Session trackers like RuneLite's: loot by source with kill counts and value, and XP
//! gained per skill with rates and time to level.
//! https://github.com/runelite/runelite/wiki/Loot-Tracker
//! https://github.com/runelite/runelite/wiki/XP-Tracker

use crate::economy::TradingPost;
use crate::types::{ItemStack, Skill, SkillSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Game ticks in an hour (a tick is 0.6 s).
pub const TICKS_PER_HOUR: u64 = 6000;

/// Everything one kind of monster has dropped.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LootSource {
    pub name: String,
    pub kills: u32,
    pub items: Vec<ItemStack>,
}

impl LootSource {
    /// The items at Trading Post prices.
    pub fn value(&self) -> u64 {
        TradingPost::value_of(&self.items)
    }

    /// The items, most valuable stack first.
    pub fn by_value(&self) -> Vec<ItemStack> {
        let mut items = self.items.clone();
        items.sort_by_key(|s| std::cmp::Reverse(TradingPost::value_of(std::slice::from_ref(s))));
        items
    }
}

/// Drops recorded by source, the most recent source first. Saved with the game.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LootLog {
    pub sources: Vec<LootSource>,
}

impl LootLog {
    /// One kill of `name` and what it dropped.
    pub fn record(&mut self, name: &str, drops: &[ItemStack]) {
        let i = match self.sources.iter().position(|s| s.name == name) {
            Some(i) => i,
            None => {
                self.sources.push(LootSource {
                    name: name.to_string(),
                    ..Default::default()
                });
                self.sources.len() - 1
            }
        };
        let mut source = self.sources.remove(i);
        source.kills += 1;
        for d in drops {
            match source.items.iter_mut().find(|s| s.id == d.id) {
                Some(s) => s.amount = s.amount.saturating_add(d.amount),
                None => source.items.push(*d),
            }
        }
        self.sources.insert(0, source);
    }

    pub fn total_value(&self) -> u64 {
        self.sources.iter().map(LootSource::value).sum()
    }

    pub fn get(&self, name: &str) -> Option<&LootSource> {
        self.sources.iter().find(|s| s.name == name)
    }
}

/// One skill's progress this session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillTrack {
    pub start_xp: u32,
    pub xp: u32,
    /// The tick of the first gain: the rate is measured from there.
    pub since_tick: u64,
    /// The most recent single gain, for "actions left".
    pub last_gain: u32,
    pub last_tick: u64,
}

impl SkillTrack {
    pub fn gained(&self) -> u32 {
        self.xp - self.start_xp
    }

    /// XP per hour over the ticks since the first gain.
    pub fn xp_per_hour(&self, now: u64) -> u32 {
        let ticks = now.saturating_sub(self.since_tick).max(1);
        (self.gained() as u64 * TICKS_PER_HOUR / ticks) as u32
    }
}

/// XP gained per skill since the session began (or the last reset). Not saved.
#[derive(Debug, Clone, Default)]
pub struct XpTracker {
    known: BTreeMap<Skill, u32>,
    pub skills: BTreeMap<Skill, SkillTrack>,
}

impl XpTracker {
    /// Start over from the current XP.
    pub fn reset(&mut self, skills: &SkillSet) {
        self.skills.clear();
        self.known = Skill::ALL.iter().map(|&s| (s, skills.get_xp(s))).collect();
    }

    /// Notes every skill whose XP went up since the last call. XP that went down (a level
    /// set by hand) drops that skill's record.
    pub fn observe(&mut self, skills: &SkillSet, tick: u64) {
        for skill in Skill::ALL {
            let xp = skills.get_xp(skill);
            let before = *self.known.entry(skill).or_insert(xp);
            if xp < before {
                self.skills.remove(&skill);
            } else if xp > before {
                let t = self.skills.entry(skill).or_insert(SkillTrack {
                    start_xp: before,
                    xp: before,
                    since_tick: tick,
                    last_gain: 0,
                    last_tick: tick,
                });
                t.last_gain = xp - t.xp;
                t.xp = xp;
                t.last_tick = tick;
            }
            self.known.insert(skill, xp);
        }
    }

    /// Skills with gains, the most recently trained first.
    pub fn recent(&self) -> Vec<(Skill, SkillTrack)> {
        let mut v: Vec<_> = self.skills.iter().map(|(&s, &t)| (s, t)).collect();
        v.sort_by_key(|(_, t)| std::cmp::Reverse(t.last_tick));
        v
    }
}

/// XP to the next level, or None at 99.
pub fn xp_left(skills: &SkillSet, skill: Skill) -> Option<u32> {
    let lvl = skills.get_level(skill);
    (lvl < 99).then(|| SkillSet::xp_for_level(lvl + 1) - skills.get_xp(skill))
}

/// Actions to the next level at the last gain's size.
pub fn actions_left(xp_left: u32, last_gain: u32) -> Option<u32> {
    (last_gain > 0).then(|| xp_left.div_ceil(last_gain))
}

/// Seconds to the next level at this rate.
pub fn secs_to_level(xp_left: u32, xp_per_hour: u32) -> Option<u64> {
    (xp_per_hour > 0).then(|| (xp_left as u64 * 3600).div_ceil(xp_per_hour as u64))
}

/// "1:02:03" or "4:05".
pub fn clock(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ItemId;

    #[test]
    fn loot_merges_by_source_and_counts_kills() {
        let mut log = LootLog::default();
        let bones = ItemStack {
            id: ItemId::Bones,
            amount: 1,
            noted: false,
        };
        log.record("Goblin", &[bones]);
        log.record("Cow", &[]);
        log.record("Goblin", &[bones]);
        assert_eq!(log.sources[0].name, "Goblin", "most recent first");
        let g = log.get("Goblin").unwrap();
        assert_eq!((g.kills, g.items.len(), g.items[0].amount), (2, 1, 2));
        assert_eq!(log.get("Cow").unwrap().kills, 1);
    }

    #[test]
    fn xp_rates_and_time_to_level() {
        let mut skills = SkillSet::default();
        let mut t = XpTracker::default();
        t.reset(&skills);
        skills.add_xp(Skill::Woodcutting, 25);
        t.observe(&skills, 100);
        skills.add_xp(Skill::Woodcutting, 25);
        t.observe(&skills, 700);
        let w = t.skills[&Skill::Woodcutting];
        assert_eq!((w.gained(), w.last_gain), (50, 25));
        // 50 XP in 600 ticks (6 minutes) is 500 an hour.
        assert_eq!(w.xp_per_hour(700), 500);
        assert_eq!(actions_left(60, 25), Some(3));
        assert_eq!(secs_to_level(500, 500), Some(3600));
        assert_eq!(clock(3723), "1:02:03");
        assert_eq!(clock(245), "4:05");
        assert_eq!(t.recent()[0].0, Skill::Woodcutting);
    }
}
