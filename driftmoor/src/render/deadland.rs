//! What lies about on the Blightlands' dead ground: old bones, loose stones and dry tufts
//! of dead grass on the ash, and stones fallen to the floor of the ditch. All of it is low
//! enough to walk over; it is drawing only, with no object behind it, and it comes from
//! the tile's seed, so nothing is stored and nothing moves between frames. (The dead trees
//! that stand on the ash are real trees, placed by worldgen and drawn by `render::trees`.)
//!
//! OSRS's Wilderness is a scorched waste strewn with bones and rocks, with dead trees
//! standing here and there.
//! https://oldschool.runescape.wiki/w/Wilderness

use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::seed::Seeded;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// What, if anything, lies on a tile of ash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Litter {
    /// An old skull with a long bone beside it, and sometimes a few ribs.
    Bones,
    /// Two to four loose stones.
    Stones,
    /// A clump or two of dry dead grass.
    Tufts,
}

/// The litter on ash tile (x, y), picked from the tile's seed: about 3 tiles in 100 have
/// bones, 7 stones and 8 tufts; the rest are bare.
pub(crate) fn litter(x: i32, y: i32) -> Option<Litter> {
    match Seeded::tile(x ^ 0x6d1e, y).int(0, 99) {
        0..=2 => Some(Litter::Bones),
        3..=9 => Some(Litter::Stones),
        10..=17 => Some(Litter::Tufts),
        _ => None,
    }
}

/// Builds whatever lies on ash tile (x, y) into `b`; `ground(x, z)` is the height of the
/// ground under a point, so each piece sits on the slope where it lies.
pub(crate) fn ash_litter(b: &mut LitBatch, x: i32, y: i32, ground: impl Fn(f32, f32) -> f32) {
    let Some(kind) = litter(x, y) else {
        return;
    };
    let mut s = Seeded::tile(x ^ 0x1b0e, y);
    let (cx, cz) = (x as f32 + 0.5, y as f32 + 0.5);
    match kind {
        Litter::Bones => {
            let (ox, oz) = (s.range(-0.15, 0.15), s.range(-0.15, 0.15));
            let p = vec3(cx + ox, ground(cx + ox, cz + oz) - 0.02, cz + oz);
            bones(b, &mut s, p);
        }
        Litter::Stones => {
            for _ in 0..s.int(2, 4) {
                let (ox, oz) = (s.range(-0.32, 0.32), s.range(-0.32, 0.32));
                let r = s.range(0.07, 0.15);
                let radii = vec3(r * s.range(0.9, 1.4), r * s.range(0.5, 0.75), r);
                let col = if s.int(0, 2) == 0 {
                    pal::CLIFF
                } else {
                    pal::ASH_STONE
                };
                let at = vec3(cx + ox, ground(cx + ox, cz + oz) + radii.y * 0.35, cz + oz);
                b.ellipsoid_n(at, radii, 5, 3, col);
            }
        }
        Litter::Tufts => {
            for _ in 0..s.int(1, 2) {
                let (ox, oz) = (s.range(-0.3, 0.3), s.range(-0.3, 0.3));
                let foot = vec3(cx + ox, ground(cx + ox, cz + oz) - 0.02, cz + oz);
                tuft(b, &mut s, foot);
            }
        }
    }
}

/// A few stones fallen to the floor of the ditch at tile (x, y): about one tile in five.
pub(crate) fn ditch_stones(b: &mut LitBatch, x: i32, y: i32, ground: impl Fn(f32, f32) -> f32) {
    let mut s = Seeded::tile(x ^ 0x3d17, y);
    if s.int(0, 4) != 0 {
        return;
    }
    let (cx, cz) = (x as f32 + 0.5, y as f32 + 0.5);
    for _ in 0..s.int(1, 3) {
        let (ox, oz) = (s.range(-0.35, 0.35), s.range(-0.25, 0.25));
        let r = s.range(0.08, 0.16);
        let radii = vec3(r * s.range(1.0, 1.5), r * 0.6, r);
        let at = vec3(cx + ox, ground(cx + ox, cz + oz) + radii.y * 0.3, cz + oz);
        b.ellipsoid_n(at, radii, 5, 3, pal::ASH_STONE);
    }
}

/// A skull lying on its side with a long bone beside it, and sometimes three ribs arching
/// out of the ash, turned by the seed.
fn bones(b: &mut LitBatch, s: &mut Seeded, p: Vec3) {
    let m = Mat4::from_translation(p) * Mat4::from_rotation_y(s.range(0.0, TAU));
    let saved = b.frame;
    b.frame = m;
    // The skull: a faceted dome with a squared muzzle and two dark eye holes.
    b.ellipsoid_n(vec3(0.0, 0.1, 0.0), vec3(0.11, 0.1, 0.13), 6, 4, pal::BONE);
    b.cube(
        vec3(0.0, 0.05, 0.12),
        vec3(0.12, 0.07, 0.09),
        pal::BONE_DARK,
    );
    for side in [-1.0, 1.0] {
        b.cube(
            vec3(0.045 * side, 0.12, 0.112),
            vec3(0.045, 0.045, 0.03),
            pal::BONE_SOCKET,
        );
    }
    b.frame = saved;
    // A long bone with a knuckle at each end.
    let (a, z) = (vec3(-0.34, 0.03, -0.05), vec3(-0.08, 0.03, -0.26));
    b.rod_in(&m, a, z, 0.05, pal::BONE_DARK);
    b.cube_in(&m, a, Vec3::splat(0.085), pal::BONE);
    b.cube_in(&m, z, Vec3::splat(0.085), pal::BONE);
    if s.int(0, 1) == 0 {
        for k in 0..3 {
            let x = 0.16 + 0.08 * k as f32;
            let (lo, top, hi) = (
                vec3(x, 0.0, 0.0),
                vec3(x + 0.02, 0.13 - 0.02 * k as f32, 0.12),
                vec3(x, 0.0, 0.24),
            );
            b.rod_in(&m, lo, top, 0.035, pal::BONE);
            b.rod_in(&m, top, hi, 0.035, pal::BONE);
        }
    }
}

/// A clump of three to five dry blades splaying out from `foot`.
fn tuft(b: &mut LitBatch, s: &mut Seeded, foot: Vec3) {
    let m = Mat4::IDENTITY;
    let turn = s.range(0.0, TAU);
    let n = s.int(3, 5);
    for k in 0..n {
        let a = turn + TAU * k as f32 / n as f32;
        let lean = s.range(0.06, 0.14);
        let h = s.range(0.18, 0.32);
        let tip = foot + vec3(a.cos() * lean, h, a.sin() * lean);
        b.rod_in(&m, foot, tip, 0.03, pal::DEAD_TUFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The faces of the litter on tile (x, y) over flat ground at height `h`.
    fn build(x: i32, y: i32, h: f32) -> Vec<([Vec3; 3], Color)> {
        let mut b = LitBatch::new();
        ash_litter(&mut b, x, y, |_, _| h);
        b.triangles()
    }

    #[test]
    fn ash_is_littered_sparsely_with_every_kind_and_stays_stable() {
        let (mut bones, mut stones, mut tufts, mut bare) = (0, 0, 0, 0);
        for y in 300..340 {
            for x in 700..740 {
                match litter(x, y) {
                    Some(Litter::Bones) => bones += 1,
                    Some(Litter::Stones) => stones += 1,
                    Some(Litter::Tufts) => tufts += 1,
                    None => bare += 1,
                }
                assert_eq!(litter(x, y), litter(x, y));
            }
        }
        assert!(
            bones > 15 && stones > 50 && tufts > 60,
            "{bones} {stones} {tufts}"
        );
        assert!(bare > 1600 * 3 / 4, "{bare} of 1600 tiles bare");
    }

    #[test]
    fn litter_lies_low_on_its_own_tile_and_on_the_ground() {
        let mut built = 0;
        for y in 300..330 {
            for x in 700..730 {
                let tris = build(x, y, 1.5);
                if litter(x, y).is_none() {
                    assert!(tris.is_empty());
                    continue;
                }
                built += 1;
                assert!(tris.len() <= 200, "{} triangles at {x},{y}", tris.len());
                for (pts, _) in &tris {
                    for p in pts {
                        // Low enough to step over, and within reach of its own tile.
                        assert!(p.y > 1.5 - 0.1 && p.y < 1.5 + 0.4, "{p} at {x},{y}");
                        assert!(p.x > x as f32 - 0.25 && p.x < x as f32 + 1.25, "{p}");
                        assert!(p.z > y as f32 - 0.25 && p.z < y as f32 + 1.25, "{p}");
                    }
                }
            }
        }
        assert!(built > 50);
    }

    #[test]
    fn bones_are_bone_coloured_and_stones_are_stone() {
        let find = |k: Litter| {
            (0..2000)
                .map(|i| (700 + i % 50, 300 + i / 50))
                .find(|&(x, y)| litter(x, y) == Some(k))
                .unwrap()
        };
        let (x, y) = find(Litter::Bones);
        let tris = build(x, y, 0.0);
        assert!(tris.iter().any(|(_, c)| c.r > 0.6), "pale bone faces");
        let (x, y) = find(Litter::Stones);
        let tris = build(x, y, 0.0);
        assert!(tris.iter().all(|(_, c)| c.r < 0.5), "grey stone faces");
    }
}
