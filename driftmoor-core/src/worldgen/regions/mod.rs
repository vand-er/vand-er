//! One pass per kingdom. Each `build` adds that kingdom's towns, buildings, shops,
//! banks, people, monsters, bosses, mines, dungeons and loot spawns.
//!
//! Each town has its own unit, `<kingdom>/<town>.rs`, with a `build` the kingdom calls in
//! its old place in the order. Places that are not towns (camps, guilds, dungeons, the
//! wilds) stay in `<kingdom>.rs`, with the helpers the towns share.

pub mod asgarnia;
pub mod desert;
pub mod fremennik;
pub mod kandarin;
pub mod karamja;
pub mod misthalin;
pub mod morytania;
pub mod tirannwn;
pub mod underworld;
pub mod wilderness;

use super::Builder;

pub fn build_all(b: &mut Builder) {
    use super::Realm;
    let passes: [(Realm, fn(&mut Builder)); 10] = [
        (Realm::Misthalin, misthalin::build),
        (Realm::Asgarnia, asgarnia::build),
        (Realm::Kandarin, kandarin::build),
        (Realm::Fremennik, fremennik::build),
        (Realm::Wilderness, wilderness::build),
        (Realm::Desert, desert::build),
        (Realm::Morytania, morytania::build),
        (Realm::Karamja, karamja::build),
        (Realm::Tirannwn, tirannwn::build),
        (Realm::Underworld, underworld::build),
    ];
    for (realm, build) in passes {
        b.realm = Some(realm);
        build(b);
    }
    b.realm = None;
}

#[cfg(test)]
mod tests {
    /// A hash of everything `generate` returns. Run it before and after a change that
    /// should not move a single tile (a refactor, a file split) and compare the two lines:
    /// `cargo test -p driftmoor-core world_fingerprint -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn world_fingerprint() {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let w = crate::worldgen::generate();
        let shops: Vec<_> = w.shops.iter().map(|s| (s.keeper, &s.store)).collect();
        let text = format!(
            "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
            w.tiles,
            w.heights,
            w.objects,
            w.next_obj,
            w.spawns,
            shops,
            w.stations,
            w.climbs,
            w.item_spawns,
            w.regions,
            w.labels,
            w.signposts,
            w.walls,
            w.shortcuts,
            w.buildings,
            w.anchors,
        );
        let mut h = DefaultHasher::new();
        text.hash(&mut h);
        println!(
            "world fingerprint: {:016x} ({} bytes)",
            h.finish(),
            text.len()
        );
    }
}
