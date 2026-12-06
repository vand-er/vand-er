//! The general store and the Trading Post. Each deal either succeeds (coins sound plus the
//! store's message) or explains why not.

use crate::GameState;
use crate::assets::anim::Act;
use crate::event::{Event, Sfx};
use crate::types::ItemId;

impl GameState {
    pub(super) fn shop_buy(&mut self, idx: usize, amount: u32) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.shop.buy_from_shop(idx, amount, &mut self.inventory);
        self.report_deal(deal);
    }

    pub(super) fn shop_sell(&mut self, idx: usize, amount: u32) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.shop.sell_to_shop(idx, amount, &mut self.inventory);
        self.report_deal(deal);
    }

    pub(super) fn market_buy(&mut self, item: ItemId, qty: u32, price: u32) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self
            .market
            .create_buy_offer(item, qty, price, &mut self.inventory);
        self.report_deal(deal);
    }

    pub(super) fn market_sell(&mut self, item: ItemId) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.market.create_sell_offer(item, &mut self.inventory);
        self.report_deal(deal);
    }

    pub(super) fn market_collect(&mut self, idx: usize) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.market.collect_offer(idx, &mut self.inventory);
        self.report_deal(deal);
    }

    /// Collect from every offer at once (OSRS: Collect, Feb 2015), into the inventory as
    /// far as it fits, or all into the bank.
    pub(super) fn market_collect_all(&mut self, to_bank: bool) {
        self.action.keep(Act::Bank, None, 3);
        if to_bank {
            let stacks = self.market.collect_all_ready();
            if stacks.is_empty() {
                self.log_game("There is nothing to collect yet.");
                return;
            }
            for s in stacks {
                self.add_to_bank(s);
            }
            self.emit(Event::Sound(Sfx::Coins));
            self.log_game("Collected everything to your bank.");
            return;
        }
        let mut any = false;
        for idx in (0..self.market.offers.len()).rev() {
            if self.market.offers[idx].coins_or_items_ready == 0 {
                continue;
            }
            match self.market.collect_offer(idx, &mut self.inventory) {
                Ok(msg) => {
                    any = true;
                    self.log_game(msg);
                }
                Err(e) => self.log_game(e),
            }
        }
        if any {
            self.emit(Event::Sound(Sfx::Coins));
        } else {
            self.log_game("There is nothing to collect yet.");
        }
    }

    pub(super) fn market_abort(&mut self, idx: usize) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.market.abort_offer(idx, &mut self.inventory);
        self.report_deal(deal);
    }

    pub(super) fn market_modify(&mut self, idx: usize, qty: u32, price: u32) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self
            .market
            .modify_offer(idx, qty, price, &mut self.inventory);
        self.report_deal(deal);
    }

    fn report_deal(&mut self, deal: Result<String, &'static str>) {
        match deal {
            Ok(msg) => {
                self.emit(Event::Sound(Sfx::Coins));
                self.log_game(msg);
            }
            Err(err) => self.log_game(err),
        }
    }
}
