//! The spellbook: teleports, the combat bolts and the ancient spells.

use crate::GameState;
use crate::assets::anim::{self, Act};
use crate::combat::NpcKind;
use crate::event::{Event, Sfx};
use crate::legacy::legacy;
use crate::projectiles::{Projectile, ProjectileKind};
use crate::rules::{accuracy, hit_delay};
use crate::sim::hits::HitTarget;
use crate::special_combat;
use crate::spells::TELEPORTS;
use crate::types::{ItemId, Skill, TilePos};

/// Ticks between casts.
const SPELL_ATTACK_SPEED: u8 = 5;

/// A single-target bolt that auto-aims at the nearest attackable creature in range.
pub(super) struct Bolt {
    runes: &'static [(ItemId, u32)],
    missing_runes: &'static str,
    projectile: ProjectileKind,
    element: anim::Element,
    /// Damage rolls in `0..max_roll`.
    max_roll: u32,
    base_xp: u32,
}

pub(super) const GUST_BOLT: Bolt = Bolt {
    runes: &[(ItemId::AirRune, 1), (ItemId::MindRune, 1)],
    missing_runes: "You do not have enough Air and Mind runes to cast Gust Bolt.",
    projectile: ProjectileKind::GustBolt,
    element: anim::Element::Air,
    max_roll: 3,
    base_xp: 6,
};

pub(super) const FLAME_BOLT: Bolt = Bolt {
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
        if self.world.is_blightlands(self.player_pos)
            && self.world.blight_level(self.player_pos) > 20
        {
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
        self.teleport_player(dest);
        self.action.play(Act::Teleport, None, 4);
        self.grant_xp(Skill::Magic, spell.xp);
        self.log_game(format!("You cast {}.", spell.name));
    }

    pub(super) fn cast_home_teleport(&mut self) {
        self.teleport_player(legacy(32, 107));
        self.action.play(Act::Teleport, None, 4);
        self.log_game("You cast Home Teleport.");
    }

    /// Combat spells share the attack cooldown with melee.
    fn spell_on_cooldown(&mut self) -> bool {
        if self.attack_cooldown > 0 {
            self.log_game("You can't cast that yet.");
            return true;
        }
        false
    }

    pub(super) fn cast_bolt(&mut self, bolt: &Bolt) {
        if self.spell_on_cooldown() {
            return;
        }
        if bolt
            .runes
            .iter()
            .any(|(id, n)| self.inventory.count(*id) < *n)
        {
            self.log_game(bolt.missing_runes);
            return;
        }
        let Some(idx) = self.nearest_spell_target() else {
            self.log_game("There are no attackable targets within spell range.");
            return;
        };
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
        // Magic level here, so their Defence stands in for it in the defence roll.
        let delay = hit_delay::magic(self.player_pos.chebyshev_distance(npc_pos) as u32);
        self.projectiles.push(Projectile::timed(
            bolt.projectile,
            self.player_pos,
            npc_pos,
            delay,
        ));
        let attack = accuracy::max_roll(
            accuracy::effective_magic_attack(self.skills.get_level(Skill::Magic)),
            self.equipment.total_bonuses().attack_magic,
        );
        let defence = accuracy::npc_defence_roll(stats.defence, stats.defence_bonus);
        let dmg = if accuracy::roll_hit(attack, defence) {
            crate::rng::gen_range(0, bolt.max_roll)
        } else {
            0
        };
        self.queue_hit(HitTarget::Npc(npc_id), dmg, delay);
        self.grant_xp(Skill::Magic, bolt.base_xp + dmg * 2);
    }

    /// Index of the closest living, attackable NPC within 8 tiles and in line of sight.
    fn nearest_spell_target(&self) -> Option<usize> {
        self.npcs
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                n.is_alive()
                    && n.kind.stats().attackable
                    && n.pos.chebyshev_distance(self.player_pos) <= 8
                    && self.world.has_line_of_sight(self.player_pos, n.pos)
            })
            .min_by_key(|(_, n)| n.pos.manhattan_distance(self.player_pos))
            .map(|(i, _)| i)
    }

    /// Frost Storm (`ice`) or Crimson Drain: area spells that hit everything near the target.
    pub(super) fn cast_ancient(&mut self, ice: bool) {
        if self.spell_on_cooldown() {
            return;
        }
        let cast = special_combat::cast_ancient_spell(
            ice,
            self.player_pos,
            &self.world,
            &mut self.inventory,
            &mut self.npcs,
            &mut self.projectiles,
        );
        let (dmg, heal, msg) = match cast {
            Ok(hit) => hit,
            Err(e) => {
                self.log_game(e);
                return;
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
    }
}
