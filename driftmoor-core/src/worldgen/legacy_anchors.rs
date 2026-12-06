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

const SITES: &[&[LegacyAnchor]] = &[THRONE_KEEP, MILLBROOK];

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
