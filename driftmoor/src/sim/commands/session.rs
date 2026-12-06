//! Session commands: saving, loading, logging out, window toggles and settings.

use crate::event::Event;
use crate::types::SidebarTab;
use crate::{GameState, save};

/// Ticks after being attacked before logging out works.
const LOGOUT_LOCK_TICKS: u64 = 16;
/// Ticks a first Load waits for the second that confirms it.
const LOAD_CONFIRM_TICKS: u64 = 5;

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

    /// Picks a track from the music list (only unlocked ones play), or back to Area mode.
    pub(super) fn pick_track(&mut self, t: Option<driftmoor_core::music::TrackId>) {
        if t.is_some_and(|t| !self.music.is_unlocked(t)) {
            self.log_game("You haven't unlocked that track yet.");
            return;
        }
        self.music_pick = t;
        if let Some(t) = t.or(self.music_area) {
            self.emit(Event::Track(t));
        }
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
        if self.logout_blocked() {
            self.log_game("You can't load a save until 10 seconds after the end of combat.");
            return;
        }
        // Loading throws away everything since the last save, so it asks twice.
        if self.tick_count > self.load_confirm_until {
            self.load_confirm_until = self.tick_count + LOAD_CONFIRM_TICKS;
            self.log_game(
                "Load your last save? Everything since then is lost. Load again to confirm.",
            );
            return;
        }
        self.load_confirm_until = 0;
        match save::load_profile(&self.profile) {
            Ok(data) => {
                self.apply_save(data);
                self.log_game("Game loaded.");
            }
            Err(e) => self.log_game(format!("Load failed: {}", e)),
        }
    }

    /// True for 16 ticks after the player was last attacked: no logging out or loading.
    /// https://oldschool.runescape.wiki/w/Logout_button
    pub(crate) fn logout_blocked(&self) -> bool {
        self.last_attacked
            .is_some_and(|t| self.tick_count < t + LOGOUT_LOCK_TICKS)
    }

    /// Saves and closes the session; the app only leaves the game when `logout_blocked` is
    /// false.
    pub(super) fn logout(&mut self) {
        if self.logout_blocked() {
            self.log_game("You can't log out until 10 seconds after the end of combat.");
            return;
        }
        self.save_on_quit();
    }

    /// Closing the window saves whatever is going on (a trade's items go back first).
    pub(crate) fn save_on_quit(&mut self) {
        // Items offered in a trade go back to the pack before saving.
        if let Some(t) = self.active_trade.take() {
            t.cancel(&mut self.inventory);
        }
        self.save_game();
    }
}
