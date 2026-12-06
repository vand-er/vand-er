use crate::combat::NpcKind;
use crate::items::Inventory;
use crate::legacy::legacy;
use crate::rng::gen_range;
use crate::types::{ItemId, ItemStack, Skill, SkillSet, TilePos};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlayerTask {
    pub target_kind: NpcKind,
    pub target_name: String,
    pub remaining: u32,
}

/// Slayer XP for killing a task monster: its Hitpoints.
/// https://oldschool.runescape.wiki/w/Slayer
pub fn slayer_xp(kind: NpcKind) -> u32 {
    kind.stats().max_hp
}

/// Points Master Orrin gives per task, like a mid-level OSRS master.
pub const SLAYER_POINTS_PER_TASK: u32 = 8;

/// Slayer reward points for finishing task number `streak` in a row: none for the first
/// four, then the base, times 5 / 15 / 25 / 35 / 50 on every 10th / 50th / 100th / 250th /
/// 1,000th task. https://oldschool.runescape.wiki/w/Slayer_reward_point
pub fn slayer_points(streak: u32) -> u32 {
    if streak < 5 {
        return 0;
    }
    let times = [(1000, 50), (250, 35), (100, 25), (50, 15), (10, 5)]
        .iter()
        .find(|&&(every, _)| streak % every == 0)
        .map_or(1, |&(_, x)| x);
    SLAYER_POINTS_PER_TASK * times
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvmState {
    pub slayer_task: Option<SlayerTask>,
    pub slayer_streak: u32,
    /// Slayer reward points, earned by finishing tasks (added in save version 17).
    #[serde(default)]
    pub slayer_points: u32,
    pub crypt_kills: [bool; 6], // Morvane, Ulrich, Kessa, Brannoc, Sylas, Ezrin
    pub ember_pit_wave: u8,     // 0 = outside, 1..=5 = active waves (Wave 5 = Magmaw)
    /// Kills of each boss, by name.
    #[serde(default)]
    pub boss_kc: std::collections::BTreeMap<String, u32>,
    /// Every monster's drops, with kill counts (the loot tracker tab).
    #[serde(default)]
    pub loot: crate::trackers::LootLog,
    /// Where the player wakes after dying, and the waystones they have paid for.
    #[serde(default)]
    pub respawn: crate::respawn::RespawnState,
    /// NPC ids of the current wave's monsters.
    #[serde(skip, default)]
    pub ember_wave_npcs: Vec<usize>,
}

pub const EMBER_PIT_ENTRANCE: TilePos = legacy(108, 139);
pub const EMBER_PIT_ARENA: TilePos = legacy(108, 145);

/// Monsters in each Ember Pit wave; wave 5 is Magmaw.
pub fn ember_wave(wave: u8) -> &'static [NpcKind] {
    match wave {
        1 => &[NpcKind::EmberImp, NpcKind::EmberImp],
        2 => &[NpcKind::EmberImp, NpcKind::EmberImp, NpcKind::EmberImp],
        3 => &[NpcKind::CinderHound, NpcKind::CinderHound],
        4 => &[NpcKind::MagmaGolem, NpcKind::CinderHound],
        _ => &[NpcKind::Magmaw],
    }
}

impl Default for PvmState {
    fn default() -> Self {
        Self {
            slayer_task: None,
            slayer_streak: 0,
            slayer_points: 0,
            crypt_kills: [false; 6],
            ember_pit_wave: 0,
            boss_kc: Default::default(),
            loot: Default::default(),
            respawn: Default::default(),
            ember_wave_npcs: Vec::new(),
        }
    }
}

impl PvmState {
    pub fn assign_slayer_task(&mut self, skills: &SkillSet) -> String {
        if let Some(task) = &self.slayer_task {
            return format!(
                "Orrin: You already have a task to slay {} {}s.",
                task.remaining, task.target_name
            );
        }
        let cmb = skills.combat_level();
        let candidates: &[(NpcKind, &'static str, u32)] = if cmb < 20 {
            &[
                (NpcKind::Goblin, "Goblin", 12),
                (NpcKind::Cow, "Cow", 14),
                (NpcKind::GiantFrog, "Giant frog", 8),
            ]
        } else if cmb < 50 {
            &[
                (NpcKind::Raider, "Raider", 15),
                (NpcKind::Guard, "Guard", 16),
                (NpcKind::DarkWizard, "Dark wizard", 12),
            ]
        } else {
            &[
                (NpcKind::LesserDemon, "Lesser demon", 14),
                (NpcKind::Guard, "Guard", 20),
            ]
        };

        let (kind, name, count) = candidates[gen_range(0, candidates.len())];
        self.slayer_task = Some(SlayerTask {
            target_kind: kind,
            target_name: name.to_string(),
            remaining: count,
        });
        format!(
            "Orrin: Your new Slayer task is to kill {} {}s!",
            count, name
        )
    }

    pub fn on_npc_killed(&mut self, kind: NpcKind, skills: &mut SkillSet) -> Option<String> {
        // Track Crypt Lords kills
        match kind {
            NpcKind::Morvane => self.crypt_kills[0] = true,
            NpcKind::Ulrich => self.crypt_kills[1] = true,
            NpcKind::Kessa => self.crypt_kills[2] = true,
            NpcKind::Brannoc => self.crypt_kills[3] = true,
            NpcKind::Sylas => self.crypt_kills[4] = true,
            NpcKind::Ezrin => self.crypt_kills[5] = true,
            _ => {}
        }

        // Check active Slayer task
        if let Some(mut task) = self.slayer_task.clone() {
            if task.target_kind == kind {
                skills.add_xp(Skill::Slayer, slayer_xp(kind));
                if task.remaining > 1 {
                    task.remaining -= 1;
                    let msg = format!(
                        "Slayer task update: {} {}s left to kill.",
                        task.remaining, task.target_name
                    );
                    self.slayer_task = Some(task);
                    return Some(msg);
                } else {
                    self.slayer_task = None;
                    self.slayer_streak += 1;
                    let points = slayer_points(self.slayer_streak);
                    self.slayer_points += points;
                    return Some(match points {
                        0 => format!(
                            "You've completed {} Slayer task{} in a row. Slayer points start from your fifth.",
                            self.slayer_streak,
                            if self.slayer_streak == 1 { "" } else { "s" }
                        ),
                        _ => format!(
                            "You've completed {} Slayer tasks in a row and received {} points; you now have {} Slayer points.",
                            self.slayer_streak, points, self.slayer_points
                        ),
                    });
                }
            }
        }
        None
    }

    /// Opens the chest: the loot goes into the pack (or under the player when it is full).
    pub fn loot_crypt_chest(&mut self, inv: &mut Inventory) -> Result<CryptLoot, String> {
        let kc = self.crypt_kills.iter().filter(|&&k| k).count();
        if kc == 0 {
            return Err(
                "You must defeat at least one Crypt Lord before opening the chest!".to_string(),
            );
        }
        self.crypt_kills = [false; 6];
        let coins = gen_range(800, 3200) * (kc as u32);
        let mut items = vec![
            ItemStack {
                id: ItemId::Coins,
                amount: coins,
                noted: false,
            },
            ItemStack {
                id: ItemId::MindRune,
                amount: 120,
                noted: false,
            },
            ItemStack {
                id: ItemId::AirRune,
                amount: 150,
                noted: false,
            },
        ];
        // One roll per lord slain plus one, each 1 in (450 - 58 x lords): about 1 in 15
        // chests with all six down. A unique is never given twice from one chest.
        // https://oldschool.runescape.wiki/w/Chest_(Barrows)
        let mut uniques = vec![
            ItemId::MorvanesGreataxe,
            ItemId::MorvanesPlatebody,
            ItemId::UlrichsFlail,
            ItemId::KessasWarspear,
        ];
        let mut rares = Vec::new();
        for _ in 0..crypt_rolls(kc) {
            if !uniques.is_empty() && gen_range(0, crypt_unique_denominator(kc)) == 0 {
                rares.push(uniques.swap_remove(gen_range(0, uniques.len())));
            }
        }
        items.extend(rares.iter().map(|&id| ItemStack {
            id,
            amount: 1,
            noted: false,
        }));
        for stack in &items {
            inv.add_or_overflow(stack.id, stack.amount);
        }
        Ok(CryptLoot {
            lords: kc,
            items,
            rares,
        })
    }
}

/// What one Crypt Chest gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptLoot {
    pub lords: usize,
    /// Everything given, rares last.
    pub items: Vec<ItemStack>,
    pub rares: Vec<ItemId>,
}

impl CryptLoot {
    /// The chat line for it.
    pub fn message(&self) -> String {
        let coins = self.items[0].amount;
        if self.rares.is_empty() {
            format!(
                "Crypt Chest ({} brothers slain): You looted {} coins and runes!",
                self.lords, coins
            )
        } else {
            let names: Vec<_> = self.rares.iter().map(|d| d.def().name).collect();
            format!(
                "Crypt Chest ({} brothers slain): RARE DROP! You received {} and {} coins!",
                self.lords,
                names.join(" and "),
                coins
            )
        }
    }
}

/// Rolls on the Crypt Chest's unique table: one per lord slain, plus one (at most 7).
pub fn crypt_rolls(kc: usize) -> u32 {
    (kc as u32 + 1).min(7)
}

/// The 1-in-N chance of a unique on each roll.
pub fn crypt_unique_denominator(kc: usize) -> u32 {
    450 - 58 * (kc.min(6) as u32)
}

#[cfg(test)]
mod crypt_tests {
    use super::*;

    #[test]
    fn about_one_chest_in_fifteen_has_a_unique() {
        crate::rng::seed(7);
        let mut hits = 0;
        let n = 6000;
        for _ in 0..n {
            let mut pvm = PvmState::default();
            pvm.crypt_kills = [true; 6];
            let mut inv = Inventory::default();
            if !pvm.loot_crypt_chest(&mut inv).unwrap().rares.is_empty() {
                hits += 1;
            }
        }
        // 1 - (101/102)^7 is about 6.7%.
        assert!((300..520).contains(&hits), "{hits} uniques in {n} chests");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slayer_points_start_at_the_fifth_task_and_jump_on_milestones() {
        let base = SLAYER_POINTS_PER_TASK;
        assert_eq!(slayer_points(1), 0);
        assert_eq!(slayer_points(4), 0);
        assert_eq!(slayer_points(5), base);
        assert_eq!(slayer_points(10), base * 5);
        assert_eq!(slayer_points(50), base * 15);
        assert_eq!(slayer_points(100), base * 25);
        assert_eq!(slayer_points(250), base * 35);
        assert_eq!(slayer_points(1000), base * 50);
        assert_eq!(slayer_points(1001), base);
    }

    #[test]
    fn a_task_kill_gives_its_hitpoints_and_the_last_kill_gives_points_not_xp() {
        let mut pvm = PvmState::default();
        let mut skills = SkillSet::default();
        let kind = NpcKind::Goblin;
        pvm.slayer_task = Some(SlayerTask {
            target_kind: kind,
            target_name: "Goblin".to_string(),
            remaining: 2,
        });
        pvm.slayer_streak = 4;
        let start = skills.get_xp(Skill::Slayer);
        pvm.on_npc_killed(kind, &mut skills);
        assert_eq!(skills.get_xp(Skill::Slayer) - start, kind.stats().max_hp);
        let msg = pvm.on_npc_killed(kind, &mut skills).unwrap();
        // The last kill is worth its Hitpoints too, and nothing more in XP.
        assert_eq!(
            skills.get_xp(Skill::Slayer) - start,
            2 * kind.stats().max_hp
        );
        assert!(pvm.slayer_task.is_none());
        assert_eq!(pvm.slayer_streak, 5);
        assert_eq!(pvm.slayer_points, SLAYER_POINTS_PER_TASK);
        assert!(msg.contains("Slayer points"), "{msg}");
    }
}
