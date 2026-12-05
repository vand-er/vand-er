//! The ground: one mesh coloured by terrain and blended at the corners, fading into fog
//! at the edge, with walls, rocks, fences and wheat raised.

use crate::render::lit::{Faces, LitBatch};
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
    let mut lit = LitBatch::new();
    lit.fog = fog;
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
            lit.fog_amount = fade(tx as f32 + 0.5, ty as f32 + 0.5);
            draw_tile(world, pos, &mut lit);
        }
    }
    ground.flush();
    lit.flush();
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

/// How tall the solid block on a tile is drawn (walls and rock), or None where nothing solid
/// is drawn. Cave walls deep inside the rock (no open floor beside them) are not drawn.
fn block_height(world: &World, pos: TilePos) -> Option<f32> {
    let (tx, ty) = (pos.x, pos.y);
    match world.get_terrain(pos) {
        Terrain::CaveWall => {
            let open = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                world.get_terrain(TilePos::new(tx + dx, ty + dy)) != Terrain::CaveWall
            });
            open.then(|| 1.8 + (tx * 5 + ty * 3).rem_euclid(4) as f32 * 0.2)
        }
        Terrain::CastleWall => Some(2.2),
        Terrain::HouseWall => Some(1.9),
        Terrain::Rock => Some(0.9 + (tx * 7 + ty * 13).rem_euclid(5) as f32 * 0.22),
        _ => None,
    }
}

/// The faces of a block of height `h` on `pos` that can be seen: not its underside, and not
/// a side pressed against a block at least as tall. A straight run of wall reads as one
/// solid mass, shaded by the light instead of outlined.
fn open_faces(world: &World, pos: TilePos, h: f32) -> Faces {
    let mut faces = Faces::ALL.without(Faces::BOTTOM);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let next = TilePos::new(pos.x + dx, pos.y + dy);
        if block_height(world, next).is_some_and(|nh| nh >= h) {
            faces = faces.without(Faces::side(dx, dy));
        }
    }
    faces
}

/// A solid block of height `h` on the tile, with its covered faces left out.
fn solid(lit: &mut LitBatch, world: &World, pos: TilePos, h: f32, col: Color) {
    let center = vec3(pos.x as f32 + 0.5, h / 2.0, pos.y as f32 + 0.5);
    let faces = open_faces(world, pos, h);
    lit.cube_faces_in(&Mat4::IDENTITY, center, vec3(1.0, h, 1.0), col, faces);
}

/// The raised part of a tile (walls, rocks, fences, wheat), lit and fogged by `lit`. Flat
/// ground is drawn by `draw_terrain`'s mesh.
fn draw_tile(world: &World, pos: TilePos, lit: &mut LitBatch) {
    let terrain = world.get_terrain(pos);
    let col = terrain_color(terrain, 0.0);
    let center = vec3(pos.x as f32 + 0.5, 0.0, pos.y as f32 + 0.5);
    match terrain {
        Terrain::CaveWall | Terrain::CastleWall => {
            if let Some(h) = block_height(world, pos) {
                solid(lit, world, pos, h, col);
            }
        }
        Terrain::HouseWall => {
            // A plaster wall under a red tiled eave.
            solid(lit, world, pos, 1.9, col);
            let eave = Color::new(0.5, 0.18, 0.12, 1.0);
            let mut faces = Faces::ALL;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::HouseWall {
                    faces = faces.without(Faces::side(dx, dy));
                }
            }
            lit.cube_faces_in(
                &Mat4::IDENTITY,
                center + vec3(0.0, 1.95, 0.0),
                vec3(1.08, 0.14, 1.08),
                eave,
                faces,
            );
        }
        Terrain::Rock => {
            if let Some(h) = block_height(world, pos) {
                // Rock outcrops stand a little apart, so each reads as its own boulder.
                let faces = open_faces(world, pos, h);
                lit.cube_faces_in(
                    &Mat4::IDENTITY,
                    center + vec3(0.0, h / 2.0, 0.0),
                    vec3(0.96, h, 0.96),
                    col,
                    faces,
                );
            }
        }
        Terrain::Fence => draw_fence(world, pos, center, col, lit),
        Terrain::Wheat => lit.block(center, vec3(0.85, 0.6, 0.85), col),
        _ => {}
    }
}

/// A post, with rails to the next fence tile east and south.
fn draw_fence(world: &World, pos: TilePos, center: Vec3, col: Color, lit: &mut LitBatch) {
    lit.block(center, vec3(0.14, 1.0, 0.14), col);
    for (dx, dy) in [(1, 0), (0, 1)] {
        if world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::Fence {
            let off = vec3(dx as f32 * 0.5, 0.0, dy as f32 * 0.5);
            let size = if dx != 0 {
                vec3(1.0, 0.09, 0.08)
            } else {
                vec3(0.08, 0.09, 1.0)
            };
            lit.cube(center + off + vec3(0.0, 0.75, 0.0), size, col);
            lit.cube(center + off + vec3(0.0, 0.4, 0.0), size, col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{block_height, fog_amount, open_faces};
    use crate::render::lit::Faces;
    use crate::types::{MAP_WIDTH, TilePos};
    use crate::world::{Terrain, World};

    #[test]
    fn the_drawn_edge_fades_into_fog() {
        assert_eq!(fog_amount(0.0, 26.0), 0.0);
        assert_eq!(fog_amount(18.0, 26.0), 0.0);
        assert!((0.2..0.8).contains(&fog_amount(22.5, 26.0)));
        assert_eq!(fog_amount(26.0, 26.0), 1.0);
    }

    #[test]
    fn a_straight_wall_hides_the_faces_between_its_blocks() {
        let mut world = World::new();
        let at = |x: i32| TilePos::new(300 + x, 300);
        let mut set = |p: TilePos, t: Terrain| world.tiles[(p.y * MAP_WIDTH + p.x) as usize] = t;
        for x in -1..6 {
            for y in -1..=1 {
                set(TilePos::new(300 + x, 300 + y), Terrain::Grass);
            }
        }
        for x in 0..3 {
            set(at(x), Terrain::CastleWall);
        }
        set(at(3), Terrain::Rock);
        let mid = open_faces(&world, at(1), 2.2);
        assert!(
            !mid.has(Faces::POS_X) && !mid.has(Faces::NEG_X),
            "no seams along the run"
        );
        assert!(mid.has(Faces::POS_Z) && mid.has(Faces::NEG_Z) && mid.has(Faces::TOP));
        assert!(!mid.has(Faces::BOTTOM));
        assert!(
            open_faces(&world, at(0), 2.2).has(Faces::NEG_X),
            "the end of the wall is closed"
        );
        // A taller block beside a short one hides the short one's side, not the other way.
        let rock = block_height(&world, at(3)).unwrap();
        assert!(rock < 2.2);
        assert!(open_faces(&world, at(2), 2.2).has(Faces::POS_X));
        assert!(!open_faces(&world, at(3), rock).has(Faces::NEG_X));
    }
}
