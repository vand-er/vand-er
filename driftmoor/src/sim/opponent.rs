//! What the HUD shows about the fight: the opponent's name, level and Hitpoints, the
//! Slayer task count, and timer infoboxes (poison, potion boosts). RuneLite's Opponent Information, official in OSRS since 2021.
//! https://github.com/runelite/runelite/wiki/Opponent-Information

use crate::sim::state::{GameState, PendingInteraction};

/// Ticks the box stays up after the last swing either way (about 10 seconds).
pub(crate) const OPPONENT_SHOW_TICKS: u64 = 16;

/// The player's current opponent, as the HUD draws it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Opponent {
    pub name: String,
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    /// Bosses get a wide bar across the top of the view.
    pub boss: bool,
}

impl GameState {
    /// Where to dig for the clue scroll the player carries, for the map markers.
    pub(crate) fn clue_target(&self) -> Option<crate::types::TilePos> {
        (self.inventory.contains(crate::types::ItemId::ClueScroll))
            .then(|| self.clues.current_target())
    }

    /// The tracked quest step's target: the nearest living NPC it is about, for the
    /// guidance markers (`None` with Quest guidance off).
    pub(crate) fn quest_target(&self) -> Option<(crate::types::TilePos, usize)> {
        if !self.settings.display.quest_guidance {
            return None;
        }
        let me = self.player_pos;
        crate::quests::QuestId::ALL.iter().find_map(|&q| {
            let kind = crate::ui::help::quest_target(&self.quests, q, &self.inventory)?;
            (self.npcs.iter())
                .filter(|n| n.kind == kind && n.is_alive())
                .min_by_key(|n| (n.pos.x - me.x).abs().max((n.pos.y - me.y).abs()))
                .map(|n| (n.pos, n.id))
        })
    }

    /// The bot the player is fighting (either way round), while the fight is recent.
    pub(crate) fn bot_foe(&self) -> Option<usize> {
        match self.fighting {
            Some((PendingInteraction::AttackBot(id), tick))
                if self.tick_count.saturating_sub(tick) <= OPPONENT_SHOW_TICKS =>
            {
                Some(id)
            }
            _ => None,
        }
    }

    /// Whether "Hide bots" hides bot `id`: every bot but one fighting the player is not
    /// drawn and cannot be clicked. https://github.com/runelite/runelite/wiki/Entity-Hider
    pub(crate) fn bot_hidden(&self, id: usize) -> bool {
        self.settings.hide_bots && self.bot_foe() != Some(id)
    }

    /// Who the player is fighting, while the fight is recent and the target is alive.
    pub(crate) fn opponent(&self) -> Option<Opponent> {
        let (target, tick) = self.fighting.as_ref()?;
        if self.tick_count.saturating_sub(*tick) > OPPONENT_SHOW_TICKS {
            return None;
        }
        match *target {
            PendingInteraction::AttackNpc(id) => {
                let npc = self.npcs.iter().find(|n| n.id == id && n.current_hp > 0)?;
                let stats = npc.kind.stats();
                Some(Opponent {
                    name: stats.name.to_string(),
                    level: stats.combat_level,
                    hp: npc.current_hp,
                    max_hp: stats.max_hp,
                    boss: npc.kind.is_boss(),
                })
            }
            PendingInteraction::AttackBot(id) => {
                let bot = self.bots.iter().find(|b| b.id == id && b.current_hp > 0)?;
                Some(Opponent {
                    name: bot.name.to_string(),
                    level: bot.skills.combat_level(),
                    hp: bot.current_hp,
                    max_hp: bot.max_hp,
                    boss: false,
                })
            }
            _ => None,
        }
    }

    /// The Slayer task as one line, e.g. "Slayer: 14 Goblins left", then the Slayer reward
    /// points once there are any ("Slayer points: 40" alone between tasks).
    pub(crate) fn slayer_line(&self) -> Option<String> {
        let points = self.pvm.slayer_points;
        let Some(task) = self.pvm.slayer_task.as_ref() else {
            return (points > 0).then(|| format!("Slayer points: {points}"));
        };
        let line = format!(
            "Slayer: {} {}{} left",
            task.remaining,
            task.target_name,
            if task.remaining == 1 { "" } else { "s" }
        );
        Some(match points {
            0 => line,
            _ => format!("{line} ({points} points)"),
        })
    }
}

/// One timer infobox (RuneLite's Timers & Buffs): a short name, a value and seconds left.
/// https://github.com/runelite/runelite/wiki/Timers-&-Buffs
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Timer {
    pub name: &'static str,
    /// "4" for poison damage, "+5" or "-2" for a boost or drain.
    pub value: String,
    /// Seconds to the next change: the next poison hit, or the boost moving a level.
    pub secs: u32,
    pub poison: bool,
}

impl GameState {
    /// The timers to show, poison first.
    pub(crate) fn timers(&self) -> Vec<Timer> {
        use driftmoor_core::rules::{poison::POISON_INTERVAL, potions::RESTORE_TICKS};
        let secs = |ticks: u32| (ticks * 6).div_ceil(10);
        let mut out = Vec::new();
        let poison = self.spec.poison;
        if poison.is_active() {
            out.push(Timer {
                name: "Poison",
                value: poison.damage().to_string(),
                secs: secs(POISON_INTERVAL.saturating_sub(poison.timer)),
                poison: true,
            });
        }
        let restore = secs(RESTORE_TICKS.saturating_sub(self.restore_ticks));
        for (&skill, &b) in &self.skills.boosts {
            out.push(Timer {
                name: skill.name(),
                value: format!("{b:+}"),
                secs: restore,
                poison: false,
            });
        }
        out
    }
}
