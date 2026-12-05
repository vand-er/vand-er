//! Items kept on death, the grave, and what reclaiming costs.
//! https://oldschool.runescape.wiki/w/Items_Kept_on_Death
//! https://oldschool.runescape.wiki/w/Grave
//! https://oldschool.runescape.wiki/w/Death%27s_Office

use crate::types::{ItemStack, TilePos};
use serde::{Deserialize, Serialize};

/// Where a player's lost items wait after a death outside the Blightlands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub pos: TilePos,
    pub items: Vec<ItemStack>,
    /// Ticks until the items go to storage.
    pub ticks_left: u32,
}

/// Adds `stack` to `items`, joining a stack of the same item.
pub fn merge_into(items: &mut Vec<ItemStack>, stack: ItemStack) {
    match items
        .iter_mut()
        .find(|s| s.id == stack.id && s.noted == stack.noted)
    {
        Some(s) => s.amount += stack.amount,
        None => items.push(stack),
    }
}

/// An unskulled player keeps their 3 most valuable items.
pub const ITEMS_KEPT: usize = 3;

/// The death plays on the spot for this many ticks before the player respawns.
pub const DYING_TICKS: u8 = 4;

/// A grave waits 15 minutes (1500 ticks) for its owner, then its items go to storage.
pub const GRAVE_TICKS: u32 = 1500;

/// Items worth this much or more cost a fee to reclaim.
const FEE_THRESHOLD: u32 = 100_000;

/// Total grave fees never pass this.
const GRAVE_FEE_CAP: u64 = 500_000;

/// How many units of each stack are kept, given `keep` free picks. The most valuable
/// single items win; a stack counts one unit per item, so a valuable stack gives up only
/// as many units as there are picks. Ties go to the earlier stack.
pub fn kept_counts(
    stacks: &[ItemStack],
    keep: usize,
    value: impl Fn(&ItemStack) -> u32,
) -> Vec<u32> {
    let mut order: Vec<usize> = (0..stacks.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(value(&stacks[i])));
    let mut left = keep as u32;
    let mut kept = vec![0; stacks.len()];
    for i in order {
        let take = stacks[i].amount.min(left);
        kept[i] = take;
        left -= take;
    }
    kept
}

/// Grave fee for one item: free under 100k, then 1k, 10k or 100k by value.
fn grave_fee_each(value: u32) -> u64 {
    match value {
        v if v < FEE_THRESHOLD => 0,
        v if v < 1_000_000 => 1_000,
        v if v < 10_000_000 => 10_000,
        _ => 100_000,
    }
}

/// What it costs to take these items out of a grave, capped at 500k in total.
pub fn grave_fee(items: &[ItemStack], value: impl Fn(&ItemStack) -> u32) -> u32 {
    let total: u64 = items
        .iter()
        .map(|s| grave_fee_each(value(s)) * s.amount as u64)
        .sum();
    total.min(GRAVE_FEE_CAP) as u32
}

/// What it costs to collect items from storage once the grave is gone: 5% of the value of
/// every item worth 100k or more.
pub fn storage_fee(items: &[ItemStack], value: impl Fn(&ItemStack) -> u32) -> u32 {
    let total: u64 = items
        .iter()
        .filter(|s| value(s) >= FEE_THRESHOLD)
        .map(|s| value(s) as u64 * s.amount as u64 * 5 / 100)
        .sum();
    total.min(u32::MAX as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ItemId;

    fn stack(id: ItemId, amount: u32) -> ItemStack {
        ItemStack {
            id,
            amount,
            noted: false,
        }
    }

    /// Value by position in a fixed price list, so the tests don't hang on item tables.
    fn priced(prices: &'static [(ItemId, u32)]) -> impl Fn(&ItemStack) -> u32 {
        move |s| prices.iter().find(|(id, _)| *id == s.id).map_or(0, |p| p.1)
    }

    #[test]
    fn keeps_the_three_most_valuable() {
        let items = [
            stack(ItemId::Bones, 1),
            stack(ItemId::BronzeAxe, 1),
            stack(ItemId::Logs, 1),
            stack(ItemId::BronzePickaxe, 1),
            stack(ItemId::Shrimps, 1),
        ];
        let v = priced(&[
            (ItemId::Bones, 1),
            (ItemId::BronzeAxe, 50),
            (ItemId::Logs, 5),
            (ItemId::BronzePickaxe, 40),
            (ItemId::Shrimps, 10),
        ]);
        assert_eq!(kept_counts(&items, ITEMS_KEPT, v), vec![0, 1, 0, 1, 1]);
    }

    #[test]
    fn a_valuable_stack_gives_up_one_unit_per_pick() {
        let items = [stack(ItemId::Coins, 1000), stack(ItemId::Logs, 1)];
        let v = priced(&[(ItemId::Coins, 100), (ItemId::Logs, 1)]);
        assert_eq!(kept_counts(&items, ITEMS_KEPT, v), vec![3, 0]);
    }

    #[test]
    fn grave_fees_follow_the_tiers_and_cap() {
        let v = priced(&[
            (ItemId::Logs, 99_999),
            (ItemId::Bones, 100_000),
            (ItemId::Shrimps, 1_000_000),
            (ItemId::Coins, 10_000_000),
        ]);
        assert_eq!(grave_fee(&[stack(ItemId::Logs, 5)], &v), 0);
        assert_eq!(grave_fee(&[stack(ItemId::Bones, 2)], &v), 2_000);
        assert_eq!(grave_fee(&[stack(ItemId::Shrimps, 1)], &v), 10_000);
        assert_eq!(grave_fee(&[stack(ItemId::Coins, 1)], &v), 100_000);
        assert_eq!(grave_fee(&[stack(ItemId::Coins, 9)], &v), 500_000);
    }

    #[test]
    fn storage_charges_five_percent_over_100k() {
        let v = priced(&[(ItemId::Logs, 99_999), (ItemId::Bones, 200_000)]);
        let items = [stack(ItemId::Logs, 1), stack(ItemId::Bones, 2)];
        assert_eq!(storage_fee(&items, v), 20_000);
    }
}
