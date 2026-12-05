//! What the HUD shows about the fight: the opponent's name, level and Hitpoints, and the
//! Slayer task count. RuneLite's Opponent Information, official in OSRS since 2021.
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

    /// The Slayer task as one line, e.g. "Slayer: 14 Goblins left".
    pub(crate) fn slayer_line(&self) -> Option<String> {
        let task = self.pvm.slayer_task.as_ref()?;
        Some(format!(
            "Slayer: {} {}{} left",
            task.remaining,
            task.target_name,
            if task.remaining == 1 { "" } else { "s" }
        ))
    }
}
