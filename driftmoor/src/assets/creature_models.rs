//! 3D bodies for the creature table's shapes, added to a lit batch whose frame is already
//! placed at the creature's feet and turned so +x is "forward". Humanoid shapes
//! return false so the regular character model is drawn instead.

use crate::creatures::Shape;
use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use macroquad::prelude::*;

pub(crate) fn darker(c: Color, k: f32) -> Color {
    // palette: computed (a shade of a palette colour)
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

/// How tall a shape stands at scale 1, from its feet to the top of the model. Humanoid
/// shapes use the person model's height.
pub fn shape_height(shape: Shape) -> f32 {
    match shape {
        Shape::Humanoid | Shape::Giant | Shape::Skeleton => crate::render::actors::PERSON_HEIGHT,
        Shape::Ghost => 1.95,
        Shape::Quadruped => 1.1,
        Shape::Bear => 1.5,
        Shape::Dragon => 1.95,
        Shape::Spider => 0.7,
        Shape::Scorpion => 1.05,
        Shape::Crab => 0.5,
        Shape::Serpent => 0.95,
        Shape::Blob => 1.3,
        Shape::Bird => 0.95,
        Shape::Bat => 1.5,
        Shape::Insect => 0.7,
        Shape::Demon => 2.1,
    }
}

/// Adds the body for `shape` to `b`, whose frame is the creature's. Returns false for
/// humanoid shapes, which use the character model instead.
pub fn draw_shape(b: &mut LitBatch, shape: Shape, body: Color, head: Color, s: f32) -> bool {
    let leg = |b: &mut LitBatch, x: f32, z: f32, h: f32, w: f32, c: Color| {
        b.cube(vec3(x, h * 0.5, z), vec3(w, h, w), c)
    };
    match shape {
        Shape::Humanoid | Shape::Giant | Shape::Skeleton => false,
        Shape::Ghost => {
            let mist = Color { a: 0.55, ..body };
            b.cube(vec3(0.0, 1.0, 0.0) * s, vec3(0.5, 1.1, 0.6) * s, mist);
            b.cube(
                vec3(0.0, 1.75, 0.0) * s,
                vec3(0.38, 0.38, 0.38) * s,
                Color { a: 0.7, ..head },
            );
            b.cube(vec3(0.2, 1.8, 0.09) * s, vec3(0.03, 0.06, 0.06) * s, BLACK);
            b.cube(vec3(0.2, 1.8, -0.09) * s, vec3(0.03, 0.06, 0.06) * s, BLACK);
            b.cube(
                vec3(0.0, 0.45, 0.0) * s,
                vec3(0.6, 0.12, 0.7) * s,
                Color { a: 0.3, ..body },
            );
            true
        }
        Shape::Quadruped | Shape::Bear => {
            let bulk = if shape == Shape::Bear { 1.35 } else { 1.0 };
            b.cube(
                vec3(0.0, 0.65, 0.0) * s,
                vec3(1.0 * bulk, 0.45 * bulk, 0.45 * bulk) * s,
                body,
            );
            b.cube(
                vec3(0.6 * bulk, 0.85, 0.0) * s,
                vec3(0.35, 0.32, 0.3) * bulk * s,
                head,
            );
            b.cube(
                vec3(0.82 * bulk, 0.8, 0.0) * s,
                vec3(0.16, 0.14, 0.16) * bulk * s,
                darker(head, 0.8),
            );
            for z in [0.1, -0.1] {
                b.cube(
                    vec3(0.6 * bulk, 1.05 * bulk, z * bulk) * s,
                    vec3(0.06, 0.12, 0.06) * s,
                    body,
                );
            }
            if shape == Shape::Quadruped {
                b.cube(vec3(-0.6, 0.75, 0.0) * s, vec3(0.35, 0.07, 0.07) * s, body);
            }
            for (x, z) in [(0.32, 0.15), (0.32, -0.15), (-0.32, 0.15), (-0.32, -0.15)] {
                leg(
                    b,
                    x * bulk * s,
                    z * bulk * s,
                    0.45 * s,
                    0.12 * bulk * s,
                    darker(body, 0.85),
                );
            }
            true
        }
        Shape::Dragon => {
            b.cube(vec3(0.0, 1.0, 0.0) * s, vec3(1.9, 0.9, 1.0) * s, body);
            b.cube(vec3(1.15, 1.45, 0.0) * s, vec3(0.6, 0.35, 0.35) * s, body);
            b.cube(vec3(1.55, 1.6, 0.0) * s, vec3(0.6, 0.45, 0.5) * s, head);
            b.cube(
                vec3(1.85, 1.75, 0.15) * s,
                vec3(0.08, 0.08, 0.08) * s,
                pal::EYE_AMBER,
            );
            b.cube(
                vec3(1.85, 1.75, -0.15) * s,
                vec3(0.08, 0.08, 0.08) * s,
                pal::EYE_AMBER,
            );
            b.cube(vec3(-1.4, 0.8, 0.0) * s, vec3(1.2, 0.3, 0.3) * s, body);
            for z in [1.0, -1.0] {
                b.cube(
                    vec3(0.0, 1.6, 0.9 * z) * s,
                    vec3(1.4, 0.08, 1.2) * s,
                    darker(head, 0.85),
                );
            }
            for (x, z) in [(0.6, 0.35), (0.6, -0.35), (-0.6, 0.35), (-0.6, -0.35)] {
                leg(b, x * s, z * s, 0.6 * s, 0.25 * s, darker(body, 0.85));
            }
            true
        }
        Shape::Spider => {
            b.cube(vec3(-0.25, 0.45, 0.0) * s, vec3(0.6, 0.45, 0.55) * s, body);
            b.cube(vec3(0.25, 0.4, 0.0) * s, vec3(0.32, 0.3, 0.32) * s, head);
            b.cube(
                vec3(0.42, 0.45, 0.08) * s,
                vec3(0.04, 0.05, 0.05) * s,
                pal::EYE_RED,
            );
            b.cube(
                vec3(0.42, 0.45, -0.08) * s,
                vec3(0.04, 0.05, 0.05) * s,
                pal::EYE_RED,
            );
            for i in 0..4 {
                let x = 0.25 - i as f32 * 0.18;
                for z in [1.0f32, -1.0] {
                    b.cube(
                        vec3(x, 0.4, 0.35 * z) * s,
                        vec3(0.06, 0.06, 0.45) * s,
                        darker(body, 0.7),
                    );
                    b.cube(
                        vec3(x, 0.2, 0.58 * z) * s,
                        vec3(0.06, 0.4, 0.06) * s,
                        darker(body, 0.7),
                    );
                }
            }
            true
        }
        Shape::Scorpion | Shape::Crab => {
            b.cube(vec3(0.0, 0.3, 0.0) * s, vec3(0.8, 0.3, 0.6) * s, body);
            b.cube(vec3(0.45, 0.32, 0.0) * s, vec3(0.2, 0.2, 0.3) * s, head);
            for z in [1.0f32, -1.0] {
                b.cube(
                    vec3(0.62, 0.32, 0.3 * z) * s,
                    vec3(0.35, 0.12, 0.12) * s,
                    darker(body, 0.85),
                );
                b.cube(
                    vec3(0.82, 0.32, 0.36 * z) * s,
                    vec3(0.16, 0.18, 0.2) * s,
                    head,
                );
                for i in 0..3 {
                    b.cube(
                        vec3(0.2 - i as f32 * 0.22, 0.15, 0.38 * z) * s,
                        vec3(0.06, 0.3, 0.2) * s,
                        darker(body, 0.7),
                    );
                }
            }
            if shape == Shape::Scorpion {
                b.cube(vec3(-0.5, 0.45, 0.0) * s, vec3(0.35, 0.15, 0.15) * s, body);
                b.cube(vec3(-0.65, 0.75, 0.0) * s, vec3(0.14, 0.5, 0.14) * s, body);
                b.cube(vec3(-0.5, 1.0, 0.0) * s, vec3(0.25, 0.1, 0.1) * s, head);
            }
            true
        }
        Shape::Serpent => {
            for i in 0..6 {
                let x = 0.6 - i as f32 * 0.28;
                let z = ((i as f32) * 1.3).sin() * 0.18;
                b.cube(
                    vec3(x, 0.18, z) * s,
                    vec3(0.3, 0.3, 0.3) * s,
                    if i % 2 == 0 { body } else { darker(body, 0.85) },
                );
            }
            b.cube(vec3(0.85, 0.5, 0.0) * s, vec3(0.2, 0.55, 0.22) * s, body);
            b.cube(vec3(1.0, 0.82, 0.0) * s, vec3(0.32, 0.2, 0.28) * s, head);
            b.cube(
                vec3(1.12, 0.88, 0.09) * s,
                vec3(0.04, 0.05, 0.05) * s,
                pal::EYE_AMBER,
            );
            b.cube(
                vec3(1.12, 0.88, -0.09) * s,
                vec3(0.04, 0.05, 0.05) * s,
                pal::EYE_AMBER,
            );
            true
        }
        Shape::Blob => {
            b.cube(vec3(0.0, 0.55, 0.0) * s, vec3(1.0, 0.95, 1.0) * s, body);
            b.cube(vec3(0.0, 1.15, 0.0) * s, vec3(0.7, 0.3, 0.7) * s, head);
            b.cube(vec3(0.5, 0.8, 0.15) * s, vec3(0.05, 0.12, 0.12) * s, BLACK);
            b.cube(vec3(0.5, 0.8, -0.15) * s, vec3(0.05, 0.12, 0.12) * s, BLACK);
            b.cube(
                vec3(0.5, 0.45, 0.0) * s,
                vec3(0.05, 0.1, 0.4) * s,
                darker(body, 0.5),
            );
            true
        }
        Shape::Bird => {
            b.cube(vec3(0.0, 0.55, 0.0) * s, vec3(0.55, 0.4, 0.35) * s, body);
            b.cube(vec3(0.3, 0.85, 0.0) * s, vec3(0.22, 0.22, 0.2) * s, head);
            b.cube(
                vec3(0.45, 0.83, 0.0) * s,
                vec3(0.12, 0.06, 0.06) * s,
                pal::BEAK,
            );
            for z in [1.0f32, -1.0] {
                b.cube(
                    vec3(-0.05, 0.62, 0.3 * z) * s,
                    vec3(0.4, 0.06, 0.3) * s,
                    darker(body, 0.85),
                );
            }
            leg(b, 0.05 * s, 0.08 * s, 0.35 * s, 0.05 * s, pal::BEAK);
            leg(b, 0.05 * s, -0.08 * s, 0.35 * s, 0.05 * s, pal::BEAK);
            true
        }
        Shape::Bat => {
            b.cube(vec3(0.0, 1.2, 0.0) * s, vec3(0.3, 0.3, 0.25) * s, body);
            b.cube(vec3(0.15, 1.4, 0.0) * s, vec3(0.18, 0.16, 0.18) * s, head);
            for z in [1.0f32, -1.0] {
                b.cube(
                    vec3(0.0, 1.25, 0.4 * z) * s,
                    vec3(0.35, 0.04, 0.55) * s,
                    darker(body, 0.8),
                );
            }
            true
        }
        Shape::Insect => {
            b.cube(vec3(-0.3, 0.45, 0.0) * s, vec3(0.6, 0.4, 0.5) * s, body);
            b.cube(
                vec3(0.1, 0.5, 0.0) * s,
                vec3(0.3, 0.32, 0.35) * s,
                darker(body, 0.9),
            );
            b.cube(vec3(0.38, 0.55, 0.0) * s, vec3(0.28, 0.26, 0.3) * s, head);
            for z in [1.0f32, -1.0] {
                b.cube(
                    vec3(0.55, 0.62, 0.12 * z) * s,
                    vec3(0.3, 0.04, 0.04) * s,
                    darker(head, 0.7),
                );
                for i in 0..3 {
                    b.cube(
                        vec3(0.15 - i as f32 * 0.2, 0.22, 0.3 * z) * s,
                        vec3(0.05, 0.45, 0.05) * s,
                        darker(body, 0.7),
                    );
                }
            }
            true
        }
        Shape::Demon => {
            b.cube(vec3(0.0, 1.1, 0.0) * s, vec3(0.55, 0.8, 0.75) * s, body);
            b.cube(vec3(0.05, 1.75, 0.0) * s, vec3(0.38, 0.38, 0.38) * s, head);
            for z in [1.0f32, -1.0] {
                b.cube(
                    vec3(0.05, 2.0, 0.15 * z) * s,
                    vec3(0.08, 0.25, 0.06) * s,
                    darker(head, 0.5),
                );
                b.cube(
                    vec3(-0.25, 1.4, 0.65 * z) * s,
                    vec3(0.5, 0.05, 0.7) * s,
                    darker(body, 0.6),
                );
                b.cube(vec3(0.0, 1.1, 0.48 * z) * s, vec3(0.2, 0.7, 0.2) * s, body);
                b.cube(
                    vec3(0.0, 0.35, 0.18 * z) * s,
                    vec3(0.24, 0.7, 0.24) * s,
                    darker(body, 0.85),
                );
            }
            b.cube(
                vec3(0.24, 1.8, 0.09) * s,
                vec3(0.03, 0.05, 0.05) * s,
                pal::EYE_AMBER,
            );
            b.cube(
                vec3(0.24, 1.8, -0.09) * s,
                vec3(0.03, 0.05, 0.05) * s,
                pal::EYE_AMBER,
            );
            true
        }
    }
}
