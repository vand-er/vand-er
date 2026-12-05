//! The tailor's makeover: talking to her opens the creator on the character's current
//! look, and Done takes the new one. Free, as every makeover in OSRS is now
//! (https://oldschool.runescape.wiki/w/Makeover).

use crate::sim::state::GameState;
use crate::ui::makeover::Creator;
use driftmoor_core::appearance::Appearance;

impl GameState {
    /// Opens the makeover window on the current look.
    pub(crate) fn open_makeover(&mut self) {
        self.close_windows();
        self.ui.makeover = Some(Creator::new(self.appearance));
        self.window_anchor = Some(self.player_pos);
    }

    /// Takes the new look, if the makeover window is open (it is the only way to ask).
    pub(crate) fn set_appearance(&mut self, look: Appearance) {
        if self.ui.makeover.take().is_none() {
            return;
        }
        self.window_anchor = None;
        let look = look.normalised();
        if look == self.appearance {
            return;
        }
        self.appearance = look;
        let tailor = crate::combat::NpcKind::Tailor.stats().name;
        self.log_game(format!("{tailor}: There. You look like a new person."));
    }
}
