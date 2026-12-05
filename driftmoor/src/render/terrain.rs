//! The ground: one mesh coloured by terrain and blended at the corners, fading into fog
//! at the edge, with walls, rocks, fences and wheat raised.

use crate::render::palette as pal;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{Terrain, World};
use macroquad::prelude::*;

/// Draws the ground within `view_r` of `around` (a circle, in the player's own area) as one
/// mesh whose corners blend the colours of the tiles that meet there, then the raised
/// tiles (walls, rocks, fences, wheat). The last few tiles fade into `fog`, so the drawn
/// world has no hard edge.
/// https://oldschool.runescape.wiki/w/Graphics_settings (draw distance)
pub(crate) fn draw_terrain(world: &World, around: TilePos, view_r: i32, fog: Color) {
    let min_x = (around.x - view_r).max(0);
    let max_x = (around.x + view_r).min(MAP_WIDTH - 1);
    let min_y = (around.y - view_r).max(0);
    let max_y = (around.y + view_r).min(MAP_HEIGHT - 1);
    let shown = |pos: TilePos| {
        let (dx, dy) = (pos.x - around.x, pos.y - around.y);
        dx * dx + dy * dy <= view_r * view_r && crate::worldgen::same_area(pos, around)
    };
    let centre = vec2(around.x as f32 + 0.5, around.y as f32 + 0.5);
    let fade = |x: f32, z: f32| fog_amount(vec2(x, z).distance(centre), view_r as f32);
    let mut ground = GroundMesh::default();
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            let pos = TilePos::new(tx, ty);
            if !shown(pos) {
                continue;
            }
            let terrain = world.get_terrain(pos);
            if let Some(base) = ground_color(terrain) {
                let mut corners = [Color::default(); 4];
                for (k, (cx, cy)) in [(tx, ty), (tx + 1, ty), (tx + 1, ty + 1), (tx, ty + 1)]
                    .into_iter()
                    .enumerate()
                {
                    let c = corner_color(world, terrain, base, cx, cy);
                    corners[k] = mix(c, fog, fade(cx as f32, cy as f32));
                }
                ground.quad(tx as f32, ty as f32, corners);
            }
            let f = fade(tx as f32 + 0.5, ty as f32 + 0.5);
            draw_tile(world, pos, |c| mix(c, fog, f));
        }
    }
    ground.flush();
}

/// How far into the fog a point `dist` tiles from the player is: 0 inside, 1 at the edge.
pub(crate) fn fog_amount(dist: f32, view_r: f32) -> f32 {
    let t = ((dist - (view_r - FOG_TILES)) / FOG_TILES).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Tiles over which the ground fades out at the edge of the drawn world.
const FOG_TILES: f32 = 7.0;

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

/// Ground of these kinds blends into its neighbours; paths, floors, water and the like keep
/// crisp edges.
fn blends(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::Grass
            | Terrain::DarkGrass
            | Terrain::Swamp
            | Terrain::Snow
            | Terrain::Sand
            | Terrain::BlightAsh
            | Terrain::Fence
    )
}

/// The colour of a tile's corner at grid point (cx, cy): the average of the blending tiles
/// that touch it (or the tile's own colour), with a gentle low-frequency variation so large
/// fields are not flat.
fn corner_color(world: &World, own: Terrain, base: Color, cx: i32, cy: i32) -> Color {
    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    if blends(own) {
        for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            let t = world.get_terrain(TilePos::new(cx + dx, cy + dy));
            if blends(t)
                && let Some(c) = ground_color(t)
            {
                sum += vec3(c.r, c.g, c.b);
                n += 1.0;
            }
        }
    }
    let avg = if n > 0.0 {
        sum / n
    } else {
        vec3(base.r, base.g, base.b)
    };
    let (x, y) = (cx as f32, cy as f32);
    let wobble = 1.0 + 0.04 * ((x * 0.37 + y * 0.21).sin() * (x * 0.13 - y * 0.29).cos());
    Color::new(avg.x * wobble, avg.y * wobble, avg.z * wobble, 1.0)
}

/// The ground under a tile, or None where a wall stands on it.
fn ground_color(terrain: Terrain) -> Option<Color> {
    match terrain {
        Terrain::CaveWall | Terrain::CastleWall | Terrain::HouseWall => None,
        Terrain::Rock => Some(Color::new(0.33, 0.31, 0.28, 1.0)),
        Terrain::Fence => Some(terrain_color(Terrain::Grass, 0.0)),
        Terrain::Wheat => Some(Color::new(0.5, 0.42, 0.22, 1.0)),
        t => Some(terrain_color(t, 0.0)),
    }
}

/// Ground quads gathered into meshes of up to 800 quads each.
#[derive(Default)]
struct GroundMesh {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl GroundMesh {
    fn quad(&mut self, x: f32, z: f32, c: [Color; 4]) {
        // Macroquad clamps a draw call to 5,000 indices: 800 quads use 4,800.
        if self.i.len() + 6 > 4800 {
            self.flush();
        }
        let base = self.v.len() as u16;
        for (k, (dx, dz)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            self.v
                .push(Vertex::new(x + dx, 0.0, z + dz, 0.0, 0.0, c[k]));
        }
        self.i
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn flush(&mut self) {
        if self.v.is_empty() {
            return;
        }
        draw_mesh(&Mesh {
            vertices: std::mem::take(&mut self.v),
            indices: std::mem::take(&mut self.i),
            texture: None,
        });
    }
}

/// A tile's colour; `checker` lightens it a little.
pub(crate) fn terrain_color(terrain: Terrain, checker: f32) -> Color {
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

/// A wall block whose outline is drawn only where the wall ends or turns: the top and
/// bottom edges of each side that faces open ground, and the upright edges at outer and
/// inner corners. A straight run of wall reads as one surface instead of a row of posts.
fn wall_block(world: &World, pos: TilePos, center: Vec3, size: Vec3, col: Color, edge: Color) {
    let kind = world.get_terrain(pos);
    let wall = |dx: i32, dy: i32| world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == kind;
    let mid = center + vec3(0.0, size.y / 2.0, 0.0);
    draw_cube(mid, size, None, col);
    let (hx, hz) = (size.x / 2.0, size.z / 2.0);
    let (lo, hi) = (center.y, center.y + size.y);
    let at = |x: f32, y: f32, z: f32| vec3(center.x + x, y, center.z + z);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if wall(dx, dy) {
            continue;
        }
        // The side facing (dx, dy) is open: outline its top and bottom.
        let (fx, fz) = (dx as f32 * hx, dy as f32 * hz);
        let (ax, az) = if dx != 0 { (fx, -hz) } else { (-hx, fz) };
        let (bx, bz) = if dx != 0 { (fx, hz) } else { (hx, fz) };
        draw_line_3d(at(ax, hi, az), at(bx, hi, bz), edge);
        draw_line_3d(at(ax, lo + 0.01, az), at(bx, lo + 0.01, bz), edge);
    }
    for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        if upright_edge(wall(sx, 0), wall(0, sy), wall(sx, sy)) {
            let (x, z) = (sx as f32 * hx, sy as f32 * hz);
            draw_line_3d(at(x, lo, z), at(x, hi, z), edge);
        }
    }
}

/// Does a wall corner get an upright edge? Yes at an outer corner (wall on neither side)
/// and an inner one (wall on both sides but not the diagonal); not along a straight run.
fn upright_edge(side_x: bool, side_y: bool, diag: bool) -> bool {
    (!side_x && !side_y) || (side_x && side_y && !diag)
}

/// The raised part of a tile (walls, rocks, fences, wheat), its colours passed through
/// `fog`. Flat ground is drawn by `draw_terrain`'s mesh.
fn draw_tile(world: &World, pos: TilePos, fog: impl Fn(Color) -> Color) {
    let (tx, ty) = (pos.x, pos.y);
    let terrain = world.get_terrain(pos);
    let col = fog(terrain_color(terrain, 0.0));
    let center = vec3(tx as f32 + 0.5, 0.0, ty as f32 + 0.5);
    match terrain {
        Terrain::CaveWall => {
            // Only draw cave walls that face open floor (the rest is solid rock).
            let open = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                world.get_terrain(TilePos::new(tx + dx, ty + dy)) != Terrain::CaveWall
            });
            if open {
                let h = 1.8 + ((tx * 5 + ty * 3) % 4) as f32 * 0.2;
                let edge = fog(Color::new(0.12, 0.11, 0.1, 1.0));
                wall_block(world, pos, center, vec3(1.0, h, 1.0), col, edge);
            }
        }
        Terrain::CastleWall => wall_block(
            world,
            pos,
            center,
            vec3(1.0, 2.2, 1.0),
            col,
            fog(pal::CASTLE_EDGE),
        ),
        Terrain::HouseWall => {
            // Plaster panel with a timber frame.
            let frame = fog(Color::new(0.33, 0.2, 0.1, 1.0));
            wall_block(world, pos, center, vec3(1.0, 1.9, 1.0), col, frame);
            let eave = fog(Color::new(0.5, 0.18, 0.12, 1.0));
            draw_cube(
                center + vec3(0.0, 1.95, 0.0),
                vec3(1.08, 0.14, 1.08),
                None,
                eave,
            );
        }
        Terrain::Rock => {
            let h = 0.9 + ((tx * 7 + ty * 13) % 5) as f32 * 0.22;
            let edge = fog(Color::new(0.28, 0.26, 0.24, 1.0));
            block(center, vec3(0.96, h, 0.96), col, edge);
        }
        Terrain::Fence => draw_fence(world, pos, center, col),
        Terrain::Wheat => {
            draw_cube(
                center + vec3(0.0, 0.3, 0.0),
                vec3(0.85, 0.6, 0.85),
                None,
                col,
            );
        }
        _ => {}
    }
}

/// A post, with rails to the next fence tile east and south.
fn draw_fence(world: &World, pos: TilePos, center: Vec3, col: Color) {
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

#[cfg(test)]
mod tests {
    use super::{fog_amount, upright_edge};

    #[test]
    fn the_drawn_edge_fades_into_fog() {
        assert_eq!(fog_amount(0.0, 26.0), 0.0);
        assert_eq!(fog_amount(18.0, 26.0), 0.0);
        assert!((0.2..0.8).contains(&fog_amount(22.5, 26.0)));
        assert_eq!(fog_amount(26.0, 26.0), 1.0);
    }

    #[test]
    fn walls_show_edges_only_at_corners() {
        assert!(
            !upright_edge(true, false, false),
            "a straight run has no seams"
        );
        assert!(upright_edge(false, false, false), "the end of a wall");
        assert!(upright_edge(true, true, false), "an inner corner");
        assert!(!upright_edge(true, true, true), "inside a solid block");
    }
}
