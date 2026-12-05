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

    pub(super) fn market_buy(&mut self, item: ItemId, qty: u32) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.market.create_buy_offer(item, qty, &mut self.inventory);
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

    pub(super) fn market_abort(&mut self, idx: usize) {
        self.action.keep(Act::Bank, None, 3);
        let deal = self.market.abort_offer(idx, &mut self.inventory);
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
