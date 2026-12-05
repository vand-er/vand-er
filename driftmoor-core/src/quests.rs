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

    /// The quest's steps in order, as the journal lists them. The first step is always
    /// talking to whoever starts the quest; the quest completes after the last one.
    pub fn steps(self) -> &'static [&'static str] {
        match self {
            QuestId::HarvestFeast => &[
                "Talk to Baker Hilda in Millbrook Castle's kitchen.",
                "Gather an Egg, a Bucket of milk and a Pot of flour.",
                "Bring the ingredients to Baker Hilda.",
            ],
            QuestId::Wyrmbane => &[
                "Talk to the Guildmaster in Millbrook courtyard.",
                "Slay Vyrnax in the north-east Volcanic Lair, carrying the Anti-dragon shield.",
            ],
            QuestId::NightWatch => &[
                "Talk to Watchman Corwin in Fenwick.",
                "Carry Corwin's stake and a hammer.",
                "Defeat the Night Stalker in the woods south of Fenwick.",
            ],
            QuestId::WoolForTheWeaver => &[
                "Talk to Weaver Ada by the sheep field.",
                "Collect 10 balls of wool from the sheep in the field.",
                "Bring the 10 balls of wool to Weaver Ada.",
            ],
            QuestId::StarCrossedLetters => &[
                "Talk to Tomas in Ashford square.",
                "Deliver Tomas's letter to Elsie in Millbrook.",
                "Take Elsie's reply back to Tomas in Ashford square.",
            ],
            QuestId::TheSealedLetter => &[
                "Talk to Lord Aldwin in Millbrook courtyard.",
                "Take the strange talisman to Sage Mirela in Ashford.",
                "Bring Mirela's research notes back to Lord Aldwin.",
            ],
            QuestId::GoblinTruce => &[
                "Talk to Chief Grubfoot at the goblin camp.",
                "Collect 3 goblin mail from goblins.",
                "Bring the 3 goblin mail to Chief Grubfoot.",
            ],
        }
    }

    /// The combat level the journal recommends before starting, for quests with a fight.
    /// https://oldschool.runescape.wiki/w/Quests (the journal shows it since 2022)
    pub fn recommended_combat(self) -> Option<u32> {
        match self {
            QuestId::Wyrmbane => Some(60),
            QuestId::NightWatch => Some(25),
            QuestId::GoblinTruce => Some(5),
            _ => None,
        }
    }

    /// Who starts the quest and where to find them (shown in the quest tab).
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

    /// The index into `q.steps()` of the step the player is on: 0 before the quest is
    /// started, and `steps().len()` once it is complete.
    pub fn current_step(&self, q: QuestId, inv: &Inventory) -> usize {
        let in_progress = match self.status(q) {
            QuestStatus::NotStarted => return 0,
            QuestStatus::Completed => return q.steps().len(),
            QuestStatus::InProgress => 1,
        };
        let ready = match q {
            QuestId::HarvestFeast => {
                inv.contains(ItemId::Egg)
                    && inv.contains(ItemId::BucketOfMilk)
                    && inv.contains(ItemId::PotOfFlour)
            }
            QuestId::Wyrmbane => false,
            QuestId::NightWatch => inv.contains(ItemId::Stake) && inv.contains(ItemId::Hammer),
            QuestId::WoolForTheWeaver => inv.count(ItemId::Wool) >= 10,
            QuestId::StarCrossedLetters => inv.contains(ItemId::ReplyLetter),
            QuestId::TheSealedLetter => inv.contains(ItemId::ResearchNotes),
            QuestId::GoblinTruce => inv.count(ItemId::GoblinMail) >= 3,
        };
        (in_progress + ready as usize).min(q.steps().len() - 1)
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
            return (true, "The Night Stalker crumbles to dust.".to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn set_all(log: &mut QuestLog, s: QuestStatus) {
        log.harvest_feast = s;
        log.wyrmbane = s;
        log.night_watch = s;
        log.wool_for_the_weaver = s;
        log.star_crossed_letters = s;
        log.the_sealed_letter = s;
        log.goblin_truce = s;
    }

    #[test]
    fn every_quest_has_concrete_steps() {
        for q in QuestId::ALL {
            let steps = q.steps();
            assert!(
                steps.len() >= 2,
                "{} needs a start step and at least one more",
                q.name()
            );
            assert!(
                steps[0].starts_with("Talk to"),
                "{}: first step should say who to talk to",
                q.name()
            );
            assert!(steps.iter().all(|s| !s.trim().is_empty()));
        }
    }

    #[test]
    fn current_step_stays_in_bounds() {
        let mut full = Inventory::default();
        for id in [
            ItemId::Egg,
            ItemId::BucketOfMilk,
            ItemId::PotOfFlour,
            ItemId::Stake,
            ItemId::Hammer,
            ItemId::ReplyLetter,
            ItemId::ResearchNotes,
        ] {
            full.add_or_overflow(id, 1);
        }
        full.add_or_overflow(ItemId::Wool, 10);
        full.add_or_overflow(ItemId::GoblinMail, 3);
        let empty = Inventory::default();
        let mut log = QuestLog::default();
        for inv in [&empty, &full] {
            set_all(&mut log, QuestStatus::NotStarted);
            for q in QuestId::ALL {
                assert_eq!(log.current_step(q, inv), 0);
            }
            set_all(&mut log, QuestStatus::InProgress);
            for q in QuestId::ALL {
                let i = log.current_step(q, inv);
                assert!(i >= 1 && i < q.steps().len(), "{} step {}", q.name(), i);
            }
            set_all(&mut log, QuestStatus::Completed);
            for q in QuestId::ALL {
                assert_eq!(log.current_step(q, inv), q.steps().len());
            }
        }
        // With everything in hand, an in-progress quest is on its last step.
        set_all(&mut log, QuestStatus::InProgress);
        for q in QuestId::ALL {
            if q != QuestId::Wyrmbane {
                assert_eq!(
                    log.current_step(q, &full),
                    q.steps().len() - 1,
                    "{}",
                    q.name()
                );
            }
        }
    }

    #[test]
    fn steps_follow_the_quest() {
        let mut log = QuestLog::default();
        let mut inv = Inventory::default();
        let q = QuestId::StarCrossedLetters;
        assert_eq!(log.current_step(q, &inv), 0);
        log.interact_tomas(&mut inv);
        assert_eq!(log.current_step(q, &inv), 1);
        log.interact_elsie(&mut inv);
        assert_eq!(log.current_step(q, &inv), 2);
        log.interact_tomas(&mut inv);
        assert_eq!(log.current_step(q, &inv), q.steps().len());
    }
}
