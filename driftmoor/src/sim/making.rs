//! Make-X: production that repeats. Starting to cook, fletch, sew or mix with materials for more
//! than one opens a chatbox menu of products and amounts (1, 5, 10, All, the last one
//! remembered); the chosen product is then made once every few ticks until the amount is
//! done, the materials run out or the player does something else.
//! https://oldschool.runescape.wiki/w/Update:Halloween_2017_%26_Make-All

use crate::rules::{fletching, item_use};
use crate::sim::state::GameState;
use crate::types::{ItemId, Skill, TilePos};

/// One product being made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MakeJob {
    /// Cook this raw food on the fire or range at the tile.
    Cook(ItemId, TilePos),
    /// A batch of a fletching recipe.
    Fletch(usize),
    /// A skill step made by using this item (see `item_use::PAIRS`).
    Use(ItemId),
    /// A leather item sewn with a needle and thread (`crafting::LEATHER`).
    Sew(usize),
}

/// A product in the menu: what it makes and whether the level allows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MakeChoice {
    pub job: MakeJob,
    pub product: ItemId,
    pub can: bool,
}

/// What is being made: the job, how many are still to make, and ticks to the next.
#[derive(Debug, Clone, Copy)]
pub struct Making {
    pub job: MakeJob,
    pub left: u32,
    pub wait: u8,
}

/// The amounts on the menu's buttons; 0 is All.
pub const MAKE_AMOUNTS: [u32; 4] = [1, 5, 10, 0];

impl MakeJob {
    /// Ticks between one item and the next.
    fn interval(self) -> u8 {
        match self {
            MakeJob::Cook(..) => 4,
            MakeJob::Fletch(_) | MakeJob::Sew(_) => 3,
            MakeJob::Use(_) => 2,
        }
    }
}

/// The cooked food a raw one becomes.
pub fn cooked(raw: ItemId) -> Option<ItemId> {
    match raw {
        ItemId::RawShrimps => Some(ItemId::Shrimps),
        ItemId::RawAnchovies => Some(ItemId::Anchovies),
        ItemId::RawBeef => Some(ItemId::CookedMeat),
        _ => None,
    }
}

impl GameState {
    /// How many of a job the pack has the materials for (a short fletching batch counts 1).
    pub(crate) fn make_available(&self, job: MakeJob) -> u32 {
        let inv = &self.inventory;
        match job {
            MakeJob::Cook(raw, _) => inv.count(raw),
            MakeJob::Fletch(r) => {
                let recipe = &fletching::RECIPES[r];
                if recipe.batch(inv) == 0 {
                    return 0;
                }
                (recipe.uses.iter())
                    .map(|&(id, n)| inv.count(id) / n.max(1))
                    .min()
                    .unwrap_or(1)
                    .max(1)
            }
            MakeJob::Use(first) => match item_use::pair(first) {
                Some((second, _)) if item_use::is_tool(first) => inv.count(second),
                Some((second, _)) => inv.count(first).min(inv.count(second)),
                None => 0,
            },
            MakeJob::Sew(_) => self.sew_available(),
        }
    }

    /// Offers the choices: made at once when there is one product with materials for one,
    /// otherwise the Make-X menu opens.
    pub(crate) fn offer_make(&mut self, choices: Vec<MakeChoice>) {
        let Some(first) = choices.first().copied() else {
            return;
        };
        if choices.len() == 1 && first.can && self.make_available(first.job) <= 1 {
            self.start_making(first.job, 1);
        } else {
            self.ui.make_menu = Some(choices);
        }
    }

    /// Makes `amount` of a job (0 for as many as possible): one now, then one every few ticks.
    pub(crate) fn start_making(&mut self, job: MakeJob, amount: u32) {
        self.ui.make_menu = None;
        self.player_path.clear();
        self.pending_interaction = None;
        let left = if amount == 0 { u32::MAX } else { amount };
        self.making = Some(Making { job, left, wait: 0 });
        self.tick_making();
    }

    /// Makes the next item when its time comes; stops when the player walks or acts,
    /// the amount is done or nothing could be made.
    pub(crate) fn tick_making(&mut self) {
        let Some(mut m) = self.making else {
            return;
        };
        if !self.player_path.is_empty() || self.pending_interaction.is_some() {
            self.making = None;
            return;
        }
        if m.wait > 0 {
            m.wait -= 1;
            self.making = Some(m);
            return;
        }
        let before = self.inventory.clone();
        self.make_one(m.job);
        let made = self.inventory.slots != before.slots;
        m.left = m.left.saturating_sub(1);
        m.wait = m.job.interval() - 1;
        self.making = (made && m.left > 0 && self.make_available(m.job) > 0).then_some(m);
    }

    fn make_one(&mut self, job: MakeJob) {
        match job {
            MakeJob::Cook(raw, at) => self.cook(at, Some(raw)),
            MakeJob::Fletch(r) => self.fletch(r),
            MakeJob::Sew(r) => self.sew(r),
            MakeJob::Use(first) => {
                if let Some(slot) = (self.inventory.slots.iter())
                    .position(|s| s.is_some_and(|s| s.id == first && !s.noted))
                {
                    self.use_for_skill(slot, first);
                }
            }
        }
    }

    /// The cooking menu at a fire or range: one product per raw food carried (only
    /// `prefer` when given).
    pub(crate) fn offer_cooking(&mut self, at: TilePos, prefer: Option<ItemId>) {
        let choices: Vec<MakeChoice> = [ItemId::RawShrimps, ItemId::RawAnchovies, ItemId::RawBeef]
            .into_iter()
            .filter(|&raw| prefer.is_none_or(|p| p == raw) && self.inventory.contains(raw))
            .filter_map(|raw| {
                Some(MakeChoice {
                    job: MakeJob::Cook(raw, at),
                    product: cooked(raw)?,
                    can: true,
                })
            })
            .collect();
        if choices.is_empty() {
            self.cook(at, prefer);
        } else {
            self.offer_make(choices);
        }
    }

    /// The fletching menu for these recipes: those with materials carried, greyed when the
    /// Fletching level is too low.
    pub(crate) fn offer_fletching(&mut self, recipes: &[usize]) {
        let level = self.skills.get_level(Skill::Fletching);
        let choices: Vec<MakeChoice> = (recipes.iter())
            .filter(|&&r| fletching::RECIPES[r].batch(&self.inventory) > 0)
            .map(|&r| MakeChoice {
                job: MakeJob::Fletch(r),
                product: fletching::RECIPES[r].makes.0,
                can: level >= fletching::RECIPES[r].level,
            })
            .collect();
        match choices.as_slice() {
            // Nothing carried to make it from: the recipe says what is missing.
            [] => {
                if let Some(&r) = recipes.first() {
                    self.fletch(r);
                }
            }
            // One product the level is too low for: say so rather than offer it.
            [one] if !one.can => {
                if let MakeJob::Fletch(r) = one.job {
                    self.fletch(r);
                }
            }
            _ => self.offer_make(choices),
        }
    }
}
