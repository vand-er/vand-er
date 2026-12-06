//! Moves the original towns (see `legacy.rs`) into the continent.
//!
//! For each site, built features (walls, floors, roads, water, fences) are copied
//! across, plain ground is kept walkable, and the whole rectangle is reserved so later
//! passes don't build over it. Objects inside a site move with it; objects outside
//! every site (a few stray trees) are dropped.

use super::Builder;
use crate::legacy::{SITES, site_of};
use crate::types::TilePos;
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

pub fn stamp(b: &mut Builder) {
    let (tiles, objects, names) = World::legacy_grid();
    for site in SITES {
        for y in site.y0..=site.y1 {
            for x in site.x0..=site.x1 {
                // Overlapping rectangles: the first site in the list owns the tile.
                if site_of(x, y).map(|s| s.name) != Some(site.name) {
                    continue;
                }
                let t = tiles[(y * LEGACY_W + x) as usize];
                let p = TilePos::new(x + site.dx, y + site.dy);
                if !plain(t) {
                    b.set_raw(p, t);
                } else if b.get(p).is_some_and(|cur| {
                    !cur.is_walkable() || cur == Terrain::Water || cur == Terrain::BlightDitch
                }) {
                    b.set_raw(p, t);
                }
                b.reserve(p);
            }
        }
    }
    for obj in objects {
        if let Some(site) = site_of(obj.pos.x, obj.pos.y) {
            let p = TilePos::new(obj.pos.x + site.dx, obj.pos.y + site.dy);
            let fishing = matches!(obj.kind, crate::world::ObjectKind::FishingSpotNet);
            if b.get(p)
                .is_some_and(|t| t.is_walkable() || (fishing && t == Terrain::Water))
            {
                b.object(p, obj.kind);
            }
        }
    }
    open_air_banks(b);
    super::legacy_anchors::declare(b);
    // The original small map was the heart of the moor: its towns share that kingdom's music.
    b.realm = Some(super::Realm::Misthalin);
    for (pos, name) in names {
        if let Some(site) = site_of(pos.x, pos.y) {
            b.region(name, TilePos::new(pos.x + site.dx, pos.y + site.dy));
        }
    }
    b.realm = None;
}

/// The original towns' open-air banks (original-map rows of booths: x0..=x1 on row y):
/// each gets an unbroken counter with a banker behind every booth, and a low stone wall
/// round the staff aisle behind it, so players bank across the booths and can't walk
/// round behind them. https://oldschool.runescape.wiki/w/Bank_booth
const OPEN_AIR_BANKS: [(i32, i32, i32); 3] = [
    (30, 36, 31),  // Edgemere
    (77, 83, 56),  // Ashford, west bank
    (10, 18, 123), // Fenwick
];

fn open_air_banks(b: &mut Builder) {
    use crate::legacy::legacy;
    use crate::walls::{Material, Side};
    for (x0, x1, y) in OPEN_AIR_BANKS {
        b.bank_counter(legacy(x0, y), legacy(x1, y), (0, -1));
        for x in x0..=x1 {
            b.wall_edge(legacy(x, y - 1), Side::N, Material::Stone);
        }
        b.wall_edge(legacy(x0, y - 1), Side::W, Material::Stone);
        b.wall_edge(legacy(x1, y - 1), Side::E, Material::Stone);
    }
}
