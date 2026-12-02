use crate::legacy::legacy;
use crate::combat::NpcKind;
use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet, TilePos};
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlayerTask {
    pub target_kind: NpcKind,
    pub target_name: String,
    pub remaining: u32,
    pub xp_per_kill: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvmState {
    pub slayer_task: Option<SlayerTask>,
    pub slayer_streak: u32,
    pub crypt_kills: [bool; 6], // Morvane, Ulrich, Kessa, Brannoc, Sylas, Ezrin
    pub ember_pit_wave: u8,     // 0 = outside, 1..=5 = active waves (Wave 5 = Magmaw)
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
            crypt_kills: [false; 6],
            ember_pit_wave: 0,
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
        let candidates: &[(NpcKind, &'static str, u32, u32)] = if cmb < 20 {
            &[
                (NpcKind::Goblin, "Goblin", 12, 10),
                (NpcKind::Cow, "Cow", 14, 12),
                (NpcKind::GiantFrog, "Giant frog", 8, 25),
            ]
        } else if cmb < 50 {
            &[
                (NpcKind::Raider, "Raider", 15, 20),
                (NpcKind::Guard, "Guard", 16, 28),
                (NpcKind::DarkWizard, "Dark wizard", 12, 22),
            ]
        } else {
            &[
                (NpcKind::LesserDemon, "Lesser demon", 14, 80),
                (NpcKind::Guard, "Guard", 20, 28),
            ]
        };

        let (kind, name, count, xp) = candidates[gen_range(0, candidates.len())];
        self.slayer_task = Some(SlayerTask {
            target_kind: kind,
            target_name: name.to_string(),
            remaining: count,
            xp_per_kill: xp,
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
                skills.add_xp(Skill::Slayer, task.xp_per_kill);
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
                    let bonus_xp = 250 * self.slayer_streak;
                    skills.add_xp(Skill::Slayer, bonus_xp);
                    return Some(format!(
                        "You've completed your Slayer task (streak {}) and gained {} bonus Slayer XP!",
                        self.slayer_streak, bonus_xp
                    ));
                }
            }
        }
        None
    }

    pub fn loot_crypt_chest(&mut self, inv: &mut Inventory) -> String {
        let kc = self.crypt_kills.iter().filter(|&&k| k).count();
        if kc == 0 {
            return "You must defeat at least one Crypt Lord before opening the chest!".to_string();
        }
        self.crypt_kills = [false; 6];
        let coins = gen_range(800, 3200) * (kc as u32);
        inv.add_or_overflow(ItemId::Coins, coins);
        inv.add_or_overflow(ItemId::MindRune, 120);
        inv.add_or_overflow(ItemId::AirRune, 150);
        // ~1/5 chance per brother slain for a Crypt unique
        if gen_range(0, 30) < (kc * 5) {
            let uniques = [
                ItemId::MorvanesGreataxe,
                ItemId::MorvanesPlatebody,
                ItemId::UlrichsFlail,
                ItemId::KessasWarspear,
            ];
            let drop = uniques[gen_range(0, uniques.len())];
            inv.add_or_overflow(drop, 1);
            format!(
                "Crypt Chest ({} brothers slain): RARE DROP! You received {} and {} coins!",
                kc,
                drop.def().name,
                coins
            )
        } else {
            format!(
                "Crypt Chest ({} brothers slain): You looted {} coins and runes!",
                kc, coins
            )
        }
    }
}
