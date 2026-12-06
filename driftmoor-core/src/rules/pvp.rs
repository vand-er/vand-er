//! Blightlands player-vs-player: two fighters may only attack each other while their combat
//! levels are within the Blightlands level of each other, so the gap allowed grows the
//! deeper they go. Each side's own level counts, so the shallower of the two decides.
//! https://oldschool.runescape.wiki/w/Wilderness#Wilderness_levels

/// Whether fighters of combat levels `a` and `b`, standing at Blightlands levels `level_a`
/// and `level_b`, are in range to fight. Level 0 (outside the Blightlands) never is.
pub fn in_combat_range(a: u32, level_a: u32, b: u32, level_b: u32) -> bool {
    let level = level_a.min(level_b);
    level > 0 && a.abs_diff(b) <= level
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_allowed_is_the_shallower_blightlands_level() {
        assert!(in_combat_range(50, 10, 60, 10));
        assert!(!in_combat_range(50, 9, 60, 30));
        assert!(!in_combat_range(50, 30, 61, 10));
        assert!(in_combat_range(90, 1, 90, 1));
        assert!(!in_combat_range(90, 0, 90, 5));
    }
}
