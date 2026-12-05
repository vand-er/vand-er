//! Teleport spells to the great cities, cast from the spellbook.

use crate::types::{ItemId, TilePos};
use crate::worldgen::at;

pub struct TeleportSpell {
    pub name: &'static str,
    pub level: u32,
    pub runes: &'static [(ItemId, u32)],
    pub xp: u32,
    /// Atlas spot (see `worldgen::at`); the nearest open tile is used.
    pub atlas: (i32, i32),
}

pub const TELEPORTS: &[TeleportSpell] = &[
    TeleportSpell {
        name: "Ashford Teleport",
        level: 25,
        runes: &[
            (ItemId::LawRune, 1),
            (ItemId::AirRune, 3),
            (ItemId::FireRune, 1),
        ],
        xp: 35,
        atlas: (3213, 3426),
    },
    TeleportSpell {
        name: "Millbrook Teleport",
        level: 31,
        runes: &[
            (ItemId::LawRune, 1),
            (ItemId::AirRune, 3),
            (ItemId::EarthRune, 1),
        ],
        xp: 41,
        atlas: (3222, 3218),
    },
    TeleportSpell {
        name: "Whitehold Teleport",
        level: 37,
        runes: &[
            (ItemId::LawRune, 1),
            (ItemId::AirRune, 3),
            (ItemId::WaterRune, 1),
        ],
        xp: 48,
        atlas: (2965, 3378),
    },
    TeleportSpell {
        name: "Camlorn Teleport",
        level: 45,
        runes: &[(ItemId::LawRune, 1), (ItemId::AirRune, 5)],
        xp: 55,
        atlas: (2757, 3470),
    },
    TeleportSpell {
        name: "Ardenmoor Teleport",
        level: 51,
        runes: &[(ItemId::LawRune, 2), (ItemId::WaterRune, 2)],
        xp: 61,
        atlas: (2662, 3305),
    },
    TeleportSpell {
        name: "Yarrowfort Teleport",
        level: 58,
        runes: &[(ItemId::LawRune, 2), (ItemId::EarthRune, 2)],
        xp: 68,
        atlas: (2600, 3092),
    },
    TeleportSpell {
        name: "Grimtop Teleport",
        level: 61,
        runes: &[(ItemId::LawRune, 2), (ItemId::FireRune, 2)],
        xp: 68,
        atlas: (2890, 3676),
    },
];

impl TeleportSpell {
    pub fn target(&self) -> TilePos {
        at(self.atlas.0, self.atlas.1)
    }
    pub fn rune_text(&self) -> String {
        self.runes
            .iter()
            .map(|(id, n)| format!("{} {}", n, id.def().name.trim_end_matches(" rune")))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
