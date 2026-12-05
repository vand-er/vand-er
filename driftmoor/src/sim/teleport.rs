//! Teleports in flight: the cast animation plays first and the player lands a few ticks
//! later. Home Teleport is a long channel that a hit or a step cancels (`rules::teleport`).

use crate::GameState;
use crate::assets::anim::Act;
use crate::legacy::legacy;
use crate::rules::{multi, teleport};
use crate::types::TilePos;

/// A teleport cast and not yet landed.
#[derive(Debug, Clone)]
pub(crate) struct Teleport {
    pub(crate) dest: TilePos,
    /// The tick whose teleport phase moves the player.
    pub(crate) lands: u64,
    /// Home Teleport: cancelled by a hit or a step, and starts the cooldown when it lands.
    pub(crate) home: bool,
    /// Where the player stood when it was cast.
    pub(crate) from: TilePos,
}

impl GameState {
    /// Starts a teleport to `dest`, landing `ticks` from now. The player stops what they
    /// were doing.
    pub(crate) fn start_teleport(&mut self, dest: TilePos, ticks: u32, home: bool) {
        self.player_path.clear();
        self.pending_interaction = None;
        self.teleporting = Some(Teleport {
            dest,
            lands: self.tick_count + ticks as u64,
            home,
            from: self.player_pos,
        });
        self.action
            .play(Act::Teleport, None, ticks.clamp(1, u8::MAX as u32) as u8);
    }

    /// In combat: hit, or swinging, within the last few ticks.
    pub(crate) fn in_combat(&self) -> bool {
        self.attacked_by.is_some()
            || self
                .fighting
                .as_ref()
                .is_some_and(|(_, at)| self.tick_count < at + multi::COMBAT_TICKS)
    }

    pub(crate) fn cast_home_teleport(&mut self) {
        if self.teleporting.is_some() {
            return;
        }
        if self.home_teleport_cooldown > 0 {
            self.log_game(teleport::cooldown_message(self.home_teleport_cooldown));
            return;
        }
        if self.in_combat() {
            self.log_game("You can't use that in combat.");
            return;
        }
        if self.world.blight_level(self.player_pos) > teleport::MAX_BLIGHT_LEVEL {
            self.log_game(
                "A magical force stops you from teleporting this deep in the Blightlands.",
            );
            return;
        }
        self.start_teleport(legacy(32, 107), teleport::HOME_TICKS, true);
        self.log_game("You begin to cast Home Teleport.");
    }

    /// The teleport phase, after hits land: counts the cooldown down, cancels a Home Teleport
    /// that was hit or walked out of, and lands a teleport that is due.
    pub(super) fn tick_teleport(&mut self, hit_this_tick: bool) {
        self.home_teleport_cooldown = self.home_teleport_cooldown.saturating_sub(1);
        let Some(tp) = self.teleporting.clone() else {
            return;
        };
        if self.dying_ticks > 0 {
            self.teleporting = None;
            return;
        }
        if tp.home && (hit_this_tick || self.player_pos != tp.from || !self.player_path.is_empty())
        {
            self.teleporting = None;
            self.action.play(Act::None, None, 1);
            self.log_game("Your teleport was interrupted.");
            return;
        }
        if !tp.home {
            // Mid-spell the player stays put.
            self.player_path.clear();
        }
        if self.tick_count >= tp.lands {
            self.teleporting = None;
            self.teleport_player(tp.dest);
            if tp.home {
                self.home_teleport_cooldown = teleport::HOME_COOLDOWN;
            }
        }
    }
}
