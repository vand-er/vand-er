//! Named anchors (see `anchors`) for the sites the old-map stamp still owns and reserves
//! (`legacy::Owner::Stamp`: the Blightlands, the bosses, the fields round Millbrook...),
//! in original-map coordinates.
//!
//! The old towns (Millbrook, Fenwick, Ashford, Edgemere, the Trading Post) are not here:
//! each declares its anchors in its own build, in world tiles. A spot in a town's block
//! can't be declared here (`moved` panics).
//!
//! One list per site, names sorted, so tickets adding anchors to different sites don't
//! touch the same lines.

use super::Builder;
use crate::legacy::{Owner, site_of};
use crate::types::TilePos;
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

/// Quest givers on the farmland east of Millbrook (site "Farm strip").
const FARM_STRIP_QUESTS: &[LegacyAnchor] = &[
    spot("Millbrook goblin field Grubfoot", 56, 108),
    spot("Millbrook sheep farm Ada", 55, 98),
];

/// The Night Watch's quarry (site "Marsh").
const MARSH_QUESTS: &[LegacyAnchor] = &[spot("Millbrook marsh Night Stalker", 26, 140)];

/// The clue spot in the raiders' camp (site "Raiders").
const RAIDERS_CLUES: &[LegacyAnchor] = &[spot("Raiders' camp longhouse dig spot", 29, 60)];

// Bot spots and respawn points (#288): where each bot starts and wanders around, and
// where each town's respawn steward stands. A bot spot is "<site> <bot>'s spot".

/// The cow field east of Millbrook (site "Cow field").
const COW_FIELD_BOTS: &[LegacyAnchor] = &[
    spot("Cow field CowhideKing's spot", 69, 92),
    spot("Cow field Moorlord_Aldric's spot", 64, 90),
    spot("Cow field xX_SlayerGod_Xx's spot", 62, 86),
];

/// The goblin strip beside Millbrook's farms (site "Farm strip").
const FARM_STRIP_BOTS: &[LegacyAnchor] = &[
    spot("Farm strip GoblinBane's spot", 54, 108),
    spot("Farm strip noob_pker_42's spot", 57, 105),
];

/// The marsh fishing shore (site "Marsh").
const MARSH_BOTS: &[LegacyAnchor] = &[
    spot("Marsh FishLvl64's spot", 32, 145),
    spot("Marsh ShrimpCatcher's spot", 28, 145),
];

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

/// The fields east of Millbrook's river (site "Farm strip").
const FARM_STRIP_FIELDS: &[LegacyAnchor] = &[
    spot("Millbrook farm strip", 60, 100),
    spot("Millbrook goblin field", 53, 107),
    spot("Millbrook open field", 62, 101),
];

/// Millbrook's cow field (site "Cow field").
const COW_FIELD_PASTURE: &[LegacyAnchor] = &[spot("Millbrook cow field", 64, 90)];

/// The lesser demons' ground in the Blightlands (site "Demons").
const DEMONS_GROUND: &[LegacyAnchor] = &[spot("Blightlands demons", 60, 10)];

// Where the game's own NPC list (`GameState`) puts the ordinary NPCs of these sites (#291).

/// The cows (site "Cow field").
const COW_FIELD_NPCS: &[LegacyAnchor] = &[
    spot("Millbrook cow field cow 1", 62, 86),
    spot("Millbrook cow field cow 2", 66, 88),
    spot("Millbrook cow field cow 3", 71, 87),
    spot("Millbrook cow field cow 4", 68, 93),
    spot("Millbrook cow field cow 5", 61, 94),
];

/// The goblins, chickens and sheep (site "Farm strip").
const FARM_STRIP_NPCS: &[LegacyAnchor] = &[
    spot("Millbrook farm strip chicken 1", 51, 95),
    spot("Millbrook farm strip chicken 2", 53, 97),
    spot("Millbrook goblin field goblin 1", 53, 105),
    spot("Millbrook goblin field goblin 2", 55, 109),
    spot("Millbrook goblin field goblin 3", 58, 106),
    spot("Millbrook goblin field goblin 4", 54, 112),
    spot("Millbrook sheep farm sheep 1", 57, 100),
    spot("Millbrook sheep farm sheep 2", 59, 99),
    spot("Millbrook sheep farm sheep 3", 58, 102),
    spot("Millbrook sheep farm sheep 4", 55, 101),
];

/// The giant frogs (site "Marsh").
const MARSH_NPCS: &[LegacyAnchor] = &[
    spot("Millbrook marsh frog 1", 31, 140),
    spot("Millbrook marsh frog 2", 35, 141),
];

/// The raiders (site "Raiders").
const RAIDERS_NPCS: &[LegacyAnchor] = &[
    spot("Raiders' camp raider 1", 26, 58),
    spot("Raiders' camp raider 2", 30, 62),
    spot("Raiders' camp raider 3", 28, 63),
];

/// The lesser demons (site "Demons").
const DEMONS_NPCS: &[LegacyAnchor] = &[
    spot("Blightlands lesser demon 1", 62, 10),
    spot("Blightlands lesser demon 2", 72, 12),
];

const SITES: &[&[LegacyAnchor]] = &[
    THRONE_KEEP,
    COW_FIELD_BOTS,
    FARM_STRIP_BOTS,
    MARSH_BOTS,
    PKER_FIELDS_BOTS,
    RAIDERS_BOTS,
    // Quests, clues, the keep, bosses and Banner Clash (#289).
    THRONE_KEEP_BOSS,
    VYRNAX_LAIR,
    CRYPTS,
    EMBER_PITS,
    BANNER_ARENA,
    FARM_STRIP_QUESTS,
    MARSH_QUESTS,
    RAIDERS_CLUES,
    FARM_STRIP_FIELDS,
    COW_FIELD_PASTURE,
    DEMONS_GROUND,
    // Ordinary NPCs (#291).
    COW_FIELD_NPCS,
    FARM_STRIP_NPCS,
    MARSH_NPCS,
    RAIDERS_NPCS,
    DEMONS_NPCS,
];

/// Where an original-map spot of a site the stamp owns is now. Panics for a spot of an
/// old town (`Owner::Town`): a town declares its anchors in its own build, in world tiles.
fn moved(name: &str, (x, y): (i32, i32)) -> TilePos {
    match site_of(x, y) {
        Some(s) if s.owner == Owner::Stamp => s.moved(x, y),
        Some(s) => panic!(
            "named anchor {name:?} is in {}, which its town builds: declare it there",
            s.name
        ),
        None => panic!("named anchor {name:?}: ({x}, {y}) is outside every old-map site"),
    }
}

/// Declare every old-map anchor. Runs after the stamp has placed the old map's objects.
pub fn declare(b: &mut Builder) {
    for a in SITES.iter().flat_map(|s| s.iter()) {
        let p = moved(a.name, a.at);
        match a.holds {
            Some(kind) => b.anchor_on(a.name, p, kind),
            None => b.anchor(a.name, p),
        }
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
