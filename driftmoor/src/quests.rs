use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestId {
    HarvestFeast,
    Wyrmbane,
    NightWatch,
    WoolForTheWeaver,
    StarCrossedLetters,
    TheSealedLetter,
    GoblinTruce,
}

impl QuestId {
    pub const ALL: [QuestId; 7] = [
        QuestId::HarvestFeast,
        QuestId::Wyrmbane,
        QuestId::NightWatch,
        QuestId::WoolForTheWeaver,
        QuestId::StarCrossedLetters,
        QuestId::TheSealedLetter,
        QuestId::GoblinTruce,
    ];

    pub fn name(self) -> &'static str {
        match self {
            QuestId::HarvestFeast => "The Harvest Feast",
            QuestId::Wyrmbane => "Wyrmbane",
            QuestId::NightWatch => "The Night Watch",
            QuestId::WoolForTheWeaver => "Wool for the Weaver",
            QuestId::StarCrossedLetters => "Star-Crossed Letters",
            QuestId::TheSealedLetter => "The Sealed Letter",
            QuestId::GoblinTruce => "Goblin Truce",
        }
    }

    pub fn quest_points(self) -> u32 {
        match self {
            QuestId::HarvestFeast => 1,
            QuestId::Wyrmbane => 2,
            QuestId::NightWatch => 3,
            QuestId::WoolForTheWeaver => 1,
            QuestId::StarCrossedLetters => 5,
            QuestId::TheSealedLetter => 1,
            QuestId::GoblinTruce => 5,
        }
    }

    /// Who starts the quest and where to find them (shown in the quest tab).
    #[allow(dead_code)]
    pub fn start_hint(self) -> &'static str {
        match self {
            QuestId::HarvestFeast => "Baker Hilda, Millbrook Castle kitchen",
            QuestId::Wyrmbane => "the Guildmaster, Millbrook courtyard",
            QuestId::NightWatch => "Watchman Corwin, Fenwick",
            QuestId::WoolForTheWeaver => "Weaver Ada, by the sheep field",
            QuestId::StarCrossedLetters => "Tomas, Ashford square",
            QuestId::TheSealedLetter => "Lord Aldwin, Millbrook courtyard",
            QuestId::GoblinTruce => "Chief Grubfoot, the goblin camp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum QuestStatus {
    #[default]
    NotStarted,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestLog {
    pub harvest_feast: QuestStatus,
    pub wyrmbane: QuestStatus,
    pub night_watch: QuestStatus,
    #[serde(default)]
    pub wool_for_the_weaver: QuestStatus,
    #[serde(default)]
    pub star_crossed_letters: QuestStatus,
    #[serde(default)]
    pub the_sealed_letter: QuestStatus,
    #[serde(default)]
    pub goblin_truce: QuestStatus,
}

impl Default for QuestLog {
    fn default() -> Self {
        Self {
            harvest_feast: QuestStatus::NotStarted,
            wyrmbane: QuestStatus::NotStarted,
            night_watch: QuestStatus::NotStarted,
            wool_for_the_weaver: QuestStatus::NotStarted,
            star_crossed_letters: QuestStatus::NotStarted,
            the_sealed_letter: QuestStatus::NotStarted,
            goblin_truce: QuestStatus::NotStarted,
        }
    }
}

impl QuestLog {
    pub fn status(&self, id: QuestId) -> QuestStatus {
        match id {
            QuestId::HarvestFeast => self.harvest_feast,
            QuestId::Wyrmbane => self.wyrmbane,
            QuestId::NightWatch => self.night_watch,
            QuestId::WoolForTheWeaver => self.wool_for_the_weaver,
            QuestId::StarCrossedLetters => self.star_crossed_letters,
            QuestId::TheSealedLetter => self.the_sealed_letter,
            QuestId::GoblinTruce => self.goblin_truce,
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

    // ---------------------------------------------------------------- The Night Watch

    pub fn interact_corwin(&mut self, inv: &mut Inventory) -> String {
        match self.night_watch {
            QuestStatus::NotStarted => {
                self.night_watch = QuestStatus::InProgress;
                inv.add_or_overflow(ItemId::Stake, 1);
                "Corwin: A Night Stalker haunts the woods south of Fenwick. Normal blows won't keep it down - take this stake, and bring a hammer to drive it home.".to_string()
            }
            QuestStatus::InProgress => {
                if !inv.contains(ItemId::Stake) {
                    inv.add_or_overflow(ItemId::Stake, 1);
                    "Corwin: Lost your stake? Here's another. Don't forget a hammer!".to_string()
                } else {
                    "Corwin: The Night Stalker lurks in the woods south of Fenwick. Stake and hammer, friend.".to_string()
                }
            }
            QuestStatus::Completed => "Corwin: Fenwick sleeps soundly thanks to you.".to_string(),
        }
    }

    /// Called when the Night Stalker would die. Returns false if it rises again because
    /// the player has no stake and hammer.
    pub fn night_stalker_slain(
        &mut self,
        inv: &mut Inventory,
        skills: &mut SkillSet,
    ) -> (bool, String) {
        if self.night_watch == QuestStatus::Completed {
            // Once the quest is done the stalker stays down like any other monster.
            return (
                true,
                "The Night Stalker crumbles to dust.".to_string(),
            );
        }
        if !(inv.contains(ItemId::Stake) && inv.contains(ItemId::Hammer)) {
            return (
                false,
                "The Night Stalker rises again! You need a stake and a hammer to finish it."
                    .to_string(),
            );
        }
        inv.remove_amount(ItemId::Stake, 1);
        if self.night_watch == QuestStatus::InProgress {
            self.night_watch = QuestStatus::Completed;
            skills.add_xp(Skill::Attack, 4825);
            return (
                true,
                "You drive the stake home. Quest Complete: The Night Watch! 3 Quest Points and 4,825 Attack XP.".to_string(),
            );
        }
        (
            true,
            "You drive the stake home and the Night Stalker crumbles to dust.".to_string(),
        )
    }

    // ---------------------------------------------------------------- Wool for the Weaver

    pub fn interact_ada(&mut self, inv: &mut Inventory, skills: &mut SkillSet) -> String {
        match self.wool_for_the_weaver {
            QuestStatus::NotStarted => {
                self.wool_for_the_weaver = QuestStatus::InProgress;
                "Ada: My loom sits idle! Bring me 10 balls of wool from the sheep in the field."
                    .to_string()
            }
            QuestStatus::InProgress => {
                let have = inv.count(ItemId::Wool);
                if have >= 10 {
                    inv.remove_amount(ItemId::Wool, 10);
                    self.wool_for_the_weaver = QuestStatus::Completed;
                    skills.add_xp(Skill::Crafting, 150);
                    inv.add_or_overflow(ItemId::Coins, 60);
                    "Quest Complete: Wool for the Weaver! 1 Quest Point, 150 Crafting XP and 60 coins.".to_string()
                } else {
                    format!("Ada: I need 10 balls of wool - you have {}.", have)
                }
            }
            QuestStatus::Completed => "Ada: The loom hasn't stopped since. Thank you!".to_string(),
        }
    }

    // ---------------------------------------------------------------- Star-Crossed Letters

    pub fn interact_tomas(&mut self, inv: &mut Inventory) -> String {
        match self.star_crossed_letters {
            QuestStatus::NotStarted => {
                self.star_crossed_letters = QuestStatus::InProgress;
                inv.add_or_overflow(ItemId::LoveLetter, 1);
                "Tomas: Please, take this letter to Elsie in Millbrook. Her family won't let me near her!".to_string()
            }
            QuestStatus::InProgress => {
                if inv.remove_amount(ItemId::ReplyLetter, 1) {
                    self.star_crossed_letters = QuestStatus::Completed;
                    inv.add_or_overflow(ItemId::Coins, 500);
                    "Quest Complete: Star-Crossed Letters! 5 Quest Points and 500 coins."
                        .to_string()
                } else if !inv.contains(ItemId::LoveLetter) {
                    inv.add_or_overflow(ItemId::LoveLetter, 1);
                    "Tomas: Here, I wrote it out again. Elsie is in Millbrook.".to_string()
                } else {
                    "Tomas: Have you seen Elsie yet? She lives in Millbrook.".to_string()
                }
            }
            QuestStatus::Completed => "Tomas: We're to be married in spring!".to_string(),
        }
    }

    pub fn interact_elsie(&mut self, inv: &mut Inventory) -> String {
        if self.star_crossed_letters == QuestStatus::InProgress
            && inv.remove_amount(ItemId::LoveLetter, 1)
        {
            inv.add_or_overflow(ItemId::ReplyLetter, 1);
            "Elsie: From Tomas? Oh! Please take him my reply.".to_string()
        } else {
            "Elsie: Lovely weather in Millbrook today.".to_string()
        }
    }

    // ---------------------------------------------------------------- The Sealed Letter

    pub fn interact_aldwin(&mut self, inv: &mut Inventory) -> String {
        match self.the_sealed_letter {
            QuestStatus::NotStarted => {
                self.the_sealed_letter = QuestStatus::InProgress;
                inv.add_or_overflow(ItemId::StrangeTalisman, 1);
                "Aldwin: This talisman hums with power. Take it to Sage Mirela in Ashford."
                    .to_string()
            }
            QuestStatus::InProgress => {
                if inv.remove_amount(ItemId::ResearchNotes, 1) {
                    self.the_sealed_letter = QuestStatus::Completed;
                    inv.add_or_overflow(ItemId::RawEssence, 25);
                    "Quest Complete: The Sealed Letter! You can now bind runes at the air altar. 1 Quest Point and 25 raw essence.".to_string()
                } else if !inv.contains(ItemId::StrangeTalisman) {
                    inv.add_or_overflow(ItemId::StrangeTalisman, 1);
                    "Aldwin: You lost it? Here - and take it to Sage Mirela in Ashford this time."
                        .to_string()
                } else {
                    "Aldwin: Sage Mirela is in Ashford.".to_string()
                }
            }
            QuestStatus::Completed => {
                "Aldwin: Mirela's research is changing everything.".to_string()
            }
        }
    }

    pub fn interact_mirela(&mut self, inv: &mut Inventory) -> String {
        if self.the_sealed_letter == QuestStatus::InProgress
            && inv.remove_amount(ItemId::StrangeTalisman, 1)
        {
            inv.add_or_overflow(ItemId::ResearchNotes, 1);
            "Mirela: An air talisman! Take my notes back to Lord Aldwin.".to_string()
        } else {
            "Mirela: Essence, talismans, altars... so much to study.".to_string()
        }
    }

    // ---------------------------------------------------------------- Goblin Truce

    pub fn interact_grubfoot(&mut self, inv: &mut Inventory, skills: &mut SkillSet) -> String {
        match self.goblin_truce {
            QuestStatus::NotStarted => {
                self.goblin_truce = QuestStatus::InProgress;
                "Grubfoot: Goblins fight because nobody has nice armour! Bring 3 goblin mail and there be peace.".to_string()
            }
            QuestStatus::InProgress => {
                let have = inv.count(ItemId::GoblinMail);
                if have >= 3 {
                    inv.remove_amount(ItemId::GoblinMail, 3);
                    self.goblin_truce = QuestStatus::Completed;
                    skills.add_xp(Skill::Crafting, 200);
                    inv.add_or_overflow(ItemId::Coins, 100);
                    "Quest Complete: Goblin Truce! 5 Quest Points, 200 Crafting XP and 100 coins."
                        .to_string()
                } else {
                    format!("Grubfoot: Need 3 goblin mail! You got {}.", have)
                }
            }
            QuestStatus::Completed => "Grubfoot: Peace! Mostly.".to_string(),
        }
    }
}
