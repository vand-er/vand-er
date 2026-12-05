//! The bank window: deposit and withdraw.

use crate::GameState;
use crate::assets::anim::Act;
use crate::types::{INVENTORY_SIZE, ItemStack};

impl GameState {
    pub(super) fn deposit_slot(&mut self, idx: usize) {
        self.action.keep(Act::Bank, None, 3);
        if let Some(stack) = self.inventory.slots[idx].take() {
            self.add_to_bank(stack);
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

    /// Every item stacks in the bank, so a deposit joins any existing stack of that item.
    pub(crate) fn add_to_bank(&mut self, stack: ItemStack) {
        if let Some(existing) = self.bank.iter_mut().find(|b| b.id == stack.id) {
            existing.amount += stack.amount;
        } else {
            self.bank.push(stack);
        }
    }

    pub(super) fn withdraw(&mut self, bidx: usize) {
        self.action.keep(Act::Bank, None, 3);
        if bidx >= self.bank.len() {
            return;
        }
        let id = self.bank[bidx].id;
        if id.def().stackable {
            // Stackable items (coins, runes, arrows) come out as a whole stack.
            let amount = self.bank[bidx].amount;
            if self.inventory.add(id, amount) {
                self.bank.remove(bidx);
            } else {
                self.log_game("You don't have enough inventory space.");
            }
        } else if self.inventory.add(id, 1) {
            if self.bank[bidx].amount > 1 {
                self.bank[bidx].amount -= 1;
            } else {
                self.bank.remove(bidx);
            }
        }
    }
}
