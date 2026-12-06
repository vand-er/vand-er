//! Clicks that set a target: the player walks until in reach, then `tick_pending_interaction`
//! acts on it. A new click always replaces the old target and walk.

use std::collections::VecDeque;

use crate::assets::anim::Act;
use crate::tools::creative;
use crate::types::TilePos;
use crate::{GameState, PendingInteraction};

impl GameState {
    pub(super) fn walk_here(&mut self, tile: TilePos) {
        self.pending_interaction = None;
        self.pending_use = None;
        // Walking off ends whatever the player was doing, so they face where they walk.
        if self.action.act != Act::Death {
            self.action.play(Act::None, None, 1);
        }
        self.player_path = if self.creative {
            creative::straight_path(self.player_pos, tile)
        } else {
            self.world.player_path(self.player_pos, tile, false)
        };
    }

    pub(crate) fn queue_object(&mut self, obj_id: usize) {
        if let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() {
            self.pending_interaction = Some(PendingInteraction::Object(obj_id));
            self.pending_use = None;
            self.climb_dir = None;
            self.gather_clock = None;
            self.forge_choice = None;
            // A new click always replaces any earlier walk.
            self.player_path = if self.player_pos.chebyshev_distance(obj.pos) > 1 {
                self.world.player_path(self.player_pos, obj.pos, true)
            } else {
                VecDeque::new()
            };
        }
    }

    pub(super) fn queue_attack_npc(&mut self, npc_id: usize) {
        if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
            self.pending_interaction = Some(PendingInteraction::AttackNpc(npc_id));
            self.walk_into_attack_reach(npc.pos);
        }
    }

    pub(super) fn queue_attack_bot(&mut self, bot_id: usize) {
        // A bot whose death is playing out can't be attacked.
        if let Some(bot) = self
            .bots
            .iter()
            .find(|b| b.id == bot_id && b.dying_ticks == 0)
            .cloned()
        {
            self.pending_interaction = Some(PendingInteraction::AttackBot(bot_id));
            self.walk_into_attack_reach(bot.pos);
        }
    }

    fn walk_into_attack_reach(&mut self, target: TilePos) {
        if !self.in_attack_reach(target) {
            self.player_path = self.path_into_reach(target);
        } else {
            self.player_path.clear();
        }
    }

    pub(super) fn queue_talk_npc(&mut self, npc_id: usize) {
        self.queue_npc_chat(npc_id, PendingInteraction::TalkNpc(npc_id));
    }

    pub(super) fn queue_slayer_rewards(&mut self, npc_id: usize) {
        self.queue_npc_chat(npc_id, PendingInteraction::SlayerRewards(npc_id));
    }

    /// Walks over to an NPC to talk (or trade words) with it.
    fn queue_npc_chat(&mut self, npc_id: usize, pending: PendingInteraction) {
        if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
            self.pending_interaction = Some(pending);
            if self.player_pos.chebyshev_distance(npc.pos) > 2 {
                self.player_path = self.world.player_path(self.player_pos, npc.pos, true);
            } else {
                self.player_path.clear();
            }
        }
    }

    pub(super) fn queue_take_ground_item(&mut self, gid: usize) {
        if let Some(g) = self
            .world
            .ground_items
            .iter()
            .find(|g| g.id == gid)
            .cloned()
        {
            self.pending_interaction = Some(PendingInteraction::TakeGroundItem(gid));
            self.player_path = if self.player_pos != g.pos {
                // An item on a table (or other unwalkable tile) is taken from beside it.
                let beside = !self.world.is_tile_walkable(g.pos);
                self.world.player_path(self.player_pos, g.pos, beside)
            } else {
                VecDeque::new()
            };
        }
    }
}
