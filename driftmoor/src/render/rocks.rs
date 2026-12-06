//! Mining rocks: a cluster of pale grey stone lumps with chunks of ore set into them. A
//! mined-out rock keeps its lumps and loses its ore, so it still reads as a rock.
//!
//! OSRS shows a rock as a grey outcrop with patches of ore that turns plain grey when
//! mined, and the ore stands out even in dark mines.
//! https://oldschool.runescape.wiki/w/Copper_rocks

use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::seed::Seeded;
use macroquad::prelude::*;

/// One stone lump of a rock, in the rock's own frame (before its seeded turn).
#[derive(Clone, Copy, Debug)]
struct Lump {
    center: Vec3,
    radii: Vec3,
    /// How much lighter or darker than plain stone this lump is.
    tone: f32,
}

/// The lumps of the rock on the tile seeded by `s`: a main lump 0.64-0.77 tall and one to
/// three smaller ones around it, all inside about 0.95 of a tile.
fn lumps(s: &mut Seeded) -> Vec<Lump> {
    let ry = s.range(0.40, 0.48);
    let mut v = vec![Lump {
        center: vec3(s.range(-0.05, 0.05), ry * 0.6, s.range(-0.05, 0.05)),
        radii: vec3(s.range(0.34, 0.40), ry, s.range(0.32, 0.38)),
        tone: s.range(0.97, 1.03),
    }];
    let extra = s.int(1, 3);
    let start = s.range(0.0, std::f32::consts::TAU);
    for k in 0..extra {
        let a = start + k as f32 * std::f32::consts::TAU / extra as f32 + s.range(-0.4, 0.4);
        let d = s.range(0.22, 0.27);
        let r = s.range(0.16, 0.22);
        let h = s.range(0.18, 0.28);
        v.push(Lump {
            center: vec3(a.cos() * d, h * 0.55, a.sin() * d),
            radii: vec3(r, h, r * s.range(0.8, 1.1)),
            tone: s.range(0.9, 1.0),
        });
    }
    v
}

/// One chunk of ore: where it sits on its lump, which way it faces, its size and twist.
#[derive(Clone, Copy, Debug)]
struct Vein {
    at: Vec3,
    normal: Vec3,
    size: Vec3,
    twist: f32,
}

/// Four to six ore chunks set into the upper half of the lumps, most on the main lump.
fn veins(s: &mut Seeded, lumps: &[Lump]) -> Vec<Vein> {
    let n = s.int(4, 6);
    (0..n)
        .map(|k| {
            let l = if k < 3 || lumps.len() == 1 {
                lumps[0]
            } else {
                lumps[1 + (s.int(0, 9) as usize % (lumps.len() - 1))]
            };
            // Spread round the lump, from low on the side to near the top.
            let az = k as f32 * 2.4 + s.range(-0.5, 0.5);
            let el = s.range(0.2, 1.1);
            let d = vec3(el.cos() * az.cos(), el.sin(), el.cos() * az.sin());
            Vein {
                at: l.center + d * l.radii,
                normal: (d / l.radii).normalize(),
                size: vec3(s.range(0.16, 0.22), 0.1, s.range(0.12, 0.17)),
                twist: s.range(0.0, std::f32::consts::PI),
            }
        })
        .collect()
}

/// The rock on the tile at `p`: grey stone lumps, a soft contact shadow and, unless it is
/// mined out (`ore` is `None`), chunks of `ore` set into the stone. The lumps, their turn
/// and the ore all come from the tile, so a rock looks the same every frame.
pub(crate) fn ore_rock(b: &mut LitBatch, p: Vec3, ore: Option<Color>) {
    let mut s = Seeded::at(p);
    let yaw = s.range(0.0, std::f32::consts::TAU);
    let lumps = lumps(&mut s);
    let veins = veins(&mut s, &lumps);
    let model = Mat4::from_translation(p) * Mat4::from_rotation_y(yaw);

    let saved = b.frame;
    b.frame = model;
    b.cylinder_sides(
        vec3(0.0, 0.006, 0.0),
        0.56,
        0.56,
        0.004,
        pal::ROCK_SHADOW,
        8,
    );
    let stone = if ore.is_some() {
        pal::ORE_STONE
    } else {
        pal::ORE_STONE_SPENT
    };
    for l in &lumps {
        // palette: computed (each lump's tone)
        let c = Color::new(stone.r * l.tone, stone.g * l.tone, stone.b * l.tone, 1.0);
        b.ellipsoid(l.center, l.radii, c);
    }
    b.frame = saved;

    if let Some(col) = ore {
        for v in &veins {
            let q = Quat::from_rotation_arc(Vec3::Y, v.normal) * Quat::from_rotation_y(v.twist);
            let m = model * Mat4::from_rotation_translation(q, v.at);
            b.cube_in(&m, Vec3::ZERO, v.size, col);
        }
    }
}

/// A bare boulder of `col` stone at `p`, `scale` times a mining rock's size and sunk a
/// little into the ground so it sits on a slope: the outcrops on a mountainside. Like an ore
/// rock its lumps and turn come from the tile.
pub(crate) fn boulder(b: &mut LitBatch, p: Vec3, scale: f32, col: Color) {
    let mut s = Seeded::at(p);
    let yaw = s.range(0.0, std::f32::consts::TAU);
    let lumps = lumps(&mut s);
    let saved = b.frame;
    b.frame = Mat4::from_translation(p - vec3(0.0, 0.12 * scale, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(vec3(scale, scale * 0.8, scale));
    for l in &lumps {
        // palette: computed (each lump's tone)
        let c = Color::new(col.r * l.tone, col.g * l.tone, col.b * l.tone, 1.0);
        b.ellipsoid(l.center, l.radii, c);
    }
    b.frame = saved;
}

/// A great outcrop of raw essence centred at `p`, two tiles across: a pale, faceted mound
/// with tall crystal slabs leaning out of it, taller than a person, so it reads from across
/// the cavern. Its slabs and turn come from where it stands.
/// https://oldschool.runescape.wiki/w/Rune_Essence_(rock)
pub(crate) fn essence_outcrop(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    let yaw = s.range(0.0, std::f32::consts::TAU);
    let model = Mat4::from_translation(p) * Mat4::from_rotation_y(yaw);
    let saved = b.frame;
    b.frame = model;
    b.cylinder_sides(
        vec3(0.0, 0.006, 0.0),
        1.05,
        1.05,
        0.004,
        pal::ROCK_SHADOW,
        10,
    );
    // The mound: one wide lump and a few shoulders, cut coarse so it reads as rock.
    b.ellipsoid_n(
        vec3(0.0, 0.45, 0.0),
        vec3(0.98, 0.95, 0.92),
        7,
        4,
        pal::ESSENCE_STONE,
    );
    for k in 0..3 {
        let a = k as f32 * 2.1 + s.range(-0.3, 0.3);
        let r = s.range(0.32, 0.4);
        b.ellipsoid_n(
            vec3(a.cos() * 0.62, 0.25, a.sin() * 0.62),
            vec3(r, s.range(0.5, 0.7), r),
            6,
            3,
            pal::ESSENCE_STONE_DARK,
        );
    }
    b.frame = saved;
    // The slabs: tall pale crystals leaning out from the middle, the tallest near the top.
    let n = s.int(5, 7);
    for k in 0..n {
        let a = k as f32 * std::f32::consts::TAU / n as f32 + s.range(-0.35, 0.35);
        let out = s.range(0.4, 0.6);
        let lean = s.range(0.1, 0.22);
        let h = if k == 0 { 2.6 } else { s.range(1.6, 2.2) };
        let w = s.range(0.34, 0.46);
        let dir = vec3(a.cos(), 0.0, a.sin());
        let q = Quat::from_axis_angle(vec3(dir.z, 0.0, -dir.x), lean)
            * Quat::from_rotation_y(s.range(0.0, std::f32::consts::PI));
        let base = dir * out * if k == 0 { 0.2 } else { 1.0 } + vec3(0.0, 0.2, 0.0);
        let m = model * Mat4::from_rotation_translation(q, base);
        let col = if k % 2 == 0 {
            pal::ESSENCE_CRYSTAL
        } else {
            pal::ESSENCE_STONE
        };
        b.cube_in(&m, vec3(0.0, h * 0.5, 0.0), vec3(w, h, w * 0.8), col);
        // A pointed cap on each slab.
        b.cube_in(
            &(m * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4)),
            vec3(0.0, h, 0.0),
            vec3(w * 0.55, w * 0.55, w * 0.55),
            pal::ESSENCE_CRYSTAL,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: Color, b: Color) -> bool {
        (a.r - b.r).abs() < 1e-4 && (a.g - b.g).abs() < 1e-4 && (a.b - b.b).abs() < 1e-4
    }

    /// The faces of the rock at tile (x, y), with or without ore.
    fn build(x: i32, y: i32, ore: Option<Color>) -> Vec<([Vec3; 3], Color)> {
        let mut b = LitBatch::new();
        ore_rock(&mut b, vec3(x as f32 + 0.5, 0.0, y as f32 + 0.5), ore);
        b.triangles()
    }

    #[test]
    fn a_rock_is_stable_per_tile_and_varies_between_tiles() {
        let ore = Some(pal::COPPER_VEIN);
        let a = build(617, 603, ore);
        let again = build(617, 603, ore);
        assert_eq!(a.len(), again.len());
        assert!(a.iter().zip(&again).all(|(x, y)| x.0 == y.0));
        let shapes: std::collections::HashSet<usize> =
            (0..12).map(|k| build(600 + k, 600, ore).len()).collect();
        assert!(shapes.len() > 1, "every rock has the same lumps");
    }

    #[test]
    fn an_essence_outcrop_is_pale_and_taller_than_a_person() {
        let mut b = LitBatch::new();
        essence_outcrop(&mut b, vec3(165.0, 0.0, 1200.0));
        let tris = b.triangles();
        let top = tris
            .iter()
            .flat_map(|(t, _)| t.iter().map(|v| v.y))
            .fold(0.0, f32::max);
        assert!(top > 2.3, "only {top} tall");
        let lum = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        assert!(lum(pal::ESSENCE_STONE) > lum(pal::ORE_STONE) + 0.1);
        // Two tiles across: it stays inside its 2x2 tiles.
        for (t, _) in &tris {
            for v in t {
                assert!(
                    (v.x - 165.0).abs() < 1.3 && (v.z - 1200.0).abs() < 1.3,
                    "{v:?}"
                );
            }
        }
    }

    #[test]
    fn rocks_are_two_to_four_lumps_about_a_tile_wide_and_knee_high() {
        for k in 0..40 {
            let mut s = Seeded::tile(k * 7, 300 - k);
            let ls = lumps(&mut s);
            assert!((2..=4).contains(&ls.len()), "{} lumps", ls.len());
            let top = ls
                .iter()
                .map(|l| l.center.y + l.radii.y)
                .fold(0.0, f32::max);
            assert!((0.6..=0.8).contains(&top), "top at {top}");
            for l in &ls {
                let reach = l.center.xz().length() + l.radii.x.max(l.radii.z);
                assert!(reach <= 0.5, "lump reaches {reach} from the centre");
            }
        }
    }

    #[test]
    fn ore_shows_as_chunks_and_a_mined_rock_is_plain_stone() {
        let full = build(490, 1090, Some(pal::COAL_VEIN));
        let chunks = full.iter().filter(|(_, c)| c.r < 0.2 && c.a > 0.5).count();
        // Four to six boxes of twelve triangles each, all their faces drawn.
        assert!((48..=72).contains(&chunks), "{chunks} coal triangles");
        let spent = build(490, 1090, None);
        assert!(spent.len() < full.len());
        assert!(
            spent.iter().all(|(_, c)| c.r > 0.2 || c.a < 0.5),
            "ore left on a mined rock"
        );
        // The ore sits on the stone, above the ground and no higher than the rock.
        for (tri, c) in &full {
            if c.r < 0.2 && c.a > 0.5 {
                assert!(tri.iter().all(|v| v.y > -0.05 && v.y < 0.9));
            }
        }
    }

    #[test]
    fn stone_is_lighter_than_any_mine_floor_and_the_ore_differs_from_it() {
        use crate::render::terrain::terrain_color;
        use crate::world::Terrain;
        let lum = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        for t in [
            Terrain::CaveFloor,
            Terrain::DirtPath,
            Terrain::Grass,
            Terrain::DarkGrass,
        ] {
            assert!(
                lum(pal::ORE_STONE_SPENT) > lum(terrain_color(t)) + 0.08,
                "stone is no lighter than {t:?}"
            );
        }
        for vein in [
            pal::COPPER_VEIN,
            pal::TIN_VEIN,
            pal::IRON_VEIN,
            pal::COAL_VEIN,
        ] {
            assert!(!same(vein, pal::ORE_STONE));
            let d = (vein.r - pal::ORE_STONE.r).abs()
                + (vein.g - pal::ORE_STONE.g).abs()
                + (vein.b - pal::ORE_STONE.b).abs();
            assert!(d > 0.3, "{vein:?} is too close to the stone");
        }
    }
}
