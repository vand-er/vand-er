//! The boss arenas' moods and their scenery (`driftmoor_core::arenas`).
//!
//! Each arena has its own sky and fog: an ember-brown sky over Vyrnax's lair, near-dark in
//! the Crypts, smoky orange over the Ember Pits. The props are chunky stone and iron:
//! sarcophagi with carved lids, square pillars, iron braziers with a live fire, jagged rock
//! spires and heaps of old bones. Sarcophagi, braziers and the crypt chest turn to face
//! the middle of their arena; everything else takes its turn, size and wear from a hash of
//! its tile, so nothing moves from frame to frame but the flames.

use super::lit::LitBatch;
use super::palette as pal;
use super::seed::Seeded;
use driftmoor_core::arenas::{self, Mood, Prop};
use macroquad::prelude::*;

/// The sky and fog colour inside an arena of this mood.
pub(crate) fn sky(mood: Mood) -> Color {
    match mood {
        Mood::Volcanic => pal::ARENA_SKY_VOLCANIC,
        Mood::Tomb => pal::ARENA_SKY_TOMB,
        Mood::Crater => pal::ARENA_SKY_CRATER,
    }
}

/// The frame of a model on the tile under `p` whose +z faces the middle of its arena
/// (to the nearest quarter turn), or south when it is in none.
fn facing_centre(p: Vec3) -> Mat4 {
    let tile = driftmoor_core::types::TilePos::new(p.x.floor() as i32, p.z.floor() as i32);
    let yaw = arenas::arena_at(tile).map_or(0.0, |a| {
        let c = a.centre();
        let (dx, dz) = ((c.x - tile.x) as f32, (c.y - tile.y) as f32);
        // Snap to a quarter turn: whichever way is further.
        if dx.abs() > dz.abs() {
            dx.signum() * std::f32::consts::FRAC_PI_2
        } else if dz < 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        }
    });
    Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), p)
}

/// An arena prop on the ground at `p`; `t` (seconds) moves the brazier flames.
pub(crate) fn draw_prop(b: &mut LitBatch, prop: Prop, p: Vec3, t: f32) {
    match prop {
        Prop::Sarcophagus => sarcophagus(b, p),
        Prop::Brazier => brazier(b, p, t),
        Prop::Pillar => pillar(b, p),
        Prop::Spire => spire(b, p),
        Prop::Bones => bones(b, p),
    }
}

/// A stone coffin on a low plinth, head to the wall: a stepped lid carved with a figure
/// (a head block and folded arms), sometimes pushed a little askew, sometimes chipped.
fn sarcophagus(b: &mut LitBatch, p: Vec3) {
    // Built at a small size, then scaled up to fill most of its tile.
    let m = facing_centre(p) * Mat4::from_scale(vec3(1.18, 1.3, 1.18));
    let mut s = Seeded::at(p);
    b.cube_in(
        &m,
        vec3(0.0, 0.06, 0.0),
        vec3(0.74, 0.12, 1.0),
        pal::SARCOPHAGUS_DARK,
    );
    b.cube_in(
        &m,
        vec3(0.0, 0.36, 0.0),
        vec3(0.6, 0.48, 0.9),
        pal::SARCOPHAGUS_STONE,
    );
    // A carved band round the foot of the box.
    b.cube_in(
        &m,
        vec3(0.0, 0.2, 0.0),
        vec3(0.64, 0.08, 0.94),
        pal::SARCOPHAGUS_DARK,
    );
    // The lid: pushed off true by a hair, or by a hand's width on one in three.
    let shove = if s.int(0, 2) == 0 {
        s.range(0.06, 0.12)
    } else {
        0.0
    };
    let turn = s.range(-0.06, 0.06);
    let lid =
        m * Mat4::from_rotation_translation(Quat::from_rotation_y(turn), vec3(shove, 0.0, 0.0));
    b.cube_in(
        &lid,
        vec3(0.0, 0.65, 0.0),
        vec3(0.68, 0.1, 0.98),
        pal::SARCOPHAGUS_LID,
    );
    b.cube_in(
        &lid,
        vec3(0.0, 0.74, 0.02),
        vec3(0.46, 0.08, 0.84),
        pal::SARCOPHAGUS_LID,
    );
    // The carved sleeper: head at the wall end, arms folded on the chest, feet.
    b.cube_in(
        &lid,
        vec3(0.0, 0.84, -0.3),
        vec3(0.2, 0.14, 0.18),
        pal::SARCOPHAGUS_STONE,
    );
    b.cube_in(
        &lid,
        vec3(0.0, 0.81, -0.06),
        vec3(0.3, 0.06, 0.1),
        pal::SARCOPHAGUS_STONE,
    );
    b.cube_in(
        &lid,
        vec3(0.0, 0.8, 0.32),
        vec3(0.22, 0.05, 0.08),
        pal::SARCOPHAGUS_STONE,
    );
    // A chip knocked out of a corner on some.
    if s.int(0, 1) == 0 {
        let x = if s.int(0, 1) == 0 { -0.29 } else { 0.29 };
        b.cube_in(
            &m,
            vec3(x, 0.52, 0.4),
            vec3(0.06, 0.1, 0.12),
            pal::SARCOPHAGUS_DARK,
        );
    }
}

/// An iron fire basket on a stone foot, with glowing coals and flickering flames.
fn brazier(b: &mut LitBatch, p: Vec3, t: f32) {
    b.cylinder_sides(p, 0.3, 0.24, 0.22, pal::SARCOPHAGUS_DARK, 6);
    b.cube(
        p + vec3(0.0, 0.55, 0.0),
        vec3(0.09, 0.66, 0.09),
        pal::IRON_DARK,
    );
    // The basket: a flared bowl with four iron straps.
    b.cylinder_sides(
        p + vec3(0.0, 0.86, 0.0),
        0.16,
        0.34,
        0.24,
        pal::IRON_DARK,
        8,
    );
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        b.cube(
            p + vec3(a.cos() * 0.33, 1.08, a.sin() * 0.33),
            vec3(0.06, 0.14, 0.06),
            pal::IRON_DARK,
        );
    }
    b.cylinder_sides(
        p + vec3(0.0, 1.08, 0.0),
        0.3,
        0.26,
        0.04,
        pal::BRAZIER_COALS,
        8,
    );
    b.cylinder(p + vec3(0.0, 0.012, 0.0), 0.7, 0.7, 0.01, pal::FIRE_GLOW);
    let t = t + p.x * 1.3 + p.z * 0.7;
    for (i, (dx, dz)) in [(0.0, 0.0), (0.1, -0.08), (-0.1, 0.07)]
        .into_iter()
        .enumerate()
    {
        let k = i as f32;
        let h = (0.6 - k * 0.14) * (0.8 + 0.2 * (t * (8.0 + k * 2.5) + k * 1.9).sin());
        let base = p + vec3(dx, 1.1, dz);
        b.cone(base, 0.2 - k * 0.04, h, pal::FLAME_OUTER);
        b.cone(base, 0.11 - k * 0.02, h * 1.15, pal::FLAME_INNER);
    }
}

/// A square stone pillar with a wider foot and capital, taller than the hall walls.
fn pillar(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    b.block(p, vec3(0.8, 0.26, 0.8), pal::PILLAR_STONE_DARK);
    b.block(
        p + vec3(0.0, 0.26, 0.0),
        vec3(0.56, 2.1, 0.56),
        pal::PILLAR_STONE,
    );
    // Courses in the shaft, one a little set back.
    for k in 0..3 {
        let y = 0.75 + k as f32 * 0.6;
        let w = if s.int(0, 2) == 0 { 0.52 } else { 0.58 };
        b.cube(
            p + vec3(0.0, y, 0.0),
            vec3(w, 0.05, w),
            pal::PILLAR_STONE_DARK,
        );
    }
    b.block(
        p + vec3(0.0, 2.36, 0.0),
        vec3(0.78, 0.18, 0.78),
        pal::PILLAR_STONE_DARK,
    );
    b.block(
        p + vec3(0.0, 2.54, 0.0),
        vec3(0.9, 0.12, 0.9),
        pal::PILLAR_STONE,
    );
}

/// A spire of dark volcanic rock: three stacked lumps, each smaller and turned against the
/// last, leaning a little, with a glowing seam low down.
fn spire(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    let h = s.range(1.6, 2.4);
    let lean = vec3(s.range(-0.12, 0.12), 0.0, s.range(-0.12, 0.12));
    let mut y = 0.0;
    let mut w = s.range(0.78, 0.92);
    for k in 0..3 {
        let seg = h * [0.42, 0.34, 0.24][k];
        let turn = s.range(0.0, std::f32::consts::FRAC_PI_2);
        let at = p + lean * (y / h) + vec3(0.0, y, 0.0);
        let m = Mat4::from_rotation_translation(Quat::from_rotation_y(turn), at);
        let col = if k == 1 {
            pal::SPIRE_ROCK_LIGHT
        } else {
            pal::SPIRE_ROCK
        };
        b.cube_in(&m, vec3(0.0, seg * 0.5, 0.0), vec3(w, seg, w * 0.85), col);
        y += seg;
        w *= 0.66;
    }
    // A cap that comes to a blunt point.
    b.cylinder_sides(
        p + lean + vec3(0.0, y, 0.0),
        w * 0.55,
        0.0,
        0.3,
        pal::SPIRE_ROCK,
        4,
    );
    let m = Mat4::from_rotation_translation(Quat::from_rotation_y(s.range(0.0, 3.0)), p);
    b.cube_in(
        &m,
        vec3(0.0, 0.3, 0.39),
        vec3(0.3, 0.06, 0.04),
        pal::SPIRE_SEAM,
    );
}

/// Old bones: a skull, a couple of long bones and a rib or two, scattered by the tile hash.
fn bones(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    let m = Mat4::from_rotation_translation(Quat::from_rotation_y(s.range(0.0, 6.28)), p);
    // The skull: a cranium, a jaw and two dark sockets.
    let skull = vec3(s.range(-0.15, 0.15), 0.0, s.range(-0.15, 0.15));
    b.cube_in(
        &m,
        skull + vec3(0.0, 0.11, 0.0),
        vec3(0.2, 0.18, 0.22),
        pal::BONE,
    );
    b.cube_in(
        &m,
        skull + vec3(0.0, 0.03, 0.1),
        vec3(0.14, 0.06, 0.08),
        pal::BONE_DARK,
    );
    for x in [-0.05, 0.05] {
        b.cube_in(
            &m,
            skull + vec3(x, 0.13, 0.112),
            vec3(0.05, 0.05, 0.01),
            pal::BONE_SOCKET,
        );
    }
    for _ in 0..s.int(2, 3) {
        let a = vec3(s.range(-0.25, 0.25), 0.03, s.range(-0.25, 0.25));
        let d = vec3(s.range(-0.2, 0.2), 0.0, s.range(-0.2, 0.2));
        b.rod_in(&m, a, a + d, 0.05, pal::BONE);
        b.cube_in(&m, a + d, vec3(0.08, 0.07, 0.08), pal::BONE_DARK);
    }
    // Ribs: short curved bars, side by side.
    let r = vec3(s.range(-0.3, 0.0), 0.03, s.range(0.0, 0.3));
    for k in 0..3 {
        let o = r + vec3(k as f32 * 0.08, 0.0, 0.0);
        b.rod_in(&m, o, o + vec3(0.02, 0.06, 0.18), 0.035, pal::BONE);
    }
}

/// The Crypts' chest: a heavy iron-bound box with a rounded lid and a big lock plate,
/// facing into the hall.
pub(crate) fn draw_crypt_chest(b: &mut LitBatch, p: Vec3) {
    let m = facing_centre(p);
    b.cube_in(
        &m,
        vec3(0.0, 0.05, 0.0),
        vec3(0.96, 0.1, 0.68),
        pal::SARCOPHAGUS_DARK,
    );
    b.cube_in(
        &m,
        vec3(0.0, 0.34, 0.0),
        vec3(0.86, 0.48, 0.58),
        pal::CRYPT_CHEST,
    );
    // A rounded lid from three steps.
    for (y, h, d) in [(0.62, 0.1, 0.6), (0.71, 0.08, 0.48), (0.78, 0.06, 0.3)] {
        b.cube_in(&m, vec3(0.0, y, 0.0), vec3(0.88, h, d), pal::CRYPT_CHEST);
    }
    // Iron straps over the lid and down the front, corner caps and the lock.
    for x in [-0.3, 0.3] {
        b.cube_in(
            &m,
            vec3(x, 0.45, 0.0),
            vec3(0.07, 0.72, 0.62),
            pal::IRON_DARK,
        );
        b.cube_in(
            &m,
            vec3(x, 0.72, 0.0),
            vec3(0.07, 0.14, 0.5),
            pal::IRON_DARK,
        );
    }
    b.cube_in(&m, vec3(0.0, 0.48, 0.3), vec3(0.18, 0.2, 0.03), pal::BRASS);
    b.cube_in(
        &m,
        vec3(0.0, 0.45, 0.316),
        vec3(0.04, 0.07, 0.01),
        pal::BONE_SOCKET,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(f: impl Fn(&mut LitBatch)) -> Vec<([Vec3; 3], Color)> {
        let mut b = LitBatch::new();
        f(&mut b);
        b.triangles()
    }

    #[test]
    fn every_prop_has_a_model_that_stays_near_its_tile() {
        for prop in [
            Prop::Sarcophagus,
            Prop::Brazier,
            Prop::Pillar,
            Prop::Spire,
            Prop::Bones,
        ] {
            let p = vec3(1120.5, 0.0, 555.5);
            let t = tris(|b| draw_prop(b, prop, p, 0.0));
            assert!(!t.is_empty(), "{prop:?} has no model");
            for (v, _) in &t {
                for q in v {
                    assert!(
                        (q.x - p.x).abs() < 0.75 && (q.z - p.z).abs() < 0.75,
                        "{prop:?} spills off its tile"
                    );
                }
            }
        }
    }

    #[test]
    fn sarcophagi_lie_head_to_the_wall() {
        // On the Crypts' north row the coffin runs north-south, the long way into the hall.
        let p = vec3(1120.5, 0.0, 555.5);
        let t = tris(|b| sarcophagus(b, p));
        let (mut w, mut d) = (0.0f32, 0.0f32);
        for (v, _) in &t {
            for q in v {
                w = w.max((q.x - p.x).abs());
                d = d.max((q.z - p.z).abs());
            }
        }
        assert!(
            d > w,
            "the coffin should point into the hall (half-length {d}, half-width {w})"
        );
    }

    #[test]
    fn each_mood_has_its_own_dark_sky() {
        let skies = [sky(Mood::Volcanic), sky(Mood::Tomb), sky(Mood::Crater)];
        for (i, a) in skies.iter().enumerate() {
            assert!(
                a.r + a.g + a.b < pal::SKY.r + pal::SKY.g + pal::SKY.b,
                "darker than daylight"
            );
            for b in &skies[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
