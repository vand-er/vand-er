//! Chat commands: a line starting with `!` gets an answer from the game, like RuneLite's
//! Chat Commands plugin. https://github.com/runelite/runelite/wiki/Chat-Commands

use crate::assets::item_models::all_items;
use crate::sim::state::GameState;
use crate::types::Skill;
use driftmoor_core::economy::TradingPost;
use driftmoor_core::text::commas;

impl GameState {
    /// The answer to a `!` command, or None when the line isn't one.
    pub(crate) fn chat_command(&self, line: &str) -> Option<String> {
        let line = line.trim();
        let rest = line.strip_prefix('!')?;
        let (cmd, arg) = match rest.split_once(' ') {
            Some((c, a)) => (c.to_lowercase(), a.trim().to_lowercase()),
            None => (rest.to_lowercase(), String::new()),
        };
        Some(match cmd.as_str() {
            "lvl" | "level" => match find_skill(&arg) {
                Some(skill) => format!(
                    "Level {}: {} (XP: {})",
                    skill.name(),
                    self.skills.get_level(skill),
                    commas(self.skills.get_xp(skill) as u64)
                ),
                None => "Try !lvl and a skill, like !lvl woodcutting.".to_string(),
            },
            "total" => format!(
                "Total level: {} (XP: {})",
                self.skills.total_level(),
                commas(self.skills.total_xp())
            ),
            "qp" => format!("Quest points: {}", self.quests.total_qp()),
            "kc" => {
                if arg.is_empty() {
                    return Some("Try !kc and a boss, like !kc vyrnax.".to_string());
                }
                match self
                    .pvm
                    .boss_kc
                    .iter()
                    .find(|(name, _)| name.to_lowercase().contains(&arg))
                {
                    Some((name, kc)) => format!("{name} kill count: {kc}"),
                    None => match (self.pvm.loot.sources.iter())
                        .find(|s| s.name.to_lowercase().contains(&arg))
                    {
                        Some(s) => format!("{} kill count: {}", s.name, s.kills),
                        None => format!("No kills matching \"{arg}\" yet."),
                    },
                }
            }
            "price" => {
                let items = all_items();
                let item = items
                    .iter()
                    .find(|i| i.def().name.to_lowercase() == arg)
                    .or_else(|| {
                        items
                            .iter()
                            .find(|i| !arg.is_empty() && i.def().name.to_lowercase().contains(&arg))
                    });
                match item {
                    Some(&id) => format!(
                        "{}: {} gp on the Trading Post",
                        id.def().name,
                        commas(TradingPost::market_guide_price(id) as u64)
                    ),
                    None => format!("No item called \"{arg}\"."),
                }
            }
            _ => return None,
        })
    }
}

/// A skill by name, prefix or common short name.
fn find_skill(arg: &str) -> Option<Skill> {
    let alias = match arg {
        "wc" => "woodcutting",
        "fm" => "firemaking",
        "hp" => "hitpoints",
        "att" => "attack",
        "str" => "strength",
        "def" => "defence",
        "rc" => "runebinding",
        "con" => "construction",
        "herb" => "herblore",
        a => a,
    };
    if alias.is_empty() {
        return None;
    }
    Skill::ALL
        .iter()
        .copied()
        .find(|s| s.name().to_lowercase().starts_with(alias))
}
