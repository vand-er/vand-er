//! Named anchors (see `anchors`) for places still copied from the original map by
//! `legacy_stamp`, in original-map coordinates.
//!
//! One list per site, names sorted, so tickets adding anchors to different sites don't
//! touch the same lines. When a town is rebuilt, its anchors move from here into its own
//! build code (declaring a name twice panics, so the old line can't be left behind).

use super::Builder;
use crate::legacy::legacy;
use crate::world::ObjectKind;

/// A named spot on the original map.
struct LegacyAnchor {
    name: &'static str,
    /// Original-map position.
    at: (i32, i32),
    /// The object that stands on the spot, if any: generation checks it is there.
    holds: Option<ObjectKind>,
}

/// A spot with nothing in particular on it (a standing tile, a room).
const fn spot(name: &'static str, x: i32, y: i32) -> LegacyAnchor {
    LegacyAnchor {
        name,
        at: (x, y),
        holds: None,
    }
}

/// A spot holding an object of `kind` (a door, a booth, a station).
const fn on(name: &'static str, x: i32, y: i32, kind: ObjectKind) -> LegacyAnchor {
    LegacyAnchor {
        name,
        at: (x, y),
        holds: Some(kind),
    }
}

/// The Warlord's keep in the Blightlands (site "Throne keep").
const THRONE_KEEP: &[LegacyAnchor] = &[
    on("Keep door", 112, 16, ObjectKind::KeepDoor),
    spot("Keep exit", 111, 16),
    spot("Keep throne room", 116, 16),
];

/// Where Warlord Grukk stands and the corners of his throne room (site "Throne keep").
const THRONE_KEEP_BOSS: &[LegacyAnchor] = &[
    spot("Keep Warlord Grukk", 118, 16),
    spot("Keep throne room north-west corner", 114, 12),
    spot("Keep throne room south-east corner", 122, 20),
];

/// Vyrnax's spawn, the middle of her lair (site "Vyrnax lair").
const VYRNAX_LAIR: &[LegacyAnchor] = &[spot("Vyrnax lair Vyrnax", 95, 10)];

/// The six brothers' spawns (site "Crypts").
const CRYPTS: &[LegacyAnchor] = &[
    spot("Crypts Brannoc", 104, 127),
    spot("Crypts Ezrin", 112, 127),
    spot("Crypts Kessa", 112, 122),
    spot("Crypts Morvane", 104, 122),
    spot("Crypts Sylas", 108, 127),
    spot("Crypts Ulrich", 108, 122),
];

/// The Ember Pits: the way down and where the waves stand (site "Ember Pits").
const EMBER_PITS: &[LegacyAnchor] = &[
    spot("Ember Pits arena", 108, 145),
    on(
        "Ember Pits entrance",
        108,
        139,
        ObjectKind::EmberPitEntrance,
    ),
];

/// The Banner Clash field: each team's base and the field's corners (site "Banner arena").
const BANNER_ARENA: &[LegacyAnchor] = &[
    spot("Banner Clash Azure base", 10, 10),
    spot("Banner Clash Crimson base", 26, 22),
    spot("Banner Clash arena north-west corner", 8, 8),
    spot("Banner Clash arena south-east corner", 28, 24),
];

/// Millbrook's quest givers, clue spot and the Banner Clash lobby (site "Millbrook").
const MILLBROOK_QUESTS: &[LegacyAnchor] = &[
    spot("Millbrook Aldwin", 30, 104),
    spot("Millbrook Banner Clash lobby", 31, 106),
    spot("Millbrook Elsie", 36, 110),
    spot("Millbrook Pell", 31, 105),
    spot("Millbrook cook", 21, 112),
    spot("Millbrook courtyard dig spot", 34, 107),
    spot("Millbrook guildmaster", 33, 104),
];

/// Quest givers on the farmland east of Millbrook (site "Farm strip").
const FARM_STRIP_QUESTS: &[LegacyAnchor] = &[
    spot("Millbrook goblin field Grubfoot", 56, 108),
    spot("Millbrook sheep farm Ada", 55, 98),
];

/// Fenwick's quest giver and clue spot (site "Fenwick").
const FENWICK_QUESTS: &[LegacyAnchor] = &[
    spot("Fenwick Corwin", 16, 128),
    spot("Fenwick willows dig spot", 20, 136),
];

/// Ashford's quest givers and clue spot (site "Ashford").
const ASHFORD_QUESTS: &[LegacyAnchor] = &[
    spot("Ashford Mirela", 92, 64),
    spot("Ashford Tomas", 88, 60),
    spot("Ashford anvil dig spot", 84, 65),
];

/// The Night Watch's quarry (site "Marsh").
const MARSH_QUESTS: &[LegacyAnchor] = &[spot("Millbrook marsh Night Stalker", 26, 140)];

/// The clue spot in the raiders' camp (site "Raiders").
const RAIDERS_CLUES: &[LegacyAnchor] = &[spot("Raiders' camp longhouse dig spot", 29, 60)];

/// The clue spot by Edgemere's bank (site "Edgemere").
const EDGEMERE_CLUES: &[LegacyAnchor] = &[spot("Edgemere bank dig spot", 33, 33)];

/// Millbrook's castle (site "Millbrook").
const MILLBROOK: &[LegacyAnchor] = &[on(
    crate::data::loop_sheets::MILLBROOK_CASTLE_RANGE,
    20,
    113,
    ObjectKind::CookingRange,
)];

const SITES: &[&[LegacyAnchor]] = &[
    THRONE_KEEP,
    MILLBROOK,
    // Quests, clues, the keep, bosses and Banner Clash (#289).
    THRONE_KEEP_BOSS,
    VYRNAX_LAIR,
    CRYPTS,
    EMBER_PITS,
    BANNER_ARENA,
    MILLBROOK_QUESTS,
    FARM_STRIP_QUESTS,
    FENWICK_QUESTS,
    ASHFORD_QUESTS,
    MARSH_QUESTS,
    RAIDERS_CLUES,
    EDGEMERE_CLUES,
];

/// Declare every old-map anchor. Runs after the stamp has placed the old map's objects.
pub fn declare(b: &mut Builder) {
    for a in SITES.iter().flat_map(|s| s.iter()) {
        let p = legacy(a.at.0, a.at.1);
        if let Some(kind) = a.holds {
            assert!(
                b.object_kind_at(p) == Some(kind),
                "named anchor {:?}: no {kind:?} at {p:?}",
                a.name
            );
        }
        b.anchor(a.name, p);
    }
}
