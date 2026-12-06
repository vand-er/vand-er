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

/// Millbrook's castle (site "Millbrook").
const MILLBROOK: &[LegacyAnchor] = &[on(
    crate::data::loop_sheets::MILLBROOK_CASTLE_RANGE,
    20,
    113,
    ObjectKind::CookingRange,
)];

/// Millbrook: where new players start, the home teleport lands and the dead wake.
const MILLBROOK_HOME: &[LegacyAnchor] = &[
    spot("Millbrook castle respawn", 25, 107),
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

/// Fenwick's open-air bank (site "Fenwick").
const FENWICK_BANK: &[LegacyAnchor] = &[on("Fenwick bank", 14, 123, ObjectKind::BankBooth)];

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
    MILLBROOK,
    MILLBROOK_HOME,
    FARM_STRIP_FIELDS,
    COW_FIELD_PASTURE,
    FENWICK_BANK,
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
        for name in ["Fenwick bank", "Ashford west bank", "Edgemere bank"] {
            let kind = w.object_at(w.anchor(name)).map(|o| o.kind);
            assert_eq!(kind, Some(ObjectKind::BankBooth), "{name}");
        }
    }

    #[test]
    fn old_map_standing_spots_are_walkable() {
        let w = World::template();
        for name in [
            "Millbrook castle respawn",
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
