//! Using one inventory item on another: what the pair makes, whichever is picked first.
//! https://oldschool.runescape.wiki/w/Choose_Option

use crate::rules::{firemaking, fletching};
use crate::types::ItemId;

/// What using two items together does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Combo {
    /// Fletching recipes (indexes into `fletching::RECIPES`) that use both items.
    Fletch(Vec<usize>),
    /// A tinderbox on these logs lights a fire.
    Light(ItemId),
    /// The pair is a step another skill handles by "using" this one of the two
    /// (herb into vial, beetle into mixture, needle on hide, hammer on plank).
    Use(ItemId),
    /// Nothing happens.
    Nothing,
}

/// Pairs that work by using the first item with the second carried.
const PAIRS: &[(ItemId, ItemId)] = &[
    (ItemId::CleanSagewort, ItemId::VialOfWater),
    (ItemId::SagewortPotionUnf, ItemId::MarshBeetle),
    (ItemId::Needle, ItemId::Cowhide),
    (ItemId::Hammer, ItemId::Plank),
];

/// What using `a` on `b` (or `b` on `a`) does.
pub fn combine(a: ItemId, b: ItemId) -> Combo {
    if a == b {
        return Combo::Nothing;
    }
    let fletch: Vec<usize> = (fletching::RECIPES.iter().enumerate())
        .filter(|(_, r)| r.involves(a) && r.involves(b))
        .map(|(i, _)| i)
        .collect();
    if !fletch.is_empty() {
        return Combo::Fletch(fletch);
    }
    for (tool, other) in [(a, b), (b, a)] {
        if tool == ItemId::Tinderbox && firemaking::logs(other).is_some() {
            return Combo::Light(other);
        }
    }
    for &(first, second) in PAIRS {
        if (a, b) == (first, second) || (b, a) == (first, second) {
            return Combo::Use(first);
        }
    }
    Combo::Nothing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_work_either_way_round() {
        let knife = combine(ItemId::Knife, ItemId::Logs);
        assert_eq!(knife, combine(ItemId::Logs, ItemId::Knife));
        let Combo::Fletch(r) = knife else {
            panic!("knife on logs fletches")
        };
        assert!(r.len() >= 2, "shafts and a bow");
        assert_eq!(
            combine(ItemId::Logs, ItemId::Tinderbox),
            Combo::Light(ItemId::Logs)
        );
        assert_eq!(
            combine(ItemId::VialOfWater, ItemId::CleanSagewort),
            Combo::Use(ItemId::CleanSagewort)
        );
        assert_eq!(
            combine(ItemId::Feather, ItemId::ArrowShaft),
            Combo::Fletch(vec![4])
        );
        assert_eq!(combine(ItemId::Logs, ItemId::Coins), Combo::Nothing);
        assert_eq!(combine(ItemId::Logs, ItemId::Logs), Combo::Nothing);
    }
}
