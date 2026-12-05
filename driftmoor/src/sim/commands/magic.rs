//! The spellbook: teleports, the combat bolts and the ancient spells.

use crate::assets::anim::{self, Act};
use crate::combat::NpcKind;
use crate::event::{Event, Sfx};
use crate::legacy::legacy;
use crate::projectiles::{Projectile, ProjectileKind};
use crate::rules::{accuracy, hit_delay, multi, teleport};
use crate::sim::hits::HitTarget;
use crate::sim::teleport::Channel;
use crate::special_combat;
use crate::spells::{CombatSpell, SPELL_RANGE, TELEPORTS};
use crate::types::{ItemId, Skill, TilePos};
use crate::{GameState, PendingInteraction};

/// Ticks between casts.
const SPELL_ATTACK_SPEED: u8 = 5;

/// A single-target bolt.
struct Bolt {
    runes: &'static [(ItemId, u32)],
    missing_runes: &'static str,
    projectile: ProjectileKind,
    element: anim::Element,
    /// Damage rolls in `0..max_roll`.
    max_roll: u32,
    base_xp: u32,
}

const GUST_BOLT: Bolt = Bolt {
    runes: &[(ItemId::AirRune, 1), (ItemId::MindRune, 1)],
    missing_runes: "You do not have enough Air and Mind runes to cast Gust Bolt.",
    projectile: ProjectileKind::GustBolt,
    element: anim::Element::Air,
    max_roll: 3,
    base_xp: 6,
};

const FLAME_BOLT: Bolt = Bolt {
    runes: &[
        (ItemId::FireRune, 3),
        (ItemId::AirRune, 2),
        (ItemId::MindRune, 1),
    ],
    missing_runes: "You need 3 Fire runes, 2 Air runes, and 1 Mind rune for Flame Bolt.",
    projectile: ProjectileKind::FlameBolt,
    element: anim::Element::Fire,
    max_roll: 9,
    base_xp: 12,
};

impl GameState {
    pub(super) fn cast_teleport(&mut self, i: usize) {
        let Some(spell) = TELEPORTS.get(i) else {
            return;
        };
        if self.skills.get_level(Skill::Magic) < spell.level {
            self.log_game(format!(
                "You need a Magic level of {} to cast {}.",
                spell.level, spell.name
            ));
            return;
        }
        if let Some((id, n)) = spell
            .runes
            .iter()
            .find(|(id, n)| self.inventory.count(*id) < *n)
        {
            self.log_game(format!(
                "You need {} {}s to cast {}.",
                n,
                id.def().name.to_lowercase(),
                spell.name
            ));
            return;
        }
        if self.teleporting.is_some() {
            return;
        }
        if self.world.blight_level(self.player_pos) > teleport::MAX_BLIGHT_LEVEL {
            self.log_game(
                "A magical force stops you from teleporting this deep in the Blightlands.",
            );
            return;
        }
        for (id, n) in spell.runes {
            self.inventory.remove_amount(*id, *n);
        }
        let target = spell.target();
        let dest = (0..12)
            .flat_map(|r| {
                (-r..=r).flat_map(move |dy| {
                    (-r..=r).map(move |dx| TilePos::new(target.x + dx, target.y + dy))
                })
            })
            .find(|p| self.world.is_tile_walkable(*p))
            .unwrap_or(legacy(32, 107));
        self.start_teleport(dest, teleport::CITY_TICKS, Channel::City);
        self.grant_xp(Skill::Magic, spell.xp);
        self.log_game(format!("You cast {}.", spell.name));
    }

    /// Picks a combat spell to cast at the next click, if the player has the Magic level.
    pub(super) fn arm_spell(&mut self, spell: Option<CombatSpell>) {
        if let Some(spell) = spell
            && !self.has_spell_level(spell)
        {
            self.ui.armed_spell = None;
            return;
        }
        self.ui.armed_spell = spell;
    }

    /// Casts `spell` at an NPC, walking into range first.
    pub(super) fn cast_on(&mut self, spell: CombatSpell, npc_id: usize) {
        self.ui.armed_spell = None;
        if !self.has_spell_level(spell) {
            return;
        }
        self.player_path.clear();
        self.pending_interaction = Some(PendingInteraction::CastNpc(spell, npc_id));
    }

    fn has_spell_level(&mut self, spell: CombatSpell) -> bool {
        if self.skills.get_level(Skill::Magic) < spell.level() {
            self.log_game(format!(
                "You need a Magic level of {} to cast {}.",
                spell.level(),
                spell.name()
            ));
            return false;
        }
        true
    }

    /// The interaction phase of a cast: walk until the target is within 10 tiles and in
    /// sight, then cast once when the attack delay allows.
    pub(crate) fn cast_at_npc(&mut self, spell: CombatSpell, npc_id: usize) {
        let Some(idx) = self
            .npcs
            .iter()
            .position(|n| n.id == npc_id && n.is_alive() && n.kind.stats().attackable)
        else {
            self.pending_interaction = None;
            return;
        };
        let fp = self.npcs[idx].footprint();
        let target = fp.nearest(self.player_pos);
        let dist = self.player_pos.chebyshev_distance(target);
        if fp.contains(self.player_pos) {
            // Under a big monster: step out before casting.
            if !self.chase(fp.sw, |g| g.world.find_path_to_footprint(g.player_pos, fp)) {
                self.pending_interaction = None;
            }
            return;
        }
        if dist > SPELL_RANGE || !self.world.has_line_of_sight(self.player_pos, target) {
            if !self.chase(fp.sw, |g| g.world.player_route(g.player_pos, target, true)) {
                self.pending_interaction = None;
            }
            return;
        }
        self.player_path.clear();
        if self.attack_cooldown > 0 {
            return;
        }
        self.pending_interaction = None;
        let me = PendingInteraction::AttackNpc(npc_id);
        if !multi::may_attack(
            self.player_pos,
            self.fighting.as_ref(),
            &me,
            self.tick_count,
        ) {
            self.log_game("You're already fighting something else.");
            return;
        }
        let cast = match spell {
            CombatSpell::GustBolt => self.cast_bolt(&GUST_BOLT, idx),
            CombatSpell::FlameBolt => self.cast_bolt(&FLAME_BOLT, idx),
            CombatSpell::FrostStorm => self.cast_ancient(true, idx),
            CombatSpell::CrimsonDrain => self.cast_ancient(false, idx),
        };
        if cast {
            self.fighting = Some((me, self.tick_count));
        }
    }

    /// The player's magic attack roll.
    fn magic_attack_roll(&self) -> u32 {
        accuracy::max_roll(
            accuracy::effective_magic_attack(self.skills.get_level(Skill::Magic)),
            self.equipment.total_bonuses().attack_magic,
        )
    }

    /// Casts a bolt at `npcs[idx]`. Returns false, with a message, without the runes.
    fn cast_bolt(&mut self, bolt: &Bolt, idx: usize) -> bool {
        if bolt
            .runes
            .iter()
            .any(|(id, n)| self.inventory.count(*id) < *n)
        {
            self.log_game(bolt.missing_runes);
            return false;
        }
        for (id, n) in bolt.runes {
            self.inventory.remove_amount(*id, *n);
        }
        self.attack_cooldown = SPELL_ATTACK_SPEED;
        let (npc_id, npc_pos, stats) = {
            let n = &self.npcs[idx];
            (n.id, n.pos, n.kind.stats())
        };
        self.action.play(Act::Cast(bolt.element), Some(npc_pos), 3);
        // Rolled now, landing after the magic hit delay (OSRS wiki: Hit delay). NPCs have no
        // Magic level here, so their Defence stands in for it in the defence roll. A miss
        // splashes: no hitsplat, only the base XP.
        let delay = hit_delay::magic(self.player_pos.chebyshev_distance(npc_pos) as u32);
        self.projectiles.push(Projectile::timed(
            bolt.projectile,
            self.player_pos,
            npc_pos,
            delay,
        ));
        let defence = accuracy::npc_defence_roll(stats.defence, stats.defence_bonus);
        if accuracy::roll_hit(self.magic_attack_roll(), defence) {
            let dmg = crate::rng::gen_range(0, bolt.max_roll);
            // Rolls run 0..max_roll, so the top roll is max_roll - 1.
            let max = crate::combat::is_trimmed_max_hit(dmg, bolt.max_roll - 1);
            let target = if max {
                HitTarget::NpcMax(npc_id)
            } else {
                HitTarget::Npc(npc_id)
            };
            self.queue_hit(target, dmg, delay);
            self.grant_xp(Skill::Magic, bolt.base_xp + dmg * 2);
        } else {
            self.queue_hit(HitTarget::Splash(npc_id), 0, delay);
            self.grant_xp(Skill::Magic, bolt.base_xp);
        }
        true
    }

    /// Frost Storm (`ice`) or Crimson Drain at `npcs[idx]`: area spells that hit everything
    /// near the target.
    fn cast_ancient(&mut self, ice: bool, idx: usize) -> bool {
        let attack_roll = self.magic_attack_roll();
        let cast = special_combat::cast_ancient_spell(
            ice,
            self.player_pos,
            idx,
            attack_roll,
            &mut self.inventory,
            &mut self.npcs,
            &mut self.projectiles,
        );
        let (dmg, heal, msg, _) = match cast {
            Ok(hit) => hit,
            Err(e) => {
                self.log_game(e);
                return false;
            }
        };
        self.attack_cooldown = SPELL_ATTACK_SPEED;
        let element = if ice {
            anim::Element::Ice
        } else {
            anim::Element::Blood
        };
        self.action.play(Act::Cast(element), None, 3);
        self.emit(Event::Sound(Sfx::hit(dmg)));
        let max_hp = self.skills.get_level(Skill::Hitpoints);
        self.player_hp = (self.player_hp + heal).min(max_hp);
        self.log_game(msg);
        self.grant_xp(Skill::Magic, 30 + dmg * 2);
        let dead: Vec<(NpcKind, TilePos)> = self
            .npcs
            .iter_mut()
            .filter(|n| n.current_hp == 0 && n.respawn_timer == 0)
            .map(|n| {
                n.die();
                (n.kind, n.pos)
            })
            .collect();
        for (kind, pos) in dead {
            self.handle_npc_death(kind, pos);
        }
        true
    }
}
