//! Poison: a severity that ticks down by 1 with each hit, one hit every 30 ticks, each hit
//! dealing ⌊(severity + 4) / 5⌋. So the damage drops by 1 every 5 hits, and poison starting
//! at N damage lasts 5N hits. It can kill.
//! https://oldschool.runescape.wiki/w/Poison

use serde::{Deserialize, Serialize};

/// Ticks between poison hits.
pub const POISON_INTERVAL: u32 = 30;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poison {
    pub severity: u32,
    /// Ticks since the last hit (or since being poisoned).
    pub timer: u32,
}

impl Poison {
    pub fn is_active(&self) -> bool {
        self.severity > 0
    }

    /// The damage of the next hit.
    pub fn damage(&self) -> u32 {
        self.severity.div_ceil(5)
    }

    /// Poisons with a source whose first hit deals `damage`. A weaker poison never replaces
    /// a stronger one; becoming poisoned starts the timer.
    pub fn inflict(&mut self, damage: u32) {
        let severity = damage * 5;
        if severity <= self.severity {
            return;
        }
        if !self.is_active() {
            self.timer = 0;
        }
        self.severity = severity;
    }

    pub fn cure(&mut self) {
        *self = Poison::default();
    }

    /// One game tick. Returns the damage when a hit is due.
    pub fn tick(&mut self) -> Option<u32> {
        if !self.is_active() {
            return None;
        }
        self.timer += 1;
        if self.timer < POISON_INTERVAL {
            return None;
        }
        self.timer = 0;
        let dmg = self.damage();
        self.severity -= 1;
        Some(dmg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every hit of a poison, with the tick it lands on.
    fn run(mut p: Poison) -> Vec<(u32, u32)> {
        let mut hits = Vec::new();
        for t in 1..=5000 {
            if let Some(d) = p.tick() {
                hits.push((t, d));
            }
        }
        hits
    }

    #[test]
    fn the_wiki_example_severity_30() {
        // Severity 30: 6 damage five times, then 5, ... 105 damage over 900 ticks.
        let hits = run(Poison {
            severity: 30,
            timer: 0,
        });
        assert_eq!(hits.len(), 30);
        assert_eq!(hits.iter().map(|h| h.1).sum::<u32>(), 105);
        assert_eq!(hits.last().unwrap().0, 900);
        let first: Vec<u32> = hits.iter().take(6).map(|h| h.1).collect();
        assert_eq!(first, vec![6, 6, 6, 6, 6, 5]);
    }

    #[test]
    fn hits_come_every_30_ticks() {
        let mut p = Poison::default();
        p.inflict(3);
        let hits = run(p);
        assert_eq!(hits[0], (30, 3));
        assert_eq!(hits[1].0, 60);
        assert_eq!(hits.len(), 15, "starting at 3 lasts 15 hits");
    }

    #[test]
    fn a_weaker_poison_does_not_replace_a_stronger_one() {
        let mut p = Poison::default();
        p.inflict(6);
        p.inflict(3);
        assert_eq!(p.damage(), 6);
    }
}
