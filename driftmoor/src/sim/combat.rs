//! Combat helpers the player's attacks share: reach, ranged shots, attack animation, combat XP
//! and what happens when an NPC dies.

use crate::assets;
use crate::assets::anim::Act;
use crate::combat::NpcKind;
use crate::projectiles::{Projectile, ProjectileKind};
use crate::quests::QuestStatus;
use crate::rules::attack_type::{MeleeType, effective_style, weapon_melee_type};
use crate::rules::{accuracy, hit_delay};
use crate::sim::state::GameState;
use crate::types::{CombatStyle, EquipSlot, ItemId, Skill, TilePos};
use driftmoor_core::economy::TradingPost;
use driftmoor_core::text::commas;
use macroquad::prelude::*;

/// Drops worth this much or more (Trading Post prices) get a "Valuable drop" line.
const VALUABLE_DROP_GP: u64 = 1_000;

/// Ticks from the killing hit to the loot appearing: the death animation plays first.
/// https://oldschool.runescape.wiki/w/Hitsplat
pub(crate) const DROP_DELAY_TICKS: u64 = 3;

impl GameState {
    pub(crate) fn is_using_ranged(&self) -> bool {
        matches!(
            self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
            Some(ItemId::Shortbow)
        )
    }

    /// How the chosen style button trains and boosts with the worn weapon.
    pub(crate) fn effective_style(&self) -> CombatStyle {
        effective_style(self.worn_weapon(), self.combat_style)
    }

    fn worn_weapon(&self) -> Option<ItemId> {
        self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id)
    }

    /// Ticks between attacks: the weapon's speed, one faster on the Rapid bow style.
    pub(crate) fn player_attack_speed(&self) -> u8 {
        let speed = self.equipment.attack_speed();
        if self.is_using_ranged() && self.combat_style == CombatStyle::Aggressive {
            speed - 1
        } else {
            speed
        }
    }

    /// How far the bow reaches: 7 tiles, 9 on Longrange.
    pub(crate) fn ranged_reach(&self) -> i32 {
        if self.combat_style == CombatStyle::Defensive {
            9
        } else {
            7
        }
    }

    /// Stab, slash or crush: what the worn weapon does in the chosen combat style.
    pub(crate) fn melee_attack_type(&self) -> MeleeType {
        weapon_melee_type(
            self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
            self.combat_style,
        )
    }

    /// True when the player can hit a target at `target` from where they stand:
    /// in weapon range, and for ranged attacks with no wall in the way.
    /// Melee reaches the four tiles directly beside the player, not diagonals (OSRS wiki:
    /// Attack range); ranged reaches 7 tiles with line of sight.
    pub(crate) fn in_attack_reach(&self, target: TilePos) -> bool {
        if !self.is_using_ranged() {
            return self.player_pos.is_cardinal_to(target);
        }
        let dist = self.player_pos.chebyshev_distance(target);
        dist <= self.ranged_reach()
            && (dist <= 1 || self.world.has_line_of_sight(self.player_pos, target))
    }

    /// Follows a target that may be moving: builds a path with `build` when there is none, or
    /// when the target has moved since the current path was built, so the player never walks
    /// to where it used to be (OSRS wiki: Pathfinding). Returns false when no path exists.
    pub(crate) fn chase(
        &mut self,
        goal: TilePos,
        build: impl FnOnce(&Self) -> std::collections::VecDeque<TilePos>,
    ) -> bool {
        let current = self
            .path_goal
            .is_some_and(|(g, end)| g == goal && self.player_path.back() == Some(&end));
        if !current {
            self.player_path = build(self);
            self.path_goal = self.player_path.back().map(|&end| (goal, end));
        }
        !self.player_path.is_empty()
    }

    /// Whether the current weapon reaches a monster's footprint: never from under it.
    pub(crate) fn in_footprint_reach(&self, fp: crate::types::Footprint) -> bool {
        if fp.size <= 1 {
            return self.in_attack_reach(fp.sw);
        }
        !fp.contains(self.player_pos) && self.in_attack_reach(fp.nearest(self.player_pos))
    }

    /// A route to where the current weapon can reach a monster's footprint.
    pub(crate) fn path_into_footprint_reach(
        &self,
        fp: crate::types::Footprint,
    ) -> std::collections::VecDeque<TilePos> {
        if fp.size <= 1 {
            return self.path_into_reach(fp.sw);
        }
        if self.is_using_ranged() && !fp.contains(self.player_pos) {
            self.world
                .player_route(self.player_pos, fp.nearest(self.player_pos), true)
        } else {
            self.world.find_path_to_footprint(self.player_pos, fp)
        }
    }

    /// A route to where the current weapon can reach `target`.
    pub(crate) fn path_into_reach(&self, target: TilePos) -> std::collections::VecDeque<TilePos> {
        if self.is_using_ranged() {
            self.world.player_route(self.player_pos, target, true)
        } else {
            self.world.find_path_to_melee(self.player_pos, target)
        }
    }

    /// Looses one arrow at a target standing on `target` with the given defence. Rolls
    /// accuracy now; the caller queues the damage to land after the bow's hit delay. Returns
    /// None, with a message and nothing else, when the quiver is empty; otherwise the
    /// damage and the max hit it was rolled against.
    pub(crate) fn fire_arrow(
        &mut self,
        target: TilePos,
        def_level: u32,
        def_bonus: i32,
    ) -> Option<(u32, u32)> {
        let has_arrows = self
            .equipment
            .worn
            .get_mut(&EquipSlot::Ammo)
            .map(|a| {
                if a.amount >= 1 {
                    a.amount -= 1;
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if self
            .equipment
            .worn
            .get(&EquipSlot::Ammo)
            .is_some_and(|a| a.amount == 0)
        {
            self.equipment.worn.remove(&EquipSlot::Ammo);
        }
        if !has_arrows {
            self.log_game("There is no ammo left in your quiver.");
            return None;
        }
        let ticks = hit_delay::bow(self.player_pos.chebyshev_distance(target) as u32);
        self.projectiles.push(Projectile::timed(
            ProjectileKind::Arrow,
            self.player_pos,
            target,
            ticks,
        ));
        let rng_lvl = self.skills.boosted_level(Skill::Ranged);
        let effective =
            accuracy::effective_ranged_attack(rng_lvl, self.combat_style == CombatStyle::Accurate);
        let attack = accuracy::max_roll(effective, self.equipment.total_bonuses().attack_ranged);
        if !accuracy::roll_hit(attack, accuracy::npc_defence_roll(def_level, def_bonus)) {
            return Some((0, 0));
        }
        let max_hit = accuracy::ranged_max_hit(
            rng_lvl,
            self.combat_style == CombatStyle::Accurate,
            self.equipment.total_bonuses().ranged_strength,
        );
        Some((crate::rng::gen_range(0, max_hit + 1), max_hit))
    }

    /// Starts the swing (or bow draw) for an attack on whoever stands at `target`.
    pub(crate) fn play_attack(&mut self, ranged: bool, target: TilePos) {
        let act = if ranged {
            Act::Ranged
        } else {
            Act::Melee(assets::anim::swing_for(
                self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
            ))
        };
        self.action
            .play(act, Some(target), self.attack_cooldown.max(2));
    }

    /// Combat XP for a player hit: Ranged, or the melee skill the combat style trains.
    pub(crate) fn grant_combat_xp(&mut self, dmg: u32, ranged: bool) {
        if dmg == 0 {
            return;
        }
        // 1.33 XP per damage, kept in tenths (OSRS wiki: Combat Options).
        let third = dmg * 40 / 3;
        let style = self.effective_style();
        if ranged {
            if style == CombatStyle::Defensive {
                // Longrange splits the XP between Ranged and Defence.
                self.grant_xp(Skill::Ranged, dmg * 2);
                self.grant_xp(Skill::Defence, dmg * 2);
            } else {
                self.grant_xp(Skill::Ranged, dmg * 4);
            }
        } else {
            match style {
                CombatStyle::Accurate => self.grant_xp(Skill::Attack, dmg * 4),
                CombatStyle::Aggressive => self.grant_xp(Skill::Strength, dmg * 4),
                CombatStyle::Defensive => self.grant_xp(Skill::Defence, dmg * 4),
                CombatStyle::Controlled => {
                    self.grant_xp_tenths(Skill::Attack, third);
                    self.grant_xp_tenths(Skill::Strength, third);
                    self.grant_xp_tenths(Skill::Defence, third);
                }
            }
        }
        self.grant_xp_tenths(Skill::Hitpoints, third);
    }

    /// Puts down the loot of monsters whose death animation has finished.
    pub(super) fn land_pending_drops(&mut self) {
        let now = self.tick_count;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending_drops)
            .into_iter()
            .partition(|(tick, _, _)| *tick <= now);
        self.pending_drops = later;
        for (_, pos, drops) in due {
            for d in drops {
                self.world.spawn_ground_item(d, pos);
            }
        }
    }

    pub(crate) fn handle_npc_death(&mut self, kind: NpcKind, drop_pos: TilePos) {
        if kind == NpcKind::NightStalker {
            let (slain, msg) = self
                .quests
                .night_stalker_slain(&mut self.inventory, &mut self.skills);
            self.log_game(msg);
            if !slain {
                if let Some(n) = self
                    .npcs
                    .iter_mut()
                    .find(|n| n.kind == NpcKind::NightStalker && !n.is_alive())
                {
                    n.current_hp = n.kind.stats().max_hp / 2;
                    n.respawn_timer = 0;
                }
                return;
            }
        }
        let drops = kind.roll_drops();
        // Drops worth 1,000 gp or more at Trading Post prices get a chat line.
        for d in &drops {
            let value = TradingPost::value_of(std::slice::from_ref(d));
            if d.id != ItemId::Coins && value >= VALUABLE_DROP_GP {
                let name = d.id.def().name;
                let what = if d.amount > 1 {
                    format!("{} x {name}", d.amount)
                } else {
                    name.to_string()
                };
                self.log_game(format!("Valuable drop: {what} ({} coins)", commas(value)));
            }
        }
        if kind.is_boss() {
            let name = kind.stats().name;
            let kc = self.pvm.boss_kc.entry(name.to_string()).or_insert(0);
            *kc += 1;
            let kc = *kc;
            self.log_game(format!("Your {name} kill count is now {kc}."));
            self.emit(crate::event::Event::Screenshot(
                crate::event::Shot::BossKill,
            ));
        }
        self.pvm.loot.record(kind.stats().name, &drops);
        self.pending_drops
            .push((self.tick_count + DROP_DELAY_TICKS, drop_pos, drops));
        if matches!(kind, NpcKind::Goblin | NpcKind::Raider) {
            let kc_msg = self.keep.add_keep_kc();
            self.log_game(kc_msg);
        }
        if let Some(slayer_msg) = self.pvm.on_npc_killed(kind, &mut self.skills) {
            self.log_game(slayer_msg);
        }
        if kind == NpcKind::Vyrnax && self.quests.wyrmbane == QuestStatus::InProgress {
            self.quests.wyrmbane = QuestStatus::Completed;
            self.grant_xp(Skill::Strength, 18650);
            self.grant_xp(Skill::Defence, 18650);
            self.log_game("Quest Complete: Wyrmbane! You earned 2 Quest Points and unlocked Starmetal Platebodies!");
        }
    }
}
