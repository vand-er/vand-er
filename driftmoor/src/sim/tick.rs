//! The tick: everything that happens in one 600 ms game tick, in order.
//!
//! OSRS's feel comes from a fixed order inside each tick (clicks are processed, then the player's
//! timers, movement and queued interaction, then NPCs, then hits land). This list is that order.
//! Each phase lives in its own module; change a phase there, change the order only here.
//! See https://oldschool.runescape.wiki/w/Game_tick and docs/architecture.md, "The tick, in one place".

use crate::assets::anim::Act;
use crate::{GameState, PendingInteraction};

impl GameState {
    pub(crate) fn game_tick(&mut self) {
        self.tick_count += 1;

        // Settle what the last tick's actions left behind.
        self.announce_level_ups();
        self.drop_overflow();
        self.player_prev_pos = self.player_pos;
        self.player_mid_pos = None;

        // Background systems that don't depend on where anyone stands this tick.
        self.market.tick_market();
        self.tick_shops();
        self.tick_banner_clash();

        // The player: a death playing out, timers, then movement (walk 1 tile, run 2), then
        // the queued interaction.
        self.tick_dying();
        self.tick_player_timers();
        self.move_player();
        self.follow_route();
        self.tolerance.tick(self.player_pos, self.player_prev_pos);
        self.tick_pending_interaction();
        self.tick_firemaking();
        self.tick_forging();
        self.tick_making();

        // NPCs, then bots. Both return the damage they dealt to the player this tick.
        let npc_hits = self.tick_npcs();
        let bot_hits = self.tick_bots();

        // Distance attacks whose hit delay is up land, then every hit on the player lands
        // together, then Auto Retaliate, then poison.
        let landed = self.land_pending_hits();
        let hit = npc_hits + bot_hits + landed;
        if hit > 0 || self.attacked_by.is_some() {
            self.last_attacked = Some(self.tick_count);
        }
        self.apply_damage_to_player(hit);
        self.auto_retaliate();
        self.tick_teleport(hit > 0);
        self.tick_player_poison();

        // World timers and activities.
        self.tick_random_events();
        self.tick_ember_pits();
        self.tick_box_trap();
        self.tick_grave();
        self.grow_herbs();
        self.land_pending_drops();
        if self.agility_ticks > 0 {
            self.agility_ticks -= 1;
        }
        self.close_windows_when_away();
        self.world.tick();
        // A fishing spot that moves leaves whoever was fishing it.
        if let Some(PendingInteraction::Object(id)) = self.pending_interaction
            && self.world.moved_spots.contains(&id)
        {
            self.pending_interaction = None;
            self.player_path.clear();
            self.action.play(Act::None, None, 1);
        }
        self.action.tick();
        self.tick_music();

        // Regeneration.
        self.regenerate_hitpoints();
        self.trim_chat_log();
        self.reward_quest_completion();
        self.xp_tracker.observe(&self.skills, self.tick_count);
        self.tick_alerts();
    }

    /// Walking into a new area unlocks its track and, in Area mode, fades over to it.
    /// https://oldschool.runescape.wiki/w/Music
    fn tick_music(&mut self) {
        use driftmoor_core::music;
        let t = music::track_at(&self.world, self.player_pos);
        if self.music_area == Some(t) {
            return;
        }
        self.music_area = Some(t);
        if self.music.unlock(t) {
            self.log_game(format!(
                "You have unlocked a new music track: {}.",
                music::TRACKS[t].name
            ));
        }
        if self.music_pick.is_none() {
            self.emit(crate::event::Event::Track(t));
        }
    }

    /// Finishing a quest restores run energy and cures poison.
    /// https://oldschool.runescape.wiki/w/Quests
    fn reward_quest_completion(&mut self) {
        // A quest that just started gets a chat line, with a warning when the player is
        // under its recommended combat level.
        for q in crate::quests::QuestId::ALL {
            let status = self.quests.status(q);
            let was = self.quest_status_seen.insert(q, status);
            if was == Some(crate::quests::QuestStatus::NotStarted)
                && status != crate::quests::QuestStatus::NotStarted
            {
                self.log_game(format!("You've started a new quest: {}.", q.name()));
                if let Some(lvl) = q
                    .recommended_combat()
                    .filter(|&l| self.skills.combat_level() < l)
                {
                    self.log_game(format!(
                        "This quest recommends a combat level of {lvl}. Take care."
                    ));
                }
            }
        }
        let qp = self.quests.total_qp();
        if qp > self.quest_points_seen {
            self.run_energy = crate::rules::energy::MAX;
            self.spec.poison.cure();
        }
        self.quest_points_seen = qp;
    }
}
