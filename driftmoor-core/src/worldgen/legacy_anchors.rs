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

// Bot spots and respawn points (#288): where each bot starts and wanders around, and
// where each town's respawn steward stands. A bot spot is "<site> <bot>'s spot".

/// Ashford's square (site "Ashford").
const ASHFORD_BOTS: &[LegacyAnchor] = &[
    spot("Ashford AshfordKing99's spot", 85, 60),
    spot("Ashford TrimmingStars's spot", 80, 58),
];

/// Ashford (site "Ashford").
const ASHFORD_RESPAWN: &[LegacyAnchor] = &[spot("Ashford respawn", 84, 65)];

/// The cow field east of Millbrook (site "Cow field").
const COW_FIELD_BOTS: &[LegacyAnchor] = &[
    spot("Cow field CowhideKing's spot", 69, 92),
    spot("Cow field Moorlord_Aldric's spot", 64, 90),
    spot("Cow field xX_SlayerGod_Xx's spot", 62, 86),
];

/// Edgemere (site "Edgemere").
const EDGEMERE_RESPAWN: &[LegacyAnchor] = &[spot("Edgemere respawn", 33, 33)];

/// The goblin strip beside Millbrook's farms (site "Farm strip").
const FARM_STRIP_BOTS: &[LegacyAnchor] = &[
    spot("Farm strip GoblinBane's spot", 54, 108),
    spot("Farm strip noob_pker_42's spot", 57, 105),
];

/// Fenwick (site "Fenwick"): its woodcutters and miner, and the bank they fall back on.
const FENWICK_BOTS: &[LegacyAnchor] = &[
    spot("Fenwick bank front", 14, 125),
    spot("Fenwick OreMinerX's spot", 24, 139),
    spot("Fenwick aldric_fan99's spot", 18, 136),
    spot("Fenwick wc_lvl_78_plz's spot", 18, 139),
];

/// Fenwick (site "Fenwick").
const FENWICK_RESPAWN: &[LegacyAnchor] = &[spot("Fenwick respawn", 20, 136)];

/// The marsh fishing shore (site "Marsh").
const MARSH_BOTS: &[LegacyAnchor] = &[
    spot("Marsh FishLvl64's spot", 32, 145),
    spot("Marsh ShrimpCatcher's spot", 28, 145),
];

/// Millbrook's bank standers (site "Millbrook").
const MILLBROOK_BOTS: &[LegacyAnchor] = &[
    spot("Millbrook MillbrookGuide's spot", 31, 107),
    spot("Millbrook buying_wyrmbones's spot", 35, 107),
];

/// Millbrook Castle's courtyard (site "Millbrook").
const MILLBROOK_RESPAWN: &[LegacyAnchor] = &[spot("Millbrook respawn", 25, 107)];

/// The Blightlands fields north of the ditch (site "Pker fields").
const PKER_FIELDS_BOTS: &[LegacyAnchor] = &[
    spot("Pker fields 3x_pure_pk_x3's spot", 42, 18),
    spot("Pker fields Gravetide's spot", 50, 16),
    spot("Pker fields L00t_4_Me's spot", 58, 20),
    spot("Pker fields MageBanker's spot", 66, 15),
    spot("Pker fields MarshPker's spot", 36, 22),
    spot("Pker fields StarmetalMiner's spot", 74, 19),
];

/// The raiders' camp (site "Raiders").
const RAIDERS_BOTS: &[LegacyAnchor] = &[
    spot("Raiders RaiderSlayer's spot", 28, 60),
    spot("Raiders Str_Pure_99's spot", 31, 58),
];

/// The Trading Post (site "Trading Post").
const TRADING_POST_BOTS: &[LegacyAnchor] = &[
    spot("Trading Post Market_Mercher's spot", 66, 42),
    spot("Trading Post doubling_money's spot", 69, 43),
];

/// Millbrook: where new players start and the home teleport lands.
const MILLBROOK_HOME: &[LegacyAnchor] = &[
    spot("Millbrook home teleport", 32, 107),
    spot("Millbrook start", 34, 107),
];

/// The fields east of Millbrook's river (site "Farm strip").
const FARM_STRIP_FIELDS: &[LegacyAnchor] = &[
    spot("Millbrook farm strip", 60, 100),
    spot("Millbrook goblin field", 53, 107),
    spot("Millbrook open field", 62, 101),
];

/// Millbrook's cow field (site "Cow field").
const COW_FIELD_PASTURE: &[LegacyAnchor] = &[spot("Millbrook cow field", 64, 90)];

/// Ashford's square and west bank (site "Ashford").
const ASHFORD_SQUARE: &[LegacyAnchor] = &[
    spot("Ashford square", 85, 60),
    on("Ashford west bank", 80, 56, ObjectKind::BankBooth),
];

/// Edgemere's open-air bank (site "Edgemere").
const EDGEMERE_BANK: &[LegacyAnchor] = &[on("Edgemere bank", 33, 31, ObjectKind::BankBooth)];

/// The lesser demons' ground in the Blightlands (site "Demons").
const DEMONS_GROUND: &[LegacyAnchor] = &[spot("Blightlands demons", 60, 10)];

const SITES: &[&[LegacyAnchor]] = &[
    THRONE_KEEP,
    ASHFORD_BOTS,
    ASHFORD_RESPAWN,
    COW_FIELD_BOTS,
    EDGEMERE_RESPAWN,
    FARM_STRIP_BOTS,
    FENWICK_BOTS,
    FENWICK_RESPAWN,
    MARSH_BOTS,
    MILLBROOK,
    MILLBROOK_BOTS,
    MILLBROOK_RESPAWN,
    PKER_FIELDS_BOTS,
    RAIDERS_BOTS,
    TRADING_POST_BOTS,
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
    MILLBROOK_HOME,
    FARM_STRIP_FIELDS,
    COW_FIELD_PASTURE,
    ASHFORD_SQUARE,
    EDGEMERE_BANK,
    DEMONS_GROUND,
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

#[cfg(test)]
mod tests {
    use crate::world::{ObjectKind, World};

    #[test]
    fn old_map_banks_are_bank_booths() {
        let w = World::template();
        for name in ["Ashford west bank", "Edgemere bank"] {
            let kind = w.object_at(w.anchor(name)).map(|o| o.kind);
            assert_eq!(kind, Some(ObjectKind::BankBooth), "{name}");
        }
    }

    #[test]
    fn old_map_standing_spots_are_walkable() {
        let w = World::template();
        for name in [
            "Millbrook home teleport",
            "Millbrook start",
            "Millbrook farm strip",
            "Millbrook goblin field",
            "Millbrook open field",
            "Millbrook cow field",
            "Ashford square",
            "Blightlands demons",
        ] {
            assert!(w.is_tile_walkable(w.anchor(name)), "{name} isn't walkable");
        }
    }
}
