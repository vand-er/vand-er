//! Fletching recipes. A knife cuts logs into arrow shafts (15 from logs, 30 from oak, 45 from
//! willow) or an unstrung bow; 15 feathers go on 15 shafts to make headless arrows, then 15
//! arrowtips make arrows; a bowstring strings the bow. Each step needs a Fletching level and
//! gives XP for the batch (fewer than 15 make a smaller batch, with XP to match).
//! https://oldschool.runescape.wiki/w/Fletching
//! https://oldschool.runescape.wiki/w/Arrow_shaft
//! https://oldschool.runescape.wiki/w/Headless_arrow
//! https://oldschool.runescape.wiki/w/Bronze_arrowtips

use crate::items::Inventory;
use crate::types::ItemId;

pub struct Recipe {
    /// What the menu says: "Cut Logs into Arrow shafts".
    pub label: &'static str,
    /// A tool that has to be carried (and is kept).
    pub tool: Option<ItemId>,
    /// What one full batch uses.
    pub uses: &'static [(ItemId, u32)],
    /// What one full batch makes.
    pub makes: (ItemId, u32),
    pub level: u32,
    /// XP for a full batch, in tenths.
    pub xp_tenths: u32,
    /// A batch of up to 15 that can run short (feathers on shafts, tips on headless arrows).
    pub partial: bool,
}

use ItemId as I;

pub const RECIPES: &[Recipe] = &[
    Recipe {
        label: "Cut Logs into Arrow shafts",
        tool: Some(I::Knife),
        uses: &[(I::Logs, 1)],
        makes: (I::ArrowShaft, 15),
        level: 1,
        xp_tenths: 50,
        partial: false,
    },
    Recipe {
        label: "Cut Logs into an Unstrung shortbow",
        tool: Some(I::Knife),
        uses: &[(I::Logs, 1)],
        makes: (I::UnstrungShortbow, 1),
        level: 5,
        xp_tenths: 50,
        partial: false,
    },
    Recipe {
        label: "Cut Oak logs into Arrow shafts",
        tool: Some(I::Knife),
        uses: &[(I::OakLogs, 1)],
        makes: (I::ArrowShaft, 30),
        level: 15,
        xp_tenths: 100,
        partial: false,
    },
    Recipe {
        label: "Cut Willow logs into Arrow shafts",
        tool: Some(I::Knife),
        uses: &[(I::WillowLogs, 1)],
        makes: (I::ArrowShaft, 45),
        level: 30,
        xp_tenths: 150,
        partial: false,
    },
    Recipe {
        label: "Feather Arrow shafts into Headless arrows",
        tool: None,
        uses: &[(I::ArrowShaft, 15), (I::Feather, 15)],
        makes: (I::HeadlessArrow, 15),
        level: 1,
        xp_tenths: 150,
        partial: true,
    },
    Recipe {
        label: "Tip Headless arrows into Bronze arrows",
        tool: None,
        uses: &[(I::HeadlessArrow, 15), (I::BronzeArrowtips, 15)],
        makes: (I::BronzeArrow, 15),
        level: 1,
        xp_tenths: 195,
        partial: true,
    },
    Recipe {
        label: "String the Unstrung shortbow",
        tool: None,
        uses: &[(I::UnstrungShortbow, 1), (I::Bowstring, 1)],
        makes: (I::Shortbow, 1),
        level: 5,
        xp_tenths: 50,
        partial: false,
    },
];

impl Recipe {
    /// Does this recipe involve `item` (as its tool or one of its materials)?
    pub fn involves(&self, item: ItemId) -> bool {
        self.tool == Some(item) || self.uses.iter().any(|&(id, _)| id == item)
    }

    /// Does clicking `item` start this recipe? The knife starts the cutting recipes (logs
    /// on their own are for lighting); either material starts the others.
    pub fn used_by_clicking(&self, item: ItemId) -> bool {
        match self.tool {
            Some(tool) => tool == item,
            None => self.involves(item),
        }
    }

    /// Can this be made now, at Fletching `level`?
    pub fn ready(&self, inv: &Inventory, level: u32) -> bool {
        level >= self.level && self.batch(inv) > 0
    }

    /// How many of a batch the inventory can make now (out of the batch size), or 0.
    pub fn batch(&self, inv: &Inventory) -> u32 {
        if self.tool.is_some_and(|t| !inv.contains(t)) {
            return 0;
        }
        let full = self.uses.iter().all(|&(id, n)| inv.count(id) >= n);
        if full {
            return self.uses[0].1.max(1);
        }
        if !self.partial {
            return 0;
        }
        self.uses
            .iter()
            .map(|&(id, _)| inv.count(id))
            .min()
            .unwrap_or(0)
    }
}

/// What happened when making a recipe.
pub enum Made {
    /// Made `n` of the product for `xp` whole XP.
    Made {
        n: u32,
        xp_tenths: u32,
    },
    TooLow,
    Missing,
}

/// Makes one batch of recipe `idx` from `inv`, if the level and materials allow.
pub fn make(idx: usize, level: u32, inv: &mut Inventory) -> Made {
    let Some(r) = RECIPES.get(idx) else {
        return Made::Missing;
    };
    if level < r.level {
        return Made::TooLow;
    }
    let n = r.batch(inv);
    if n == 0 {
        return Made::Missing;
    }
    let batch = r.uses[0].1.max(1);
    for &(id, per) in r.uses {
        inv.remove_amount(id, per * n / batch);
    }
    let made = r.makes.1 * n / batch;
    inv.add_or_overflow(r.makes.0, made);
    Made::Made {
        n: made,
        xp_tenths: r.xp_tenths * n / batch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_batches_scale() {
        let mut inv = Inventory::default();
        inv.add(I::ArrowShaft, 20);
        inv.add(I::Feather, 7);
        let idx = RECIPES
            .iter()
            .position(|r| r.makes.0 == I::HeadlessArrow)
            .unwrap();
        let Made::Made { n, xp_tenths } = make(idx, 1, &mut inv) else {
            panic!("should make 7");
        };
        assert_eq!((n, xp_tenths), (7, 70));
        assert_eq!(inv.count(I::ArrowShaft), 13);
        assert_eq!(inv.count(I::Feather), 0);
    }
}
