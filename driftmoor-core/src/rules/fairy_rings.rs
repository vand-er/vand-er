//! Fairy rings: each ring answers to a code of three symbols, one from each of three dials.
//! Travelling needs a glimmer staff in hand. Rings already visited show in the travel log
//! with their codes; a code that matches no ring does nothing.
//! https://oldschool.runescape.wiki/w/Fairy_ring (the symbols and codes here are our own)

use crate::types::ItemId;

/// The four symbols on each of the three dials.
pub const DIALS: [[&str; 4]; 3] = [
    ["Moon", "Sun", "Star", "Comet"],
    ["Oak", "Ash", "Elm", "Yew"],
    ["Frost", "Flame", "Tide", "Stone"],
];

/// A dial setting: one symbol index (0..4) per dial.
pub type Code = [u8; 3];

/// Every ring's code, by the ring's station name.
pub const CODES: [(&str, Code); 13] = [
    ("Ring of the castle swamp", [0, 0, 2]),
    ("Ring of the mudflats", [1, 3, 2]),
    ("Ring of the ogre hills", [2, 1, 1]),
    ("Ring of the elven swamp", [3, 0, 0]),
    ("Ring of the treehold woods", [0, 2, 3]),
    ("Ring of the fishing lake", [1, 1, 2]),
    ("Ring of the troll highlands", [2, 3, 0]),
    ("Ring of the haunted swamp", [3, 2, 3]),
    ("Ring of the desert river", [0, 3, 1]),
    ("Ring of the jungle", [1, 0, 1]),
    ("Ring of the kingdom isles", [2, 2, 0]),
    ("Ring of the fossil isle", [3, 1, 2]),
    ("Ring of the Shimmering Glade", [0, 1, 3]),
];

/// The staff a ring needs in the traveller's hand.
pub const STAFF: ItemId = ItemId::GlimmerStaff;

/// A ring's code, by its name.
pub fn code_of(ring: &str) -> Option<Code> {
    CODES.iter().find(|c| c.0 == ring).map(|c| c.1)
}

/// The ring a code leads to.
pub fn ring_of(code: Code) -> Option<&'static str> {
    CODES.iter().find(|c| c.1 == code).map(|c| c.0)
}

/// A code as words: "Moon Ash Tide".
pub fn code_name(code: Code) -> String {
    (0..3)
        .map(|d| DIALS[d][code[d] as usize % 4])
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ring_has_its_own_code() {
        for (i, a) in CODES.iter().enumerate() {
            assert!(a.1.iter().all(|&s| s < 4), "{} has a bad symbol", a.0);
            assert!(
                CODES[i + 1..].iter().all(|b| b.1 != a.1),
                "{} shares a code",
                a.0
            );
            assert_eq!(ring_of(a.1), Some(a.0));
        }
        assert_eq!(code_name([0, 1, 2]), "Moon Ash Tide");
    }
}
