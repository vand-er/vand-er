//! Bank tabs: up to nine numbered tabs to sort the bank into. An item keeps its tab even
//! while none is banked, so a deposit goes back where it came from. The All view shows
//! untabbed items first, then each tab in order.
//! https://oldschool.runescape.wiki/w/Bank#Tabs

use crate::types::{ItemId, ItemStack};
use serde::{Deserialize, Serialize};

/// The most tabs a bank has (besides All).
pub const MAX_TABS: u8 = 9;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BankTabs {
    /// Items in a tab (1..=MAX_TABS); the rest are untabbed.
    pub items: Vec<(ItemId, u8)>,
}

impl BankTabs {
    /// The tab an item is in (0 for none).
    pub fn tab_of(&self, id: ItemId) -> u8 {
        self.items.iter().find(|t| t.0 == id).map_or(0, |t| t.1)
    }

    /// Puts an item in tab `tab` (0 takes it out of its tab).
    pub fn set(&mut self, id: ItemId, tab: u8) {
        self.items.retain(|t| t.0 != id);
        if (1..=MAX_TABS).contains(&tab) {
            self.items.push((id, tab));
        }
    }

    /// The tabs that hold at least one bank line, in order.
    pub fn used(&self, bank: &[ItemStack]) -> Vec<u8> {
        let mut tabs: Vec<u8> = bank
            .iter()
            .map(|l| self.tab_of(l.id))
            .filter(|&t| t > 0)
            .collect();
        tabs.sort_unstable();
        tabs.dedup();
        tabs
    }

    /// The first free tab number, for "New tab" (None when all nine are used).
    pub fn next_free(&self, bank: &[ItemStack]) -> Option<u8> {
        let used = self.used(bank);
        (1..=MAX_TABS).find(|t| !used.contains(t))
    }

    /// The bank lines shown on tab `tab` (0 is All), by bank index.
    pub fn view(&self, bank: &[ItemStack], tab: u8) -> Vec<usize> {
        let mut lines: Vec<usize> = (0..bank.len())
            .filter(|&i| tab == 0 || self.tab_of(bank[i].id) == tab)
            .collect();
        if tab == 0 {
            lines.sort_by_key(|&i| self.tab_of(bank[i].id));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_shows_only_its_items_and_all_shows_untabbed_first() {
        let line = |id| ItemStack {
            id,
            amount: 1,
            noted: false,
        };
        let bank = [
            line(ItemId::Logs),
            line(ItemId::Coins),
            line(ItemId::OakLogs),
            line(ItemId::Shrimps),
            line(ItemId::Wool),
        ];
        let mut t = BankTabs::default();
        for id in [ItemId::Logs, ItemId::OakLogs, ItemId::Wool] {
            t.set(id, 2);
        }
        t.set(ItemId::Shrimps, 1);
        assert_eq!(t.view(&bank, 2), vec![0, 2, 4]);
        assert_eq!(t.view(&bank, 0), vec![1, 3, 0, 2, 4]);
        assert_eq!(t.used(&bank), vec![1, 2]);
        assert_eq!(t.next_free(&bank), Some(3));
        t.set(ItemId::Shrimps, 0);
        assert_eq!(t.tab_of(ItemId::Shrimps), 0);
        assert_eq!(t.next_free(&bank), Some(1));
    }
}
