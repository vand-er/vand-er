//! Herblore and potions. A grimy sagewort is cleaned at Herblore 3 (2.5 XP); a clean one in a
//! vial of water makes an unfinished potion (no XP); a marsh beetle finishes it into a 3-dose
//! Attack potion (25 XP). Each dose raises Attack to 3 + 10% of its base level over the base,
//! and boosts wear off one level a minute. Doses go (3), (2), (1), then an empty vial.
//! https://oldschool.runescape.wiki/w/Attack_potion
//! https://oldschool.runescape.wiki/w/Guam_leaf
//! https://oldschool.runescape.wiki/w/Temporary_skill_boost

use crate::types::{ItemId, Skill};

pub const CLEAN_LEVEL: u32 = 3;
pub const CLEAN_XP_TENTHS: u32 = 25;
pub const ATTACK_POTION_LEVEL: u32 = 3;
pub const ATTACK_POTION_XP_TENTHS: u32 = 250;
/// Ticks between each level of a boost wearing off (one minute).
pub const RESTORE_TICKS: u32 = 100;
/// Ticks before another potion can be drunk.
pub const DRINK_DELAY: u8 = 3;

/// A drinkable potion: the skill it boosts, the boost for a base level, and what is left.
pub struct Dose {
    pub skill: Skill,
    pub boost: fn(u32) -> u32,
    pub next: ItemId,
}

fn attack_boost(base: u32) -> u32 {
    3 + base / 10
}

pub fn dose(id: ItemId) -> Option<Dose> {
    let next = match id {
        ItemId::AttackPotion => ItemId::AttackPotion2,
        ItemId::AttackPotion2 => ItemId::AttackPotion1,
        ItemId::AttackPotion1 => ItemId::Vial,
        _ => return None,
    };
    Some(Dose {
        skill: Skill::Attack,
        boost: attack_boost,
        next,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_boost_is_three_plus_ten_percent() {
        let d = dose(ItemId::AttackPotion).unwrap();
        assert_eq!((d.boost)(1), 3);
        assert_eq!((d.boost)(60), 9);
        assert_eq!((d.boost)(99), 12);
        assert_eq!(d.next, ItemId::AttackPotion2);
        assert_eq!(dose(ItemId::AttackPotion1).unwrap().next, ItemId::Vial);
        assert!(dose(ItemId::Vial).is_none());
    }
}
