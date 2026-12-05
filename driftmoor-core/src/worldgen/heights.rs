//! Ground heights from the finished terrain: gentle rolling hills on open land that settle
//! flat around water, buildings, floors and walls, so rivers sit at the lowest level and
//! towns stand on level ground. Pure and deterministic: the same tiles always give the same
//! heights, so they are rebuilt with the world instead of being saved.

use super::hash;
use crate::heightfield::Heightfield;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, SURFACE_H};
use crate::world::Terrain;

/// The tallest a rolling hill gets, in tiles.
pub const HILL: f32 = 2.0;
/// Tiles over which the ground rises from level (beside water or a building) to full hills.
const RAMP: f32 = 5.0;
/// Salt for the height noise, so it does not repeat the decoration noise.
const SALT: i32 = 0x48_45;

/// Ground that is always level: open water, floors, walls, bridges and molten rock. The
/// land around it ramps up from it.
fn level(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::Water
            | Terrain::StoneFloor
            | Terrain::WoodFloor
            | Terrain::HouseWall
            | Terrain::CastleWall
            | Terrain::Bridge
            | Terrain::BlightDitch
            | Terrain::Lava
            | Terrain::CaveFloor
            | Terrain::CaveWall
    )
}

/// How much of a full hill a tile of this ground carries: beaches and marsh stay low.
fn roll(t: Terrain) -> f32 {
    match t {
        Terrain::Sand => 0.45,
        Terrain::Swamp => 0.25,
        t if level(t) => 0.0,
        _ => 1.0,
    }
}

/// Value noise in 0..1 on a lattice `cell` tiles wide, smoothly interpolated.
fn value_noise(x: f32, y: f32, cell: f32, salt: i32) -> f32 {
    let (gx, gy) = (x / cell, y / cell);
    let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
    let (fx, fy) = (gx - ix as f32, gy - iy as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let v = |dx: i32, dy: i32| {
        (hash(ix + dx + salt, (iy + dy) ^ salt.wrapping_mul(31)) & 0xffff) as f32 / 65535.0
    };
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx;
    let bottom = v(0, 1) + (v(1, 1) - v(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// The raw hill shape at a corner, 0..1: broad swells with smaller bumps on them.
fn hills(cx: i32, cy: i32) -> f32 {
    let (x, y) = (cx as f32, cy as f32);
    let n = 0.68 * value_noise(x, y, 23.0, SALT) + 0.32 * value_noise(x, y, 8.0, SALT + 7);
    // Flatten the low ground a little so valleys read as valleys and tops as tops.
    let n = ((n - 0.25) / 0.75).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

/// Each tile's distance (in tiles, capped) to the nearest level tile, by a two-pass chamfer.
fn distance_to_level(tiles: &[Terrain], w: i32, h: i32) -> Vec<f32> {
    let cap = RAMP + 1.0;
    let mut d: Vec<f32> = tiles
        .iter()
        .map(|&t| if level(t) { 0.0 } else { cap })
        .collect();
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let diag = std::f32::consts::SQRT_2;
    let pass = |d: &mut Vec<f32>, x: i32, y: i32, nbrs: &[(i32, i32, f32)]| {
        let mut best = d[idx(x, y)];
        for &(dx, dy, c) in nbrs {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && nx < w && ny < h {
                best = best.min(d[idx(nx, ny)] + c);
            }
        }
        d[idx(x, y)] = best;
    };
    let fwd = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, diag), (1, -1, diag)];
    let back = [(1, 0, 1.0), (0, 1, 1.0), (1, 1, diag), (-1, 1, diag)];
    for y in 0..h {
        for x in 0..w {
            pass(&mut d, x, y, &fwd);
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            pass(&mut d, x, y, &back);
        }
    }
    d
}

/// The heights for a finished map of `MAP_WIDTH` x `MAP_HEIGHT` tiles. The dungeons
/// below the surface stay flat.
pub fn build(tiles: &[Terrain]) -> Heightfield {
    build_sized(tiles, MAP_WIDTH, MAP_HEIGHT, SURFACE_H)
}

/// `build` for any `w` x `h` map whose rows from `surface_h` down are level.
pub fn build_sized(tiles: &[Terrain], w: i32, h: i32, surface_h: i32) -> Heightfield {
    debug_assert_eq!(tiles.len(), (w * h) as usize);
    let dist = distance_to_level(tiles, w, h);
    Heightfield::from_fn(w, h, |cx, cy| {
        if cy >= surface_h {
            return 0.0;
        }
        // The four tiles that meet at this corner (off-map ones are skipped).
        let (mut near, mut carry, mut n) = (f32::MAX, 0.0, 0.0);
        for (x, y) in [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)] {
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let i = (y * w + x) as usize;
            near = near.min(dist[i]);
            carry += roll(tiles[i]);
            n += 1.0;
        }
        if n == 0.0 || near <= 0.0 {
            return 0.0;
        }
        let ramp = (near / RAMP).clamp(0.0, 1.0);
        let ramp = ramp * ramp * (3.0 - 2.0 * ramp);
        HILL * ramp * (carry / n) * hills(cx, cy)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 40 x 30 meadow with a pond, a house and a dungeon band below row 24.
    fn map() -> Vec<Terrain> {
        let (w, h) = (40, 30);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if (3..7).contains(&x) && (3..7).contains(&y) {
                    t[i] = Terrain::Water;
                } else if (30..34).contains(&x) && (4..8).contains(&y) {
                    t[i] = Terrain::WoodFloor;
                } else if y >= 24 {
                    t[i] = Terrain::CaveFloor;
                }
            }
        }
        t
    }

    #[test]
    fn heights_are_deterministic() {
        let tiles = map();
        let a = build_sized(&tiles, 40, 30, 24);
        let b = build_sized(&tiles, 40, 30, 24);
        assert_eq!(a, b);
    }

    #[test]
    fn water_and_floors_are_level_and_open_land_rolls() {
        let tiles = map();
        let f = build_sized(&tiles, 40, 30, 24);
        for (x, y) in [(3, 3), (5, 5), (7, 7), (30, 4), (34, 8), (10, 26)] {
            assert_eq!(f.corner(x, y), 0.0, "corner {x},{y} is level");
        }
        let mut open = Vec::new();
        for cy in 12..22 {
            for cx in 12..26 {
                let h = f.corner(cx, cy);
                assert!((0.0..=HILL).contains(&h));
                open.push(h);
            }
        }
        let (lo, hi) = open
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &h| (lo.min(h), hi.max(h)));
        assert!(hi - lo > 0.2, "open land is not flat: {lo}..{hi}");
        // The ground climbs gently: no step between neighbouring corners is a cliff.
        for cy in 0..30 {
            for cx in 0..40 {
                let d = (f.corner(cx + 1, cy) - f.corner(cx, cy)).abs();
                assert!(d < 0.6, "step of {d} at {cx},{cy}");
            }
        }
    }

    #[test]
    fn the_real_world_has_hills_and_level_water() {
        let world = crate::world::World::new();
        let f = &world.heights;
        assert!(f.max() > 0.5 && f.max() <= HILL);
        let mut water = 0;
        for y in (0..SURFACE_H).step_by(7) {
            for x in (0..MAP_WIDTH).step_by(7) {
                let pos = crate::types::TilePos::new(x, y);
                if world.get_terrain(pos) == Terrain::Water {
                    water += 1;
                    assert_eq!(f.tile_corners(x, y), [0.0; 4], "water at {x},{y}");
                }
            }
        }
        assert!(water > 100);
        // A tile's centre height is what actors and objects stand on.
        let p = (600.5, 620.5);
        assert_eq!(world.height_at(p.0, p.1), f.height_at(p.0, p.1));
    }
}
