//! Named anchors: named points in the generated world ("Millbrook bank", "Keep door") that
//! rules and tests refer to instead of raw coordinates, so a town can be rebuilt without
//! breaking what points into it (spec #284).
//!
//! Each anchor is declared where its place is built, with `Builder::anchor` (a plain point)
//! or `Builder::anchor_object` (the object of a kind nearest a point, such as a bank booth),
//! so every town's build code owns its own anchors (the old towns too). Sites the old-map
//! stamp still owns and reserves declare theirs in `worldgen/legacy_anchors.rs`.
//!
//! Look an anchor up with `World::anchor` (or `anchor` when no world is at hand). A name
//! nobody declared panics, naming the anchor, so a typo or a place that moved away fails
//! the first test that touches it. `World::find_anchor` asks without panicking.
//!
//! Names are "<place> <thing>", capitalised like the place: "Millbrook bank".

use crate::types::TilePos;
use std::collections::BTreeMap;

/// Every named anchor in the world, by name.
#[derive(Debug, Clone, Default)]
pub struct Anchors {
    by_name: BTreeMap<&'static str, TilePos>,
}

impl Anchors {
    /// Record `name` at `pos`. Panics if the name is already taken: two places can't share
    /// a name, and a rebuilt town must drop the old declaration when it adds its own.
    pub fn declare(&mut self, name: &'static str, pos: TilePos) {
        if let Some(old) = self.by_name.insert(name, pos) {
            panic!("named anchor {name:?} declared twice (at {old:?} and {pos:?})");
        }
    }

    /// Move every anchor at `from` to `to`: generation tidying an object it sits on (a
    /// fishing spot shifted onto the water) takes the anchor along.
    pub fn follow(&mut self, from: TilePos, to: TilePos) {
        for p in self.by_name.values_mut().filter(|p| **p == from) {
            *p = to;
        }
    }

    /// Where `name` is, if anything declared it.
    pub fn find(&self, name: &str) -> Option<TilePos> {
        self.by_name.get(name).copied()
    }

    /// Where `name` is. Panics, naming it, when nothing declared it.
    pub fn get(&self, name: &str) -> TilePos {
        self.find(name).unwrap_or_else(|| {
            let known: Vec<&str> = self.by_name.keys().copied().collect();
            panic!("no named anchor {name:?} in the world (declared: {known:?})")
        })
    }

    /// Every anchor, sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, TilePos)> + '_ {
        self.by_name.iter().map(|(&n, &p)| (n, p))
    }
}

/// Where `name` is in the generated world, for code with no `World` at hand. Panics like
/// `World::anchor`. Generates the world on first use.
pub fn anchor(name: &str) -> TilePos {
    crate::world::World::template().anchor(name)
}

#[cfg(test)]
mod tests {
    use super::Anchors;
    use crate::types::TilePos;
    use crate::world::{ObjectKind, World};

    #[test]
    #[should_panic(expected = "declared twice")]
    fn a_name_declared_twice_fails_loudly() {
        let mut a = Anchors::default();
        a.declare("Millbrook bank", TilePos::new(1, 1));
        a.declare("Millbrook bank", TilePos::new(2, 2));
    }

    fn holds(w: &World, name: &str) -> Option<ObjectKind> {
        w.object_at(w.anchor(name)).map(|o| o.kind)
    }

    #[test]
    fn millbrook_bank_is_a_bank_booth() {
        let w = World::new();
        assert_eq!(holds(&w, "Millbrook bank"), Some(ObjectKind::BankBooth));
    }

    #[test]
    fn keep_door_is_the_keep_door() {
        let w = World::new();
        assert_eq!(holds(&w, "Keep door"), Some(ObjectKind::KeepDoor));
    }

    #[test]
    fn anchors_can_be_looked_up_without_a_world_at_hand() {
        assert_eq!(super::anchor("Keep door"), World::new().anchor("Keep door"));
    }

    #[test]
    #[should_panic(expected = "no named anchor \"Nowhere bank\"")]
    fn a_missing_anchor_fails_loudly() {
        World::new().anchor("Nowhere bank");
    }

    #[test]
    fn a_missing_anchor_can_be_asked_about() {
        assert_eq!(World::new().find_anchor("Nowhere bank"), None);
    }
}
