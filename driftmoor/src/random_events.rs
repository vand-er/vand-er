use crate::combat::{Npc, NpcKind};
use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet, TilePos};
use macroquad::rand::gen_range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomEventKind {
    Genie,
    TravellingBaker,
    TipsyMiner,
    RabidRooster,
}

pub struct RandomEventManager {
    pub ticks_until_next_roll: u32,
}

impl Default for RandomEventManager {
    fn default() -> Self {
        Self {
            ticks_until_next_roll: 120, // ~72 seconds of active play
        }
    }
}

impl RandomEventManager {
    pub fn tick(
        &mut self,
        player_pos: TilePos,
        in_safe_zone: bool,
        inv: &mut Inventory,
        npcs: &mut Vec<Npc>,
    ) -> Option<String> {
        if !in_safe_zone {
            return None;
        }
        if self.ticks_until_next_roll > 0 {
            self.ticks_until_next_roll -= 1;
            return None;
        }
        self.ticks_until_next_roll = gen_range(160, 280);

        let kind = match gen_range(0, 4) {
            0 => RandomEventKind::Genie,
            1 => RandomEventKind::TravellingBaker,
            2 => RandomEventKind::TipsyMiner,
            _ => RandomEventKind::RabidRooster,
        };

        match kind {
            RandomEventKind::Genie => {
                if inv.add(ItemId::GenieLamp, 1) {
                    Some("Random Event - Genie: A mysterious Genie appears and hands you an Antique XP Lamp!".to_string())
                } else {
                    None
                }
            }
            RandomEventKind::TravellingBaker => {
                if inv.add(ItemId::Baguette, 1) {
                    Some(
                        "Random Event - Travelling Baker: 'Here, have a fresh Baguette on the house!'"
                            .to_string(),
                    )
                } else {
                    None
                }
            }
            RandomEventKind::TipsyMiner => {
                inv.add_or_overflow(ItemId::Kebab, 1);
                inv.add_or_overflow(ItemId::Beer, 1);
                Some("Random Event - Tipsy Miner: 'Oy matey! Have a Kebab and a Beer!'".to_string())
            }
            RandomEventKind::RabidRooster => {
                let next_id = npcs.iter().map(|n| n.id).max().unwrap_or(100) + 1;
                let spawn = TilePos::new(player_pos.x + 1, player_pos.y);
                let mut chicken = Npc::new(next_id, NpcKind::RabidRooster, spawn);
                chicken.target_player = true;
                npcs.push(chicken);
                Some(
                    "Random Event - Rabid Rooster: 'Bwak bwuk bwuk!' An Rabid Rooster attacks you!"
                        .to_string(),
                )
            }
        }
    }

    /// Rubbing a Genie Lamp grants `10 * current_level` XP in the player's lowest skill (authentic formula).
    pub fn rub_genie_lamp(skills: &mut SkillSet) -> (Skill, u32, String) {
        let lowest_skill = Skill::ALL
            .iter()
            .copied()
            .min_by_key(|&s| skills.get_xp(s))
            .unwrap_or(Skill::Slayer);
        let lvl = skills.get_level(lowest_skill);
        let xp_reward = lvl * 10;
        (
            lowest_skill,
            xp_reward,
            format!(
                "You rub the Genie's lamp and gain {} {} XP!",
                xp_reward,
                lowest_skill.name()
            ),
        )
    }
}
