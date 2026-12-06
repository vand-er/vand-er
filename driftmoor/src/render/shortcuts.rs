//! The marks at each end of an agility shortcut (see `driftmoor_core::shortcuts`), set on
//! the side of the tile that faces the obstacle so you can see which way it goes.

use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use driftmoor_core::shortcuts::ShortcutKind;
use macroquad::prelude::*;

/// One end of a shortcut on the tile at `p`; `dir` is the way across (+x east, +z south).
pub(crate) fn draw_shortcut(b: &mut LitBatch, kind: ShortcutKind, dir: Vec2, p: Vec3) {
    let dir = if dir == Vec2::ZERO {
        vec2(1.0, 0.0)
    } else {
        dir.normalize()
    };
    let ahead = vec3(dir.x, 0.0, dir.y);
    let side = vec3(-dir.y, 0.0, dir.x);
    // Sizes along the way across (`a`) and across it (`s`), as a box in world axes.
    let size = |a: f32, s: f32, h: f32| {
        let x = (dir.x.abs() * a + dir.y.abs() * s).max(0.02);
        let z = (dir.y.abs() * a + dir.x.abs() * s).max(0.02);
        vec3(x, h, z)
    };
    match kind {
        ShortcutKind::Climb => {
            // Worn footholds stepping up to the rock, and a knotted rope hanging down it.
            for k in 0..3 {
                let f = k as f32;
                let at = p + ahead * (0.05 + 0.15 * f) + side * (0.12 * (f - 1.0));
                b.cube(
                    at + vec3(0.0, 0.08 + 0.14 * f, 0.0),
                    size(0.2, 0.28, 0.16 + 0.28 * f),
                    pal::STONE,
                );
            }
            let rope = p + ahead * 0.44 + side * 0.18;
            b.cube(rope + vec3(0.0, 0.8, 0.0), vec3(0.04, 1.6, 0.04), pal::ROPE);
            for k in 0..4 {
                b.cube(
                    rope + vec3(0.0, 0.25 + 0.35 * k as f32, 0.0),
                    vec3(0.08, 0.06, 0.08),
                    pal::ROPE,
                );
            }
        }
        ShortcutKind::Ledge => {
            // A flat lip of rock running out from the tile's edge, scuffed pale where feet go.
            b.cube(
                p + ahead * 0.3 + vec3(0.0, 0.1, 0.0),
                size(0.45, 0.42, 0.2),
                pal::CLIFF,
            );
            b.cube(
                p + ahead * 0.3 + vec3(0.0, 0.205, 0.0),
                size(0.35, 0.18, 0.012),
                pal::STONE,
            );
            b.cube(
                p + ahead * 0.46 + side * 0.24 + vec3(0.0, 0.5, 0.0),
                vec3(0.05, 0.05, 0.05),
                pal::IRON_DARK,
            );
        }
        ShortcutKind::Squeeze => {
            // A dark crack between two pale stones on the wall side of the tile.
            let wall = p + ahead * 0.45;
            b.cube(
                wall + vec3(0.0, 0.6, 0.0),
                size(0.06, 0.22, 1.2),
                pal::CAVE_MOUTH,
            );
            for s in [-1.0, 1.0] {
                b.cube(
                    wall + side * (0.2 * s) + vec3(0.0, 0.45, 0.0),
                    size(0.12, 0.18, 0.9),
                    pal::STONE,
                );
            }
        }
    }
}
