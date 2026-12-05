//! Alerts like RuneLite's Idle Notifier: a chime and a flash around the game view when the
//! player stops doing something, the inventory fills or Hitpoints run low. Each is a setting.
//! https://github.com/runelite/runelite/wiki/Idle-Notifier

use crate::GameState;
use driftmoor_core::event::{Event, Sfx};

/// Below this share of their Hitpoints the player is warned (when the alert is on).
pub(crate) const LOW_HP_PERCENT: u32 = 25;

/// What the alerts saw last tick, so each fires once when something changes.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct AlertState {
    busy: bool,
    full: bool,
    low: bool,
}

impl GameState {
    /// Is the player skilling, fighting or on their way to either?
    fn busy(&self) -> bool {
        self.pending_interaction.is_some() || self.fighting.is_some()
    }

    /// Compares this tick with the last and raises any alert that is switched on.
    pub(crate) fn tick_alerts(&mut self) {
        let seen = self.alert_state;
        let busy = self.busy();
        let full = self.inventory.is_full();
        let max = self.skills.get_level(crate::types::Skill::Hitpoints).max(1);
        let low = self.player_hp * 100 < max * LOW_HP_PERCENT && self.player_hp > 0;
        self.alert_state = AlertState { busy, full, low };
        let alerts = self.settings.alerts;
        if alerts.idle && seen.busy && !busy && self.player_path.is_empty() {
            self.alert("You have stopped and are now idle.");
        }
        if alerts.inventory_full && full && !seen.full {
            self.alert("Your inventory is full.");
        }
        if alerts.low_hp && low && !seen.low {
            self.alert("Your Hitpoints are running low!");
        }
    }

    fn alert(&mut self, msg: &str) {
        self.log_game(msg);
        self.emit(Event::Alert);
        self.emit(Event::Sound(Sfx::Alert));
    }
}
