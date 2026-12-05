//! When trees fall and rocks empty, and how long they take to come back.
//! A regular tree falls after one log. Oaks and willows run a timer while anyone cuts them
//! and fall on the first log after it runs out. A rock empties on every ore.
//! https://oldschool.runescape.wiki/w/Woodcutting
//! https://oldschool.runescape.wiki/w/Copper_rocks
//! https://oldschool.runescape.wiki/w/Coal_rocks

use crate::rng::gen_range;
use crate::world::ObjectKind;

/// Ticks of cutting an oak or willow lasts before its next log fells it.
pub fn tree_timer(kind: ObjectKind) -> Option<u32> {
    match kind {
        ObjectKind::OakTree => Some(45),
        ObjectKind::WillowTree => Some(50),
        _ => None,
    }
}

/// Whether the log just cut fells the tree, given how long it has been cut for.
pub fn log_fells_tree(kind: ObjectKind, cut_ticks: u32) -> bool {
    tree_timer(kind).is_none_or(|t| cut_ticks >= t)
}

/// Ticks before a fallen tree or an emptied rock is back.
pub fn respawn_ticks(kind: ObjectKind) -> u32 {
    match kind {
        // 36-60 seconds.
        ObjectKind::Tree => gen_range(60, 101),
        ObjectKind::OakTree | ObjectKind::WillowTree => 14,
        ObjectKind::CopperRock | ObjectKind::TinRock => 4,
        ObjectKind::IronRock => 9,
        ObjectKind::CoalRock => 50,
        _ => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_trees_fall_at_once_and_oaks_last() {
        assert!(log_fells_tree(ObjectKind::Tree, 0));
        assert!(!log_fells_tree(ObjectKind::OakTree, 44));
        assert!(log_fells_tree(ObjectKind::OakTree, 45));
        assert!(!log_fells_tree(ObjectKind::WillowTree, 45));
    }

    #[test]
    fn rocks_follow_their_ore() {
        assert_eq!(respawn_ticks(ObjectKind::CopperRock), 4);
        assert_eq!(respawn_ticks(ObjectKind::IronRock), 9);
        assert_eq!(respawn_ticks(ObjectKind::CoalRock), 50);
        for _ in 0..50 {
            assert!((60..=100).contains(&respawn_ticks(ObjectKind::Tree)));
        }
    }
}
