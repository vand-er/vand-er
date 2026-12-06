//! Activities: Banner Clash, random events and the Ember Pits waves.

use crate::GameState;
use crate::banner_clash::{self, BannerClashMatch};
use crate::combat::{Npc, NpcKind};
use crate::pvm;
use crate::random_events::{RandomEventKind, VISIT_TICKS};
use crate::types::TilePos;

/// How far from the Ember Pits arena the player can go before the run is forfeit.
const EMBER_LEAVE: i32 = 12;

/// How far around a boss's spawn its lair reaches, for random events.
const BOSS_LAIR_RADIUS: i32 = 12;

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
            self.teleport_player(banner_clash::lobby());
        }
    }

    /// Rolls and runs random events: only in safe areas, never during a minigame.
    pub(super) fn tick_random_events(&mut self) {
        // Not in danger, a minigame or the middle of a window (OSRS wiki: Random events).
        let window_open = self.ui.bank_open
            || self.ui.shop_open
            || self.ui.market_open
            || self.ui.slayer_rewards.is_some()
            || self.ui.lamp_open
            || self.active_trade.is_some();
        let no_events_here = self.in_event_free_area();
        let in_safe = !self.world.is_blightlands(self.player_pos)
            && !self.cw.active
            && self.pvm.ember_pit_wave == 0
            && !no_events_here
            && !window_open;
        // A visitor following the player into a boss lair or minigame leaves for good.
        if no_events_here && self.visitor.is_some() {
            self.remove_visitor();
        }
        // One visitor at a time; they leave after about a minute.
        if let Some((id, until)) = self.visitor
            && self.tick_count >= until
        {
            if let Some(n) = self.npcs.iter().find(|n| n.id == id) {
                let name = n.kind.stats().name;
                self.log_game(format!("The {} wanders off.", name.to_lowercase()));
            }
            self.remove_visitor();
        }
        if self.visitor.is_some() {
            return;
        }
        if let Some(kind) = self.random_events.tick(in_safe) {
            self.spawn_visitor(kind);
        }
    }

    /// Boss lairs and minigame areas, where random events never turn up.
    /// https://oldschool.runescape.wiki/w/Random_events#Locations_without_random_events
    fn in_event_free_area(&self) -> bool {
        let pos = self.player_pos;
        banner_clash::in_arena(pos)
            || crate::keep::in_throne_room(pos)
            || pos.chebyshev_distance(pvm::ember_pit_arena()) <= EMBER_LEAVE
            || self.npcs.iter().any(|n| {
                n.kind.is_boss() && n.spawn_pos.chebyshev_distance(pos) <= BOSS_LAIR_RADIUS
            })
    }

    /// A random-event visitor turns up beside the player.
    fn spawn_visitor(&mut self, kind: RandomEventKind) {
        let here = self.player_pos;
        let spot = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ]
        .iter()
        .map(|&(dx, dy)| TilePos::new(here.x + dx, here.y + dy))
        .find(|&t| self.world.is_tile_walkable(t))
        .unwrap_or(here);
        let id = self.next_npc_id;
        self.next_npc_id += 1;
        let mut npc = Npc::new(id, NpcKind::Visitor(kind), spot);
        npc.overhead_text = Some((kind.greeting().to_string(), 8));
        let name = npc.kind.stats().name;
        self.npcs.push(npc);
        self.visitor = Some((id, self.tick_count + VISIT_TICKS));
        self.log_game(format!(
            "Random Event - a {} appears beside you. Talk to them, or dismiss them.",
            name.to_lowercase()
        ));
    }

    pub(crate) fn remove_visitor(&mut self) {
        if let Some((id, _)) = self.visitor.take() {
            self.npcs.retain(|n| n.id != id);
        }
    }

    /// Talking to the visitor: the gift, then they leave.
    pub(crate) fn greet_visitor(&mut self, kind: RandomEventKind) {
        match kind.gift(&mut self.inventory) {
            Some(msg) => {
                self.log_game(msg);
                self.remove_visitor();
            }
            None => self.log_game("You have no room for their gift."),
        }
    }

    /// Sends the visitor away without their gift.
    pub(super) fn dismiss_visitor(&mut self, npc_id: usize) {
        if self.visitor.is_some_and(|(id, _)| id == npc_id) {
            self.log_game("You wave the visitor away.");
            self.remove_visitor();
        }
    }

    /// Drops anything that didn't fit in the inventory at the player's feet.
    pub(crate) fn spawn_ember_wave(&mut self) {
        self.pvm.ember_wave_npcs.clear();
        for (i, &kind) in pvm::ember_wave(self.pvm.ember_pit_wave).iter().enumerate() {
            let off = [(3, 0), (-3, 0), (0, 3), (0, -3)][i % 4];
            let mut pos = TilePos::new(
                pvm::ember_pit_arena().x + off.0,
                pvm::ember_pit_arena().y + off.1,
            );
            if !self.world.is_tile_walkable(pos) {
                pos = pvm::ember_pit_arena();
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
        // Leaving the arena (a teleport, a death walk) forfeits the run.
        if self.player_pos.chebyshev_distance(pvm::ember_pit_arena()) > EMBER_LEAVE {
            self.end_ember_pits();
            self.log_game("You leave the Ember Pits, and the run is over.");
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
