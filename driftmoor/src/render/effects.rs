//! Draws spells, arrows and dragonfire in flight. The simulation only says where a projectile
//! starts, ends and how far along it is.

use crate::projectiles::{Projectile, ProjectileKind};
use crate::render::camera::{tile_ground, tile_to_world_vec3};
use crate::render::palette as pal;
use crate::types::TilePos;
use crate::world::World;
use macroquad::prelude::*;
use std::collections::VecDeque;

/// Where the projectile leaves its caster: a hand for spells and arrows (forward and to
/// the right of the body), the mouth for Vyrnax's dragonfire.
fn launch_point(p: &Projectile) -> Vec3 {
    let centre = vec3(p.start_pos.x as f32 + 0.5, 0.0, p.start_pos.y as f32 + 0.5);
    let target = vec3(p.end_pos.x as f32 + 0.5, 0.0, p.end_pos.y as f32 + 0.5);
    let flat = target - centre;
    let dist = flat.length();
    let dir = if dist > 0.01 { flat / dist } else { Vec3::X };
    let right = vec3(-dir.z, 0.0, dir.x);
    match p.kind {
        // Vyrnax's head is about three tiles ahead of its centre and high up.
        ProjectileKind::Dragonfire => centre + dir * (dist * 0.6).min(3.0) + vec3(0.0, 2.5, 0.0),
        _ => centre + dir * 0.35 + right * 0.18 + vec3(0.0, 1.0, 0.0),
    }
}

/// Where the projectile is and the way it is heading (along its arc), at `progress`.
/// `ground` is the height of the ground at its start and end tiles.
pub(crate) fn flight(p: &Projectile, ground: (f32, f32)) -> (Vec3, Vec3) {
    let a = launch_point(p) + vec3(0.0, ground.0, 0.0);
    let b = vec3(
        p.end_pos.x as f32 + 0.5,
        0.95 + ground.1,
        p.end_pos.y as f32 + 0.5,
    );
    let t = p.progress.clamp(0.0, 1.0);
    let pi = std::f32::consts::PI;
    let pos = a.lerp(b, t) + vec3(0.0, (t * pi).sin() * ARC, 0.0);
    let vel = (b - a) + vec3(0.0, (t * pi).cos() * pi * ARC, 0.0);
    (pos, vel.normalize_or_zero())
}

/// How high a projectile's arc rises at its middle.
const ARC: f32 = 0.45;

/// A row of small cubes from `from` along `dir`, so a shaft can point any way.
fn shaft(from: Vec3, dir: Vec3, len: f32, size: f32, col: Color) {
    let n = (len / (size * 0.7)).ceil() as i32;
    for i in 0..=n {
        let at = from + dir * (len * i as f32 / n as f32);
        draw_cube(at, Vec3::splat(size), None, col);
    }
}

pub fn draw_projectile(world: &World, p: &Projectile) {
    let ground = (
        tile_ground(world, p.start_pos).y,
        tile_ground(world, p.end_pos).y,
    );
    let (pos, dir) = flight(p, ground);
    let b = vec3(
        p.end_pos.x as f32 + 0.5,
        0.95 + ground.1,
        p.end_pos.y as f32 + 0.5,
    );
    let t = p.progress.clamp(0.0, 1.0);
    match p.kind {
        ProjectileKind::FrostStorm => {
            // Ice shards turning about the bolt's path.
            draw_sphere(pos, 0.16, None, pal::FX_FROST_CORE);
            let spin = t * 9.0;
            for k in 0..5 {
                let ang = spin + k as f32 * 1.2566;
                let off = vec3(ang.cos() * 0.26, ang.sin() * 0.26, 0.0);
                let off = vec3(off.x * dir.z, off.y, -off.x * dir.x);
                shaft(pos + off - dir * 0.12, dir, 0.28, 0.07, pal::FX_FROST_SHARD);
            }
        }
        ProjectileKind::CrimsonDrain => {
            draw_sphere(pos, 0.24, None, pal::FX_CRIMSON_CORE);
            draw_sphere(pos, 0.34, None, pal::FX_CRIMSON_HALO);
        }
        ProjectileKind::Arrow => {
            // The shaft points the way the arrow flies: head in front, fletching behind.
            let tail = pos - dir * 0.28;
            shaft(tail, dir, 0.52, 0.05, pal::FX_ARROW_SHAFT);
            draw_cube(pos + dir * 0.27, Vec3::splat(0.08), None, pal::FX_ARROWHEAD);
            draw_cube(tail, vec3(0.1, 0.1, 0.1), None, pal::FX_FLETCHING);
        }
        ProjectileKind::GustBolt => {
            draw_sphere(pos, 0.18, None, pal::FX_GUST_CORE);
            draw_sphere(pos, 0.26, None, pal::FX_GUST_HALO);
        }
        ProjectileKind::FlameBolt => {
            draw_sphere(pos, 0.20, None, pal::FX_FLAME_BOLT);
            draw_sphere(pos, 0.28, None, pal::FX_FLAME_HALO);
        }
        ProjectileKind::Dragonfire => {
            draw_sphere(pos, 0.28, None, pal::FX_DRAGONFIRE);
            draw_sphere(pos, 0.38, None, pal::FX_DRAGONFIRE_HALO);
        }
        ProjectileKind::Splash => {
            // A blue-grey puff that swells and fades on the target.
            let at = b + vec3(0.0, 0.6, 0.0);
            let fade = ((1.0 - t) * 170.0) as u8;
            draw_sphere(
                at,
                0.2 + t * 0.35,
                None,
                Color {
                    a: fade as f32 / 255.0,
                    ..pal::FX_SPLASH_OUTER
                },
            );
            draw_sphere(
                at,
                0.12 + t * 0.2,
                None,
                Color {
                    a: fade as f32 / 255.0,
                    ..pal::FX_SPLASH_INNER
                },
            );
        }
    }
    // Spells burst in a small puff as they arrive.
    let spell = !matches!(p.kind, ProjectileKind::Arrow | ProjectileKind::Splash);
    if spell && t > 0.85 {
        let k = (t - 0.85) / 0.15;
        draw_sphere(
            b,
            0.15 + k * 0.35,
            None,
            Color {
                a: ((1.0 - k) * 140.0) as u8 as f32 / 255.0,
                ..pal::FX_SPELL_BURST
            },
        );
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
        draw_sphere(
            p,
            0.10,
            None,
            if i % 2 == 0 {
                pal::FX_SPARK_GOLD
            } else {
                pal::FX_SPARK_RED
            },
        );
    }
}

/// A flat outline on the ground round a tile, with a dark rim so it reads on any ground (it
/// never hides the feet of whoever stands there, unlike a box).
pub(crate) fn draw_tile_outline(world: &World, tile: TilePos, col: Color) {
    let c = tile_to_world_vec3(tile);
    // The ground is straight along each side of a tile, so the corners are enough.
    let lift = |x: f32, z: f32| vec3(x, world.surface_at(x, z) + 0.02, z);
    for (h, col) in [(0.48, pal::FX_PATH_MARKER_EDGE), (0.45, col)] {
        let corners = [
            lift(c.x - h, c.z - h),
            lift(c.x + h, c.z - h),
            lift(c.x + h, c.z + h),
            lift(c.x - h, c.z + h),
        ];
        for i in 0..4 {
            draw_line_3d(corners[i], corners[(i + 1) % 4], col);
        }
    }
}

/// The tile indicators: the destination of the walk (always, in its chosen colour), and
/// the optional Hovered tile and True tile outlines.
/// https://github.com/runelite/runelite/wiki/Tile-Indicators
pub(crate) fn draw_tile_indicators(
    world: &World,
    path: &VecDeque<TilePos>,
    display: &driftmoor_core::settings::Display,
    hovered: Option<TilePos>,
    true_tile: TilePos,
) {
    if display.hovered_tile
        && let Some(t) = hovered
    {
        draw_tile_outline(world, t, pal::FX_HOVERED_TILE);
    }
    if display.true_tile {
        draw_tile_outline(world, true_tile, pal::FX_TRUE_TILE);
    }
    if let Some(&dest) = path.back() {
        draw_tile_outline(world, dest, pal::tile_colour(display.destination_colour));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(kind: ProjectileKind, progress: f32) -> Projectile {
        let mut p = Projectile::new(kind, TilePos { x: 10, y: 10 }, TilePos { x: 16, y: 10 });
        p.progress = progress;
        p
    }

    #[test]
    fn projectiles_leave_the_hand_or_mouth_and_face_their_flight() {
        let (start, dir) = flight(&shot(ProjectileKind::Arrow, 0.0), (0.0, 0.0));
        assert!(
            start.x > 10.5 && start.y > 0.8,
            "an arrow leaves the hand, ahead of the body"
        );
        assert!(
            dir.x > 0.8 && dir.y > 0.0,
            "it points at the target, climbing"
        );
        let (_, dir) = flight(&shot(ProjectileKind::Arrow, 0.9), (0.0, 0.0));
        assert!(dir.x > 0.5 && dir.y < 0.0, "and dips as it lands");
        let (fire, _) = flight(&shot(ProjectileKind::Dragonfire, 0.0), (0.0, 0.0));
        assert!(
            fire.x > 13.0 && fire.y > 2.0,
            "dragonfire leaves Vyrnax's mouth"
        );
    }
}
