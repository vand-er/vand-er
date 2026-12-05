//! The bank window: deposit and withdraw. A bank line can be a placeholder (amount 0):
//! it keeps the item's slot, and the next deposit of that item fills it.
//! https://oldschool.runescape.wiki/w/Bank#Placeholders

use crate::GameState;
use crate::assets::anim::Act;
use crate::types::{INVENTORY_SIZE, ItemStack};

impl GameState {
    /// Deposits up to `amount` of the item in slot `idx`, from every slot that holds it.
    pub(super) fn deposit_slot(&mut self, idx: usize, amount: u32) {
        self.action.keep(Act::Bank, None, 3);
        let Some(id) = self
            .inventory
            .slots
            .get(idx)
            .copied()
            .flatten()
            .map(|s| s.id)
        else {
            return;
        };
        let amount = amount.min(self.inventory.count(id));
        if amount > 0 && self.inventory.remove_amount(id, amount) {
            self.add_to_bank(ItemStack { id, amount });
        }
    }

    pub(super) fn deposit_all(&mut self) {
        self.action.keep(Act::Bank, None, 3);
        for idx in 0..INVENTORY_SIZE {
            if let Some(stack) = self.inventory.slots[idx].take() {
                self.add_to_bank(stack);
            }
        }
    }

    /// Deposit worn items: everything equipped goes straight into the bank.
    /// https://oldschool.runescape.wiki/w/Bank#Interface
    pub(super) fn deposit_worn(&mut self) {
        self.action.keep(Act::Bank, None, 3);
        let worn = std::mem::take(&mut self.equipment.worn);
        if worn.is_empty() {
            self.log_game("You aren't wearing anything.");
        }
        for (_, stack) in worn {
            self.add_to_bank(stack);
        }
    }

    /// Every item stacks in the bank, so a deposit joins any existing stack (or placeholder)
    /// of that item.
    pub(crate) fn add_to_bank(&mut self, stack: ItemStack) {
        if let Some(existing) = self.bank.iter_mut().find(|b| b.id == stack.id) {
            existing.amount += stack.amount;
        } else {
            self.bank.push(stack);
        }
    }

    /// Withdraws up to `amount` of bank line `bidx`: as many as there are and as fit. When
    /// the line empties it stays as a placeholder if `placeholder`.
    pub(super) fn withdraw(&mut self, bidx: usize, amount: u32, placeholder: bool) {
        self.action.keep(Act::Bank, None, 3);
        let Some(line) = self.bank.get(bidx).copied() else {
            return;
        };
        if line.amount == 0 {
            self.log_game(format!(
                "That's a placeholder: deposit {} to fill it.",
                line.id.def().name
            ));
            return;
        }
        let mut amount = amount.min(line.amount);
        if !line.id.def().stackable {
            // Each unstackable item takes a slot of its own.
            amount = amount.min(self.inventory.free_slots() as u32);
        }
        if amount == 0 || !self.inventory.add(line.id, amount) {
            self.log_game("You don't have enough inventory space.");
            return;
        }
        if line.amount > amount || placeholder {
            self.bank[bidx].amount -= amount;
        } else {
            self.bank.remove(bidx);
        }
    }

    /// Removes the placeholder at `bidx`, or every placeholder (None).
    pub(super) fn release_placeholders(&mut self, bidx: Option<usize>) {
        match bidx {
            Some(i) => {
                if self.bank.get(i).is_some_and(|l| l.amount == 0) {
                    self.bank.remove(i);
                }
            }
            None => self.bank.retain(|l| l.amount > 0),
        }
    }
}
