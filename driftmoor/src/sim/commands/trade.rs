//! Trading with bots: offer and take back items, accept twice (offer, then confirm) or decline.

use crate::GameState;
use crate::PendingInteraction;
use crate::assets::anim::Act;
use crate::event::{Event, Sfx};
use crate::trade::TradeSession;

impl GameState {
    /// Opens a trade with a bot in range, or walks over and opens it on arrival.
    pub(super) fn offer_trade(&mut self, bot_id: usize) {
        if let Some(old) = self.active_trade.take() {
            old.cancel(&mut self.inventory);
        }
        let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) else {
            return;
        };
        if self.world.can_converse(self.player_pos, bot.pos, false) {
            self.pending_interaction = None;
            self.player_path.clear();
            self.action.play(Act::Talk, Some(bot.pos), 3);
            self.active_trade = Some(TradeSession::start_with_bot(bot));
            self.log_game(format!("Sending trade offer to {}...", bot.name));
        } else {
            // Walk over; the trade opens once in range.
            self.pending_interaction = Some(PendingInteraction::TradeBot(bot_id));
            self.player_path = self
                .world
                .find_path_to_converse(self.player_pos, bot.pos, false);
        }
    }

    pub(super) fn trade_offer_slot(&mut self, idx: usize, amount: u32) {
        if let Some(trade) = &mut self.active_trade {
            trade.add_player_item(idx, amount, &mut self.inventory);
        }
    }

    pub(super) fn accept_trade(&mut self) {
        let Some(mut trade) = self.active_trade.take() else {
            return;
        };
        trade.player_accepted = true;
        trade.update_bot_acceptance();
        if trade.bot_accepted && !trade.confirming {
            // On to the second screen to check the deal.
            trade.confirming = true;
            trade.player_accepted = false;
            self.active_trade = Some(trade);
        } else if trade.bot_accepted {
            self.emit(Event::Sound(Sfx::Coins));
            let msg = trade.complete(&mut self.inventory);
            self.log_game(msg);
        } else {
            self.log_game(format!(
                "{} wants a slightly better offer first!",
                trade.bot_name
            ));
            self.active_trade = Some(trade);
        }
    }

    pub(super) fn decline_trade(&mut self) {
        if let Some(trade) = self.active_trade.take() {
            trade.cancel(&mut self.inventory);
            self.log_game("Declined trade.");
        }
    }
}
