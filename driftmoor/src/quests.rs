use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestId {
    HarvestFeast,
    Wyrmbane,
    NightWatch,
}

impl QuestId {
    pub const ALL: [QuestId; 3] = [
        QuestId::HarvestFeast,
        QuestId::Wyrmbane,
        QuestId::NightWatch,
    ];

    pub fn name(self) -> &'static str {
        match self {
            QuestId::HarvestFeast => "The Harvest Feast",
            QuestId::Wyrmbane => "Wyrmbane",
            QuestId::NightWatch => "The Night Watch",
        }
    }

    pub fn quest_points(self) -> u32 {
        match self {
            QuestId::HarvestFeast => 1,
            QuestId::Wyrmbane => 2,
            QuestId::NightWatch => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestStatus {
    NotStarted,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestLog {
    pub harvest_feast: QuestStatus,
    pub wyrmbane: QuestStatus,
    pub night_watch: QuestStatus,
}

impl Default for QuestLog {
    fn default() -> Self {
        Self {
            harvest_feast: QuestStatus::NotStarted,
            wyrmbane: QuestStatus::NotStarted,
            night_watch: QuestStatus::NotStarted,
        }
    }
}

impl QuestLog {
    pub fn status(&self, id: QuestId) -> QuestStatus {
        match id {
            QuestId::HarvestFeast => self.harvest_feast,
            QuestId::Wyrmbane => self.wyrmbane,
            QuestId::NightWatch => self.night_watch,
        }
    }

    pub fn total_qp(&self) -> u32 {
        QuestId::ALL
            .iter()
            .filter(|&&q| self.status(q) == QuestStatus::Completed)
            .map(|q| q.quest_points())
            .sum()
    }

    pub fn interact_cook(&mut self, inv: &mut Inventory, skills: &mut SkillSet) -> String {
        match self.harvest_feast {
            QuestStatus::NotStarted => {
                self.harvest_feast = QuestStatus::InProgress;
                "Hilda: Please help! I need an Egg, Bucket of milk, and Pot of flour for the festival cake!".to_string()
            }
            QuestStatus::InProgress => {
                if inv.contains(ItemId::Egg)
                    && inv.contains(ItemId::BucketOfMilk)
                    && inv.contains(ItemId::PotOfFlour)
                {
                    inv.remove_amount(ItemId::Egg, 1);
                    inv.remove_amount(ItemId::BucketOfMilk, 1);
                    inv.remove_amount(ItemId::PotOfFlour, 1);
                    self.harvest_feast = QuestStatus::Completed;
                    skills.add_xp(Skill::Cooking, 300);
                    "Quest Complete: The Harvest Feast! You gained 1 Quest Point and 300 Cooking XP."
                        .to_string()
                } else {
                    "Hilda: I still need an Egg, a Bucket of milk, and a Pot of flour!".to_string()
                }
            }
            QuestStatus::Completed => {
                "Hilda: Thank you again for saving the harvest festival feast!".to_string()
            }
        }
    }

    pub fn interact_guildmaster(&mut self, inv: &mut Inventory) -> String {
        match self.wyrmbane {
            QuestStatus::NotStarted => {
                self.wyrmbane = QuestStatus::InProgress;
                inv.add_or_overflow(ItemId::AntiDragonShield, 1);
                "Guildmaster: Slay Vyrnax in the north-east Volcanic Lair! Take this Anti-dragon shield to survive her dragonfire.".to_string()
            }
            QuestStatus::InProgress => {
                if !inv.contains(ItemId::AntiDragonShield) {
                    inv.add_or_overflow(ItemId::AntiDragonShield, 1);
                    "Guildmaster: Here is another Anti-dragon shield. Defeat Vyrnax in the north-east Volcanic Lair!".to_string()
                } else {
                    "Guildmaster: Slay Vyrnax in the north-east Volcanic Lair to earn the right to wear Starmetal Platebodies!".to_string()
                }
            }
            QuestStatus::Completed => {
                "Guildmaster: Hail, Champion of Cinder Isle! You have proven yourself worthy of Starmetal Platebodies.".to_string()
            }
        }
    }
}
