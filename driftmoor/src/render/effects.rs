//! Draws spells, arrows and dragonfire in flight. The simulation only says where a projectile
//! starts, ends and how far along it is.

use crate::projectiles::{Projectile, ProjectileKind};
use crate::render::camera::tile_to_world_vec3;
use crate::types::TilePos;
use macroquad::prelude::*;
use std::collections::VecDeque;

pub fn draw_projectile(p: &Projectile) {
    let a = vec3(p.start_pos.x as f32 + 0.5, 1.05, p.start_pos.y as f32 + 0.5);
    let b = vec3(p.end_pos.x as f32 + 0.5, 0.95, p.end_pos.y as f32 + 0.5);
    let arc_y = (p.progress * std::f32::consts::PI).sin() * 0.45;
    let pos = a.lerp(b, p.progress.clamp(0.0, 1.0)) + vec3(0.0, arc_y, 0.0);

    match p.kind {
        ProjectileKind::FrostStorm => {
            draw_cube(
                pos,
                vec3(0.45, 0.65, 0.45),
                None,
                Color::from_rgba(120, 220, 255, 210),
            );
            draw_cube_wires(pos, vec3(0.55, 0.75, 0.55), WHITE);
        }
        ProjectileKind::CrimsonDrain => {
            draw_sphere(pos, 0.24, None, Color::from_rgba(190, 15, 30, 235));
            draw_sphere(pos, 0.34, None, Color::from_rgba(255, 40, 60, 110));
        }
        ProjectileKind::Arrow => {
            draw_cube(
                pos,
                vec3(0.10, 0.10, 0.55),
                None,
                Color::from_rgba(165, 115, 60, 255),
            );
            draw_sphere(pos + vec3(0.0, 0.0, 0.25), 0.07, None, LIGHTGRAY);
        }
        ProjectileKind::GustBolt => {
            draw_sphere(pos, 0.18, None, Color::from_rgba(225, 240, 255, 235));
            draw_sphere(pos, 0.26, None, Color::from_rgba(160, 210, 255, 110));
        }
        ProjectileKind::FlameBolt => {
            draw_sphere(pos, 0.20, None, ORANGE);
            draw_sphere(pos, 0.28, None, Color::from_rgba(255, 65, 20, 130));
        }
        ProjectileKind::Dragonfire => {
            draw_sphere(pos, 0.28, None, RED);
            draw_sphere(pos, 0.38, None, Color::from_rgba(255, 140, 0, 150));
        }
        ProjectileKind::Splash => {
            // A blue-grey puff that swells and fades on the target.
            let t = p.progress.clamp(0.0, 1.0);
            let at = b + vec3(0.0, 0.6, 0.0);
            let fade = ((1.0 - t) * 170.0) as u8;
            draw_sphere(
                at,
                0.2 + t * 0.35,
                None,
                Color::from_rgba(150, 175, 230, fade),
            );
            draw_sphere(
                at,
                0.12 + t * 0.2,
                None,
                Color::from_rgba(220, 230, 255, fade),
            );
        }
    }
}

/// The level-up firework ring above a character's head.
pub(crate) fn draw_firework(pos: Vec3) {
    for i in 0..8 {
        let ang = i as f32 * 0.785;
        let p = pos
            + vec3(
                ang.cos() * 0.55,
                1.95 + (ang * 2.0).sin() * 0.25,
                ang.sin() * 0.55,
            );
        draw_sphere(p, 0.10, None, if i % 2 == 0 { YELLOW } else { RED });
    }
}

/// A flat outline on the ground round the tile the player is walking to (it never hides
/// the feet of whoever stands there, unlike a box).
pub(crate) fn draw_path_marker(path: &VecDeque<TilePos>) {
    if let Some(&dest) = path.back() {
        let c = tile_to_world_vec3(dest) + vec3(0.0, 0.02, 0.0);
        for (h, col) in [(0.48, Color::new(0.0, 0.0, 0.0, 0.6)), (0.45, YELLOW)] {
            let corners = [
                c + vec3(-h, 0.0, -h),
                c + vec3(h, 0.0, -h),
                c + vec3(h, 0.0, h),
                c + vec3(-h, 0.0, h),
            ];
            for i in 0..4 {
                draw_line_3d(corners[i], corners[(i + 1) % 4], col);
            }
        }
    }
}
