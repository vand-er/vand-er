//! Player phases of the tick: timers, prayer drain, movement and run energy, hits landing, death.

use crate::GameState;
use crate::event::{Event, Sfx};
use crate::rules::{energy, potions, prayer_drain};
use crate::special_combat::SPEC_REGEN_TICKS;
use crate::types::{HitSplat, Prayer, Skill, SplatKind};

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
        self.drink_delay = self.drink_delay.saturating_sub(1);
        // Boosts wear off one level a minute.
        if self.skills.boosts.is_empty() {
            self.restore_ticks = 0;
        } else {
            self.restore_ticks += 1;
            if self.restore_ticks >= potions::RESTORE_TICKS {
                self.restore_ticks = 0;
                self.skills.restore_one();
            }
        }
        if !self.active_prayers.is_empty() {
            let resistance = prayer_drain::resistance(self.equipment.total_bonuses().prayer_bonus);
            let effect = Prayer::total_drain(&self.active_prayers);
            let points = prayer_drain::tick(&mut self.prayer_drain, effect, resistance);
            self.prayer_points = (self.prayer_points - points as f32).max(0.0);
            if self.prayer_points <= 0.0 {
                self.active_prayers.clear();
                self.log_game("You have run out of prayer points, you can recharge at an altar.");
            }
        }
    }

    /// Run on or off. It needs at least 1% energy to go on.
    /// https://oldschool.runescape.wiki/w/Run
    pub(crate) fn toggle_run(&mut self) {
        if self.running {
            self.running = false;
        } else if self.run_energy < energy::MAX / 100 {
            self.log_game("You're too tired to run.");
        } else {
            self.running = true;
        }
    }

    /// Walks one tile, or runs two while run is on and energy lasts.
    pub(super) fn move_player(&mut self) {
        // Ctrl on the click runs (or walks) this one trip against the setting.
        let run = self.running != self.run_invert;
        let steps = if run && self.run_energy > 0 && !self.player_path.is_empty() {
            2
        } else {
            1
        };
        let mut tiles_moved = 0;
        for _ in 0..steps {
            if let Some(next_tile) = self.player_path.pop_front() {
                if self.creative || self.world.is_tile_walkable(next_tile) {
                    if tiles_moved == 1 {
                        self.player_mid_pos = Some(self.player_pos);
                    }
                    self.player_pos = next_tile;
                    tiles_moved += 1;
                } else {
                    self.player_path.clear();
                    break;
                }
            }
        }
        if self.player_path.is_empty() {
            self.run_invert = false;
        }
        // Only a real 2-tile running step costs energy; any other tick restores some, except
        // while crossing an agility obstacle.
        // https://oldschool.runescape.wiki/w/Energy
        let agility = self.skills.get_level(Skill::Agility);
        if tiles_moved == 2 {
            self.run_energy = self.run_energy.saturating_sub(energy::drain(0, agility));
            if self.run_energy == 0 {
                self.running = false;
            }
        } else if self.agility_ticks == 0 {
            self.run_energy = (self.run_energy + energy::regen(agility)).min(energy::MAX);
        }
    }

    /// Applies this tick's damage from NPCs and bots; at 0 Hitpoints the death starts (see `death.rs`).
    pub(super) fn apply_damage_to_player(&mut self, total_dmg_to_player: u32) {
        let mut total_dmg_to_player = total_dmg_to_player;
        if self.creative {
            total_dmg_to_player = 0;
            self.player_hp = self.skills.get_level(Skill::Hitpoints);
        }
        // A death already playing out can't be hit again.
        if total_dmg_to_player > 0 && self.dying_ticks == 0 {
            self.emit(Event::Sound(Sfx::HitDamage));
            self.player_hp = self.player_hp.saturating_sub(total_dmg_to_player);
            if self.player_hp == 0 {
                self.start_dying();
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
            self.attack_cooldown = self.player_attack_speed().div_ceil(2);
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

    /// Special attack energy, then poison: a green splat every 30 ticks, and it can kill.
    pub(super) fn tick_player_poison(&mut self) {
        if let Some(poison) = self.spec.tick() {
            if poison > 0 && self.player_hp > 0 && !self.creative {
                self.player_hp = self.player_hp.saturating_sub(poison);
                self.player_hitsplats.push(HitSplat {
                    damage: poison,
                    ticks_remaining: 3,
                    kind: SplatKind::Poison,
                });
                if self.player_hp == 0 {
                    self.start_dying();
                }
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
        // A trade ends when the two of them are more than 4 tiles apart (a teleport too).
        if let Some(t) = &self.active_trade {
            let near = self
                .bots
                .iter()
                .find(|b| b.id == t.bot_id)
                .is_some_and(|b| b.pos.chebyshev_distance(self.player_pos) <= TRADE_REACH);
            if !near && let Some(t) = self.active_trade.take() {
                t.cancel(&mut self.inventory);
                self.log_game("The trade was cancelled: you moved too far apart.");
            }
        }
    }
}

/// How far apart the player and a bot can be while trading.
const TRADE_REACH: i32 = 4;
