//! Teleport spells to the great cities, cast from the spellbook.

use crate::items::Inventory;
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
        rune_text(self.runes)
    }
}

/// The combat spells. Each is cast at a clicked target, needs a Magic level and rolls
/// accuracy; a miss splashes for no damage.
/// https://oldschool.runescape.wiki/w/Splashing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatSpell {
    GustBolt,
    FlameBolt,
    FrostStorm,
    CrimsonDrain,
}

/// Every combat spell reaches 10 tiles (OSRS wiki: Attack range).
pub const SPELL_RANGE: i32 = 10;

impl CombatSpell {
    pub const ALL: [CombatSpell; 4] = [
        CombatSpell::GustBolt,
        CombatSpell::FlameBolt,
        CombatSpell::FrostStorm,
        CombatSpell::CrimsonDrain,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CombatSpell::GustBolt => "Gust Bolt",
            CombatSpell::FlameBolt => "Flame Bolt",
            CombatSpell::FrostStorm => "Frost Storm",
            CombatSpell::CrimsonDrain => "Crimson Drain",
        }
    }

    /// Magic level needed, as the OSRS spell each one stands in for (Wind Strike, Fire
    /// Strike, Ice Barrage, Blood Barrage).
    pub fn level(self) -> u32 {
        match self {
            CombatSpell::GustBolt => 1,
            CombatSpell::FlameBolt => 13,
            CombatSpell::FrostStorm => 94,
            CombatSpell::CrimsonDrain => 92,
        }
    }

    /// The runes one cast uses (Wind Strike, Fire Strike, Ice Barrage and Blood Barrage's
    /// costs, with original rune names).
    /// https://oldschool.runescape.wiki/w/Standard_spellbook
    pub const fn runes(self) -> &'static [(ItemId, u32)] {
        match self {
            CombatSpell::GustBolt => &[(ItemId::AirRune, 1), (ItemId::MindRune, 1)],
            CombatSpell::FlameBolt => &[
                (ItemId::FireRune, 3),
                (ItemId::AirRune, 2),
                (ItemId::MindRune, 1),
            ],
            CombatSpell::FrostStorm => &[
                (ItemId::DeathRune, 4),
                (ItemId::BloodRune, 2),
                (ItemId::WaterRune, 6),
            ],
            CombatSpell::CrimsonDrain => &[(ItemId::DeathRune, 2), (ItemId::BloodRune, 4)],
        }
    }

    /// The highest hit one cast can roll, before any bonus.
    pub const fn max_hit(self) -> u32 {
        match self {
            CombatSpell::GustBolt => 2,
            CombatSpell::FlameBolt => 8,
            CombatSpell::FrostStorm => 30,
            CombatSpell::CrimsonDrain => 25,
        }
    }

    /// Whether a player with `magic` levels and `inv` can cast it now: a spell needs both the
    /// level and every rune (the spellbook darkens the rest).
    /// https://oldschool.runescape.wiki/w/Standard_spellbook
    pub fn castable(self, magic: u32, inv: &Inventory) -> bool {
        magic >= self.level() && has_runes(self.runes(), inv)
    }
}

impl TeleportSpell {
    /// Whether a player with `magic` levels and `inv` can cast it now.
    pub fn castable(&self, magic: u32, inv: &Inventory) -> bool {
        magic >= self.level && has_runes(self.runes, inv)
    }
}

/// Whether `inv` holds every rune in `runes`.
pub fn has_runes(runes: &[(ItemId, u32)], inv: &Inventory) -> bool {
    runes.iter().all(|&(id, n)| inv.count(id) >= n)
}

/// A rune cost as text: "3 Fire, 2 Air, 1 Mind".
pub fn rune_text(runes: &[(ItemId, u32)]) -> String {
    runes
        .iter()
        .map(|(id, n)| format!("{} {}", n, id.def().name.trim_end_matches(" rune")))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spell_needs_the_level_and_every_rune() {
        let mut inv = Inventory::default();
        let spell = CombatSpell::FlameBolt;
        assert!(!spell.castable(99, &inv));
        for &(id, n) in spell.runes() {
            inv.add(id, n);
        }
        assert!(spell.castable(13, &inv));
        assert!(!spell.castable(12, &inv), "one level short");
        inv.remove_amount(ItemId::FireRune, 1);
        assert!(!spell.castable(99, &inv), "one Fire rune short");
    }

    #[test]
    fn rune_text_names_each_rune() {
        assert_eq!(
            rune_text(CombatSpell::FlameBolt.runes()),
            "3 Fire, 2 Air, 1 Mind"
        );
        assert_eq!(TELEPORTS[0].rune_text(), rune_text(TELEPORTS[0].runes));
    }
}
