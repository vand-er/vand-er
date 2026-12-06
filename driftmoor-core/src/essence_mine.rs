//! The essence cavern: a sealed cave under Misthalin, reached only when Magus Hollis in
//! Millbrook sends you there. Four great outcrops of raw essence stand in it; they never
//! run dry, so a pickaxe mines one until the pack is full. A portal in the middle of the
//! cave sets you back down beside the magus.
//!
//! OSRS: the rune essence mine is a separate place reached by an NPC's teleport, open after
//! Rune Mysteries; its rocks need Mining 1, give 5 XP an essence and never deplete, and
//! every attempt (at the pickaxe's pace) succeeds.
//! https://oldschool.runescape.wiki/w/Rune_essence_mine
//! https://oldschool.runescape.wiki/w/Rune_Essence_(rock)

use crate::types::TilePos;

/// Where Magus Hollis stands, by the air altar south of Millbrook courtyard (Millbrook's
/// named anchor "Millbrook Hollis").
pub fn mage() -> TilePos {
    crate::anchors::anchor("Millbrook Hollis")
}

/// Where the portal sets you down: beside the magus.
pub fn return_spot() -> TilePos {
    let m = mage();
    TilePos::new(m.x, m.y - 1)
}
/// The middle of the cavern, in Misthalin's underground block.
pub const CENTER: TilePos = TilePos::new(165, 1205);
/// Where the magus's teleport sets you down.
pub const ARRIVE: TilePos = TilePos::new(CENTER.x, CENTER.y - 2);
/// The way out.
pub const PORTAL: TilePos = TilePos::new(CENTER.x, CENTER.y);
/// The south-west tile of each 2x2 outcrop of essence.
pub const OUTCROPS: [TilePos; 4] = [
    TilePos::new(CENTER.x - 8, CENTER.y - 6),
    TilePos::new(CENTER.x + 6, CENTER.y - 6),
    TilePos::new(CENTER.x - 8, CENTER.y + 4),
    TilePos::new(CENTER.x + 6, CENTER.y + 4),
];
/// Mining level to mine essence.
pub const LEVEL: u32 = 1;
/// Mining XP per essence, in tenths (5 XP).
pub const XP_TENTHS: u32 = 50;

/// Every tile of every outcrop: each one is an essence rock to mine.
pub fn rock_tiles() -> impl Iterator<Item = TilePos> {
    OUTCROPS.into_iter().flat_map(|c| {
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .into_iter()
            .map(move |(dx, dy)| TilePos::new(c.x + dx, c.y + dy))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cavern_is_underground_and_apart_from_the_portal() {
        assert!(CENTER.y >= crate::worldgen::DUNGEON_Y);
        assert!(mage().y < crate::worldgen::DUNGEON_Y);
        assert_eq!(rock_tiles().count(), 16);
        assert!(rock_tiles().all(|r| r != PORTAL && r != ARRIVE));
        assert_eq!(XP_TENTHS, 50, "5 XP an essence");
    }
}
