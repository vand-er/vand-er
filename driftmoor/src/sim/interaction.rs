//! The player's queued interaction (the thing they last clicked): walk until in reach, then act.
//! Runs once per tick after the player moves.

use crate::anim::Act;
use crate::banner_clash;
use crate::banner_clash::CwTeam;
use crate::combat::{NpcKind, calculate_melee_hit};
use crate::event::{Event, Sfx};
use crate::keep::{self, KeepState};
use crate::quests::QuestStatus;
use crate::trade::TradeSession;
use crate::types::{EquipSlot, HitSplat, ItemId, ItemStack, Skill};
use crate::world::ObjectKind;
use crate::{GameState, PendingInteraction};

impl GameState {
    pub(super) fn tick_pending_interaction(&mut self) {
        let Some(pending) = self.pending_interaction.clone() else {
            return;
        };
        match pending {
            PendingInteraction::Object(obj_id) => self.walk_to_object(obj_id),
            PendingInteraction::AttackNpc(npc_id) => self.attack_npc(npc_id),
            PendingInteraction::AttackBot(bot_id) => self.attack_bot(bot_id),
            PendingInteraction::TradeBot(bot_id) => self.trade_bot(bot_id),
            PendingInteraction::TalkNpc(npc_id) => self.talk_npc(npc_id),
            PendingInteraction::TakeGroundItem(gid) => self.take_ground_item(gid),
        }
    }

    /// Walks to an object and uses it once adjacent.
    fn walk_to_object(&mut self, obj_id: usize) {
        if let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() {
            // The Keep Door can be opened from anywhere inside the throne room.
            let leaving_keep =
                obj.kind == ObjectKind::KeepDoor && keep::in_throne_room(self.player_pos);
            if self.player_pos.chebyshev_distance(obj.pos) <= 1 || leaving_keep {
                self.handle_object_interaction(obj_id);
            } else if self.player_path.is_empty() {
                self.player_path = self.world.find_path(self.player_pos, obj.pos, true);
                if self.player_path.is_empty() {
                    self.pending_interaction = None;
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Closes to attack range, then attacks whenever the attack cooldown allows.
    fn attack_npc(&mut self, npc_id: usize) {
        if let Some(idx) = self
            .npcs
            .iter()
            .position(|n| n.id == npc_id && n.is_alive())
        {
            let npc_pos = self.npcs[idx].pos;
            let ranged = self.is_using_ranged();
            if self.in_attack_reach(npc_pos) {
                self.player_path.clear();
                if self.attack_cooldown == 0 {
                    self.attack_cooldown = self.equipment.attack_speed();
                    self.play_attack(ranged, npc_pos);
                    let stats = self.npcs[idx].kind.stats();
                    let bonus = self.equipment.total_bonuses();
                    let dmg = if ranged {
                        match self.fire_arrow(npc_pos) {
                            Some(d) => d,
                            None => {
                                self.pending_interaction = None;
                                0
                            }
                        }
                    } else if let Some((spec_dmg, spec_msg)) = self.spec.try_fire_melee_spec(
                        &self.skills,
                        &self.equipment,
                        self.combat_style,
                        &self.active_prayers,
                        stats.defence,
                        stats.defence_bonus,
                        &mut Vec::new(),
                    ) {
                        self.log_game(spec_msg);
                        // Venomfang only poisons when the special actually lands.
                        if spec_dmg > 0
                            && matches!(
                                self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
                                Some(ItemId::VenomfangDagger)
                            )
                        {
                            self.npcs[idx].poison = self.npcs[idx].poison.max(6);
                        }
                        spec_dmg
                    } else {
                        calculate_melee_hit(
                            &self.skills,
                            &bonus,
                            self.combat_style,
                            &self.active_prayers,
                            stats.defence,
                            stats.defence_bonus,
                            false,
                        )
                    };
                    self.emit(Event::Sound(Sfx::hit(dmg)));
                    self.npcs[idx].current_hp = self.npcs[idx].current_hp.saturating_sub(dmg);
                    self.npcs[idx].hitsplats.push(HitSplat {
                        damage: dmg,
                        ticks_remaining: 3,
                        is_heal: false,
                    });
                    self.npcs[idx].target_player = true;
                    self.grant_combat_xp(dmg, ranged);
                    if self.npcs[idx].current_hp == 0 {
                        let kind = self.npcs[idx].kind;
                        let drop_pos = self.npcs[idx].pos;
                        self.npcs[idx].die();
                        self.handle_npc_death(kind, drop_pos);
                        self.pending_interaction = None;
                    }
                }
            } else if self.player_path.is_empty() {
                self.player_path = self.world.find_path(self.player_pos, npc_pos, true);
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Player-vs-bot combat, only in the Blightlands or a Banner Clash arena.
    fn attack_bot(&mut self, bot_id: usize) {
        let bot_pos = self.bots.iter().find(|b| b.id == bot_id).map(|b| b.pos);
        let pvp_ok = bot_pos.is_some_and(|bp| {
            (self.world.is_blightlands(self.player_pos) && self.world.is_blightlands(bp))
                || (self.cw.active
                    && banner_clash::in_arena(self.player_pos)
                    && banner_clash::in_arena(bp))
        });
        if !pvp_ok {
            self.log_game("You can only attack other players in the Blightlands or Banner Clash!");
            self.pending_interaction = None;
        } else if let Some(bidx) = self.bots.iter().position(|b| b.id == bot_id) {
            let bpos = self.bots[bidx].pos;
            let ranged = self.is_using_ranged();
            if self.in_attack_reach(bpos) {
                self.player_path.clear();
                if self.attack_cooldown == 0 {
                    self.attack_cooldown = self.equipment.attack_speed();
                    self.play_attack(ranged, bpos);
                    let bonus = self.equipment.total_bonuses();
                    let def_lvl = self.bots[bidx].skills.get_level(Skill::Defence);
                    let dmg = if ranged {
                        match self.fire_arrow(bpos) {
                            Some(d) => d,
                            None => {
                                self.pending_interaction = None;
                                0
                            }
                        }
                    } else {
                        calculate_melee_hit(
                            &self.skills,
                            &bonus,
                            self.combat_style,
                            &self.active_prayers,
                            def_lvl,
                            25,
                            false,
                        )
                    };
                    self.emit(Event::Sound(Sfx::hit(dmg)));
                    self.bots[bidx].current_hp = self.bots[bidx].current_hp.saturating_sub(dmg);
                    self.bots[bidx].hitsplats.push(HitSplat {
                        damage: dmg,
                        ticks_remaining: 3,
                        is_heal: false,
                    });
                    self.grant_combat_xp(dmg, ranged);
                    if self.bots[bidx].current_hp == 0 {
                        let drop_pos = self.bots[bidx].pos;
                        let name = self.bots[bidx].name;
                        let bot = &mut self.bots[bidx];
                        bot.current_hp = bot.max_hp;
                        bot.pos = bot.spawn_pos;
                        bot.prev_pos = bot.spawn_pos;
                        bot.path.clear();
                        let old_target = bot.target_npc_id.take();
                        bot.target_obj_id = None;
                        // Release the NPC the bot was fighting.
                        if let Some(n) = self.npcs.iter_mut().find(|n| Some(n.id) == old_target) {
                            n.target_bot_id = None;
                        }
                        self.world.spawn_ground_item(
                            ItemStack {
                                id: ItemId::Bones,
                                amount: 1,
                            },
                            drop_pos,
                        );
                        self.log_game(format!("You have defeated {}!", name));
                        self.pending_interaction = None;
                    }
                }
            } else if self.player_path.is_empty() {
                self.player_path = self.world.find_path(self.player_pos, bpos, true);
            }
        }
    }

    /// Follows a bot until close enough to send a trade offer.
    fn trade_bot(&mut self, bot_id: usize) {
        if let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) {
            if self.player_pos.chebyshev_distance(bot.pos) <= 4 {
                self.player_path.clear();
                self.pending_interaction = None;
                self.active_trade = Some(TradeSession::start_with_bot(bot));
                let name = bot.name;
                let bpos = bot.pos;
                self.action.play(Act::Talk, Some(bpos), 3);
                self.log_game(format!("Sending trade offer to {}...", name));
            } else if self.player_path.is_empty() {
                // The bot moved on; follow it.
                let bpos = bot.pos;
                self.player_path = self.world.find_path(self.player_pos, bpos, true);
                if self.player_path.is_empty() {
                    self.pending_interaction = None;
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Walks to an NPC and talks to it (quests, banks, shops, minigames).
    fn talk_npc(&mut self, npc_id: usize) {
        if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
            if self.player_pos.chebyshev_distance(npc.pos) <= 2 {
                self.pending_interaction = None;
                let talk = if npc.kind == NpcKind::Banker {
                    Act::Bank
                } else {
                    Act::Talk
                };
                self.action.play(talk, Some(npc.pos), 4);
                match npc.kind {
                    NpcKind::Cook => {
                        let reply = self
                            .quests
                            .interact_cook(&mut self.inventory, &mut self.skills);
                        self.log_game(reply);
                    }
                    NpcKind::Guildmaster => {
                        let reply = if self.quests.wyrmbane == QuestStatus::InProgress
                            && matches!(
                                self.equipment.worn.get(&EquipSlot::Shield).map(|s| s.id),
                                Some(ItemId::AntiDragonShield)
                            ) {
                            "Guildmaster: Slay Vyrnax in the north-east Volcanic Lair to earn the right to wear Starmetal Platebodies!".to_string()
                        } else {
                            self.quests.interact_guildmaster(&mut self.inventory)
                        };
                        self.log_game(reply);
                    }
                    NpcKind::Corwin => {
                        let reply = self.quests.interact_corwin(&mut self.inventory);
                        self.log_game(reply);
                    }
                    NpcKind::Ada => {
                        let reply = self
                            .quests
                            .interact_ada(&mut self.inventory, &mut self.skills);
                        self.log_game(reply);
                    }
                    NpcKind::Tomas => {
                        let reply = self.quests.interact_tomas(&mut self.inventory);
                        self.log_game(reply);
                    }
                    NpcKind::Elsie => {
                        let reply = self.quests.interact_elsie(&mut self.inventory);
                        self.log_game(reply);
                    }
                    NpcKind::Aldwin => {
                        let reply = self.quests.interact_aldwin(&mut self.inventory);
                        self.log_game(reply);
                    }
                    NpcKind::Mirela => {
                        let reply = self.quests.interact_mirela(&mut self.inventory);
                        self.log_game(reply);
                    }
                    NpcKind::Grubfoot => {
                        let reply = self
                            .quests
                            .interact_grubfoot(&mut self.inventory, &mut self.skills);
                        self.log_game(reply);
                    }
                    NpcKind::Orrin => {
                        let reply = self.pvm.assign_slayer_task(&self.skills);
                        self.log_game(reply);
                    }
                    NpcKind::Pell if self.cw.active => {
                        self.log_game("Herald Pell: A match is already under way!");
                    }
                    NpcKind::Pell => {
                        if self.inventory.count(ItemId::ClashTicket) >= 5 {
                            if let Ok(msg) = KeepState::exchange_clash_tickets(&mut self.inventory)
                            {
                                self.log_game(msg);
                            }
                        } else {
                            let (spawn, msg) = self.cw.start_match(CwTeam::Azure);
                            self.player_pos = spawn;
                            self.player_prev_pos = spawn;
                            self.player_path.clear();
                            self.log_game(msg);
                        }
                    }
                    NpcKind::Banker => {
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
                    _ => {
                        self.log_game(format!("{}: Good day, adventurer!", npc.kind.stats().name));
                    }
                }
            } else if self.player_path.is_empty() {
                // The NPC wandered off; follow it.
                self.player_path = self.world.find_path(self.player_pos, npc.pos, true);
            }
        } else {
            self.pending_interaction = None;
        }
    }

    /// Walks onto a ground item's tile and picks it up.
    fn take_ground_item(&mut self, gid: usize) {
        if let Some(pos_idx) = self.world.ground_items.iter().position(|g| g.id == gid) {
            let gpos = self.world.ground_items[pos_idx].pos;
            if gpos == self.player_pos {
                let item = self.world.ground_items[pos_idx].stack;
                if self.inventory.add(item.id, item.amount) {
                    self.world.ground_items.remove(pos_idx);
                    self.action.play(Act::Pickup, None, 2);
                } else {
                    self.log_game("You don't have enough inventory space to hold that item.");
                }
                self.pending_interaction = None;
            } else if self.player_path.is_empty() {
                self.player_path = self.world.find_path(self.player_pos, gpos, false);
                if self.player_path.is_empty() {
                    self.pending_interaction = None;
                }
            }
        } else {
            self.pending_interaction = None;
        }
    }
}
