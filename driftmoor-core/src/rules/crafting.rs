//! Leather crafting. A tanner turns cowhides into leather for a coin each; a needle and thread
//! then sew leather into gloves, boots or a body, each with its own Crafting level and XP.
//! The needle is kept; one spool of thread is used up every fifth item sewn.
//! https://oldschool.runescape.wiki/w/Tanner
//! https://oldschool.runescape.wiki/w/Leather
//! https://oldschool.runescape.wiki/w/Thread
//! https://oldschool.runescape.wiki/w/Leather_gloves
//! https://oldschool.runescape.wiki/w/Leather_boots
//! https://oldschool.runescape.wiki/w/Leather_body

use crate::items::Inventory;
use crate::types::ItemId;

/// Coins a tanner charges per cowhide tanned into leather.
pub const TAN_FEE: u32 = 1;

/// Items sewn per spool of thread.
pub const THREAD_USES: u8 = 5;

/// One thing a needle sews from leather.
pub struct LeatherRecipe {
    pub makes: ItemId,
    pub level: u32,
    /// XP per item, in tenths.
    pub xp_tenths: u32,
}

pub const LEATHER: &[LeatherRecipe] = &[
    LeatherRecipe {
        makes: ItemId::LeatherGloves,
        level: 1,
        xp_tenths: 138,
    },
    LeatherRecipe {
        makes: ItemId::LeatherBoots,
        level: 7,
        xp_tenths: 163,
    },
    LeatherRecipe {
        makes: ItemId::LeatherBody,
        level: 14,
        xp_tenths: 250,
    },
];

/// Is `id` a needle, thread or leather (what starts sewing)?
pub fn sews(id: ItemId) -> bool {
    matches!(id, ItemId::Needle | ItemId::Thread | ItemId::Leather)
}

/// What happened when sewing one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sewn {
    /// Made one; `thread_spent` when this used up a spool.
    Made {
        xp_tenths: u32,
        thread_spent: bool,
    },
    TooLow,
    NoNeedle,
    NoThread,
    NoLeather,
}

/// Sews one of `LEATHER[idx]` at Crafting `level`. `thread_used` counts items sewn on the
/// current spool and is carried between calls (and saved).
pub fn sew(idx: usize, level: u32, inv: &mut Inventory, thread_used: &mut u8) -> Sewn {
    let Some(r) = LEATHER.get(idx) else {
        return Sewn::NoLeather;
    };
    if level < r.level {
        return Sewn::TooLow;
    }
    if !inv.contains(ItemId::Needle) {
        return Sewn::NoNeedle;
    }
    if !inv.contains(ItemId::Thread) {
        return Sewn::NoThread;
    }
    if !inv.remove_amount(ItemId::Leather, 1) {
        return Sewn::NoLeather;
    }
    inv.add_or_overflow(r.makes, 1);
    *thread_used += 1;
    let thread_spent = *thread_used >= THREAD_USES;
    if thread_spent {
        *thread_used = 0;
        inv.remove_amount(ItemId::Thread, 1);
    }
    Sewn::Made {
        xp_tenths: r.xp_tenths,
        thread_spent,
    }
}

/// What a tanner did with the hides carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tanned {
    /// Tanned `n` hides for `n * TAN_FEE` coins.
    Tanned(u32),
    NoHides,
    NoCoins,
}

/// Tans every unnoted cowhide carried that the coins carried can pay for.
pub fn tan(inv: &mut Inventory) -> Tanned {
    let hides = inv.count(ItemId::Cowhide);
    if hides == 0 {
        return Tanned::NoHides;
    }
    let n = hides.min(inv.count(ItemId::Coins) / TAN_FEE);
    if n == 0 {
        return Tanned::NoCoins;
    }
    inv.remove_amount(ItemId::Coins, n * TAN_FEE);
    inv.remove_amount(ItemId::Cowhide, n);
    inv.add_or_overflow(ItemId::Leather, n);
    Tanned::Tanned(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> usize {
        (LEATHER.iter())
            .position(|r| r.makes == ItemId::LeatherBody)
            .unwrap()
    }

    #[test]
    fn a_spool_of_thread_sews_five() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Needle, 1);
        inv.add(ItemId::Thread, 2);
        inv.add(ItemId::Leather, 6);
        let mut used = 0;
        for i in 0..5 {
            let made = sew(0, 1, &mut inv, &mut used);
            assert_eq!(
                made,
                Sewn::Made {
                    xp_tenths: 138,
                    thread_spent: i == 4
                }
            );
        }
        assert_eq!(inv.count(ItemId::Thread), 1);
        assert_eq!(inv.count(ItemId::LeatherGloves), 5);
        assert!(inv.contains(ItemId::Needle), "the needle is kept");
    }

    #[test]
    fn a_body_needs_crafting_14_and_thread() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Needle, 1);
        inv.add(ItemId::Leather, 1);
        let mut used = 0;
        assert_eq!(sew(body(), 13, &mut inv, &mut used), Sewn::TooLow);
        assert_eq!(sew(body(), 14, &mut inv, &mut used), Sewn::NoThread);
        inv.add(ItemId::Thread, 1);
        assert!(matches!(
            sew(body(), 14, &mut inv, &mut used),
            Sewn::Made { xp_tenths: 250, .. }
        ));
        assert_eq!(inv.count(ItemId::Leather), 0);
    }

    #[test]
    fn tanning_costs_a_coin_a_hide() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Cowhide, 4);
        assert_eq!(tan(&mut inv), Tanned::NoCoins);
        inv.add(ItemId::Coins, 3);
        assert_eq!(tan(&mut inv), Tanned::Tanned(3));
        assert_eq!(inv.count(ItemId::Leather), 3);
        assert_eq!(inv.count(ItemId::Cowhide), 1);
        assert_eq!(inv.count(ItemId::Coins), 0);
    }
}
