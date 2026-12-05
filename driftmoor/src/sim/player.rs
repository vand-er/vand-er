//! Player phases of the tick: timers, prayer drain, movement and run energy, hits landing, death.

use crate::GameState;
use crate::assets::anim::Act;
use crate::banner_clash::BannerClashMatch;
use crate::event::{Event, Sfx};
use crate::legacy::legacy;
use crate::special_combat::SPEC_REGEN_TICKS;
use crate::types::{HitSplat, Prayer, Skill};

/// Ticks per natural Hitpoint. https://oldschool.runescape.wiki/w/Hitpoints
pub(crate) const HP_REGEN_TICKS: u8 = 100;
/// How long the overhead health bar lingers after the last hitsplat fades.
const HP_BAR_TICKS: u8 = 8;

impl GameState {
    /// Overhead text, level-up fireworks, hitsplats, attack, eat and bury delays, prayer drain.
    pub(super) fn tick_player_timers(&mut self) {
        if let Some((_, t)) = &mut self.player_overhead {
            if *t > 1 {
                *t -= 1;
            } else {
                self.player_overhead = None;
            }
        }
        if self.player_firework_ticks > 0 {
            self.player_firework_ticks -= 1;
        }
        self.player_hitsplats.retain_mut(|h| {
            if h.ticks_remaining > 1 {
                h.ticks_remaining -= 1;
                true
            } else {
                false
            }
        });
        self.hp_bar_ticks = if self.player_hitsplats.is_empty() {
            self.hp_bar_ticks.saturating_sub(1)
        } else {
            HP_BAR_TICKS
        };
        self.attack_cooldown = self.attack_cooldown.saturating_sub(1);
        self.eat_delay = self.eat_delay.saturating_sub(1);
        self.bury_delay = self.bury_delay.saturating_sub(1);
        if !self.active_prayers.is_empty() {
            let drain = Prayer::total_drain(&self.active_prayers);
            self.prayer_points = (self.prayer_points - drain).max(0.0);
            if self.prayer_points <= 0.0 {
                self.active_prayers.clear();
                self.log_game("You have run out of prayer points, you can recharge at an altar.");
            }
        }
    }

    /// Walks one tile, or runs two while run is on and energy lasts.
    pub(super) fn move_player(&mut self) {
        let steps = if self.running && self.run_energy >= 1.0 && !self.player_path.is_empty() {
            2
        } else {
            1
        };
        let mut tiles_moved = 0;
        for _ in 0..steps {
            if let Some(next_tile) = self.player_path.pop_front() {
                if self.creative || self.world.is_tile_walkable(next_tile) {
                    self.player_pos = next_tile;
                    tiles_moved += 1;
                } else {
                    self.player_path.clear();
                    break;
                }
            }
        }
        // Only a real 2-tile running step costs energy.
        if tiles_moved == 2 {
            self.run_energy = (self.run_energy - 0.65).max(0.0);
            if self.run_energy <= 0.0 {
                self.running = false;
            }
        } else {
            self.run_energy = (self.run_energy + 0.35).min(100.0);
        }
    }

    /// Applies this tick's damage from NPCs and bots; handles death and respawn.
    pub(super) fn apply_damage_to_player(&mut self, total_dmg_to_player: u32) {
        let mut total_dmg_to_player = total_dmg_to_player;
        if self.creative {
            total_dmg_to_player = 0;
            self.player_hp = self.skills.get_level(Skill::Hitpoints);
        }
        if total_dmg_to_player > 0 {
            self.emit(Event::Sound(Sfx::HitDamage));
            self.player_hp = self.player_hp.saturating_sub(total_dmg_to_player);
            if self.player_hp == 0 {
                self.log_game("Oh dear, you are dead! You respawn in Millbrook Castle.");
                let died_at = self.player_pos;
                self.action.play(Act::Death, Some(died_at), 6);
                self.player_pos = legacy(25, 107);
                self.player_prev_pos = self.player_pos;
                self.player_path.clear();
                self.pending_interaction = None;
                self.attacked_by = None;
                self.player_hp = self.skills.get_level(Skill::Hitpoints);
                self.active_prayers.clear();
                self.spec.player_poison_dmg = 0;
                self.spec.poison_tick_counter = 0;
                if self.pvm.ember_pit_wave > 0 {
                    self.end_ember_pits();
                    self.log_game("You were driven out of the Ember Pits.");
                }
                if self.cw.active {
                    // Dying forfeits the match and drops any carried standard.
                    self.cw = BannerClashMatch::default();
                    self.log_game("You were knocked out of the Banner Clash match.");
                }
            }
        }
    }

    /// Auto Retaliate: a player hit this tick while idle (not walking, nothing queued) targets
    /// the attacker, and swings on the next tick's interaction phase. Retaliating sets the
    /// attack delay to half the weapon's speed, rounded up.
    /// https://oldschool.runescape.wiki/w/Auto_Retaliate
    pub(super) fn auto_retaliate(&mut self) {
        let Some(attacker) = self.attacked_by.take() else {
            return;
        };
        let idle = self.pending_interaction.is_none() && self.player_path.is_empty();
        if self.settings.auto_retaliate && idle {
            self.pending_interaction = Some(attacker);
            self.attack_cooldown = self.equipment.attack_speed().div_ceil(2);
        }
    }

    /// One Hitpoint back every 100 ticks while below the maximum. Time at full health
    /// doesn't count toward the next one.
    pub(super) fn regenerate_hitpoints(&mut self) {
        let max = self.skills.get_level(Skill::Hitpoints);
        if self.player_hp >= max {
            self.hp_regen_ticks = 0;
            return;
        }
        self.hp_regen_ticks += 1;
        if self.hp_regen_ticks >= HP_REGEN_TICKS {
            self.hp_regen_ticks = 0;
            self.player_hp += 1;
        }
    }

    /// Progress toward the next natural Hitpoint (for the orb's timer), or None at full health.
    pub(crate) fn hp_regen_progress(&self) -> Option<f32> {
        (self.player_hp < self.skills.get_level(Skill::Hitpoints))
            .then(|| self.hp_regen_ticks as f32 / HP_REGEN_TICKS as f32)
    }

    /// Progress toward the next special attack restore, or None when the bar is full.
    pub(crate) fn spec_regen_progress(&self) -> Option<f32> {
        (self.spec.spec_energy < 100)
            .then(|| self.spec.regen_tick_counter as f32 / SPEC_REGEN_TICKS as f32)
    }

    /// Whether the overhead health bar is up: while hitsplats show and for a few ticks after.
    pub(crate) fn shows_hp_bar(&self) -> bool {
        self.hp_bar_ticks > 0 || !self.player_hitsplats.is_empty()
    }

    pub(super) fn tick_player_poison(&mut self) {
        if let Some(poison) = self.spec.tick() {
            if poison > 0 && self.player_hp > 0 && !self.creative {
                self.player_hp = self.player_hp.saturating_sub(poison).max(1);
                self.player_hitsplats.push(HitSplat {
                    damage: poison,
                    ticks_remaining: 3,
                    is_heal: false,
                });
            }
        }
    }

    /// Bank, shop and Trading Post windows close once the player walks away.
    pub(super) fn close_windows_when_away(&mut self) {
        if self
            .window_anchor
            .is_some_and(|a| a.chebyshev_distance(self.player_pos) > 2)
        {
            self.close_windows();
        }
    }
}
