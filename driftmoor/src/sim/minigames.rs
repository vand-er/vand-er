//! Activities: Banner Clash, random events and the Ember Pits waves.

use crate::GameState;
use crate::banner_clash::{self, BannerClashMatch};
use crate::combat::{Npc, NpcKind};
use crate::pvm;
use crate::types::TilePos;

impl GameState {
    pub(super) fn tick_banner_clash(&mut self) {
        if self.cw.active && !banner_clash::in_arena(self.player_pos) {
            // Leaving the arena (e.g. by teleporting) forfeits the match: no tickets.
            self.cw = BannerClashMatch::default();
            self.log_game("You left the arena and forfeit the Banner Clash match.");
        }
        let was_in_match = self.cw.active;
        if let Some(cw_msg) = self
            .cw
            .tick(self.player_pos, &mut self.bots, &mut self.inventory)
        {
            self.log_game(cw_msg);
        }
        if was_in_match && !self.cw.active {
            self.teleport_player(banner_clash::LOBBY_POS);
        }
    }

    /// Rolls and runs random events (only in safe areas), and clears defeated event roosters.
    pub(super) fn tick_random_events(&mut self) {
        let in_safe = !self.world.is_blightlands(self.player_pos) && !self.cw.active;
        if let Some(re_msg) = self.random_events.tick(
            self.player_pos,
            in_safe,
            &mut self.inventory,
            &mut self.npcs,
        ) {
            self.log_game(re_msg);
            // Make sure a freshly spawned rooster stands somewhere it can move.
            if let Some(npc) = self.npcs.last_mut() {
                if npc.kind == NpcKind::RabidRooster {
                    npc.id = self.next_npc_id;
                    self.next_npc_id += 1;
                }
                if npc.kind == NpcKind::RabidRooster && !self.world.is_tile_walkable(npc.pos) {
                    npc.pos = self.player_pos;
                    npc.prev_pos = self.player_pos;
                    npc.spawn_pos = self.player_pos;
                }
            }
        }
        // Random-event roosters don't respawn once defeated.
        self.npcs
            .retain(|n| !(n.kind == NpcKind::RabidRooster && !n.is_alive()));
    }

    /// Drops anything that didn't fit in the inventory at the player's feet.
    pub(crate) fn spawn_ember_wave(&mut self) {
        self.pvm.ember_wave_npcs.clear();
        for (i, &kind) in pvm::ember_wave(self.pvm.ember_pit_wave).iter().enumerate() {
            let off = [(3, 0), (-3, 0), (0, 3), (0, -3)][i % 4];
            let mut pos = TilePos::new(
                pvm::EMBER_PIT_ARENA.x + off.0,
                pvm::EMBER_PIT_ARENA.y + off.1,
            );
            if !self.world.is_tile_walkable(pos) {
                pos = pvm::EMBER_PIT_ARENA;
            }
            let id = self.next_npc_id;
            self.next_npc_id += 1;
            let mut npc = Npc::new(id, kind, pos);
            npc.target_player = true;
            self.pvm.ember_wave_npcs.push(id);
            self.npcs.push(npc);
        }
    }

    pub(crate) fn end_ember_pits(&mut self) {
        let ids = std::mem::take(&mut self.pvm.ember_wave_npcs);
        self.npcs.retain(|n| !ids.contains(&n.id));
        self.pvm.ember_pit_wave = 0;
    }

    /// Advances the Ember Pits when a wave is cleared.
    pub(crate) fn tick_ember_pits(&mut self) {
        if self.pvm.ember_pit_wave == 0 {
            return;
        }
        // An active wave with no tracked monsters (e.g. just loaded from a save) is
        // rebuilt rather than counted as cleared.
        if self.pvm.ember_wave_npcs.is_empty() {
            self.spawn_ember_wave();
            return;
        }
        // Wave monsters never respawn: remove each one as soon as it dies.
        let ids = self.pvm.ember_wave_npcs.clone();
        self.npcs
            .retain(|n| !(ids.contains(&n.id) && !n.is_alive()));
        let alive = self.npcs.iter().any(|n| ids.contains(&n.id));
        if alive {
            return;
        }
        if self.pvm.ember_pit_wave >= 5 {
            self.pvm.ember_wave_npcs.clear();
            self.pvm.ember_pit_wave = 0;
            self.log_game("You have conquered the Ember Pits! Claim your Ember cape.");
        } else {
            self.pvm.ember_pit_wave += 1;
            self.spawn_ember_wave();
            let wave = self.pvm.ember_pit_wave;
            if wave == 5 {
                self.log_game("Final wave: Magmaw rises from the lava!");
            } else {
                self.log_game(format!("Wave {} of 5.", wave));
            }
        }
    }
}
