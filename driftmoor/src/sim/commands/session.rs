//! Session commands: saving, loading, logging out, window toggles and settings.

use crate::event::Event;
use crate::types::SidebarTab;
use crate::{GameState, save};

impl GameState {
    pub(super) fn toggle_leaderboard(&mut self) {
        self.ui.leaderboard_open = !self.ui.leaderboard_open;
        self.ui.active_tab = if self.ui.leaderboard_open {
            SidebarTab::Leaderboard
        } else {
            SidebarTab::Inventory
        };
    }

    pub(super) fn toggle_music(&mut self) {
        self.settings.music_muted = !self.settings.music_muted;
        self.emit(Event::Music(!self.settings.music_muted));
    }

    pub(super) fn save_game(&mut self) {
        if self.active_trade.is_some() {
            self.log_game("Finish or decline your trade before saving.");
            return;
        }
        match self.save_profile() {
            Ok(()) => self.log_game("Game saved."),
            Err(e) => self.log_game(format!("Save failed: {}", e)),
        }
    }

    pub(super) fn load_game(&mut self) {
        match save::load_profile(&self.profile) {
            Ok(data) => {
                self.apply_save(data);
                self.log_game("Game loaded.");
            }
            Err(e) => self.log_game(format!("Load failed: {}", e)),
        }
    }

    /// Saves and closes the session.
    pub(super) fn logout(&mut self) {
        // Items offered in a trade go back to the pack before saving.
        if let Some(t) = self.active_trade.take() {
            t.cancel(&mut self.inventory);
        }
        self.save_game();
    }
}
