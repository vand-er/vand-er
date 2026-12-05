//! What each skill level unlocks, for level-up messages and the skill guides.
//! https://oldschool.runescape.wiki/w/Skill_guide
//!
//! Lists built from the rule tables (bars, smithing, fletching, prayers, spells, logs,
//! canoes) follow those tables. The gathering lists repeat the levels in the game's
//! object code (`sim/objects.rs`), which checks them.

use crate::rules::{fletching, smithing, transport};
use crate::spells::{CombatSpell, TELEPORTS};
use crate::types::{ItemId, Prayer, Skill};

/// Everything `skill` unlocks, by level (lowest first).
pub fn unlocks(skill: Skill) -> Vec<(u32, String)> {
    let name = |id: ItemId| id.def().name.to_string();
    let mut out: Vec<(u32, String)> = match skill {
        Skill::Woodcutting => {
            let trees = [
                (1, "Trees".to_string()),
                (15, "Oak trees".into()),
                (30, "Willow trees".into()),
                (41, "Starmetal axe".into()),
            ];
            let canoes = (transport::CANOES.iter())
                .map(|c| (c.level, format!("Shape a {} at a canoe station", c.name)));
            trees.into_iter().chain(canoes).collect()
        }
        Skill::Mining => vec![
            (1, "Copper and tin rocks".into()),
            (15, "Iron rocks".into()),
            (30, "Coal rocks".into()),
            (41, "Starmetal pickaxe".into()),
        ],
        Skill::Fishing => vec![(1, "Shrimps".into()), (15, "Anchovies".into())],
        Skill::Thieving => vec![(20, "The silk stall".into())],
        Skill::Firemaking => [ItemId::Logs, ItemId::OakLogs, ItemId::WillowLogs]
            .iter()
            .filter_map(|&id| crate::rules::firemaking::logs(id).map(|l| (l.level, name(id))))
            .collect(),
        Skill::Smithing => {
            let bars = smithing::BARS
                .iter()
                .map(|b| (b.level, format!("Smelt {}", name(b.bar))));
            let items = smithing::SMITHS.iter().map(|s| (s.level, name(s.item)));
            bars.chain(items).collect()
        }
        Skill::Fletching => fletching::RECIPES
            .iter()
            .map(|r| (r.level, name(r.makes.0)))
            .collect(),
        Skill::Prayer => [
            Prayer::HardyHide,
            Prayer::SurgeOfMight,
            Prayer::KeenMind,
            Prayer::StoneHide,
            Prayer::TitansMight,
            Prayer::QuickenedMind,
            Prayer::WardMagic,
            Prayer::WardMissiles,
            Prayer::WardMelee,
        ]
        .iter()
        .map(|p| (p.required_level(), p.name().to_string()))
        .collect(),
        Skill::Magic => {
            let combat = CombatSpell::ALL
                .iter()
                .map(|s| (s.level(), s.name().to_string()));
            let teleports = TELEPORTS.iter().map(|t| (t.level, t.name.to_string()));
            combat.chain(teleports).collect()
        }
        _ => Vec::new(),
    };
    out.sort_by_key(|(lvl, _)| *lvl);
    out
}

/// What reaching levels in `(from, to]` unlocked.
pub fn unlocked_between(skill: Skill, from: u32, to: u32) -> Vec<String> {
    unlocks(skill)
        .into_iter()
        .filter(|(lvl, _)| *lvl > from && *lvl <= to)
        .map(|(_, what)| what)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ups_name_their_unlocks() {
        assert_eq!(
            unlocked_between(Skill::Woodcutting, 14, 15),
            vec!["Oak trees"]
        );
        assert!(unlocked_between(Skill::Woodcutting, 15, 26).is_empty());
        assert_eq!(
            unlocked_between(Skill::Woodcutting, 26, 27).len(),
            1,
            "the bark canoe"
        );
        let magic = unlocked_between(Skill::Magic, 12, 13);
        assert_eq!(magic, vec!["Flame Bolt"]);
        let prayer = unlocks(Skill::Prayer);
        assert_eq!(prayer.first().map(|p| p.0), Some(1));
        assert!(
            prayer.windows(2).all(|w| w[0].0 <= w[1].0),
            "sorted by level"
        );
    }
}
