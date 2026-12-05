//! Loadouts: named snapshots of what is worn and carried, saved at the bank. Showing one
//! filters the bank to its items and outlines pack slots that don't match; withdrawing one
//! takes out what is missing and wears the gear.
//! https://github.com/dillydill123/inventory-setups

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
}
