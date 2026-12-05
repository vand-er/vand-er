//! Characters and creatures: creature models, NPC weapons, hitsplats and names.

use crate::assets;
use crate::combat::NpcKind;
use crate::creatures;
use crate::render::camera::world_to_screen;
use crate::types::HitSplat;
use crate::ui::in_game_view;
use macroquad::prelude::*;

/// The weapon a humanoid NPC carries (None = fights with its fists).
pub(crate) fn npc_weapon(kind: NpcKind) -> Option<(assets::anim::WeaponShape, Color)> {
    use assets::anim::WeaponShape as W;
    let iron = Color::from_rgba(150, 150, 158, 255);
    match kind {
        NpcKind::Guard => Some((W::Sword, iron)),
        NpcKind::Raider => Some((W::Scimitar, iron)),
        NpcKind::WarlordGrukk => Some((W::Greatsword, Color::from_rgba(120, 30, 30, 255))),
        NpcKind::Morvane => Some((W::Greataxe, Color::from_rgba(90, 70, 110, 255))),
        NpcKind::Ulrich => Some((W::Flail, Color::from_rgba(110, 110, 120, 255))),
        NpcKind::Kessa => Some((W::Spear, iron)),
        NpcKind::Creature(cr) => match cr.def().shape {
            creatures::Shape::Skeleton => Some((W::Sword, Color::from_rgba(200, 195, 180, 255))),
            creatures::Shape::Giant => Some((W::Club, Color::from_rgba(110, 80, 50, 255))),
            _ => None,
        },
        _ => None,
    }
}
/// Non-humanoid models (animals, frogs, the dragon), drawn in the frame `model`
/// (feet at the origin, +x forward). Returns false for humanoids.
pub(crate) fn draw_creature_3d(
    kind: NpcKind,
    model: Mat4,
    body: Color,
    head: Color,
    scale: f32,
) -> bool {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.push_model_matrix(model);
    let leg = |x: f32, z: f32, h: f32, w: f32, c: Color| {
        draw_cube(vec3(x, h * 0.5, z), vec3(w, h, w), None, c);
    };
    let handled = match kind {
        NpcKind::Cow => {
            let patch = Color::from_rgba(40, 35, 30, 255);
            draw_cube(vec3(0.0, 0.72, 0.0), vec3(1.15, 0.55, 0.6), None, body);
            draw_cube(vec3(0.15, 0.73, 0.0), vec3(0.35, 0.56, 0.61), None, patch);
            draw_cube(vec3(0.72, 0.85, 0.0), vec3(0.36, 0.36, 0.36), None, body);
            draw_cube(
                vec3(0.92, 0.78, 0.0),
                vec3(0.08, 0.18, 0.26),
                None,
                Color::from_rgba(230, 170, 170, 255),
            );
            draw_cube(
                vec3(0.7, 1.08, 0.14),
                vec3(0.06, 0.12, 0.06),
                None,
                LIGHTGRAY,
            );
            draw_cube(
                vec3(0.7, 1.08, -0.14),
                vec3(0.06, 0.12, 0.06),
                None,
                LIGHTGRAY,
            );
            for (x, z) in [(0.42, 0.2), (0.42, -0.2), (-0.42, 0.2), (-0.42, -0.2)] {
                leg(x, z, 0.46, 0.14, body);
            }
            true
        }
        NpcKind::Chicken | NpcKind::RabidRooster => {
            let s = if kind == NpcKind::RabidRooster {
                1.8
            } else {
                1.0
            };
            draw_cube(
                vec3(0.0, 0.32, 0.0) * s,
                vec3(0.38, 0.28, 0.26) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.2, 0.52, 0.0) * s,
                vec3(0.16, 0.18, 0.16) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.21, 0.64, 0.0) * s,
                vec3(0.1, 0.07, 0.05) * s,
                None,
                head,
            );
            draw_cube(
                vec3(0.3, 0.5, 0.0) * s,
                vec3(0.07, 0.04, 0.05) * s,
                None,
                ORANGE,
            );
            draw_cube(
                vec3(-0.22, 0.42, 0.0) * s,
                vec3(0.1, 0.18, 0.18) * s,
                None,
                body,
            );
            leg(0.04 * s, 0.07 * s, 0.18 * s, 0.03 * s, ORANGE);
            leg(0.04 * s, -0.07 * s, 0.18 * s, 0.03 * s, ORANGE);
            true
        }
        NpcKind::GiantFrog => {
            draw_cube(vec3(0.0, 0.3, 0.0), vec3(0.8, 0.45, 0.7), None, body);
            draw_cube(vec3(0.38, 0.5, 0.0), vec3(0.3, 0.3, 0.55), None, body);
            draw_sphere(vec3(0.45, 0.68, 0.18), 0.09, None, YELLOW);
            draw_sphere(vec3(0.45, 0.68, -0.18), 0.09, None, YELLOW);
            for z in [0.38, -0.38] {
                draw_cube(vec3(-0.25, 0.15, z), vec3(0.45, 0.22, 0.18), None, body);
                draw_cube(vec3(0.25, 0.1, z * 0.8), vec3(0.14, 0.2, 0.12), None, body);
            }
            true
        }
        NpcKind::Sheep => {
            let wool = Color::from_rgba(238, 236, 228, 255);
            let face = Color::from_rgba(60, 55, 50, 255);
            draw_cube(vec3(0.0, 0.62, 0.0), vec3(0.95, 0.55, 0.62), None, wool);
            draw_cube(vec3(0.0, 0.92, 0.0), vec3(0.8, 0.12, 0.5), None, wool);
            draw_cube(vec3(0.58, 0.82, 0.0), vec3(0.3, 0.3, 0.28), None, face);
            draw_cube(vec3(0.5, 0.95, 0.0), vec3(0.18, 0.16, 0.36), None, wool);
            for (x, z) in [(0.3, 0.18), (0.3, -0.18), (-0.3, 0.18), (-0.3, -0.18)] {
                leg(x, z, 0.38, 0.11, face);
            }
            true
        }
        NpcKind::CinderHound => {
            let ember = Color::from_rgba(255, 120, 30, 255);
            draw_cube(vec3(0.0, 0.6, 0.0), vec3(0.95, 0.38, 0.38), None, body);
            draw_cube(vec3(0.55, 0.78, 0.0), vec3(0.34, 0.3, 0.3), None, body);
            draw_cube(vec3(0.76, 0.72, 0.0), vec3(0.16, 0.14, 0.18), None, head);
            draw_cube(vec3(-0.58, 0.72, 0.0), vec3(0.3, 0.08, 0.08), None, ember);
            for z in [0.09, -0.09] {
                draw_cube(vec3(0.6, 0.98, z), vec3(0.06, 0.14, 0.05), None, body);
                draw_cube(
                    vec3(0.71, 0.82, z * 0.9),
                    vec3(0.03, 0.04, 0.03),
                    None,
                    ember,
                );
            }
            for (x, z) in [(0.32, 0.13), (0.32, -0.13), (-0.32, 0.13), (-0.32, -0.13)] {
                leg(x, z, 0.42, 0.11, body);
            }
            true
        }
        NpcKind::MagmaGolem | NpcKind::Magmaw => {
            let s = if kind == NpcKind::Magmaw { 1.6 } else { 1.0 };
            let lava = Color::from_rgba(255, 130, 30, 255);
            draw_cube(vec3(0.0, 1.1, 0.0) * s, vec3(0.8, 0.9, 1.0) * s, None, body);
            draw_cube(
                vec3(0.05, 1.2, 0.0) * s,
                vec3(0.82, 0.12, 0.6) * s,
                None,
                lava,
            );
            draw_cube(
                vec3(0.15, 1.75, 0.0) * s,
                vec3(0.45, 0.4, 0.45) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.38, 1.78, 0.1) * s,
                vec3(0.04, 0.06, 0.06) * s,
                None,
                lava,
            );
            draw_cube(
                vec3(0.38, 1.78, -0.1) * s,
                vec3(0.04, 0.06, 0.06) * s,
                None,
                lava,
            );
            for z in [0.62, -0.62] {
                draw_cube(vec3(0.1, 1.0, z) * s, vec3(0.32, 0.9, 0.3) * s, None, body);
                draw_cube(vec3(0.1, 0.5, z) * s, vec3(0.36, 0.2, 0.34) * s, None, lava);
            }
            for z in [0.25, -0.25] {
                draw_cube(
                    vec3(0.0, 0.33, z) * s,
                    vec3(0.34, 0.66, 0.32) * s,
                    None,
                    body,
                );
            }
            true
        }
        NpcKind::Vyrnax => {
            let s = scale;
            draw_cube(vec3(0.0, 1.0, 0.0) * s, vec3(1.9, 0.9, 1.0) * s, None, body);
            draw_cube(
                vec3(1.15, 1.45, 0.0) * s,
                vec3(0.6, 0.35, 0.35) * s,
                None,
                body,
            );
            draw_cube(
                vec3(1.55, 1.6, 0.0) * s,
                vec3(0.6, 0.45, 0.5) * s,
                None,
                head,
            );
            draw_cube(
                vec3(-1.4, 0.8, 0.0) * s,
                vec3(1.2, 0.3, 0.3) * s,
                None,
                body,
            );
            for z in [1.0, -1.0] {
                draw_cube(
                    vec3(0.0, 1.6, 0.9 * z) * s,
                    vec3(1.4, 0.08, 1.2) * s,
                    None,
                    head,
                );
            }
            for (x, z) in [(0.6, 0.35), (0.6, -0.35), (-0.6, 0.35), (-0.6, -0.35)] {
                leg(x * s, z * s, 0.6 * s, 0.25 * s, body);
            }
            true
        }
        NpcKind::Creature(cr) => {
            crate::assets::creature_models::draw_shape(cr.def().shape, body, head, scale)
        }
        _ => false,
    };
    gl.pop_model_matrix();
    handled
}

pub(crate) fn draw_hitsplats_and_name(
    cam: &Camera3D,
    world_pos: Vec3,
    label: Option<(&str, Color)>,
    overhead: Option<&str>,
    hitsplats: &[HitSplat],
    hp_ratio: Option<f32>,
) {
    let Some(screen_head) = world_to_screen(cam, world_pos + vec3(0.0, 1.85, 0.0)) else {
        return;
    };
    let sx = screen_head.x;
    let sy = screen_head.y;
    if !in_game_view(sx, sy) {
        return;
    }
    if let Some(ratio) = hp_ratio {
        let bw = 38.0;
        draw_rectangle(sx - bw * 0.5, sy - 10.0, bw, 5.0, RED);
        draw_rectangle(
            sx - bw * 0.5,
            sy - 10.0,
            bw * ratio.clamp(0.0, 1.0),
            5.0,
            GREEN,
        );
    }
    if let Some((name, col)) = label {
        let tw = measure_text(name, None, 14, 1.0).width;
        draw_text(name, sx - tw * 0.5, sy - 14.0, 14.0, col);
    }
    if let Some(chat) = overhead {
        let tw = measure_text(chat, None, 16, 1.0).width;
        draw_text(chat, sx - tw * 0.5, sy - 30.0, 16.0, YELLOW);
    }
    for (i, splat) in hitsplats.iter().enumerate() {
        let hy = sy + 18.0 + i as f32 * 22.0;
        let col = if splat.damage == 0 {
            Color::from_rgba(30, 80, 195, 255)
        } else {
            Color::from_rgba(195, 25, 25, 255)
        };
        draw_circle(sx, hy, 11.0, col);
        draw_text(
            &format!("{}", splat.damage),
            sx - 4.0,
            hy + 4.0,
            15.0,
            WHITE,
        );
    }
}
