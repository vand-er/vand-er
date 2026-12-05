//! The ground: a tile grid coloured by terrain, with walls, rocks, fences and wheat raised.

use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{Terrain, World};
use macroquad::prelude::*;

/// Draws every tile within `view_r` of `around`.
pub(crate) fn draw_terrain(world: &World, around: TilePos, view_r: i32) {
    let min_x = (around.x - view_r).max(0);
    let max_x = (around.x + view_r).min(MAP_WIDTH - 1);
    let min_y = (around.y - view_r).max(0);
    let max_y = (around.y + view_r).min(MAP_HEIGHT - 1);
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            let pos = TilePos::new(tx, ty);
            // A dungeon shows only itself, surrounded by darkness.
            if crate::worldgen::same_area(pos, around) {
                draw_tile(world, pos);
            }
        }
    }
}

/// A tile's colour; `checker` lightens every other tile a little.
fn terrain_color(terrain: Terrain, checker: f32) -> Color {
    match terrain {
        Terrain::Grass => Color::new(0.24 + checker, 0.44 + checker, 0.17, 1.0),
        Terrain::DirtPath => Color::new(0.48 + checker, 0.39 + checker, 0.27, 1.0),
        Terrain::StoneFloor => Color::new(0.45 + checker, 0.45 + checker, 0.47, 1.0),
        Terrain::Water => Color::new(0.14, 0.34 + checker, 0.62, 1.0),
        Terrain::Sand => Color::new(0.76, 0.70, 0.46, 1.0),
        Terrain::Bridge => Color::new(0.42, 0.27, 0.15, 1.0),
        Terrain::CastleWall => Color::new(0.36, 0.35, 0.34, 1.0),
        Terrain::BlightAsh => Color::new(0.22 + checker, 0.20 + checker, 0.19, 1.0),
        Terrain::BlightDitch => Color::new(0.68, 0.24, 0.10, 1.0),
        Terrain::DarkGrass => Color::new(0.16 + checker, 0.33 + checker, 0.13, 1.0),
        Terrain::Swamp => Color::new(0.26 + checker, 0.31 + checker, 0.19, 1.0),
        Terrain::Wheat => Color::new(0.78 + checker, 0.66 + checker, 0.30, 1.0),
        Terrain::WoodFloor => Color::new(0.46 + checker, 0.31 + checker, 0.18, 1.0),
        Terrain::Rock => Color::new(0.42, 0.39, 0.35, 1.0),
        Terrain::HouseWall => Color::new(0.86, 0.80, 0.66, 1.0),
        Terrain::Fence => Color::new(0.45, 0.30, 0.16, 1.0),
        Terrain::Snow => Color::new(0.88 + checker, 0.90 + checker, 0.93, 1.0),
        Terrain::Lava => Color::new(0.95, 0.38 + checker * 3.0, 0.08, 1.0),
        Terrain::CaveFloor => Color::new(0.27 + checker, 0.24 + checker, 0.21, 1.0),
        Terrain::CaveWall => Color::new(0.20, 0.18, 0.17, 1.0),
    }
}

/// A solid block standing on the tile, with its edges outlined.
fn block(center: Vec3, size: Vec3, col: Color, edge: Color) {
    let mid = center + vec3(0.0, size.y / 2.0, 0.0);
    draw_cube(mid, size, None, col);
    draw_cube_wires(mid, size, edge);
}

fn draw_tile(world: &World, pos: TilePos) {
    let (tx, ty) = (pos.x, pos.y);
    let terrain = world.get_terrain(pos);
    let checker = if (tx + ty) % 2 == 0 { 0.0 } else { 0.03 };
    let col = terrain_color(terrain, checker);
    let center = vec3(tx as f32 + 0.5, 0.0, ty as f32 + 0.5);
    let ground = |c: Color| draw_plane(center, vec2(0.5, 0.5), None, c);
    match terrain {
        Terrain::CaveWall => {
            // Only draw cave walls that face open floor (the rest is solid rock).
            let open = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                world.get_terrain(TilePos::new(tx + dx, ty + dy)) != Terrain::CaveWall
            });
            if open {
                let h = 1.8 + ((tx * 5 + ty * 3) % 4) as f32 * 0.2;
                block(
                    center,
                    vec3(1.0, h, 1.0),
                    col,
                    Color::new(0.12, 0.11, 0.1, 1.0),
                );
            }
        }
        Terrain::CastleWall => block(center, vec3(1.0, 2.2, 1.0), col, DARKGRAY),
        Terrain::HouseWall => {
            // Plaster panel with a timber frame.
            block(
                center,
                vec3(1.0, 1.9, 1.0),
                col,
                Color::new(0.33, 0.2, 0.1, 1.0),
            );
            let eave = Color::new(0.5, 0.18, 0.12, 1.0);
            draw_cube(
                center + vec3(0.0, 1.95, 0.0),
                vec3(1.08, 0.14, 1.08),
                None,
                eave,
            );
        }
        Terrain::Rock => {
            let h = 0.9 + ((tx * 7 + ty * 13) % 5) as f32 * 0.22;
            ground(Color::new(0.33, 0.31, 0.28, 1.0));
            block(
                center,
                vec3(0.96, h, 0.96),
                col,
                Color::new(0.28, 0.26, 0.24, 1.0),
            );
        }
        Terrain::Fence => draw_fence(world, pos, center, col),
        Terrain::Wheat => {
            ground(Color::new(0.5, 0.42, 0.22, 1.0));
            draw_cube(
                center + vec3(0.0, 0.3, 0.0),
                vec3(0.85, 0.6, 0.85),
                None,
                col,
            );
        }
        _ => ground(col),
    }
}

/// A post, with rails to the next fence tile east and south.
fn draw_fence(world: &World, pos: TilePos, center: Vec3, col: Color) {
    draw_plane(
        center,
        vec2(0.5, 0.5),
        None,
        Color::new(0.24, 0.44, 0.17, 1.0),
    );
    draw_cube(
        center + vec3(0.0, 0.5, 0.0),
        vec3(0.14, 1.0, 0.14),
        None,
        col,
    );
    for (dx, dy) in [(1, 0), (0, 1)] {
        if world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::Fence {
            let off = vec3(dx as f32 * 0.5, 0.0, dy as f32 * 0.5);
            let size = if dx != 0 {
                vec3(1.0, 0.09, 0.08)
            } else {
                vec3(0.08, 0.09, 1.0)
            };
            draw_cube(center + off + vec3(0.0, 0.75, 0.0), size, None, col);
            draw_cube(center + off + vec3(0.0, 0.4, 0.0), size, None, col);
        }
    }
}
