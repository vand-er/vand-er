//! Tree models: a trunk you could stand beside and a crown above your head, with a
//! shape for each kind of tree so a grove reads at a glance from the default camera.
//!
//! OSRS trees are taller than the player, with the foliage above head height. Normal
//! trees, oaks and willows each have their own outline, and dead trees grow in harsh
//! places (they are chopped like normal trees for plain logs).
//! https://oldschool.runescape.wiki/w/Willow_tree
//! https://oldschool.runescape.wiki/w/Dead_tree
//!
//! Every model is built from the tile's seed: its turn, a size within 10% either way and
//! the placing of its leaf lumps and branches, so trees are never copies of each other
//! and never change between frames. A felled tree's stump is drawn by
//! `render::objects` (per-kind stumps).

use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::seed::Seeded;
use crate::types::TilePos;
use crate::world::{ObjectKind, Terrain, World};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// What a tree object looks like where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TreeLook {
    /// A round crown of three or four offset leaf lumps on a slim trunk.
    Normal,
    /// A thick trunk forking into a wide, flat crown.
    Oak,
    /// A leaning trunk under a low dome with strands hanging from its rim.
    Willow,
    /// Bare grey wood with crooked branches: the Blightlands, the haunted east, the desert.
    Dead,
    /// Three stacked cones dusted with snow: the frozen north.
    Pine,
}

/// The look of `kind` at `pos`, or `None` if it is not a tree. A normal tree is always
/// dead in the Blightlands; on and beside snow it grows as a pine, with a few dead among
/// them; in the haunted lands and the desert some trees are dead and some alive (picked
/// per tile). Oaks die only in the
/// Blightlands. All of this is drawing: the tree chops the same either way.
pub(crate) fn tree_look(world: &World, kind: ObjectKind, pos: TilePos) -> Option<TreeLook> {
    let ground = world.get_terrain(pos);
    let harsh = world.is_blightlands(pos) || ground == Terrain::BlightAsh;
    let pick = || Seeded::tile(pos.x ^ 0x5bd1, pos.y).int(0, 9);
    match kind {
        ObjectKind::WillowTree => Some(TreeLook::Willow),
        ObjectKind::OakTree if harsh => Some(TreeLook::Dead),
        ObjectKind::OakTree => Some(TreeLook::Oak),
        ObjectKind::Tree => {
            let snowy = snowy(world, pos);
            Some(if harsh {
                TreeLook::Dead
            } else if snowy && (pick() < 3 || above_tree_line(world, pos)) {
                TreeLook::Dead
            } else if snowy {
                TreeLook::Pine
            } else if crate::worldgen::base::in_haunted_lands(pos) && pick() < 4 {
                TreeLook::Dead
            } else if ground == Terrain::Sand && pick() < 5 {
                TreeLook::Dead
            } else {
                TreeLook::Normal
            })
        }
        _ => None,
    }
}

/// How high (in tiles above the lowlands) snowy ground has to lie before only bare trees
/// grow on it: the upper slopes of a snowy peak.
pub(crate) const TREE_LINE: f32 = 2.5;

/// Whether `pos` lies above the tree line.
fn above_tree_line(world: &World, pos: TilePos) -> bool {
    world.height_at(pos.x as f32 + 0.5, pos.y as f32 + 0.5) >= TREE_LINE
}

/// Whether the tree at `pos` stands on or beside snow: its crown carries snow.
pub(crate) fn snowy(world: &World, pos: TilePos) -> bool {
    [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|(dx, dy)| world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::Snow)
}

/// The tree's frame: on the tile at `p`, turned and sized by the tile's seed.
fn frame(s: &mut Seeded, p: Vec3) -> Mat4 {
    let yaw = s.range(0.0, TAU);
    let scale = s.range(0.9, 1.1);
    Mat4::from_translation(p) * Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(scale))
}

/// `c` made lighter or darker by `k`.
fn tone(c: Color, k: f32) -> Color {
    Color::new(
        (c.r * k).min(1.0),
        (c.g * k).min(1.0),
        (c.b * k).min(1.0),
        c.a,
    )
}

/// A chunky leaf lump: a six-sided ball, cheaper and more faceted than a stone.
fn leaf(b: &mut LitBatch, center: Vec3, r: Vec3, c: Color) {
    b.ellipsoid_n(center, r, 6, 4, c);
}

/// The soft shadow a tree throws on the ground round its foot.
fn shadow(b: &mut LitBatch, r: f32) {
    b.cylinder_sides(vec3(0.0, 0.006, 0.0), r, r, 0.004, pal::TREE_SHADOW, 8);
}

/// The bottom and top radius of the trunk of each look.
fn trunk_radii(look: TreeLook) -> (f32, f32) {
    match look {
        TreeLook::Normal => (0.18, 0.12),
        TreeLook::Oak => (0.32, 0.22),
        TreeLook::Willow => (0.26, 0.17),
        TreeLook::Dead => (0.18, 0.09),
        TreeLook::Pine => (0.17, 0.10),
    }
}

/// The tree on the tile at `p`, with snow lying on its crown if `snow`.
pub(crate) fn draw_tree(b: &mut LitBatch, look: TreeLook, snow: bool, p: Vec3) {
    let mut s = Seeded::at(p);
    let saved = b.frame;
    b.frame = frame(&mut s, p);
    match look {
        TreeLook::Normal => normal(b, &mut s, snow),
        TreeLook::Oak => oak(b, &mut s, snow),
        TreeLook::Willow => willow(b, &mut s, snow),
        TreeLook::Dead => dead(b, &mut s, snow),
        TreeLook::Pine => pine(b, &mut s),
    }
    b.frame = saved;
}

/// A trunk from the ground to `h`, six-sided.
fn trunk(b: &mut LitBatch, look: TreeLook, h: f32, bark: Color) {
    let (r0, r1) = trunk_radii(look);
    b.cylinder_sides(Vec3::ZERO, r0, r1, h, bark, 6);
}

/// A branch from `a` to `c` in the tree's frame.
fn branch(b: &mut LitBatch, a: Vec3, c: Vec3, w: f32, col: Color) {
    let m = b.frame;
    b.rod_in(&m, a, c, w, col);
}

fn normal(b: &mut LitBatch, s: &mut Seeded, snow: bool) {
    shadow(b, 0.75);
    trunk(b, TreeLook::Normal, 2.45, pal::BARK);
    let leaves = pal::LEAVES;
    // The main crown, two or three lumps hanging off its sides, one on top.
    leaf(b, vec3(0.0, 2.8, 0.0), vec3(0.78, 0.62, 0.78), leaves);
    let n = s.int(2, 3);
    let start = s.range(0.0, TAU);
    for k in 0..n {
        let a = start + k as f32 * TAU / n as f32 + s.range(-0.3, 0.3);
        let d = s.range(0.42, 0.52);
        let r = s.range(0.48, 0.58);
        let y = s.range(2.48, 2.62);
        let c = tone(leaves, s.range(0.88, 1.0));
        leaf(b, vec3(a.cos() * d, y, a.sin() * d), vec3(r, 0.46, r), c);
    }
    let (tx, tz) = (s.range(-0.18, 0.18), s.range(-0.18, 0.18));
    leaf(
        b,
        vec3(tx, 3.3, tz),
        vec3(0.46, 0.4, 0.46),
        tone(leaves, 1.1),
    );
    if snow {
        leaf(b, vec3(tx, 3.56, tz), vec3(0.34, 0.18, 0.34), pal::SNOW_CAP);
    }
}

fn oak(b: &mut LitBatch, s: &mut Seeded, snow: bool) {
    shadow(b, 0.95);
    trunk(b, TreeLook::Oak, 2.0, pal::BARK);
    // Two thick limbs fork out under the crown.
    let a = s.range(0.0, TAU);
    for k in 0..2 {
        let a = a + k as f32 * std::f32::consts::PI + s.range(-0.3, 0.3);
        let end = vec3(a.cos() * 0.62, 2.35, a.sin() * 0.62);
        branch(b, vec3(0.0, 1.55, 0.0), end, 0.17, pal::BARK);
    }
    // A wide, flat crown: a ring of low lumps round a broad middle.
    let leaves = pal::OAK_LEAVES;
    leaf(b, vec3(0.0, 2.7, 0.0), vec3(0.95, 0.42, 0.95), leaves);
    if snow {
        leaf(
            b,
            vec3(0.0, 2.98, 0.0),
            vec3(0.72, 0.2, 0.72),
            pal::SNOW_CAP,
        );
    }
    let n = s.int(5, 6);
    let start = s.range(0.0, TAU);
    for k in 0..n {
        let a = start + k as f32 * TAU / n as f32 + s.range(-0.2, 0.2);
        let d = s.range(0.74, 0.86);
        let r = s.range(0.52, 0.62);
        let c = tone(leaves, s.range(0.86, 1.04));
        leaf(
            b,
            vec3(a.cos() * d, s.range(2.38, 2.5), a.sin() * d),
            vec3(r, 0.34, r),
            c,
        );
    }
}

fn willow(b: &mut LitBatch, s: &mut Seeded, snow: bool) {
    shadow(b, 0.9);
    // The trunk leans, and the crown sits over its top.
    let lean = s.range(0.12, 0.2);
    let h = 2.75;
    let tilt = Mat4::from_rotation_z(lean);
    let saved = b.frame;
    b.frame = saved * tilt;
    trunk(b, TreeLook::Willow, h, pal::BARK);
    b.frame = saved;
    let top = tilt.transform_point3(vec3(0.0, h, 0.0));
    let leaves = pal::WILLOW_LEAVES;
    let c = top + vec3(0.0, 0.3, 0.0);
    leaf(b, c, vec3(0.98, 0.5, 0.98), leaves);
    leaf(
        b,
        c + vec3(0.1, 0.38, -0.05),
        vec3(0.55, 0.36, 0.55),
        tone(leaves, 1.08),
    );
    if snow {
        leaf(
            b,
            c + vec3(0.1, 0.62, -0.05),
            vec3(0.4, 0.16, 0.4),
            pal::SNOW_CAP,
        );
    }
    // Strands hang from the rim, thin at the tip, ending above head height.
    let n = s.int(9, 11);
    let start = s.range(0.0, TAU);
    for k in 0..n {
        let a = start + k as f32 * TAU / n as f32 + s.range(-0.15, 0.15);
        let d = s.range(0.82, 0.92);
        let len = s.range(0.78, 0.92);
        let tip = c + vec3(a.cos() * d, -len, a.sin() * d);
        let col = tone(leaves, s.range(0.82, 0.95));
        b.cylinder_sides(tip, 0.05, 0.13, len + 0.05, col, 4);
    }
}

fn dead(b: &mut LitBatch, s: &mut Seeded, snow: bool) {
    shadow(b, 0.6);
    let wood = pal::DEAD_WOOD;
    let lean = s.range(-0.08, 0.08);
    let saved = b.frame;
    b.frame = saved * Mat4::from_rotation_z(lean);
    trunk(b, TreeLook::Dead, 2.6, wood);
    // Three or four crooked branches reaching up and out, each with a twig.
    let n = s.int(3, 4);
    let start = s.range(0.0, TAU);
    for k in 0..n {
        let a = start + k as f32 * TAU / n as f32 + s.range(-0.4, 0.4);
        let y = 1.3 + k as f32 * 0.32 + s.range(0.0, 0.15);
        let out = s.range(0.55, 0.8);
        let from = vec3(a.cos() * 0.08, y, a.sin() * 0.08);
        let bend = from + vec3(a.cos() * out, s.range(0.35, 0.55), a.sin() * out);
        branch(b, from, bend, 0.1, wood);
        let a2 = a + s.range(-0.9, 0.9);
        let tip = bend + vec3(a2.cos() * 0.3, s.range(0.25, 0.4), a2.sin() * 0.3);
        branch(b, bend, tip, 0.065, tone(wood, 0.92));
        if snow {
            // A ridge of snow lying along the top of the branch.
            let up = vec3(0.0, 0.07, 0.0);
            branch(
                b,
                from.lerp(bend, 0.3) + up,
                bend + up,
                0.075,
                pal::SNOW_CAP,
            );
        }
    }
    if snow {
        // And a cap on the broken top of the trunk.
        b.cylinder_sides(vec3(0.0, 2.6, 0.0), 0.11, 0.04, 0.12, pal::SNOW_CAP, 6);
    }
    b.frame = saved;
}

fn pine(b: &mut LitBatch, s: &mut Seeded) {
    shadow(b, 0.8);
    trunk(b, TreeLook::Pine, 2.2, pal::BARK);
    // Three stacked tiers, each with snow lying on its upper half.
    let needles = pal::PINE_NEEDLES;
    for (y, r, h) in [(1.95, 1.0, 1.0), (2.45, 0.78, 0.95), (2.9, 0.54, 0.95)] {
        let r = r * s.range(0.94, 1.06);
        b.cylinder_sides(vec3(0.0, y, 0.0), r, 0.0, h, needles, 7);
        b.cylinder_sides(
            vec3(0.0, y + h * 0.5, 0.0),
            r * 0.52,
            0.0,
            h * 0.5 + 0.02,
            pal::SNOW_CAP,
            7,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::bodies::Body;

    const LOOKS: [TreeLook; 5] = [
        TreeLook::Normal,
        TreeLook::Oak,
        TreeLook::Willow,
        TreeLook::Dead,
        TreeLook::Pine,
    ];

    /// The faces of a tree of `look` on tile (x, y).
    fn build(look: TreeLook, x: i32, y: i32) -> (Vec3, Vec<([Vec3; 3], Color)>) {
        let p = vec3(x as f32 + 0.5, 0.0, y as f32 + 0.5);
        let mut b = LitBatch::new();
        draw_tree(&mut b, look, false, p);
        (p, b.triangles())
    }

    /// Whether a face is foliage (green and not bark, wood or snow).
    fn is_leaf(c: Color) -> bool {
        c.g > c.r * 1.12 && c.g > c.b
    }

    /// Height and widest reach of a tree's faces from its tile centre.
    fn extent(p: Vec3, tris: &[([Vec3; 3], Color)]) -> (f32, f32) {
        let pts = tris.iter().flat_map(|(t, _)| t.iter().copied());
        pts.fold((0.0f32, 0.0f32), |(h, w), v| {
            (h.max(v.y), w.max((v - p).with_y(0.0).length()))
        })
    }

    #[test]
    fn foliage_stays_over_the_head_of_someone_chopping_beside_the_tree() {
        let f = Body::Human.frame();
        let head_top = f.hip + f.neck + f.head_c + f.head_h * 0.5;
        // Someone on a neighbouring tile is at least 1 tile from the trunk, and about
        // 0.3 wide: any leaf further out than 0.65 must clear their head.
        for look in LOOKS {
            for (x, y) in [(10, 10), (617, 603), (-3, 44), (1046, 450), (412, 162)] {
                let (p, tris) = build(look, x, y);
                for (t, c) in &tris {
                    if !is_leaf(*c) {
                        continue;
                    }
                    for v in t {
                        let out = (*v - p).with_y(0.0).length();
                        assert!(
                            out < 0.65 || v.y > head_top + 0.08,
                            "{look:?} at {x},{y}: leaf at {:.2} up, {out:.2} out, head {head_top:.2}",
                            v.y
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_kind_has_its_own_outline() {
        // Averaged over many tiles so the seeded size jitter does not decide it.
        let mean = |look: TreeLook| {
            let mut sum = (0.0, 0.0);
            for k in 0..40 {
                let (p, tris) = build(look, k * 7, k * 3 + 1);
                let (h, w) = extent(p, &tris);
                sum = (sum.0 + h / 40.0, sum.1 + w / 40.0);
            }
            sum
        };
        let [normal, oak, willow, dead, pine] = LOOKS.map(mean);
        assert!(
            willow.1 > normal.1,
            "willow strands spread past a normal crown"
        );
        // Everything stands well over a person.
        for (look, (h, _)) in LOOKS.iter().zip([normal, oak, willow, dead, pine]) {
            assert!(h > 2.8, "{look:?} is only {h:.2} tall");
        }
        assert!(oak.1 > normal.1 + 0.25, "oaks are wider than normal trees");
        assert!(oak.1 / oak.0 > normal.1 / normal.0, "oaks are flatter");
        assert!(pine.0 > normal.0, "pines are taller");
        assert!(pine.1 < oak.1, "pines are narrower than oaks");
        assert!(dead.0 < pine.0, "dead trees are lower than pines");
        // Dead trees have no leaves; the rest do.
        let leaves = |look| {
            build(look, 5, 5)
                .1
                .iter()
                .filter(|(_, c)| is_leaf(*c))
                .count()
        };
        assert_eq!(leaves(TreeLook::Dead), 0);
        for look in [
            TreeLook::Normal,
            TreeLook::Oak,
            TreeLook::Willow,
            TreeLook::Pine,
        ] {
            assert!(leaves(look) > 20, "{look:?} has foliage");
        }
        // Willow strands hang below the crown's middle; pines carry snow.
        let (_, tris) = build(TreeLook::Willow, 8, 8);
        let crown = tris
            .iter()
            .filter(|(_, c)| is_leaf(*c))
            .flat_map(|(t, _)| t.iter())
            .map(|v| v.y)
            .fold(f32::MAX, f32::min);
        assert!(crown < 2.6 && crown > 1.7, "strands hang to {crown:.2}");
        let white = |tris: &[([Vec3; 3], Color)]| tris.iter().any(|(_, c)| c.b > 0.8 && c.r > 0.75);
        assert!(white(&build(TreeLook::Pine, 8, 8).1));
        // Leafy trees in snow carry it on their crowns; elsewhere they do not.
        for look in [
            TreeLook::Normal,
            TreeLook::Oak,
            TreeLook::Willow,
            TreeLook::Dead,
        ] {
            let p = vec3(8.5, 0.0, 8.5);
            let mut b = LitBatch::new();
            draw_tree(&mut b, look, true, p);
            assert!(white(&b.triangles()), "{look:?} in snow");
            assert!(!white(&build(look, 8, 8).1), "{look:?} on grass");
        }
    }

    #[test]
    fn each_tile_has_its_own_turn_and_size_and_keeps_them() {
        for look in LOOKS {
            let (_, a) = build(look, 617, 603);
            let (_, again) = build(look, 617, 603);
            assert_eq!(a.len(), again.len());
            assert!(
                a.iter().zip(&again).all(|(x, y)| x.0 == y.0),
                "{look:?} is stable"
            );
            let (_, other) = build(look, 618, 603);
            assert!(
                a.len() != other.len() || a.iter().zip(&other).any(|(x, y)| x.0 != y.0),
                "{look:?} differs next door"
            );
        }
        // Sizes spread within 10% either way.
        let heights: Vec<f32> = (0..60)
            .map(|k| {
                let (p, tris) = build(TreeLook::Pine, k, 2 * k);
                extent(p, &tris).0
            })
            .collect();
        let lo = heights.iter().copied().fold(f32::MAX, f32::min);
        let hi = heights.iter().copied().fold(0.0, f32::max);
        assert!(hi / lo > 1.12 && hi / lo < 1.23, "heights {lo:.2}..{hi:.2}");
    }

    #[test]
    fn a_tree_is_cheap_enough_to_fill_a_forest() {
        // A dense forest shows a few hundred trees; each is built every frame.
        for look in LOOKS {
            for k in 0..20 {
                let n = build(look, k, k * 5).1.len();
                assert!(n <= 320, "{look:?} has {n} triangles");
            }
        }
    }

    #[test]
    fn trees_wither_in_harsh_places_and_turn_to_pine_in_snow() {
        let world = World::new();
        let looks = |want: fn(&World, TilePos) -> bool| {
            let mut seen = Vec::new();
            for o in &world.objects {
                if o.kind == ObjectKind::Tree && want(&world, o.pos) {
                    seen.push(tree_look(&world, o.kind, o.pos).unwrap());
                }
            }
            assert!(!seen.is_empty());
            seen
        };
        let snow = looks(|w, p| w.get_terrain(p) == Terrain::Snow && !w.is_blightlands(p));
        let pines = snow.iter().filter(|l| **l == TreeLook::Pine).count();
        assert!(
            snow.iter()
                .all(|l| matches!(l, TreeLook::Pine | TreeLook::Dead))
        );
        assert!(
            pines * 2 > snow.len(),
            "{pines} of {} snow trees are pines",
            snow.len()
        );
        // Above the tree line on a snowy peak only bare trees grow.
        let high = looks(|w, p| snowy(w, p) && above_tree_line(w, p));
        assert!(high.iter().all(|l| *l == TreeLook::Dead));
        let blight = looks(|w, p| w.is_blightlands(p));
        assert!(blight.iter().all(|l| *l == TreeLook::Dead));
        let haunted = looks(|w, p| {
            crate::worldgen::base::in_haunted_lands(p) && w.get_terrain(p) == Terrain::DarkGrass
        });
        let dead = haunted.iter().filter(|l| **l == TreeLook::Dead).count();
        assert!(
            dead * 5 > haunted.len() && dead * 5 < haunted.len() * 3,
            "{dead} of {} haunted trees are dead",
            haunted.len()
        );
        let green = looks(|w, p| {
            let near_snow = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| w.get_terrain(TilePos::new(p.x + dx, p.y + dy)) == Terrain::Snow);
            w.get_terrain(p) == Terrain::Grass
                && !near_snow
                && !w.is_blightlands(p)
                && !crate::worldgen::base::in_haunted_lands(p)
        });
        assert!(green.iter().all(|l| *l == TreeLook::Normal));
        let p = world
            .objects
            .iter()
            .find(|o| o.kind == ObjectKind::WillowTree)
            .unwrap()
            .pos;
        assert_eq!(
            tree_look(&world, ObjectKind::WillowTree, p),
            Some(TreeLook::Willow)
        );
        assert_eq!(tree_look(&world, ObjectKind::Anvil, p), None);
    }
}
