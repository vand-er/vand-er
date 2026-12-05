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

/// Pairs that work by using the first item with the second carried, and what they make
/// (hammering a plank is practice that makes nothing, so it has no Make-X menu).
const PAIRS: &[(ItemId, ItemId, Option<ItemId>)] = &[
    (
        ItemId::CleanSagewort,
        ItemId::VialOfWater,
        Some(ItemId::SagewortPotionUnf),
    ),
    (
        ItemId::SagewortPotionUnf,
        ItemId::MarshBeetle,
        Some(ItemId::AttackPotion),
    ),
    (ItemId::Needle, ItemId::Cowhide, Some(ItemId::LeatherBody)),
    (ItemId::Hammer, ItemId::Plank, None),
];

/// For an item that starts a pair with a product: the other item and the product.
pub fn pair(first: ItemId) -> Option<(ItemId, ItemId)> {
    PAIRS
        .iter()
        .find(|p| p.0 == first)
        .and_then(|&(_, second, product)| Some((second, product?)))
}

/// Tools are kept when used (the needle, the hammer).
pub fn is_tool(id: ItemId) -> bool {
    matches!(id, ItemId::Needle | ItemId::Hammer)
}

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
    for &(first, second, _) in PAIRS {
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
