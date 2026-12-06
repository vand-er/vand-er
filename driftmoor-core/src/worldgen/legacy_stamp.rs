//! Moves the original map's sites (see `legacy.rs`) into the continent.
//!
//! For each site, built features (walls, floors, roads, water, fences) are copied
//! across, plain ground is kept walkable, the site's objects move with it and its region
//! names come along. Objects outside every site (a few stray trees) are dropped.
//!
//! The sites the old-map stamp owns (`Owner::Stamp`) are stamped first, before the
//! kingdoms, and reserved so later passes build around them. The old towns
//! (`Owner::Town`) are not: each town's build calls `stamp_town` for its own block and
//! declares its own named anchors, so rebuilding a town means dropping that call.

use super::Builder;
use crate::legacy::{Owner, SITES, Site, site_of};
use crate::world::{LEGACY_W, Terrain, World};

/// Ground that is "nothing in particular" on the original map.
fn plain(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::Grass
            | Terrain::DarkGrass
            | Terrain::Swamp
            | Terrain::Sand
            | Terrain::BlightAsh
            | Terrain::BlightDitch
    )
}

/// Stamp and reserve every site the old-map stamp owns.
pub fn stamp(b: &mut Builder) {
    let sites: Vec<&Site> = SITES.iter().filter(|s| s.owner == Owner::Stamp).collect();
    copy(b, &sites, true);
    super::legacy_anchors::declare(b);
}

/// Stamp the old town `town`'s blocks of the original map (its `Owner::Town` sites),
/// without reserving them. Region names are declared in the current kingdom.
pub fn stamp_town(b: &mut Builder, town: &str) {
    let sites: Vec<&Site> = SITES
        .iter()
        .filter(|s| matches!(s.owner, Owner::Town(t) if t == town))
        .collect();
    assert!(!sites.is_empty(), "no old-map site belongs to {town:?}");
    copy(b, &sites, false);
}

fn copy(b: &mut Builder, sites: &[&Site], reserve: bool) {
    let (tiles, objects, names) = World::legacy_grid();
    // Overlapping rectangles: the first site in the list owns the tile.
    let ours = |x: i32, y: i32| site_of(x, y).filter(|s| sites.iter().any(|o| o.name == s.name));
    for site in sites {
        for y in site.y0..=site.y1 {
            for x in site.x0..=site.x1 {
                if ours(x, y).map(|s| s.name) != Some(site.name) {
                    continue;
                }
                let t = tiles[(y * LEGACY_W + x) as usize];
                let p = site.moved(x, y);
                if !plain(t) {
                    b.set_raw(p, t);
                } else if b.get(p).is_some_and(|cur| {
                    !cur.is_walkable() || cur == Terrain::Water || cur == Terrain::BlightDitch
                }) {
                    b.set_raw(p, t);
                }
                if reserve {
                    b.reserve(p);
                }
            }
        }
    }
    for obj in objects {
        if let Some(site) = ours(obj.pos.x, obj.pos.y) {
            let p = site.moved(obj.pos.x, obj.pos.y);
            let fishing = matches!(obj.kind, crate::world::ObjectKind::FishingSpotNet);
            if b.get(p)
                .is_some_and(|t| t.is_walkable() || (fishing && t == Terrain::Water))
            {
                b.object(p, obj.kind);
            }
        }
    }
    // The original small map was the heart of the moor: the sites the stamp owns share
    // that kingdom's music. A town's names belong to the kingdom building it.
    let realm = b.realm;
    if reserve {
        b.realm = Some(super::Realm::Misthalin);
    }
    for (pos, name) in names {
        if let Some(site) = ours(pos.x, pos.y) {
            b.region(name, site.moved(pos.x, pos.y));
        }
    }
    b.realm = realm;
}

#[cfg(test)]
mod tests {
    use crate::legacy::{Owner, SITES};

    /// The old towns can be rebuilt: no tile of theirs is reserved once the world is built.
    #[test]
    fn the_old_towns_are_not_reserved() {
        let b = super::super::built_up();
        for site in SITES.iter().filter(|s| s.owner != Owner::Stamp) {
            for y in site.y0..=site.y1 {
                for x in site.x0..=site.x1 {
                    if crate::legacy::site_of(x, y).map(|s| s.name) != Some(site.name) {
                        continue;
                    }
                    let p = site.moved(x, y);
                    assert!(!b.is_reserved(p), "{} is reserved at {p:?}", site.name);
                }
            }
        }
    }

    /// Millbrook castle, Fenwick bank, Ashford's core and Edgemere are town-owned.
    #[test]
    fn the_named_old_towns_belong_to_their_towns() {
        for (site, town) in [
            ("Millbrook", "Millbrook"),
            ("Fenwick", "Fenwick"),
            ("Ashford", "Ashford"),
            ("Edgemere", "Edgemere"),
        ] {
            let s = SITES.iter().find(|s| s.name == site).unwrap();
            assert_eq!(s.owner, Owner::Town(town), "{site}");
        }
    }
}
