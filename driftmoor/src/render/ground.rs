//! What the ground mesh needs beyond the terrain's own colours: each region's tint
//! (`StyleField`, #104), a low, broad variation so a field is never one flat colour
//! (`ground_noise`, #56), and paths whose corners are cut on the diagonal instead of
//! stepping tile by tile (`cut_corner`, #56).

use crate::render::palette::{self as pal, StyleLook};
use crate::types::TilePos;
use crate::world::Terrain;
use driftmoor_core::worldgen::heights::value_noise;
use driftmoor_core::worldgen::style::style_at;
use macroquad::prelude::Color;
use std::collections::HashMap;

/// Tiles per side of the blocks a region's ground tint is sampled on; the tint is
/// interpolated between block centres, so it fades over this many tiles at a border.
const BLOCK: i32 = 8;

/// The regional ground tint, sampled once per block and smoothed between blocks. Made
/// for one frame's drawing (the minimap or the ground mesh) and dropped after it.
#[derive(Default)]
pub(crate) struct StyleField {
    blocks: HashMap<(i32, i32), [f32; 3]>,
}

impl StyleField {
    fn block(&mut self, bx: i32, by: i32) -> [f32; 3] {
        *self.blocks.entry((bx, by)).or_insert_with(|| {
            let centre = TilePos::new(bx * BLOCK + BLOCK / 2, by * BLOCK + BLOCK / 2);
            pal::style_look(style_at(centre)).ground_tint
        })
    }

    /// The ground tint at grid point (x, y), blended between the nearest block centres.
    pub(crate) fn tint(&mut self, x: i32, y: i32) -> [f32; 3] {
        let half = BLOCK as f32 / 2.0;
        let fx = (x as f32 - half) / BLOCK as f32;
        let fy = (y as f32 - half) / BLOCK as f32;
        let (bx, by) = (fx.floor() as i32, fy.floor() as i32);
        let (tx, ty) = (fx - bx as f32, fy - by as f32);
        let (a, b) = (self.block(bx, by), self.block(bx + 1, by));
        let (c, d) = (self.block(bx, by + 1), self.block(bx + 1, by + 1));
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * tx;
            let bottom = c[i] + (d[i] - c[i]) * tx;
            top + (bottom - top) * ty
        })
    }

    /// `col` tinted for grid point (x, y).
    pub(crate) fn tinted(&mut self, col: Color, x: i32, y: i32) -> Color {
        let t = self.tint(x, y);
        // palette: computed (a ground colour in its region's tint)
        Color::new(col.r * t[0], col.g * t[1], col.b * t[2], col.a)
    }
}

/// The look of the houses on `pos`: its region's walls and roofs.
pub(crate) fn house_look(pos: TilePos) -> StyleLook {
    pal::style_look(style_at(pos))
}

/// A brightness factor within a few percent of 1 for the ground corner (x, y): smooth
/// value noise in broad patches with a finer ripple on them, so neighbouring corners are
/// close and a field shades softly instead of in a checkerboard.
pub(crate) fn ground_noise(x: i32, y: i32) -> f32 {
    let (fx, fy) = (x as f32, y as f32);
    let n = 0.65 * value_noise(fx, fy, 9.0, 0x96d) + 0.35 * value_noise(fx, fy, 3.0, 0x96e);
    1.0 + NOISE * (n * 2.0 - 1.0)
}

/// How far the ground noise moves a corner's brightness either way.
const NOISE: f32 = 0.05;

/// A tile's corners, NW, NE, SE, SW, as steps from the tile: corner k lies towards
/// `CORNERS[k]`.
const CORNERS: [(i32, i32); 4] = [(-1, -1), (1, -1), (1, 1), (-1, 1)];

/// Where a path meets open ground on two sides that share a corner, that corner of the
/// tile is cut on the diagonal (OSRS ground overlays have diagonal shapes, so paths and
/// shores run straight instead of in steps). `at(dx, dy)` is the terrain that many tiles
/// from the tile. Returns the corner (0 NW, 1 NE, 2 SE, 3 SW) whose half of the tile, the
/// triangle cut off by the other diagonal, takes the other ground, and that ground's kind:
/// a path tile on the outside of a bend gives its corner to the grass, and a grass tile
/// on the inside of a bend gives its corner to the path. A path's end, or a lone tile,
/// stays square.
pub(crate) fn cut_corner(at: impl Fn(i32, i32) -> Terrain) -> Option<(usize, Terrain)> {
    let own = at(0, 0);
    let path = |t: Terrain| t == Terrain::DirtPath;
    let open = |t: Terrain| super::terrain::blends(t) && t != Terrain::Fence;
    let (is_path, is_open) = (path(own), open(own));
    if !is_path && !is_open {
        return None;
    }
    // A path tile is cut where open ground meets it; open ground where a path does.
    let other = |t: Terrain| if is_path { open(t) } else { path(t) };
    CORNERS.iter().enumerate().find_map(|(k, &(dx, dy))| {
        let near = [at(dx, 0), at(0, dy), at(dx, dy)];
        let far = [at(-dx, 0), at(0, -dy)];
        (near.iter().all(|&t| other(t)) && !far.iter().any(|&t| other(t))).then_some((k, near[2]))
    })
}

#[cfg(test)]
mod tests {
    use super::{StyleField, cut_corner, ground_noise};
    use crate::world::Terrain;

    /// A small map from rows of '.' (grass) and '#' (path); outside it is grass.
    fn grid<'a>(rows: &'a [&'a str]) -> impl Fn(i32, i32) -> Terrain + 'a {
        move |x, y| {
            let c = usize::try_from(y)
                .ok()
                .and_then(|y| rows.get(y))
                .and_then(|r| usize::try_from(x).ok().and_then(|x| r.as_bytes().get(x)));
            if c == Some(&b'#') {
                Terrain::DirtPath
            } else {
                Terrain::Grass
            }
        }
    }

    fn cut(rows: &[&str], x: i32, y: i32) -> Option<usize> {
        let at = grid(rows);
        cut_corner(|dx, dy| at(x + dx, y + dy)).map(|(k, _)| k)
    }

    #[test]
    fn a_bend_in_a_path_is_cut_on_the_diagonal() {
        // A path running east, then turning south at (1, 1).
        let rows = [".....", ".####", ".#...", ".#...", "....."];
        // The outside of the bend gives its NW corner to the grass ...
        assert_eq!(cut(&rows, 1, 1), Some(0));
        let at = grid(&rows);
        assert_eq!(
            cut_corner(|dx, dy| at(1 + dx, 1 + dy)),
            Some((0, Terrain::Grass))
        );
        // ... and the grass inside it gives its NW corner to the path.
        assert_eq!(cut(&rows, 2, 2), Some(0));
        // Straight runs, the path's ends and open grass stay square.
        assert_eq!(cut(&rows, 2, 1), None);
        assert_eq!(cut(&rows, 4, 1), None);
        assert_eq!(cut(&rows, 1, 3), None);
        assert_eq!(cut(&rows, 3, 3), None);
    }

    #[test]
    fn a_staircase_path_becomes_one_straight_edge() {
        // Path below the diagonal x == y: every step's path tile is cut on its NE corner and
        // every grass tile in the step on its SW corner, both along the same corner line.
        let rows = ["#.....", "##....", "###...", "####..", "#####.", "######"];
        for i in 1..5 {
            assert_eq!(cut(&rows, i, i), Some(1), "path ({i}, {i})");
            assert_eq!(cut(&rows, i, i - 1), Some(3), "grass ({i}, {})", i - 1);
        }
    }

    #[test]
    fn the_ground_varies_softly_with_no_checkerboard() {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for y in 0..200 {
            for x in 0..200 {
                let n = ground_noise(x, y);
                lo = lo.min(n);
                hi = hi.max(n);
                // Next-door corners are close: no tile-by-tile flicker.
                assert!((n - ground_noise(x + 1, y)).abs() < 0.03, "{x},{y}");
            }
        }
        assert!(lo >= 0.95 && hi <= 1.05, "{lo}..{hi}");
        assert!(hi - lo > 0.04, "{lo}..{hi}: too flat");
    }

    #[test]
    fn a_regions_ground_tint_fades_in_across_its_border() {
        use crate::types::TilePos;
        use driftmoor_core::worldgen::style::{Style, style_at};
        let mut field = StyleField::default();
        // Walk from the green middle kingdom (Millbrook) south into the desert.
        let x = 820;
        let tints: Vec<[f32; 3]> = (600..900).map(|y| field.tint(x, y)).collect();
        assert_eq!(style_at(TilePos::new(x, 600)), Style::Heartland);
        assert_eq!(style_at(TilePos::new(x, 899)), Style::Desert);
        assert_eq!(tints[0], [1.0, 1.0, 1.0]);
        assert!(tints[299][2] < 0.9, "the desert is warm: {:?}", tints[299]);
        for w in tints.windows(2) {
            let step = (0..3)
                .map(|i| (w[1][i] - w[0][i]).abs())
                .fold(0.0, f32::max);
            assert!(step < 0.03, "{w:?}");
        }
    }
}
