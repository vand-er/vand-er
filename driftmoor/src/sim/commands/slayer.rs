//! Orrin's rewards window: each purchase either succeeds (coins sound plus his message) or
//! explains why not. The rules live in `driftmoor_core::slayer_rewards`.

use crate::GameState;
use crate::event::{Event, Sfx};
use crate::items::Inventory;
use driftmoor_core::pvm::PvmState;

impl GameState {
    /// Spends Slayer points on one reward and reports how it went.
    pub(super) fn slayer_deal(
        &mut self,
        deal: impl FnOnce(&mut PvmState, &mut Inventory) -> Result<String, String>,
    ) {
        match deal(&mut self.pvm, &mut self.inventory) {
            Ok(msg) => {
                self.emit(Event::Sound(Sfx::Coins));
                self.log_game(msg);
            }
            Err(err) => self.log_game(err),
        }
    }
}
