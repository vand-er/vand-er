//! Activity phases of the tick: Banner Clash and random events.

use crate::GameState;
use crate::banner_clash::{self, BannerClashMatch};
use crate::combat::NpcKind;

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
}
