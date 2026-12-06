//! Ground height: one height per tile corner, read anywhere on the map on the two triangles
//! each tile is folded into. World generation builds it from the terrain (`worldgen::heights`), so it is
//! never saved: every game regenerates the same heights. Movement stays on the 2D tile grid;
//! height is where things are drawn and where a click lands.
//!
//! OSRS keeps one height per tile corner and interpolates inside a tile; models and actors sit
//! on the interpolated height (RuneLite `Perspective.getTileHeight`).
//! https://oldschool.runescape.wiki/w/RuneScape:Map

/// Heights at the (w + 1) x (h + 1) corners of a w x h tile map, in tiles. Corner (cx, cy)
/// is the north-west corner of tile (cx, cy), at world (x = cx, z = cy).
///
/// Besides the ground it holds two flat surfaces that stand above the ground in places:
/// the level of the water on and beside water tiles (the ground under it is the bed and
/// the banks, which slope down into it), and the decks of bridges and piers.
#[derive(Debug, Clone, PartialEq)]
pub struct Heightfield {
    w: i32,
    h: i32,
    corners: Vec<f32>,
    max: f32,
    /// The water level over each tile, or `NO_WATER` where there is none.
    water: Vec<f32>,
    /// The deck over each bridge tile over water.
    decks: std::collections::BTreeMap<(i32, i32), Deck>,
}

/// The walkable deck of a bridge or a pier over one tile. Its top is a quad through the
/// heights at the tile's corners, so a bridge climbs from its banks on ramps to a raised
/// span (OSRS bridges are a plane above the water: RuneLite `Tile.getBridge`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deck {
    /// The top's height at the tile's corners: north-west, north-east, south-east,
    /// south-west, as in `Heightfield::tile_corners`.
    pub corners: [f32; 4],
    /// Whether the deck runs east-west (along x) rather than north-south: a bridge spans
    /// from bank to bank along it, a pier reaches out from its shore along it.
    pub along_x: bool,
    /// A bridge, which joins two banks and is raised and railed, rather than a pier,
    /// which reaches out from one shore and lies low on its posts.
    pub bridge: bool,
}

impl Deck {
    /// The top's height at (tx, tz) inside the tile (each 0..1 from its north-west corner),
    /// bilinear between the corners.
    pub fn height_at(&self, tx: f32, tz: f32) -> f32 {
        let [a, b, c, d] = self.corners;
        let north = a + (b - a) * tx;
        let south = d + (c - d) * tx;
        north + (south - north) * tz
    }

    /// The top's height at the tile's centre.
    pub fn center(&self) -> f32 {
        self.height_at(0.5, 0.5)
    }
}

/// The `water` entry of a tile without water.
const NO_WATER: f32 = f32::NEG_INFINITY;

impl Heightfield {
    /// Flat ground at height 0 for a `w` x `h` tile map.
    pub fn flat(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            corners: vec![0.0; ((w + 1) * (h + 1)) as usize],
            max: 0.0,
            water: vec![NO_WATER; (w * h) as usize],
            decks: Default::default(),
        }
    }

    /// Builds the field from a height for each corner.
    pub fn from_fn(w: i32, h: i32, mut f: impl FnMut(i32, i32) -> f32) -> Self {
        let mut corners = Vec::with_capacity(((w + 1) * (h + 1)) as usize);
        for cy in 0..=h {
            for cx in 0..=w {
                corners.push(f(cx, cy));
            }
        }
        let max = corners.iter().copied().fold(0.0, f32::max);
        Self {
            w,
            h,
            corners,
            max,
            water: vec![NO_WATER; (w * h) as usize],
            decks: Default::default(),
        }
    }

    /// Sets the water level over each tile (None where there is no water) and the deck of
    /// each bridge tile (None for every other tile).
    pub fn with_surfaces(
        mut self,
        mut water: impl FnMut(i32, i32) -> Option<f32>,
        mut deck: impl FnMut(i32, i32) -> Option<Deck>,
    ) -> Self {
        for y in 0..self.h {
            for x in 0..self.w {
                let i = (y * self.w + x) as usize;
                self.water[i] = water(x, y).unwrap_or(NO_WATER);
                if let Some(d) = deck(x, y) {
                    self.decks.insert((x, y), d);
                    self.max = d.corners.iter().copied().fold(self.max, f32::max);
                }
                self.max = self.max.max(self.water[i]);
            }
        }
        self
    }

    /// The level of the water over tile (x, y), if it has any: water tiles and the banks
    /// around them, whose ground dips below it near the water.
    pub fn water_level(&self, x: i32, y: i32) -> Option<f32> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let l = self.water[(y * self.w + x) as usize];
        (l != NO_WATER).then_some(l)
    }

    /// The deck over bridge tile (x, y), if it is a bridge or pier over water.
    pub fn deck(&self, x: i32, y: i32) -> Option<Deck> {
        self.decks.get(&(x, y)).copied()
    }

    /// What stands on point (x, z) stands on: a bridge deck, the water, or the ground,
    /// whichever is on top. A fishing spot floats; a bed under the water is never stood on.
    pub fn surface_at(&self, x: f32, z: f32) -> f32 {
        let (tx, ty) = (x.floor() as i32, z.floor() as i32);
        if let Some(d) = self.deck(tx, ty) {
            return d.height_at(x - tx as f32, z - ty as f32);
        }
        let ground = self.height_at(x, z);
        self.water_level(tx, ty).map_or(ground, |l| ground.max(l))
    }

    /// The height at corner (cx, cy); corners off the map take the nearest edge corner.
    pub fn corner(&self, cx: i32, cy: i32) -> f32 {
        let cx = cx.clamp(0, self.w);
        let cy = cy.clamp(0, self.h);
        self.corners[(cy * (self.w + 1) + cx) as usize]
    }

    /// The highest corner anywhere (at least 0).
    pub fn max(&self) -> f32 {
        self.max
    }

    /// The four corner heights of tile (x, y): north-west, north-east, south-east,
    /// south-west, i.e. at (x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1).
    pub fn tile_corners(&self, x: i32, y: i32) -> [f32; 4] {
        [
            self.corner(x, y),
            self.corner(x + 1, y),
            self.corner(x + 1, y + 1),
            self.corner(x, y + 1),
        ]
    }

    /// Whether a tile with corner heights `h` (NW, NE, SE, SW) is folded along its NW-SE
    /// diagonal rather than its NE-SW one: the diagonal whose ends are closer in height, so a
    /// ridge or a valley that runs across the tile keeps its crease instead of being cut by
    /// the fold. The drawn ground and `height_at` both follow it.
    pub fn folds_nw_se(h: [f32; 4]) -> bool {
        (h[0] - h[2]).abs() <= (h[1] - h[3]).abs()
    }

    /// The ground height at world point (x, z), on the triangle of its tile that holds it
    /// (see `folds_nw_se`), so what stands on the ground meets the drawn mesh even on steep
    /// mountain sides. A tile's centre is (x + 0.5, y + 0.5).
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = (x.floor(), z.floor());
        let (tx, tz) = (x - fx, z - fz);
        let h = self.tile_corners(fx as i32, fz as i32);
        let [a, b, c, d] = h;
        if Self::folds_nw_se(h) {
            if tx >= tz {
                a + (b - a) * tx + (c - b) * tz
            } else {
                a + (c - d) * tx + (d - a) * tz
            }
        } else if tx + tz <= 1.0 {
            a + (b - a) * tx + (d - a) * tz
        } else {
            c + (d - c) * (1.0 - tx) + (b - c) * (1.0 - tz)
        }
    }

    /// Where a ray from `origin` along `dir` first meets the surface (`surface_at`: the
    /// ground, the water or a bridge deck), or None if it never does
    /// within `max_t` (in units of `dir`). Marches in short steps from where the ray drops
    /// below the highest corner, then refines by bisection, so a click on a slope lands on
    /// the tile under the mouse rather than where the ray would cross height 0.
    pub fn ray_hit(&self, origin: [f32; 3], dir: [f32; 3], max_t: f32) -> Option<[f32; 3]> {
        let at = |t: f32| {
            [
                origin[0] + dir[0] * t,
                origin[1] + dir[1] * t,
                origin[2] + dir[2] * t,
            ]
        };
        let below = |p: [f32; 3]| p[1] <= self.surface_at(p[0], p[2]);
        // Skip the empty air above the highest point of the map.
        let mut t = 0.0;
        if origin[1] > self.max {
            if dir[1] >= 0.0 {
                return None;
            }
            t = (self.max - origin[1]) / dir[1];
        }
        if below(at(t)) {
            return (t <= max_t).then(|| at(t));
        }
        let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        if len < 1e-6 {
            return None;
        }
        // About a fifth of a tile per step: no corner-to-corner bump is thinner than that.
        let step = 0.2 / len;
        loop {
            let next = t + step;
            if next > max_t {
                return None;
            }
            if below(at(next)) {
                let (mut lo, mut hi) = (t, next);
                for _ in 0..16 {
                    let mid = (lo + hi) * 0.5;
                    if below(at(mid)) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Some(at(hi));
            }
            t = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Deck, Heightfield};

    fn sample() -> Heightfield {
        // A 4 x 4 map whose corner (cx, cy) stands at cx + 2 * cy, with one spike.
        Heightfield::from_fn(4, 4, |cx, cy| {
            if (cx, cy) == (2, 2) {
                5.0
            } else {
                (cx + 2 * cy) as f32 * 0.25
            }
        })
    }

    #[test]
    fn corners_are_exact() {
        let f = sample();
        for cy in 0..=4 {
            for cx in 0..=4 {
                assert_eq!(f.height_at(cx as f32, cy as f32), f.corner(cx, cy));
            }
        }
        assert_eq!(f.corner(2, 2), 5.0);
        assert_eq!(f.max(), 5.0);
        assert_eq!(f.tile_corners(1, 1), [0.75, 1.0, 5.0, 1.25]);
    }

    #[test]
    fn inside_a_tile_follows_its_two_triangles() {
        let f = sample();
        // Tile (0, 0) is a plane: 0 at NW, 0.25 at NE, 0.5 at SW, 0.75 at SE.
        assert!((f.height_at(0.5, 0.5) - 0.375).abs() < 1e-6);
        assert!((f.height_at(0.25, 0.0) - 0.0625).abs() < 1e-6);
        assert!((f.height_at(0.8, 0.3) - (0.2 + 0.15)).abs() < 1e-6);
        // Tile (1, 1) has the spike at its SE corner, so it folds along NE-SW and the
        // centre lies on that crease, untouched by the spike.
        assert!(!Heightfield::folds_nw_se(f.tile_corners(1, 1)));
        assert!((f.height_at(1.5, 1.5) - (1.0 + 1.25) / 2.0).abs() < 1e-6);
        // The spike's triangle rises towards it; the other one does not feel it.
        assert!((f.height_at(1.9, 1.9) - (5.0 * 0.8 + 0.1 * 1.0 + 0.1 * 1.25)).abs() < 1e-5);
        assert!((f.height_at(1.1, 1.1) - (0.75 + 0.1 * 0.25 + 0.1 * 0.5)).abs() < 1e-5);
        // Along an edge only that edge's two corners count.
        assert!((f.height_at(2.0, 1.5) - (1.0 + 5.0) / 2.0).abs() < 1e-6);
        // Off the map the edge carries on flat.
        assert_eq!(f.height_at(-3.0, 0.0), f.corner(0, 0));
        assert_eq!(f.height_at(9.0, 9.0), f.corner(4, 4));
    }

    #[test]
    fn a_ray_lands_on_the_slope_not_on_height_zero() {
        let f = sample();
        // Looking down at 45 degrees towards +z from high above tile (1, 0).
        let origin = [1.5, 6.0, -4.0];
        let dir = [0.0, -1.0, 1.0];
        let hit = f.ray_hit(origin, dir, 100.0).unwrap();
        let ground = f.height_at(hit[0], hit[2]);
        assert!((hit[1] - ground).abs() < 1e-3, "on the surface: {hit:?}");
        // The y = 0 plane would be met at z = 2; the raised ground stops the ray sooner.
        assert!(hit[2] < 2.0 && hit[2] > 0.0, "{hit:?}");
        // Straight down onto a point lands at that point's height.
        let down = f.ray_hit([1.5, 9.0, 1.5], [0.0, -1.0, 0.0], 100.0).unwrap();
        assert!((down[1] - f.height_at(1.5, 1.5)).abs() < 1e-3);
        // Looking up never hits.
        assert!(f.ray_hit([1.0, 6.0, 1.0], [0.0, 1.0, 0.0], 100.0).is_none());
    }

    #[test]
    fn water_and_decks_stand_above_the_ground_under_them() {
        // A 4 x 1 strip sloping down to a bed at -0.6 at its east end, with water at -0.3
        // over the two eastern tiles and a deck over the last one that ramps up from 0 at
        // its west edge to 0.4 at its east edge.
        let ramp = Deck {
            corners: [0.0, 0.4, 0.4, 0.0],
            along_x: true,
            bridge: true,
        };
        let f = Heightfield::from_fn(4, 1, |cx, _| -0.2 * cx as f32 + 0.2).with_surfaces(
            |x, _| (x >= 2).then_some(-0.3),
            |x, _| (x == 3).then_some(ramp),
        );
        assert_eq!(f.water_level(1, 0), None);
        assert_eq!(f.water_level(2, 0), Some(-0.3));
        assert_eq!(f.water_level(9, 0), None);
        // Dry ground is the ground; where the bank dips under the water, the water.
        assert_eq!(f.surface_at(1.5, 0.5), f.height_at(1.5, 0.5));
        assert!((f.surface_at(2.2, 0.5) - (-0.24)).abs() < 1e-5);
        assert_eq!(f.surface_at(2.8, 0.5), -0.3);
        // The deck is stood on, high above the water, and climbs along its ramp.
        assert_eq!(f.deck(3, 0), Some(ramp));
        assert!((f.surface_at(3.5, 0.5) - 0.2).abs() < 1e-5);
        assert!((f.surface_at(3.75, 0.1) - 0.3).abs() < 1e-5);
        assert_eq!(ramp.center(), 0.2);
        assert_eq!(f.max(), 0.4);
        // A click from above lands on the water, not on the bed under it.
        let hit = f.ray_hit([2.8, 5.0, 0.5], [0.0, -1.0, 0.0], 100.0).unwrap();
        assert!((hit[1] + 0.3).abs() < 1e-3, "{hit:?}");
    }

    #[test]
    fn flat_ground_matches_the_old_plane_pick() {
        let f = Heightfield::flat(10, 10);
        let hit = f.ray_hit([0.0, 4.0, 0.0], [1.0, -1.0, 2.0], 100.0).unwrap();
        assert!(hit[1].abs() < 1e-3);
        assert!((hit[0] - 4.0).abs() < 1e-2 && (hit[2] - 8.0).abs() < 1e-2);
    }
}
