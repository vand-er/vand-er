//! The player's queued interaction (the thing they last clicked): walk until in reach, then act.
//! Runs once per tick after the player moves.

use crate::assets::anim::Act;
use crate::banner_clash;
use crate::banner_clash::CwTeam;
use crate::combat::{Npc, NpcKind, calculate_melee_hit, is_trimmed_max_hit, melee_max_hit};
use crate::keep::{self, KeepState};
use crate::quests::QuestStatus;
use crate::rules::{hit_delay, multi};
use crate::sim::hits::HitTarget;
use crate::trade::TradeSession;
use crate::types::{EquipSlot, ItemId, Skill};
use crate::world::ObjectKind;
use crate::{GameState, PendingInteraction};

/// Bots carry no tracked equipment, so their defence bonus is a flat stand-in.
const BOT_DEFENCE_BONUS: i32 = 25;

impl GameState {
    pub(super) fn tick_pending_interaction(&mut self) {
        let Some(pending) = self.pending_interaction.clone() else {
            return;
        };
        match pending {
            PendingInteraction::Object(obj_id) => self.walk_to_object(obj_id),
            PendingInteraction::AttackNpc(npc_id) => self.attack_npc(npc_id),
            PendingInteraction::CastNpc(spell, npc_id) => self.cast_at_npc(spell, npc_id),
            PendingInteraction::AttackBot(bot_id) => self.attack_bot(bot_id),
            PendingInteraction::TradeBot(bot_id) => self.trade_bot(bot_id),
            PendingInteraction::FollowBot(bot_id) => self.follow_bot(bot_id),
            PendingInteraction::TalkNpc(npc_id) => self.talk_npc(npc_id, false),
            PendingInteraction::SlayerRewards(npc_id) => self.talk_npc(npc_id, true),
            PendingInteraction::TakeGroundItem(gid) => self.take_ground_item(gid),
        }
    }

    /// Walks to an object and uses it once adjacent.
    fn walk_to_object(&mut self, obj_id: usize) {
        if let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() {
            // The Keep Door can be opened from anywhere inside the throne room.
            let leaving_keep =
                obj.kind == ObjectKind::KeepDoor && keep::in_throne_room(self.player_pos);
            if self.world.can_use_object(self.player_pos, &obj) || leaving_keep {
                self.handle_object_interaction(obj_id);
            } else if self.player_path.is_empty() {
                self.player_path = self.world.player_path_to_object(self.player_pos, &obj);
                if self.player_path.is_empty() {
                    self.pending_interaction = None;
                    self.log_game("I can't reach that!");
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Closes to attack range, then attacks whenever the attack cooldown allows. Melee lands
    /// at once; an arrow lands after the bow's hit delay.
    fn attack_npc(&mut self, npc_id: usize) {
        let Some(idx) = self
            .npcs
            .iter()
            .position(|n| n.id == npc_id && n.is_alive())
        else {
            self.pending_interaction = None;
            return;
        };
        // A big monster is reached at the footprint tile nearest the player.
        let fp = self.npcs[idx].footprint();
        let npc_pos = fp.nearest(self.player_pos);
        if !self.in_footprint_reach(fp) {
            self.chase(fp.sw, |g| g.path_into_footprint_reach(fp));
            return;
        }
        self.player_path.clear();
        if self.attack_cooldown > 0 {
            return;
        }
        let me = PendingInteraction::AttackNpc(npc_id);
        if !multi::may_attack(
            self.player_pos,
            self.fighting.as_ref(),
            &me,
            self.tick_count,
        ) {
            self.pending_interaction = None;
            self.log_game("You're already fighting something else.");
            return;
        }
        self.fighting = Some((me, self.tick_count));
        let stats = self.npcs[idx].kind.stats();
        if self.is_using_ranged() {
            let Some((dmg, max)) = self.fire_arrow(npc_pos, stats.defence, stats.defence_bonus)
            else {
                self.pending_interaction = None;
                return;
            };
            self.attack_cooldown = self.player_attack_speed();
            self.play_attack(true, npc_pos);
            let delay = hit_delay::bow(self.player_pos.chebyshev_distance(npc_pos) as u32);
            let target = if is_trimmed_max_hit(dmg, max) {
                HitTarget::NpcMax(npc_id)
            } else {
                HitTarget::Npc(npc_id)
            };
            self.queue_hit(target, dmg, delay);
            self.grant_combat_xp(dmg, true);
            return;
        }
        self.attack_cooldown = self.player_attack_speed();
        self.play_attack(false, npc_pos);
        let bonus = self.equipment.total_bonuses();
        let attack_type = self.melee_attack_type();
        let def_bonus = self.npcs[idx].kind.melee_defence(attack_type);
        // A special can hit more than once; each hit lands with its own hitsplat.
        let mut spec_hits = Vec::new();
        let style = self.effective_style();
        let max_hit = melee_max_hit(&self.skills, &bonus, style, &self.active_prayers);
        let mut special = false;
        let hits: Vec<u32> = if let Some((spec_dmg, spec_msg)) = self.spec.try_fire_melee_spec(
            &self.skills,
            &self.equipment,
            self.effective_style(),
            attack_type,
            &self.active_prayers,
            stats.defence,
            def_bonus,
            &mut spec_hits,
        ) {
            self.log_game(spec_msg);
            special = true;
            let weapon = self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
            if let Some(spec) = crate::assets::anim::spec_for(weapon) {
                let ticks = self.attack_cooldown.max(2);
                self.action.play(
                    crate::assets::anim::Act::Special(spec),
                    Some(npc_pos),
                    ticks,
                );
            }
            // Venomfang only poisons when the special actually lands.
            if spec_dmg > 0
                && matches!(
                    self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
                    Some(ItemId::VenomfangDagger)
                )
            {
                self.npcs[idx].poison.inflict(6);
            }
            spec_hits.iter().map(|h| h.damage).collect()
        } else {
            vec![calculate_melee_hit(
                &self.skills,
                &bonus,
                self.effective_style(),
                attack_type,
                &self.active_prayers,
                stats.defence,
                def_bonus,
                false,
            )]
        };
        self.grant_combat_xp(hits.iter().sum(), false);
        for dmg in hits {
            // A special's hits don't follow the normal max, so they stay plain.
            let max = !special && is_trimmed_max_hit(dmg, max_hit);
            self.land_hit_on_npc(npc_id, dmg, max);
        }
    }

    /// Player-vs-bot combat, only in the Blightlands or a Banner Clash arena.
    fn attack_bot(&mut self, bot_id: usize) {
        let bot_pos = self
            .bots
            .iter()
            .find(|b| b.id == bot_id && b.dying_ticks == 0)
            .map(|b| b.pos);
        if bot_pos.is_none() {
            self.pending_interaction = None;
            return;
        }
        let pvp_ok = bot_pos.is_some_and(|bp| {
            (self.world.is_blightlands(self.player_pos) && self.world.is_blightlands(bp))
                || (self.cw.active
                    && banner_clash::in_arena(self.player_pos)
                    && banner_clash::in_arena(bp))
        });
        if !pvp_ok {
            self.log_game("You can only attack other players in the Blightlands or Banner Clash!");
            self.pending_interaction = None;
            return;
        }
        let Some(bidx) = self.bots.iter().position(|b| b.id == bot_id) else {
            return;
        };
        // In the Blightlands the combat-level gap must fit the Blightlands level.
        // https://oldschool.runescape.wiki/w/Wilderness#Wilderness_levels
        if !banner_clash::in_arena(self.player_pos)
            && !self.bots[bidx].can_pk(&self.world, self.player_pos, self.skills.combat_level())
        {
            self.log_game(
                "Your level difference is too great! You need to move deeper into the Blightlands.",
            );
            self.pending_interaction = None;
            return;
        }
        let bpos = self.bots[bidx].pos;
        if !self.in_attack_reach(bpos) {
            self.chase(bpos, |g| g.path_into_reach(bpos));
            return;
        }
        self.player_path.clear();
        if self.attack_cooldown > 0 {
            return;
        }
        let def_lvl = self.bots[bidx].skills.get_level(Skill::Defence);
        if self.is_using_ranged() {
            let Some((dmg, _)) = self.fire_arrow(bpos, def_lvl, BOT_DEFENCE_BONUS) else {
                self.pending_interaction = None;
                return;
            };
            self.attack_cooldown = self.player_attack_speed();
            self.play_attack(true, bpos);
            let delay = hit_delay::bow(self.player_pos.chebyshev_distance(bpos) as u32);
            self.queue_hit(HitTarget::Bot(bot_id), dmg, delay);
            self.grant_combat_xp(dmg, true);
            return;
        }
        self.attack_cooldown = self.player_attack_speed();
        self.play_attack(false, bpos);
        let dmg = calculate_melee_hit(
            &self.skills,
            &self.equipment.total_bonuses(),
            self.effective_style(),
            self.melee_attack_type(),
            &self.active_prayers,
            def_lvl,
            BOT_DEFENCE_BONUS,
            false,
        );
        self.grant_combat_xp(dmg, false);
        self.land_hit_on_bot(bot_id, dmg);
    }

    /// Follows a bot until close enough to send a trade offer.
    fn trade_bot(&mut self, bot_id: usize) {
        if let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) {
            if self.world.can_converse(self.player_pos, bot.pos, false) {
                self.player_path.clear();
                self.pending_interaction = None;
                self.active_trade = Some(TradeSession::start_with_bot(bot));
                let name = bot.name;
                let bpos = bot.pos;
                self.action.play(Act::Talk, Some(bpos), 3);
                self.log_game(format!("Sending trade offer to {}...", name));
            } else {
                // Follow the bot wherever it goes.
                let bpos = bot.pos;
                if !self.chase(bpos, |g| {
                    g.world.find_path_to_converse(g.player_pos, bpos, false)
                }) {
                    self.pending_interaction = None;
                    self.log_game("I can't reach that!");
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Follows a bot: re-paths each tick toward the tile it just left, so the player trails
    /// one step behind. https://oldschool.runescape.wiki/w/Follow
    fn follow_bot(&mut self, bot_id: usize) {
        let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) else {
            self.pending_interaction = None;
            return;
        };
        let behind = if bot.prev_pos != bot.pos {
            bot.prev_pos
        } else {
            bot.pos
        };
        if self.player_pos == behind
            || (self.player_pos.is_cardinal_to(bot.pos) && behind == bot.pos)
        {
            self.player_path.clear();
            return;
        }
        let bpos = bot.pos;
        self.chase(behind, |g| {
            if behind == bpos {
                g.world.find_path_to_melee(g.player_pos, bpos)
            } else {
                g.world.player_route(g.player_pos, behind, false)
            }
        });
    }

    /// Walks to an NPC and talks to it (quests, banks, shops, minigames).
    /// Walks up to an NPC and talks to it, or (`rewards`) opens the slayer master's rewards.
    fn talk_npc(&mut self, npc_id: usize, rewards: bool) {
        let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() else {
            self.pending_interaction = None;
            return;
        };
        let counter = npc.kind == NpcKind::Banker;
        if self.world.can_converse(self.player_pos, npc.pos, counter) {
            self.pending_interaction = None;
            let talk = if npc.kind == NpcKind::Banker {
                Act::Bank
            } else {
                Act::Talk
            };
            self.action.play(talk, Some(npc.pos), 4);
            if rewards {
                self.close_windows();
                self.ui.slayer_rewards = Some(0);
                self.window_anchor = Some(self.player_pos);
            } else {
                self.converse(&npc);
            }
        } else {
            // Follow the NPC wherever it wanders.
            let npos = npc.pos;
            if !self.chase(npos, |g| {
                g.world.find_path_to_converse(g.player_pos, npos, counter)
            }) {
                self.pending_interaction = None;
                self.log_game("I can't reach that!");
            }
        }
    }

    /// What talking to an NPC does: quest dialogue, a service window, or a greeting.
    fn converse(&mut self, npc: &Npc) {
        if let Some(reply) = self.quest_reply(npc.kind) {
            self.log_game(reply);
            return;
        }
        match npc.kind {
            NpcKind::Visitor(kind) => self.greet_visitor(kind),
            NpcKind::Pell => self.talk_to_herald(),
            NpcKind::Hollis => self.talk_to_hollis(),
            NpcKind::Banker => {
                self.collect_death_storage();
                self.ui.bank_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            NpcKind::Shopkeeper => {
                self.select_shop(npc.spawn_pos);
                self.ui.shop_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            NpcKind::MarketClerk => {
                self.ui.market_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            NpcKind::Tailor => self.open_makeover(),
            NpcKind::Tanner => self.talk_to_tanner(npc.kind.stats().name),
            NpcKind::Steward(i) => {
                let reply = self.pvm.respawn.choose(i, &mut self.inventory);
                self.log_game(format!("{}: {reply}", npc.kind.stats().name));
            }
            _ => {
                self.log_game(format!("{}: Good day, adventurer!", npc.kind.stats().name));
            }
        }
    }

    /// Quest givers and the slayer master answer with a line of dialogue (and may hand out
    /// items, XP or a task while doing so).
    fn quest_reply(&mut self, kind: NpcKind) -> Option<String> {
        let reply = match kind {
            NpcKind::Cook => self
                .quests
                .interact_cook(&mut self.inventory, &mut self.skills),
            NpcKind::Guildmaster => {
                if self.quests.wyrmbane == QuestStatus::InProgress
                    && matches!(
                        self.equipment.worn.get(&EquipSlot::Shield).map(|s| s.id),
                        Some(ItemId::AntiDragonShield)
                    )
                {
                    "Guildmaster: Slay Vyrnax in the north-east Volcanic Lair to earn the right to wear Starmetal Platebodies!".to_string()
                } else {
                    self.quests.interact_guildmaster(&mut self.inventory)
                }
            }
            NpcKind::Corwin => self.quests.interact_corwin(&mut self.inventory),
            NpcKind::Ada => self
                .quests
                .interact_ada(&mut self.inventory, &mut self.skills),
            NpcKind::Tomas => self.quests.interact_tomas(&mut self.inventory),
            NpcKind::Elsie => self.quests.interact_elsie(&mut self.inventory),
            NpcKind::Aldwin => self.quests.interact_aldwin(&mut self.inventory),
            NpcKind::Mirela => self.quests.interact_mirela(&mut self.inventory),
            NpcKind::Grubfoot => self
                .quests
                .interact_grubfoot(&mut self.inventory, &mut self.skills),
            NpcKind::Orrin => self.pvm.assign_slayer_task(&self.skills),
            _ => return None,
        };
        Some(reply)
    }

    /// Herald Pell trades in clash tickets, or starts a Banner Clash match.
    fn talk_to_herald(&mut self) {
        if self.cw.active {
            self.log_game("Herald Pell: A match is already under way!");
        } else if self.inventory.count(ItemId::ClashTicket) >= 5 {
            if let Ok(msg) = KeepState::exchange_clash_tickets(&mut self.inventory) {
                self.log_game(msg);
            }
        } else {
            let (spawn, msg) = self.cw.start_match(CwTeam::Azure);
            self.player_pos = spawn;
            self.player_prev_pos = spawn;
            self.player_mid_pos = None;
            self.player_path.clear();
            self.log_game(msg);
        }
    }

    /// Walks onto a ground item's tile and picks it up.
    fn take_ground_item(&mut self, gid: usize) {
        if let Some(pos_idx) = self.world.ground_items.iter().position(|g| g.id == gid) {
            let gpos = self.world.ground_items[pos_idx].pos;
            let beside = !self.world.is_tile_walkable(gpos);
            if gpos == self.player_pos || (beside && self.world.touches(self.player_pos, gpos)) {
                let item = self.world.ground_items[pos_idx].stack;
                if self.inventory.add_stack(item) {
                    self.world.ground_items.remove(pos_idx);
                    self.action.play(Act::Pickup, None, 2);
                } else {
                    self.log_game("You don't have enough inventory space to hold that item.");
                }
                self.pending_interaction = None;
            } else if self.player_path.is_empty() {
                self.player_path = self.world.player_path(self.player_pos, gpos, beside);
                if self.player_path.is_empty() {
                    self.pending_interaction = None;
                    self.log_game("I can't reach that!");
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }
}
