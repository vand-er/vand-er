//! Single-way combat: outside a multicombat area, only one attacker fights the player at a
//! time. A fight holds the player for a few ticks after the last blow, so a second monster
//! has to wait until the first one stops.
//! https://oldschool.runescape.wiki/w/Single-way_combat
//! https://oldschool.runescape.wiki/w/Multicombat_area

use crate::types::TilePos;

/// Ticks a fight holds the player after the last attack, in either direction.
pub const COMBAT_TICKS: u64 = 8;

/// The few places where any number of monsters can fight the player at once: the Ember Pits
/// and the Warlord's throne room.
pub fn is_multi(pos: TilePos) -> bool {
    pos.chebyshev_distance(crate::pvm::ember_pit_arena()) <= 8 || crate::keep::in_throne_room(pos)
}

/// Whether `attacker` may fight someone whose last fight was with `last` (and when), on
/// tick `now`, at `pos`.
pub fn may_attack<T: PartialEq>(
    pos: TilePos,
    last: Option<&(T, u64)>,
    attacker: &T,
    now: u64,
) -> bool {
    is_multi(pos)
        || match last {
            Some((who, at)) => who == attacker || now >= at + COMBAT_TICKS,
            None => true,
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_attacker_at_a_time_outside_multi() {
        let field = TilePos::new(40, 40);
        let last = Some((1usize, 100u64));
        assert!(may_attack(field, last.as_ref(), &1, 101));
        assert!(!may_attack(field, last.as_ref(), &2, 101));
        assert!(may_attack(field, last.as_ref(), &2, 100 + COMBAT_TICKS));
        assert!(may_attack(
            crate::pvm::ember_pit_arena(),
            last.as_ref(),
            &2,
            101
        ));
        assert!(may_attack::<usize>(field, None, &2, 0));
    }
}
