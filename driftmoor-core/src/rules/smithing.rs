//! Smelting and smithing. A furnace turns ore into bars, one bar every 4 ticks: bronze (copper
//! and tin, level 1, 6.2 XP), iron (level 15, 12.5 XP, but half the ore is too impure and is
//! lost with no XP) and steel (iron ore and 2 coal, level 30, 17.5 XP). An anvil and a hammer
//! turn bars into equipment, one item every 5 ticks, for the bar's XP times the bars used
//! (12.5 a bronze bar, 25 iron, 37.5 steel). Iron items need 15 levels more than bronze, steel 30.
//! https://oldschool.runescape.wiki/w/Bronze_bar
//! https://oldschool.runescape.wiki/w/Iron_bar
//! https://oldschool.runescape.wiki/w/Steel_bar
//! https://oldschool.runescape.wiki/w/Smithing

use crate::items::Inventory;
use crate::types::ItemId;

use ItemId as I;

/// Ticks per bar at a furnace.
pub const SMELT_TICKS: u8 = 4;
/// Ticks per item at an anvil.
pub const SMITH_TICKS: u8 = 5;

pub struct Bar {
    pub bar: ItemId,
    pub ores: &'static [(ItemId, u32)],
    pub level: u32,
    /// Smelting XP, in tenths.
    pub smelt_xp_tenths: u32,
    /// Chance out of 100 that the ore makes a bar (iron loses half).
    pub success_pct: u32,
    /// Smithing XP per bar used at the anvil, in tenths.
    pub smith_xp_tenths: u32,
}

pub const BARS: &[Bar] = &[
    Bar {
        bar: I::BronzeBar,
        ores: &[(I::CopperOre, 1), (I::TinOre, 1)],
        level: 1,
        smelt_xp_tenths: 62,
        success_pct: 100,
        smith_xp_tenths: 125,
    },
    Bar {
        bar: I::IronBar,
        ores: &[(I::IronOre, 1)],
        level: 15,
        smelt_xp_tenths: 125,
        success_pct: 50,
        smith_xp_tenths: 250,
    },
    Bar {
        bar: I::SteelBar,
        ores: &[(I::IronOre, 1), (I::Coal, 2)],
        level: 30,
        smelt_xp_tenths: 175,
        success_pct: 100,
        smith_xp_tenths: 375,
    },
];

pub struct Smith {
    pub item: ItemId,
    pub makes: u32,
    pub bar: ItemId,
    pub bars: u32,
    pub level: u32,
}

const fn s(item: ItemId, makes: u32, bar: ItemId, bars: u32, level: u32) -> Smith {
    Smith {
        item,
        makes,
        bar,
        bars,
        level,
    }
}

pub const SMITHS: &[Smith] = &[
    s(I::BronzeAxe, 1, I::BronzeBar, 1, 1),
    s(I::BronzeSword, 1, I::BronzeBar, 1, 4),
    s(I::BronzeArrowtips, 15, I::BronzeBar, 1, 5),
    s(I::BronzeFullHelm, 1, I::BronzeBar, 2, 7),
    s(I::BronzePlatelegs, 1, I::BronzeBar, 3, 16),
    s(I::BronzePlatebody, 1, I::BronzeBar, 5, 18),
    s(I::IronScimitar, 1, I::IronBar, 2, 20),
    s(I::IronFullHelm, 1, I::IronBar, 2, 22),
    s(I::IronKiteshield, 1, I::IronBar, 3, 27),
    s(I::IronPlatelegs, 1, I::IronBar, 3, 31),
    s(I::IronPlatebody, 1, I::IronBar, 5, 33),
    s(I::SteelScimitar, 1, I::SteelBar, 2, 35),
];

/// What the player is making at a furnace (an index into `BARS`) or anvil (into `SMITHS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Smelt(usize),
    Smith(usize),
}

impl Job {
    pub fn ticks(self) -> u8 {
        match self {
            Job::Smelt(_) => SMELT_TICKS,
            Job::Smith(_) => SMITH_TICKS,
        }
    }
}

pub fn bar(id: ItemId) -> Option<&'static Bar> {
    BARS.iter().find(|b| b.bar == id)
}

impl Bar {
    pub fn has_ores(&self, inv: &Inventory) -> bool {
        self.ores.iter().all(|&(id, n)| inv.count(id) >= n)
    }
}

impl Smith {
    /// Smithing XP in tenths.
    pub fn xp_tenths(&self) -> u32 {
        bar(self.bar).map_or(0, |b| b.smith_xp_tenths) * self.bars
    }

    pub fn has_bars(&self, inv: &Inventory) -> bool {
        inv.count(self.bar) >= self.bars
    }
}

/// The furnace's left-click choice: the highest bar the player has the level and ores for.
pub fn best_bar(inv: &Inventory, level: u32) -> Option<usize> {
    BARS.iter()
        .enumerate()
        .rev()
        .find(|(_, b)| level >= b.level && b.has_ores(inv))
        .map(|(i, _)| i)
}

/// The anvil's left-click choice: the highest item the player has the level and bars for.
pub fn best_smith(inv: &Inventory, level: u32) -> Option<usize> {
    SMITHS
        .iter()
        .enumerate()
        .rev()
        .find(|(_, s)| level >= s.level && s.has_bars(inv))
        .map(|(i, _)| i)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    /// A bar or item was made, for this much XP (tenths).
    Made {
        item: ItemId,
        n: u32,
        xp_tenths: u32,
    },
    /// The ore was too impure: it is used up with nothing made.
    Impure,
    TooLow(u32),
    Missing,
}

/// One smelt: takes the ores and, if the roll (0..100) passes, adds the bar.
pub fn smelt(idx: usize, level: u32, roll: u32, inv: &mut Inventory) -> Step {
    let Some(b) = BARS.get(idx) else {
        return Step::Missing;
    };
    if level < b.level {
        return Step::TooLow(b.level);
    }
    if !b.has_ores(inv) {
        return Step::Missing;
    }
    for &(id, n) in b.ores {
        inv.remove_amount(id, n);
    }
    if roll >= b.success_pct {
        return Step::Impure;
    }
    inv.add_or_overflow(b.bar, 1);
    Step::Made {
        item: b.bar,
        n: 1,
        xp_tenths: b.smelt_xp_tenths,
    }
}

/// One item at the anvil (the hammer is checked by the caller).
pub fn smith(idx: usize, level: u32, inv: &mut Inventory) -> Step {
    let Some(r) = SMITHS.get(idx) else {
        return Step::Missing;
    };
    if level < r.level {
        return Step::TooLow(r.level);
    }
    if !r.has_bars(inv) {
        return Step::Missing;
    }
    inv.remove_amount(r.bar, r.bars);
    inv.add_or_overflow(r.item, r.makes);
    Step::Made {
        item: r.item,
        n: r.makes,
        xp_tenths: r.xp_tenths(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steel_takes_two_coal_and_iron_can_fail() {
        let mut inv = Inventory::default();
        inv.add(I::IronOre, 2);
        inv.add(I::Coal, 2);
        assert_eq!(best_bar(&inv, 30), Some(2));
        assert_eq!(best_bar(&inv, 29), Some(1));
        assert!(matches!(smelt(2, 30, 0, &mut inv), Step::Made { .. }));
        assert_eq!(inv.count(I::Coal), 0);
        assert_eq!(smelt(1, 30, 50, &mut inv), Step::Impure);
        assert_eq!(inv.count(I::IronOre), 0);
        assert_eq!(inv.count(I::IronBar), 0);
    }

    #[test]
    fn platebody_xp_is_five_bars() {
        let body = SMITHS
            .iter()
            .find(|s| s.item == I::BronzePlatebody)
            .unwrap();
        assert_eq!(body.xp_tenths(), 625);
        let mut inv = Inventory::default();
        inv.add(I::BronzeBar, 4);
        let idx = SMITHS
            .iter()
            .position(|s| s.item == I::BronzePlatebody)
            .unwrap();
        assert_eq!(smith(idx, 18, &mut inv), Step::Missing);
        inv.add(I::BronzeBar, 1);
        assert_eq!(smith(idx, 17, &mut inv), Step::TooLow(18));
        assert!(matches!(smith(idx, 18, &mut inv), Step::Made { n: 1, .. }));
        assert_eq!(inv.count(I::BronzeBar), 0);
    }
}
