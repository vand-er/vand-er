//! Construction: a hammer, planks and nails turn a building plot into a piece of furniture.
//! Each piece needs a level and a set number of planks and nails; a finished piece stands
//! on the plot until the yard's buyer carts it away, and the plot can be built on again.
//! https://oldschool.runescape.wiki/w/Construction, https://oldschool.runescape.wiki/w/Nails

use crate::items::Inventory;
use crate::types::ItemId;

/// One thing a plot can be built into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub name: &'static str,
    pub level: u32,
    pub planks: u32,
    pub nails: u32,
    pub xp: u32,
}

/// What a building plot can hold, lowest level first (about 29 XP a plank).
pub const PIECES: [Piece; 5] = [
    Piece {
        name: "Rough stool",
        level: 1,
        planks: 2,
        nails: 2,
        xp: 58,
    },
    Piece {
        name: "Plank bookshelf",
        level: 4,
        planks: 4,
        nails: 4,
        xp: 115,
    },
    Piece {
        name: "Garden bench",
        level: 8,
        planks: 4,
        nails: 6,
        xp: 120,
    },
    Piece {
        name: "Market crate",
        level: 12,
        planks: 5,
        nails: 5,
        xp: 150,
    },
    Piece {
        name: "Farmhouse table",
        level: 18,
        planks: 6,
        nails: 8,
        xp: 180,
    },
];

/// Ticks a finished piece stands before the plot is clear again (one minute).
pub const STANDS_FOR: u32 = 100;

/// Why a piece can't be built, or None when it can.
pub fn missing(piece: &Piece, level: u32, inv: &Inventory) -> Option<String> {
    if level < piece.level {
        return Some(format!(
            "You need a Construction level of {} to build a {}.",
            piece.level,
            piece.name.to_lowercase()
        ));
    }
    if !inv.contains(ItemId::Hammer) {
        return Some("You need a hammer to build with.".to_string());
    }
    if inv.count(ItemId::Plank) < piece.planks || inv.count(ItemId::Nails) < piece.nails {
        return Some(format!(
            "A {} takes {} planks and {} nails.",
            piece.name.to_lowercase(),
            piece.planks,
            piece.nails
        ));
    }
    None
}

/// The highest piece the level and materials allow (what a plain click builds).
pub fn best(level: u32, inv: &Inventory) -> Option<usize> {
    (0..PIECES.len())
        .rev()
        .find(|&i| missing(&PIECES[i], level, inv).is_none())
}

/// Builds `PIECES[i]`: takes the planks and nails and returns the XP, or why not.
pub fn build(i: usize, level: u32, inv: &mut Inventory) -> Result<u32, String> {
    let piece = PIECES
        .get(i)
        .ok_or("There is nothing like that to build.")?;
    if let Some(why) = missing(piece, level, inv) {
        return Err(why);
    }
    inv.remove_amount(ItemId::Plank, piece.planks);
    inv.remove_amount(ItemId::Nails, piece.nails);
    Ok(piece.xp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_climb_in_level_and_cost() {
        for w in PIECES.windows(2) {
            assert!(w[0].level < w[1].level && w[0].planks <= w[1].planks);
        }
    }
}
