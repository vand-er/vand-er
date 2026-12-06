//! Teleports in flight: the cast animation plays first and the player lands a few ticks
//! later. Home and Minigame Teleport are long channels that a hit or a step cancels
//! (`rules::teleport`).

use crate::GameState;
use crate::assets::anim::Act;
use crate::rules::{multi, teleport};
use crate::types::TilePos;

/// What kind of teleport is in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    /// A rune teleport: lands after a short cast; the player can't walk off.
    City,
    /// Home Teleport: a long channel, and a cooldown when it lands.
    Home,
    /// Minigame Teleport: like Home Teleport, with its own cooldown.
    Minigame,
}

/// A teleport cast and not yet landed.
#[derive(Debug, Clone)]
pub(crate) struct Teleport {
    pub(crate) dest: TilePos,
    /// The tick whose teleport phase moves the player.
    pub(crate) lands: u64,
    /// Home and Minigame Teleport are cancelled by a hit or a step, and start their
    /// cooldown when they land.
    pub(crate) channel: Channel,
    /// Where the player stood when it was cast.
    pub(crate) from: TilePos,
}

impl GameState {
    /// Starts a teleport to `dest`, landing `ticks` from now. The player stops what they
    /// were doing.
    pub(crate) fn start_teleport(&mut self, dest: TilePos, ticks: u32, channel: Channel) {
        self.player_path.clear();
        self.pending_interaction = None;
        self.teleporting = Some(Teleport {
            dest,
            lands: self.tick_count + ticks as u64,
            channel,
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
        if self.can_channel(self.home_teleport_cooldown) {
            let home = self.world.anchor("Millbrook home teleport");
            self.start_teleport(home, teleport::HOME_TICKS, Channel::Home);
            self.log_game("You begin to cast Home Teleport.");
        }
    }

    /// Minigame Teleport to the `which`th minigame (`rules::teleport::minigames`).
    pub(crate) fn cast_minigame_teleport(&mut self, which: usize) {
        let Some(&(name, dest)) = teleport::minigames().get(which) else {
            return;
        };
        if self.can_channel(self.minigame_teleport_cooldown) {
            self.start_teleport(dest, teleport::HOME_TICKS, Channel::Minigame);
            self.log_game(format!("You begin to teleport to {name}."));
        }
    }

    /// Whether a channelled teleport with `cooldown` ticks left can start now; says why not.
    fn can_channel(&mut self, cooldown: u32) -> bool {
        if self.teleporting.is_some() {
            return false;
        }
        if cooldown > 0 {
            self.log_game(teleport::cooldown_message(cooldown));
            return false;
        }
        if self.in_combat() {
            self.log_game("You can't use that in combat.");
            return false;
        }
        if self.world.blight_level(self.player_pos) > teleport::MAX_BLIGHT_LEVEL {
            self.log_game(
                "A magical force stops you from teleporting this deep in the Blightlands.",
            );
            return false;
        }
        true
    }

    /// The teleport phase, after hits land: counts the cooldown down, cancels a Home Teleport
    /// that was hit or walked out of, and lands a teleport that is due.
    pub(super) fn tick_teleport(&mut self, hit_this_tick: bool) {
        self.home_teleport_cooldown = self.home_teleport_cooldown.saturating_sub(1);
        self.minigame_teleport_cooldown = self.minigame_teleport_cooldown.saturating_sub(1);
        let Some(tp) = self.teleporting.clone() else {
            return;
        };
        if self.dying_ticks > 0 {
            self.teleporting = None;
            return;
        }
        let channelled = tp.channel != Channel::City;
        if channelled
            && (hit_this_tick || self.player_pos != tp.from || !self.player_path.is_empty())
        {
            self.teleporting = None;
            self.action.play(Act::None, None, 1);
            self.log_game("Your teleport was interrupted.");
            return;
        }
        if !channelled {
            // Mid-spell the player stays put.
            self.player_path.clear();
        }
        if self.tick_count >= tp.lands {
            self.teleporting = None;
            self.teleport_player(tp.dest);
            match tp.channel {
                Channel::Home => self.home_teleport_cooldown = teleport::HOME_COOLDOWN,
                Channel::Minigame => self.minigame_teleport_cooldown = teleport::MINIGAME_COOLDOWN,
                Channel::City => {}
            }
        }
    }
}
