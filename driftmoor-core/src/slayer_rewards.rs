//! Spending Slayer points at Orrin's rewards window: cancel or block a task, unlocks that
//! change what he assigns, and items bought for points.
//! https://oldschool.runescape.wiki/w/Slayer_Rewards

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::items::Inventory;
use crate::pvm::PvmState;
use crate::types::ItemId;
use serde::{Deserialize, Serialize};

/// Points to cancel the current task. It goes without penalty: the streak is kept.
/// https://oldschool.runescape.wiki/w/Slayer_Rewards (Tasks: "Cancel task", 30-100)
pub const CANCEL_COST: u32 = 30;
/// Points to block the current task's monster for good (what the top masters charge).
pub const BLOCK_COST: u32 = 100;
/// How many monsters can be blocked at once.
pub const MAX_BLOCKS: usize = 4;
/// Combat level from which Orrin gives his hardest tasks.
const HIGH_COMBAT: u32 = 50;

/// One task Orrin can give: the monster, its name on the task, and how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskDef {
    pub kind: NpcKind,
    pub name: &'static str,
    pub count: u32,
}

const fn task(kind: NpcKind, name: &'static str, count: u32) -> TaskDef {
    TaskDef { kind, name, count }
}

const LOW: &[TaskDef] = &[
    task(NpcKind::Goblin, "Goblin", 12),
    task(NpcKind::Cow, "Cow", 14),
    task(NpcKind::GiantFrog, "Giant frog", 8),
];
const MID: &[TaskDef] = &[
    task(NpcKind::Raider, "Raider", 15),
    task(NpcKind::Guard, "Guard", 16),
    task(NpcKind::DarkWizard, "Dark wizard", 12),
];
const HIGH: &[TaskDef] = &[
    task(NpcKind::LesserDemon, "Lesser demon", 14),
    task(NpcKind::Guard, "Guard", 20),
];
/// Added to the high list by the Scales and Fire unlock.
const DRAGONS: TaskDef = task(NpcKind::Creature(Cr::GreenDragon), "Green dragon", 10);

/// Orrin's usual list for a combat level, before blocks and unlocks.
pub fn base_tasks(combat: u32) -> &'static [TaskDef] {
    match combat {
        0..20 => LOW,
        20..HIGH_COMBAT => MID,
        _ => HIGH,
    }
}

/// What Orrin can assign now: his list for the level, plus unlocked monsters, less the
/// blocked ones, with Longer Hunts making each half as long again.
pub fn task_choices(combat: u32, rewards: &SlayerRewards) -> Vec<TaskDef> {
    let mut list = base_tasks(combat).to_vec();
    if combat >= HIGH_COMBAT && rewards.active(Unlock::ScalesAndFire) {
        list.push(DRAGONS);
    }
    list.retain(|t| !rewards.is_blocked(t.kind));
    if rewards.active(Unlock::LongerHunts) {
        for t in &mut list {
            t.count = t.count * 3 / 2;
        }
    }
    list
}

/// The name a monster goes by on a task (for the blocked list).
pub fn task_name(kind: NpcKind) -> &'static str {
    [LOW, MID, HIGH, &[DRAGONS]]
        .iter()
        .flat_map(|l| l.iter())
        .find(|t| t.kind == kind)
        .map_or_else(|| kind.stats().name, |t| t.name)
}

/// Rewards bought on the Unlock tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unlock {
    /// Every task is half as long again (like OSRS's Extend rewards, for all of them).
    LongerHunts,
    /// Orrin may give green dragons to high-level slayers (like OSRS's Seeing Red).
    ScalesAndFire,
}

pub struct UnlockDef {
    pub name: &'static str,
    pub cost: u32,
    pub about: &'static str,
    /// Switched off and on again for free once bought; otherwise permanent.
    pub toggle: bool,
}

impl Unlock {
    pub const ALL: [Unlock; 2] = [Unlock::LongerHunts, Unlock::ScalesAndFire];

    pub fn def(self) -> UnlockDef {
        match self {
            Unlock::LongerHunts => UnlockDef {
                name: "Longer Hunts",
                cost: 100,
                about: "Tasks are half as long again. Switch it off and on for free.",
                toggle: true,
            },
            Unlock::ScalesAndFire => UnlockDef {
                name: "Scales and Fire",
                cost: 50,
                about: "From combat 50, Orrin may send you after green dragons.",
                toggle: false,
            },
        }
    }
}

/// An item on the Buy tab: how many come for the points.
pub struct Buyable {
    pub item: ItemId,
    pub amount: u32,
    pub cost: u32,
}

/// The Buy tab. https://oldschool.runescape.wiki/w/Slayer_Rewards (Buy)
pub const BUY: &[Buyable] = &[
    Buyable {
        item: ItemId::TrackingGem,
        amount: 1,
        cost: 10,
    },
    Buyable {
        item: ItemId::BronzeArrow,
        amount: 250,
        cost: 25,
    },
    Buyable {
        item: ItemId::Antipoison,
        amount: 1,
        cost: 10,
    },
];

/// What has been bought with Slayer points (saved with the character since version 18).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlayerRewards {
    /// Monsters Orrin never assigns, at most `MAX_BLOCKS`.
    #[serde(default)]
    pub blocked: Vec<NpcKind>,
    #[serde(default)]
    pub unlocked: Vec<Unlock>,
    /// Bought toggles that are switched off.
    #[serde(default)]
    pub switched_off: Vec<Unlock>,
}

impl SlayerRewards {
    /// Bought and switched on.
    pub fn active(&self, u: Unlock) -> bool {
        self.unlocked.contains(&u) && !self.switched_off.contains(&u)
    }

    pub fn is_blocked(&self, kind: NpcKind) -> bool {
        self.blocked.contains(&kind)
    }
}

impl PvmState {
    fn spend(&mut self, cost: u32, what: &str) -> Result<(), String> {
        if self.slayer_points < cost {
            return Err(format!(
                "You need {cost} Slayer points to {what}; you have {}.",
                self.slayer_points
            ));
        }
        self.slayer_points -= cost;
        Ok(())
    }

    /// Drops the current task for `CANCEL_COST` points. The streak is kept, as in OSRS.
    pub fn cancel_task(&mut self) -> Result<String, String> {
        let Some(task) = self.slayer_task.clone() else {
            return Err("You have no Slayer task to cancel.".to_string());
        };
        self.spend(CANCEL_COST, "cancel a task")?;
        self.slayer_task = None;
        Ok(format!(
            "Orrin: Your task to kill {}s is cancelled. Ask me for another.",
            task.target_name
        ))
    }

    /// Blocks the current task's monster for `BLOCK_COST` points and drops the task.
    pub fn block_task(&mut self) -> Result<String, String> {
        let Some(task) = self.slayer_task.clone() else {
            return Err("You need a task to block. Ask Orrin for one first.".to_string());
        };
        if self.rewards.blocked.len() >= MAX_BLOCKS {
            return Err(format!(
                "All {MAX_BLOCKS} block slots are used. Unblock a monster first."
            ));
        }
        self.spend(BLOCK_COST, "block a task")?;
        self.rewards.blocked.push(task.target_kind);
        self.slayer_task = None;
        Ok(format!(
            "Orrin: I won't send you after {}s again.",
            task.target_name
        ))
    }

    /// Frees a block slot (the points are not given back).
    pub fn unblock(&mut self, slot: usize) -> Result<String, String> {
        if slot >= self.rewards.blocked.len() {
            return Err("There is nothing blocked there.".to_string());
        }
        let kind = self.rewards.blocked.remove(slot);
        Ok(format!(
            "Orrin: {}s can be your task again.",
            task_name(kind)
        ))
    }

    /// Buys an unlock, or switches a bought toggle off or on for free.
    pub fn unlock(&mut self, u: Unlock) -> Result<String, String> {
        let def = u.def();
        if self.rewards.unlocked.contains(&u) {
            if !def.toggle {
                return Err(format!("You have already unlocked {}.", def.name));
            }
            let off = &mut self.rewards.switched_off;
            let now_on = if let Some(i) = off.iter().position(|&x| x == u) {
                off.remove(i);
                true
            } else {
                off.push(u);
                false
            };
            let state = if now_on { "on" } else { "off" };
            return Ok(format!("{} is now {state}.", def.name));
        }
        self.spend(def.cost, &format!("unlock {}", def.name))?;
        self.rewards.unlocked.push(u);
        Ok(format!("You unlock {}.", def.name))
    }

    /// Buys line `i` of `BUY` into the pack.
    pub fn buy_reward(&mut self, i: usize, inv: &mut Inventory) -> Result<String, String> {
        let Some(b) = BUY.get(i) else {
            return Err("That isn't for sale.".to_string());
        };
        let name = b.item.def().name;
        if self.slayer_points < b.cost {
            return Err(format!(
                "You need {} Slayer points to buy that; you have {}.",
                b.cost, self.slayer_points
            ));
        }
        if !inv.add(b.item, b.amount) {
            return Err("You don't have enough inventory space.".to_string());
        }
        self.slayer_points -= b.cost;
        Ok(match b.amount {
            1 => format!(
                "You buy a {} for {} Slayer points.",
                name.to_lowercase(),
                b.cost
            ),
            n => format!("You buy {n} x {name} for {} Slayer points.", b.cost),
        })
    }

    /// The tracking gem's Check: the task, the streak and the points.
    /// https://oldschool.runescape.wiki/w/Enchanted_gem
    pub fn check_task(&self) -> String {
        let tail = format!(
            "Streak: {}. Slayer points: {}.",
            self.slayer_streak, self.slayer_points
        );
        match &self.slayer_task {
            Some(t) => format!(
                "Your task is to kill {} more {}s. {tail}",
                t.remaining, t.target_name
            ),
            None => format!("You have no Slayer task; speak to Orrin for one. {tail}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pvm::SlayerTask;
    use crate::types::SkillSet;

    fn with_task(kind: NpcKind, points: u32) -> PvmState {
        PvmState {
            slayer_task: Some(SlayerTask {
                target_kind: kind,
                target_name: task_name(kind).to_string(),
                remaining: 5,
            }),
            slayer_streak: 7,
            slayer_points: points,
            ..Default::default()
        }
    }

    #[test]
    fn cancelling_costs_30_and_keeps_the_streak() {
        let mut pvm = with_task(NpcKind::Goblin, 40);
        pvm.cancel_task().unwrap();
        assert!(pvm.slayer_task.is_none());
        assert_eq!(pvm.slayer_points, 10);
        assert_eq!(pvm.slayer_streak, 7);
        // Too few points, or no task: nothing changes.
        let mut pvm = with_task(NpcKind::Goblin, 29);
        assert!(pvm.cancel_task().is_err());
        assert!(pvm.slayer_task.is_some());
        assert_eq!(pvm.slayer_points, 29);
        assert!(PvmState::default().cancel_task().is_err());
    }

    #[test]
    fn a_blocked_monster_is_never_assigned() {
        let mut pvm = with_task(NpcKind::Goblin, 250);
        pvm.block_task().unwrap();
        assert_eq!(pvm.slayer_points, 150);
        assert!(pvm.slayer_task.is_none());
        assert_eq!(pvm.rewards.blocked, vec![NpcKind::Goblin]);
        let skills = SkillSet::default();
        for _ in 0..60 {
            pvm.slayer_task = None;
            pvm.assign_slayer_task(&skills);
            assert_ne!(
                pvm.slayer_task.as_ref().unwrap().target_kind,
                NpcKind::Goblin
            );
        }
        // Unblocking frees the slot, with no refund.
        pvm.unblock(0).unwrap();
        assert!(pvm.rewards.blocked.is_empty());
        assert_eq!(pvm.slayer_points, 150);
    }

    #[test]
    fn block_slots_run_out() {
        let mut pvm = with_task(NpcKind::Goblin, 10_000);
        pvm.rewards.blocked = vec![NpcKind::Cow; MAX_BLOCKS];
        assert!(pvm.block_task().is_err());
        assert_eq!(pvm.slayer_points, 10_000);
    }

    #[test]
    fn every_task_blocked_leaves_orrin_with_nothing() {
        let mut pvm = PvmState::default();
        pvm.rewards.blocked = base_tasks(3).iter().map(|t| t.kind).collect();
        let msg = pvm.assign_slayer_task(&SkillSet::default());
        assert!(pvm.slayer_task.is_none(), "{msg}");
    }

    #[test]
    fn longer_hunts_lengthen_tasks_and_toggle_for_free() {
        let mut rewards = SlayerRewards::default();
        let plain = task_choices(3, &rewards)[0].count;
        let mut pvm = PvmState {
            slayer_points: 100,
            ..Default::default()
        };
        pvm.unlock(Unlock::LongerHunts).unwrap();
        assert_eq!(pvm.slayer_points, 0);
        rewards = pvm.rewards.clone();
        assert_eq!(task_choices(3, &rewards)[0].count, plain * 3 / 2);
        pvm.unlock(Unlock::LongerHunts).unwrap();
        assert!(!pvm.rewards.active(Unlock::LongerHunts));
        assert_eq!(task_choices(3, &pvm.rewards)[0].count, plain);
        pvm.unlock(Unlock::LongerHunts).unwrap();
        assert!(pvm.rewards.active(Unlock::LongerHunts));
        assert_eq!(pvm.slayer_points, 0);
    }

    #[test]
    fn scales_and_fire_adds_dragons_at_high_combat_only() {
        let mut pvm = PvmState {
            slayer_points: 50,
            ..Default::default()
        };
        let dragon = NpcKind::Creature(Cr::GreenDragon);
        let has = |p: &PvmState, cmb| {
            task_choices(cmb, &p.rewards)
                .iter()
                .any(|t| t.kind == dragon)
        };
        assert!(!has(&pvm, 80));
        pvm.unlock(Unlock::ScalesAndFire).unwrap();
        assert!(has(&pvm, 80));
        assert!(!has(&pvm, 30));
        assert!(pvm.unlock(Unlock::ScalesAndFire).is_err(), "bought twice");
    }

    #[test]
    fn buying_takes_points_and_needs_room() {
        let mut pvm = PvmState {
            slayer_points: 30,
            ..Default::default()
        };
        let mut inv = Inventory::default();
        pvm.buy_reward(1, &mut inv).unwrap();
        assert_eq!(inv.count(ItemId::BronzeArrow), 250);
        assert_eq!(pvm.slayer_points, 30 - BUY[1].cost);
        assert!(pvm.buy_reward(1, &mut inv).is_err(), "too few points");
        let mut full = Inventory::default();
        while full.add(ItemId::Logs, 1) && !full.is_full() {}
        pvm.slayer_points = 100;
        assert!(pvm.buy_reward(0, &mut full).is_err());
        assert_eq!(pvm.slayer_points, 100);
    }
}
