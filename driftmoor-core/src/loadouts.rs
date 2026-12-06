//! Loadouts: named snapshots of what is worn and carried, saved at the bank. Showing one
//! filters the bank to its items, outlines pack slots that don't match and lists what is
//! missing. Items are then withdrawn and worn by hand: OSRS has bank tags and tag layouts,
//! not one-click presets that withdraw and equip (that is RS3).
//! https://oldschool.runescape.wiki/w/Bank (17 June 2026: bank tags)

use crate::items::{Equipment, Inventory};
use crate::types::{ItemId, ItemStack};
use serde::{Deserialize, Serialize};

/// The most loadouts kept.
pub const MAX_LOADOUTS: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loadout {
    pub name: String,
    /// Worn items.
    pub worn: Vec<ItemStack>,
    /// The pack, slot by slot.
    pub pack: Vec<Option<ItemStack>>,
}

impl Loadout {
    /// What is worn and carried now.
    pub fn capture(name: String, equipment: &Equipment, inv: &Inventory) -> Self {
        Self {
            name,
            worn: equipment.worn.values().copied().collect(),
            pack: inv.slots.to_vec(),
        }
    }

    /// Whether an item is part of it (worn or carried).
    pub fn has(&self, id: ItemId) -> bool {
        self.worn.iter().any(|s| s.id == id) || self.pack.iter().flatten().any(|s| s.id == id)
    }

    /// Pack slots holding something other than the loadout's item for that slot.
    pub fn mismatched(&self, inv: &Inventory) -> Vec<usize> {
        (0..inv.slots.len())
            .filter(|&k| {
                let want = self.pack.get(k).copied().flatten().map(|s| s.id);
                inv.slots[k].map(|s| s.id) != want
            })
            .collect()
    }

    /// The loadout's items that are neither worn, carried nor in `bank`, in loadout order,
    /// each named once: what the bank view says is missing.
    pub fn missing(
        &self,
        bank: &[ItemStack],
        equipment: &Equipment,
        inv: &Inventory,
    ) -> Vec<ItemId> {
        let mut out: Vec<ItemId> = Vec::new();
        let wanted = self.worn.iter().chain(self.pack.iter().flatten());
        for s in wanted {
            let here = bank.iter().any(|b| b.id == s.id && b.amount > 0)
                || equipment.worn.values().any(|w| w.id == s.id)
                || inv.slots.iter().flatten().any(|c| c.id == s.id);
            if !here && !out.contains(&s.id) {
                out.push(s.id);
            }
        }
        out
    }
}

/// A free "Loadout N" name.
pub fn next_name(list: &[Loadout]) -> String {
    (1..)
        .map(|n| format!("Loadout {n}"))
        .find(|n| list.iter().all(|l| &l.name != n))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EquipSlot;

    #[test]
    fn a_loadout_notices_moved_items() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Shrimps, 1);
        inv.add(ItemId::Logs, 1);
        let mut eq = Equipment::default();
        eq.worn.insert(
            EquipSlot::Weapon,
            ItemStack {
                id: ItemId::BronzeSword,
                amount: 1,
                noted: false,
            },
        );
        let l = Loadout::capture(next_name(&[]), &eq, &inv);
        assert_eq!(l.name, "Loadout 1");
        assert!(l.has(ItemId::BronzeSword) && l.has(ItemId::Logs) && !l.has(ItemId::Coins));
        assert!(l.mismatched(&inv).is_empty());
        inv.slots.swap(0, 1);
        assert_eq!(l.mismatched(&inv), vec![0, 1]);
        assert_eq!(next_name(&[l]), "Loadout 2");
    }

    #[test]
    fn a_loadout_lists_what_is_nowhere() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Shrimps, 1);
        inv.add(ItemId::Logs, 1);
        let mut eq = Equipment::default();
        let sword = ItemStack {
            id: ItemId::BronzeSword,
            amount: 1,
            noted: false,
        };
        eq.worn.insert(EquipSlot::Weapon, sword);
        let l = Loadout::capture(next_name(&[]), &eq, &inv);
        assert!(l.missing(&[], &eq, &inv).is_empty());
        // The sword went into the bank, the logs were dropped: only the logs are missing.
        let bank = vec![sword];
        eq.worn.clear();
        inv.slots[1] = None;
        assert_eq!(l.missing(&bank, &eq, &inv), vec![ItemId::Logs]);
        // An empty placeholder line doesn't count as having it.
        let bank = vec![ItemStack { amount: 0, ..sword }];
        assert_eq!(
            l.missing(&bank, &eq, &inv),
            vec![ItemId::BronzeSword, ItemId::Logs]
        );
    }
}
