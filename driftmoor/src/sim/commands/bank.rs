//! The bank window: deposit and withdraw. A bank line can be a placeholder (amount 0):
//! it keeps the item's slot, and the next deposit of that item fills it.
//! https://oldschool.runescape.wiki/w/Bank#Placeholders
//! With the Note switch on, unstackable items come out as one stack of bank notes, which a
//! deposit (or using them on a booth) turns back into items.
//! https://oldschool.runescape.wiki/w/Bank_note

use crate::GameState;
use crate::assets::anim::Act;
use crate::sim::command::{BankX, Command};
use crate::types::{INVENTORY_SIZE, ItemId, ItemStack};
use driftmoor_core::loadouts::{self, Loadout};

impl GameState {
    /// The amount typed into the bank's X prompt: it becomes the last X (offered as
    /// Withdraw-n and Deposit-n from then on) and is used at once.
    /// https://oldschool.runescape.wiki/w/Bank#Withdrawals
    pub(super) fn bank_enter_x(&mut self, target: BankX, n: u32) {
        self.ui.bank_x = None;
        if n == 0 {
            return;
        }
        self.settings.bank_last_x = n;
        match target {
            BankX::Withdraw(idx) => {
                let keep = self.settings.bank_placeholders;
                self.withdraw(idx, n, keep, self.settings.bank_withdraw_noted)
            }
            BankX::Deposit(idx) => self.deposit_slot(idx, n),
            BankX::LeftClick => self.ui.bank_quantity = crate::ui::BANK_LAST_X,
        }
    }

    /// Deposits up to `amount` of the item in slot `idx`, from every slot that holds it.
    pub(super) fn deposit_slot(&mut self, idx: usize, amount: u32) {
        self.action.keep(Act::Bank, None, 3);
        let Some(stack) = self.inventory.slots.get(idx).copied().flatten() else {
            return;
        };
        let id = stack.id;
        let removed = if stack.noted {
            let amount = amount.min(self.inventory.count_noted(id));
            (amount > 0 && self.inventory.remove_noted(id, amount)).then_some(amount)
        } else {
            let amount = amount.min(self.inventory.count(id));
            (amount > 0 && self.inventory.remove_amount(id, amount)).then_some(amount)
        };
        if let Some(amount) = removed {
            self.add_to_bank(ItemStack {
                id,
                amount,
                noted: false,
            });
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
    /// of that item. Notes go in as the items they stand for.
    pub(crate) fn add_to_bank(&mut self, mut stack: ItemStack) {
        stack.noted = false;
        if let Some(existing) = self.bank.iter_mut().find(|b| b.id == stack.id) {
            existing.amount += stack.amount;
        } else {
            self.bank.push(stack);
        }
    }

    /// Withdraws up to `amount` of bank line `bidx`: as many as there are and as fit. When
    /// the line empties it stays as a placeholder if `placeholder`. With `noted`, unstackable
    /// items come out as one stack of notes.
    pub(super) fn withdraw(&mut self, bidx: usize, amount: u32, placeholder: bool, noted: bool) {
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
        if !line.id.def().stackable && !noted {
            // Each unstackable item takes a slot of its own.
            amount = amount.min(self.inventory.free_slots() as u32);
        }
        let added = if noted {
            self.inventory.add_noted(line.id, amount)
        } else {
            self.inventory.add(line.id, amount)
        };
        if amount == 0 || !added {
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

    /// Saves what is worn and carried as a new loadout, and shows it.
    pub(super) fn save_loadout(&mut self) {
        let list = &mut self.settings.loadouts;
        if list.len() >= loadouts::MAX_LOADOUTS {
            self.log_game("You can't keep more loadouts; delete one first.");
            return;
        }
        let name = loadouts::next_name(list);
        list.push(Loadout::capture(
            name.clone(),
            &self.equipment,
            &self.inventory,
        ));
        self.ui.bank_loadout = Some(list.len() - 1);
        self.log_game(format!("Saved {name}."));
    }

    fn noted_at(&self, idx: usize) -> bool {
        self.inventory
            .slots
            .get(idx)
            .copied()
            .flatten()
            .is_some_and(|s| s.noted)
    }

    /// Notes can't be eaten, worn or used on other items: only dropped, deposited, sold,
    /// traded, or used on a bank booth (see `unnote_at_booth`).
    pub(super) fn uses_a_note(&self, command: &Command) -> bool {
        match *command {
            Command::UseInventorySlot(i) => self.noted_at(i),
            Command::UseItemOn(a, b) => self.noted_at(a) || self.noted_at(b),
            _ => false,
        }
    }

    /// A note used on a bank booth: swaps as many as fit back into items.
    pub(crate) fn unnote_at_booth(&mut self, id: ItemId) {
        let notes = self.inventory.count_noted(id);
        // Swapping the whole stack frees its slot too.
        let fit = self.inventory.free_slots() as u32 + 1;
        let n = if notes <= fit { notes } else { fit - 1 };
        if n == 0 {
            self.log_game("You don't have enough inventory space.");
            return;
        }
        self.inventory.remove_noted(id, n);
        self.inventory.add(id, n);
        self.action.keep(Act::Bank, None, 3);
        self.log_game(format!(
            "The bank swaps your notes for {n} x {}.",
            id.def().name
        ));
    }
}
