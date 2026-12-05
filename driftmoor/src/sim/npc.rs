//! NPC and bot phases of the tick: respawns, poison, aggression, chasing, wandering and attacks.

use crate::combat::{AttackStyle, NPC_DISTANCE_REACH, NpcKind, calculate_npc_hit};
use crate::projectiles::{Projectile, ProjectileKind};
use crate::rules::{aggression, hit_delay, multi};
use crate::sim::hits::{HitTarget, PendingHit};
use crate::types::{CombatStyle, EquipSlot, HitSplat, ItemId, Prayer, Skill, SplatKind, TilePos};
use crate::{GameState, PendingInteraction};
use std::collections::HashMap;

impl GameState {
    /// Moves and fights every NPC. Returns the damage they dealt to the player this tick.
    pub(super) fn tick_npcs(&mut self) -> u32 {
        let player_pos = self.player_pos;
        let player_bonus = self.equipment.total_bonuses();
        let player_style = self.effective_style();
        let has_antidragon = matches!(
            self.equipment.worn.get(&EquipSlot::Shield).map(|s| s.id),
            Some(ItemId::AntiDragonShield)
        );
        // A dying player draws no new attackers.
        let dying = self.dying_ticks > 0;
        let player_level = self.skills.combat_level();
        let tolerant = self.tolerance.tolerant();
        let in_blightlands = self.world.is_blightlands(player_pos);
        let mut total_dmg_to_player = 0;
        let mut poisoned_now = false;
        let mut poison_deaths: Vec<(NpcKind, TilePos)> = Vec::new();
        // NPCs don't walk onto each other's tiles (OSRS wiki: Safespot), so packs spread out.
        let mut taken: HashMap<TilePos, u32> = HashMap::new();
        for n in self.npcs.iter().filter(|n| n.is_alive()) {
            *taken.entry(n.pos).or_default() += 1;
        }
        fn move_npc(taken: &mut HashMap<TilePos, u32>, npc: &mut crate::combat::Npc, to: TilePos) {
            if let Some(c) = taken.get_mut(&npc.pos) {
                *c = c.saturating_sub(1);
            }
            *taken.entry(to).or_default() += 1;
            npc.pos = to;
        }
        for npc in &mut self.npcs {
            npc.prev_pos = npc.pos;
            npc.hitsplats.retain_mut(|h| {
                if h.ticks_remaining > 1 {
                    h.ticks_remaining -= 1;
                    true
                } else {
                    false
                }
            });
            if npc.respawn_timer > 0 {
                npc.respawn_timer -= 1;
                if npc.respawn_timer == 0 {
                    npc.pos = npc.spawn_pos;
                    npc.prev_pos = npc.spawn_pos;
                    npc.current_hp = npc.kind.stats().max_hp;
                    npc.target_bot_id = None;
                    npc.target_player = false;
                    npc.poison.cure();
                    npc.frozen_ticks = 0;
                    npc.freeze_immune_ticks = 0;
                }
                continue;
            }
            // Poison (see `rules::poison`): a green splat every 30 ticks, and it can kill.
            if let Some(dmg) = npc.poison.tick() {
                let dmg = dmg.min(npc.current_hp);
                npc.current_hp -= dmg;
                npc.hitsplats.push(HitSplat {
                    damage: dmg,
                    ticks_remaining: 3,
                    kind: SplatKind::Poison,
                });
                if npc.current_hp == 0 {
                    npc.die();
                    poison_deaths.push((npc.kind, npc.pos));
                    continue;
                }
            }
            if npc.attack_cooldown > 0 {
                npc.attack_cooldown -= 1;
            }
            let frozen = npc.tick_freeze();
            let stats = npc.kind.stats();
            // Ordinary monsters ignore players over twice their level (not in the
            // Blightlands) and grow tolerant after 10 minutes (see `rules::aggression`).
            let picks_fights = npc.kind.always_aggressive()
                || (!tolerant
                    && (in_blightlands
                        || aggression::attacks_level(player_level, stats.combat_level)));
            // It hunts 5 tiles around itself, but only for a player within its aggression
            // range of its spawn, so a chase never starts again out past its leash.
            let reach = match npc.kind.attack_style() {
                AttackStyle::Melee => 1,
                _ => NPC_DISTANCE_REACH as i32,
            };
            if stats.aggressive
                && picks_fights
                && !dying
                && npc.footprint().distance(player_pos) <= 5
                && aggression::in_aggression_range(npc.spawn_pos, player_pos, reach)
            {
                npc.target_player = true;
            }
            if npc.target_player {
                // Melee reaches only the four tiles beside the NPC (OSRS wiki: Attack range);
                // ranged and magic reach a few tiles in line of sight.
                // A big monster reaches from the edge of its footprint nearest the player.
                let style = npc.kind.attack_style();
                let fp = npc.footprint();
                let near = fp.nearest(player_pos);
                let in_reach = match style {
                    AttackStyle::Melee => fp.in_melee_reach(player_pos),
                    AttackStyle::Ranged | AttackStyle::Magic => {
                        let d = near.chebyshev_distance(player_pos) as u32;
                        (1..=NPC_DISTANCE_REACH).contains(&d)
                            && self.world.has_line_of_sight(near, player_pos)
                    }
                };
                // Outside multicombat areas a monster waits its turn while the player is
                // fighting something else.
                let me = PendingInteraction::AttackNpc(npc.id);
                let my_turn =
                    multi::may_attack(player_pos, self.fighting.as_ref(), &me, self.tick_count);
                if in_reach {
                    if npc.attack_cooldown == 0 && my_turn {
                        self.fighting = Some((me, self.tick_count));
                        npc.attack_cooldown = stats.attack_speed;
                        if npc.kind == NpcKind::Vyrnax && crate::rng::gen_range(0, 3) == 0 {
                            // Dragonfire lands after the magic hit delay (OSRS wiki: Hit delay).
                            let delay =
                                hit_delay::magic(npc.pos.chebyshev_distance(player_pos) as u32);
                            self.projectiles.push(Projectile::timed(
                                ProjectileKind::Dragonfire,
                                npc.pos,
                                player_pos,
                                delay,
                            ));
                            let dmg = if has_antidragon {
                                crate::rng::gen_range(0, 4)
                            } else {
                                crate::rng::gen_range(12, 28)
                            };
                            self.pending_hits.push(PendingHit {
                                target: HitTarget::Player,
                                damage: dmg,
                                land_tick: self.tick_count + delay as u64,
                            });
                            self.attacked_by = Some(PendingInteraction::AttackNpc(npc.id));
                            continue;
                        }
                        let dmg = calculate_npc_hit(
                            stats,
                            style,
                            npc.kind.melee_type(),
                            &self.skills,
                            &player_bonus,
                            player_style,
                            &self.active_prayers,
                        );
                        if style != AttackStyle::Melee {
                            // Arrows and spells land after their hit delay (OSRS wiki: Hit delay).
                            let d = npc.pos.chebyshev_distance(player_pos) as u32;
                            let (kind, delay) = match style {
                                AttackStyle::Ranged => (ProjectileKind::Arrow, hit_delay::bow(d)),
                                _ => (ProjectileKind::GustBolt, hit_delay::magic(d)),
                            };
                            self.projectiles
                                .push(Projectile::timed(kind, npc.pos, player_pos, delay));
                            self.pending_hits.push(PendingHit {
                                target: HitTarget::Player,
                                damage: dmg,
                                land_tick: self.tick_count + delay as u64,
                            });
                            self.attacked_by = Some(PendingInteraction::AttackNpc(npc.id));
                            continue;
                        }
                        if dmg > 0
                            && matches!(npc.kind, NpcKind::GiantFrog | NpcKind::NightStalker)
                            && !self.spec.poison.is_active()
                            && crate::rng::gen_range(0, 6) == 0
                        {
                            self.spec.poison.inflict(3);
                            poisoned_now = true;
                        }
                        total_dmg_to_player += dmg;
                        self.attacked_by = Some(PendingInteraction::AttackNpc(npc.id));
                        self.player_hitsplats.push(HitSplat {
                            damage: dmg,
                            ticks_remaining: 3,
                            kind: SplatKind::Damage,
                        });
                    }
                } else if frozen {
                    // Frozen in place: can still fight back, but can't chase.
                } else if npc.pos.chebyshev_distance(npc.spawn_pos) < 12 {
                    // A straight step at the player, never a detour: an NPC stuck behind an
                    // obstacle stays stuck (a safespot) until the leash pulls it home.
                    let occupied = |t: TilePos| taken.get(&t).is_some_and(|&c| c > 0);
                    // A big monster never steps on top of the player.
                    let size = npc.kind.size();
                    if let Some(step) = self.world.npc_step(npc.pos, player_pos, occupied)
                        && (size <= 1
                            || !crate::types::Footprint { sw: step, size }.contains(player_pos))
                    {
                        move_npc(&mut taken, npc, step);
                    }
                } else {
                    // Pulled too far from home: give up and walk back.
                    npc.target_player = false;
                    npc.wander_to = Some(npc.spawn_pos);
                }
            } else if !frozen {
                // Idle: now and then pick a spot within the wander range and walk there.
                let radius = npc.kind.wander_radius();
                if npc.wander_to.is_none() && radius > 0 && crate::rng::gen_range(0, 8) == 0 {
                    let dest = TilePos::new(
                        npc.spawn_pos.x + crate::rng::gen_range(-radius, radius + 1),
                        npc.spawn_pos.y + crate::rng::gen_range(-radius, radius + 1),
                    );
                    if dest != npc.pos && self.world.is_tile_walkable(dest) {
                        npc.wander_to = Some(dest);
                    }
                }
                if let Some(dest) = npc.wander_to {
                    let occupied = |t: TilePos| taken.get(&t).is_some_and(|&c| c > 0);
                    match self.world.npc_walk_step(npc.pos, dest, occupied) {
                        Some(step) => move_npc(&mut taken, npc, step),
                        // A monster heading home steps around whatever blocks the way.
                        None if dest == npc.spawn_pos => {
                            let detour = self.world.find_path(npc.pos, dest, true).front().copied();
                            if let Some(step) = detour.filter(|&t| !occupied(t)) {
                                move_npc(&mut taken, npc, step);
                            }
                        }
                        None => npc.wander_to = None,
                    }
                    if npc.pos == dest {
                        npc.wander_to = None;
                    }
                }
            }
        }
        if poisoned_now {
            self.log_game("You have been poisoned!");
        }
        for (kind, pos) in poison_deaths {
            self.handle_npc_death(kind, pos);
        }
        total_dmg_to_player
    }

    /// Runs every bot's turn. Returns the damage bots dealt to the player this tick.
    pub(super) fn tick_bots(&mut self) -> u32 {
        let mut total_dmg_to_player = 0;
        let trading = self.active_trade.as_ref().map(|t| t.bot_id);
        // The player's slash defence: boosted Defence, the stance bonus (folded into the
        // +9 the melee roll adds), the armour's slash bonus, and Ward against Melee.
        let stance = match self.combat_style {
            CombatStyle::Defensive => 3,
            CombatStyle::Controlled => 1,
            _ => 0,
        };
        let def_level = (self.skills.boosted_level(Skill::Defence) + stance).saturating_sub(1);
        let def_bonus = self.equipment.total_bonuses().defence_slash;
        let warded = self.active_prayers.contains(&Prayer::WardMelee);
        let player_combat = self.skills.combat_level();
        for bot in &mut self.bots {
            // A bot in a trade window with the player waits for it to finish.
            if trading == Some(bot.id) {
                continue;
            }
            let swung = bot.tick(
                &mut self.world,
                &mut self.npcs,
                self.player_pos,
                player_combat,
                &mut self.chat_log,
            );
            if swung {
                let bot_dmg = bot.pker_hit(def_level, def_bonus, warded);
                total_dmg_to_player += bot_dmg;
                self.attacked_by = Some(PendingInteraction::AttackBot(bot.id));
                self.fighting = Some((PendingInteraction::AttackBot(bot.id), self.tick_count));
                self.player_hitsplats.push(HitSplat {
                    damage: bot_dmg,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
            }
        }
        total_dmg_to_player
    }
}
