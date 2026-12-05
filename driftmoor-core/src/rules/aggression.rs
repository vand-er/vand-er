//! Who aggressive monsters go for. A monster ignores a player whose combat level is more
//! than twice its own, and every ordinary monster grows tolerant after the player has
//! spent 10 minutes in the same area.
//! https://oldschool.runescape.wiki/w/Aggressiveness
//! https://oldschool.runescape.wiki/w/Tolerance

use crate::types::TilePos;

/// 10 minutes.
pub const TOLERANCE_TICKS: u32 = 1000;

/// A tolerance region reaches this far each way from its centre (21x21 tiles).
pub const REGION_RADIUS: i32 = 10;

/// A monster's max range: how far from its spawn point it may stand and fight.
/// https://oldschool.runescape.wiki/w/Retreat
pub const MAX_RANGE: i32 = 7;

/// The aggression range: a monster only picks a fight with a player standing within its max
/// range plus its attack reach of its spawn point (not of wherever it has wandered).
/// https://oldschool.runescape.wiki/w/Aggressiveness#Aggression_range
pub fn in_aggression_range(spawn: TilePos, player: TilePos, attack_reach: i32) -> bool {
    spawn.chebyshev_distance(player) <= MAX_RANGE + attack_reach
}

/// Whether a level-gated monster of `npc_level` attacks a player of `player_level`.
pub fn attacks_level(player_level: u32, npc_level: u32) -> bool {
    player_level <= npc_level * 2
}

/// The player's two tolerance regions and the time spent inside them. Stepping out of both
/// starts over with new regions, and the monsters there are aggressive again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tolerance {
    regions: Option<[TilePos; 2]>,
    ticks: u32,
}

impl Tolerance {
    /// One tick with the player at `pos`, having been at `prev` the tick before.
    pub fn tick(&mut self, pos: TilePos, prev: TilePos) {
        let inside = self
            .regions
            .is_some_and(|r| r.iter().any(|c| c.chebyshev_distance(pos) <= REGION_RADIUS));
        if inside {
            self.ticks = self.ticks.saturating_add(1);
        } else {
            // A new region round the player, and one round where they came in from.
            self.regions = Some([pos, prev]);
            self.ticks = 0;
        }
    }

    pub fn tolerant(&self) -> bool {
        self.ticks >= TOLERANCE_TICKS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggression_range_is_from_the_spawn() {
        let spawn = TilePos::new(100, 100);
        assert!(in_aggression_range(spawn, TilePos::new(108, 100), 1));
        assert!(!in_aggression_range(spawn, TilePos::new(109, 100), 1));
        assert!(in_aggression_range(spawn, TilePos::new(114, 100), 7));
    }

    #[test]
    fn the_level_gate_is_twice_the_monster_level() {
        // The wiki's hobgoblin: level 28 attacks a 51 and ignores a 57.
        assert!(attacks_level(51, 28));
        assert!(attacks_level(56, 28));
        assert!(!attacks_level(57, 28));
    }

    #[test]
    fn tolerant_after_ten_minutes_in_the_area() {
        let home = TilePos::new(100, 100);
        let mut t = Tolerance::default();
        for i in 0..=TOLERANCE_TICKS {
            // Pace about inside the region.
            let p = TilePos::new(100 + (i % 8) as i32, 100);
            t.tick(p, p);
        }
        assert!(t.tolerant());
        // Leaving both regions resets it.
        let away = TilePos::new(home.x + 30, home.y);
        t.tick(away, away);
        assert!(!t.tolerant());
    }

    #[test]
    fn stepping_just_outside_one_region_keeps_the_time() {
        let mut t = Tolerance::default();
        t.tick(TilePos::new(100, 100), TilePos::new(95, 100));
        for _ in 0..TOLERANCE_TICKS {
            t.tick(TilePos::new(100, 100), TilePos::new(100, 100));
        }
        // 12 west of the first centre is still inside the one round (95, 100).
        t.tick(TilePos::new(88, 100), TilePos::new(89, 100));
        assert!(t.tolerant());
    }
}
