//! The ground: one mesh over the corner heights (`World::heights`), coloured by terrain and
//! blended at the corners, each triangle shaded by its slope (steep rock faces darker, as
//! cliffs), fading into fog at the edge, with walls, rock outcrops, fences and wheat raised.
//! Mountains are the ground itself (`worldgen::heights`), with a few boulders on them.

use crate::render::lit::{self, Faces, LitBatch};
use crate::render::palette as pal;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{Terrain, World};
use driftmoor_core::heightfield::Heightfield;
use driftmoor_core::worldgen::heights;
use macroquad::prelude::*;

/// Draws the ground within `view_r` of `around` (a circle, in the player's own area) as one
/// mesh over the corner heights, whose corners blend the colours of the tiles that meet
/// there, then the raised tiles (walls, rocks, fences, wheat). The last few tiles fade into
/// `fog`, so the drawn world has no hard edge.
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
                let mut fades = [0.0; 4];
                for (k, (cx, cy)) in [(tx, ty), (tx + 1, ty), (tx + 1, ty + 1), (tx, ty + 1)]
                    .into_iter()
                    .enumerate()
                {
                    corners[k] = corner_color(world, terrain, base, cx, cy);
                    fades[k] = fade(cx as f32, cy as f32);
                }
                let heights = world.heights.tile_corners(tx, ty);
                ground.quad(tx as f32, ty as f32, heights, corners, fades, fog);
            }
            lit.fog_amount = fade(tx as f32 + 0.5, ty as f32 + 0.5);
            draw_tile(world, pos, &mut lit);
            crate::render::walls::draw_edge_walls(world, pos, &mut lit);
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
    // palette: computed (a blend of two colours)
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
    // palette: computed (the blended corner)
    Color::new(avg.x * wobble, avg.y * wobble, avg.z * wobble, 1.0)
}

/// The ground under a tile, or None where a wall stands on it.
fn ground_color(terrain: Terrain) -> Option<Color> {
    match terrain {
        Terrain::CaveWall | Terrain::CastleWall | Terrain::HouseWall => None,
        Terrain::Rock => Some(pal::MOUNTAIN),
        Terrain::Fence => Some(terrain_color(Terrain::Grass, 0.0)),
        Terrain::Wheat => Some(pal::WHEAT_GROUND),
        t => Some(terrain_color(t, 0.0)),
    }
}

/// The two triangles of a tile, as corner indices (0 NW, 1 NE, 2 SE, 3 SW). The tile is
/// folded along the diagonal whose ends are closer in height, so a ridge or a valley that
/// runs across the tile keeps its crease instead of being cut by the fold.
/// `Heightfield::height_at` follows the same fold, so what stands on the ground meets it.
pub(crate) fn tile_triangles(h: [f32; 4]) -> [[usize; 3]; 2] {
    if Heightfield::folds_nw_se(h) {
        [[0, 1, 2], [0, 2, 3]]
    } else {
        [[0, 1, 3], [1, 2, 3]]
    }
}

/// The light on a ground triangle through `a`, `b`, `c`: flat ground keeps its colour,
/// slopes turned to the light brighten a little and slopes turned away darken. The ground
/// takes the light more strongly than models (`lit::brightness`), so gentle hills still
/// read; each triangle gets one tone, a faceted look.
pub(crate) fn slope_light(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let n = (c - a).cross(b - a).normalize_or_zero();
    let n = if n.y < 0.0 { -n } else { n };
    let light = lit::LIGHT.normalize();
    (1.0 + (n.dot(light) - Vec3::Y.dot(light)) * SLOPE_CONTRAST).clamp(0.55, 1.12)
}

/// How strongly the ground's slope changes its tone.
const SLOPE_CONTRAST: f32 = 1.2;

/// Whether the ground triangle through `a`, `b`, `c` is a rock face: steeper than about 50
/// degrees, which only the crags of a mountain are (walkable ground never is).
pub(crate) fn is_cliff(a: Vec3, b: Vec3, c: Vec3) -> bool {
    let n = (c - a).cross(b - a).normalize_or_zero();
    n.y.abs() < CLIFF_UP
}

/// The largest upward share of a ground normal that still counts as a cliff.
const CLIFF_UP: f32 = 0.64;

/// Ground triangles gathered into meshes of up to 800 tiles each.
#[derive(Default)]
struct GroundMesh {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl GroundMesh {
    /// Tile (x, z) with corner heights `h`, corner colours `c` and corner fog amounts
    /// `fades`, all in the order NW, NE, SE, SW.
    fn quad(&mut self, x: f32, z: f32, h: [f32; 4], c: [Color; 4], fades: [f32; 4], fog: Color) {
        // Macroquad clamps a draw call to 5,000 indices: 800 tiles use 4,800.
        if self.i.len() + 6 > 4800 {
            self.flush();
        }
        let at = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(dx, dz)| vec3(x + dx, 0.0, z + dz));
        let p: [Vec3; 4] = std::array::from_fn(|k| at[k] + vec3(0.0, h[k], 0.0));
        for tri in tile_triangles(h) {
            let (a, b, d) = (p[tri[0]], p[tri[1]], p[tri[2]]);
            let k = slope_light(a, b, d);
            let cliff = is_cliff(a, b, d);
            for corner in tri {
                let col = if cliff { pal::CLIFF } else { c[corner] };
                // palette: computed (the corner colour lit by the slope)
                let lit = Color::new(col.r * k, col.g * k, col.b * k, 1.0);
                let col = mix(lit, fog, fades[corner]);
                let q = p[corner];
                self.i.push(self.v.len() as u16);
                self.v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
            }
        }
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
    // The checker lightens the red and green channels.
    let rg = |c: Color| Color {
        r: c.r + checker,
        g: c.g + checker,
        ..c
    };
    match terrain {
        Terrain::Grass => rg(pal::GRASS),
        Terrain::DirtPath => rg(pal::DIRT_PATH),
        Terrain::StoneFloor => rg(pal::STONE_FLOOR),
        Terrain::Water => Color {
            g: pal::WATER.g + checker,
            ..pal::WATER
        },
        Terrain::Sand => pal::SAND,
        Terrain::Bridge => pal::BRIDGE,
        Terrain::CastleWall => pal::CASTLE_WALL,
        Terrain::BlightAsh => rg(pal::BLIGHT_ASH),
        Terrain::BlightDitch => pal::BLIGHT_DITCH,
        Terrain::DarkGrass => rg(pal::DARK_GRASS),
        Terrain::Swamp => rg(pal::SWAMP),
        Terrain::Wheat => rg(pal::WHEAT),
        Terrain::WoodFloor => rg(pal::WOOD_FLOOR),
        Terrain::Rock => pal::ROCK,
        Terrain::HouseWall => pal::HOUSE_WALL,
        Terrain::Fence => pal::FENCE,
        Terrain::Snow => rg(pal::SNOW),
        Terrain::Lava => Color {
            g: pal::LAVA.g + checker * 3.0,
            ..pal::LAVA
        },
        Terrain::CaveFloor => rg(pal::CAVE_FLOOR),
        Terrain::CaveWall => pal::CAVE_WALL,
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
        Terrain::CastleWall if castle_corner(world, pos) => Some(CASTLE_TOWER),
        Terrain::CastleWall => Some(CASTLE_WALL),
        Terrain::HouseWall => Some(1.9),
        Terrain::Rock if mountain(world, pos) || foot_of_mountain(world, pos) => None,
        Terrain::Rock => Some(0.9 + (tx * 7 + ty * 13).rem_euclid(5) as f32 * 0.22),
        _ => None,
    }
}

/// How tall a run of castle wall stands, and the corners and tower rings above it.
const CASTLE_WALL: f32 = 2.2;
const CASTLE_TOWER: f32 = 3.4;

/// Whether the castle wall on `pos` turns a corner (wall beside it both along x and along
/// y): the corners of a keep and the rings of round towers, which rise above the walls.
fn castle_corner(world: &World, pos: TilePos) -> bool {
    let wall = |dx: i32, dy: i32| {
        world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::CastleWall
    };
    (wall(1, 0) || wall(-1, 0)) && (wall(0, 1) || wall(0, -1))
}

/// Whether the rock on `pos` is part of a mountain, drawn as raised ground, rather than a
/// lone outcrop drawn as a block.
fn mountain(world: &World, pos: TilePos) -> bool {
    let at = |x: i32, y: i32| world.get_terrain(TilePos::new(x, y));
    heights::in_mountain(at, pos.x, pos.y, crate::types::SURFACE_H)
}

/// Whether the rock on `pos` is not raised itself but lies against a mountain: the ragged
/// edge of the rock, drawn as a boulder at the mountain's foot instead of a block.
fn foot_of_mountain(world: &World, pos: TilePos) -> bool {
    !mountain(world, pos)
        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| mountain(world, TilePos::new(pos.x + dx, pos.y + dy)))
}

/// The bottom and top of the solid block on a tile (see `block_height`): it starts at the
/// tile's lowest corner, so no gap shows under it on a slope, and rises `h` above the
/// ground at its centre.
fn block_span(world: &World, pos: TilePos) -> Option<(f32, f32)> {
    let h = block_height(world, pos)?;
    let corners = world.heights.tile_corners(pos.x, pos.y);
    let low = corners.iter().copied().fold(f32::MAX, f32::min);
    let mid = world.height_at(pos.x as f32 + 0.5, pos.y as f32 + 0.5);
    Some((low, mid + h))
}

/// The faces of the block spanning `span` on `pos` that can be seen: not its underside,
/// and not a side pressed against a block that covers it from bottom to top. A straight run
/// of wall reads as one solid mass, shaded by the light instead of outlined.
fn open_faces(world: &World, pos: TilePos, span: (f32, f32)) -> Faces {
    let mut faces = Faces::ALL.without(Faces::BOTTOM);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let next = TilePos::new(pos.x + dx, pos.y + dy);
        if block_span(world, next).is_some_and(|(lo, hi)| lo <= span.0 && hi >= span.1) {
            faces = faces.without(Faces::side(dx, dy));
        }
    }
    faces
}

/// The solid block on the tile, `width` wide, with its covered faces left out.
fn solid(lit: &mut LitBatch, world: &World, pos: TilePos, width: f32, col: Color) {
    let Some(span) = block_span(world, pos) else {
        return;
    };
    let (lo, hi) = span;
    let center = vec3(pos.x as f32 + 0.5, (lo + hi) / 2.0, pos.y as f32 + 0.5);
    let faces = open_faces(world, pos, span);
    lit.cube_faces_in(
        &Mat4::IDENTITY,
        center,
        vec3(width, hi - lo, width),
        col,
        faces,
    );
}

/// The raised part of a tile (walls, rocks, fences, wheat), lit and fogged by `lit`. Flat
/// ground is drawn by `draw_terrain`'s mesh.
fn draw_tile(world: &World, pos: TilePos, lit: &mut LitBatch) {
    let terrain = world.get_terrain(pos);
    let col = terrain_color(terrain, 0.0);
    let center = crate::render::camera::tile_ground(world, pos);
    match terrain {
        Terrain::CaveWall => solid(lit, world, pos, 1.0, col),
        Terrain::CastleWall => {
            solid(lit, world, pos, 1.0, col);
            // Battlements: a merlon on every other tile, so the top reads as notched.
            if let Some((_, top)) = block_span(world, pos)
                && (pos.x + pos.y).rem_euclid(2) == 0
            {
                lit.block(vec3(center.x, top, center.z), vec3(0.62, 0.36, 0.62), col);
            }
        }
        Terrain::HouseWall => {
            // A plaster wall under a red tiled eave.
            solid(lit, world, pos, 1.0, col);
            let eave = pal::HOUSE_EAVE;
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
        // A mountain is the ground itself; about one rock tile in ten carries a boulder.
        Terrain::Rock if mountain(world, pos) => {
            let mut s = crate::render::seed::Seeded::tile(pos.x ^ 0x2c1f, pos.y);
            if s.int(0, 9) == 0 {
                let scale = s.range(1.0, 1.7);
                crate::render::rocks::boulder(lit, center, scale, pal::CRAG_STONE);
            }
        }
        // The ragged edge of a mountain's rock: a big boulder that fills the tile.
        Terrain::Rock if foot_of_mountain(world, pos) => {
            let scale = crate::render::seed::Seeded::tile(pos.x ^ 0x2c1f, pos.y).range(1.4, 1.8);
            crate::render::rocks::boulder(lit, center, scale, pal::CLIFF);
        }
        // Rock outcrops stand a little apart, so each reads as its own boulder.
        Terrain::Rock => solid(lit, world, pos, 0.96, col),
        Terrain::Fence => draw_fence(world, pos, center, col, lit),
        Terrain::Wheat => {
            // Sunk to the tile's lowest corner, so the downhill side meets the ground.
            let low = world.heights.tile_corners(pos.x, pos.y);
            let low = low.iter().copied().fold(f32::MAX, f32::min);
            let h = 0.6 + (center.y - low);
            lit.block(vec3(center.x, low, center.z), vec3(0.85, h, 0.85), col);
        }
        _ => {}
    }
}

/// A post on the ground at `center`, with rails to the next fence tile east and south
/// that follow the slope between the two posts.
fn draw_fence(world: &World, pos: TilePos, center: Vec3, col: Color, lit: &mut LitBatch) {
    // Sunk a little, so a post on a slope does not stand on its uphill edge.
    lit.block(center - vec3(0.0, 0.1, 0.0), vec3(0.14, 1.1, 0.14), col);
    for (dx, dy) in [(1, 0), (0, 1)] {
        let next = TilePos::new(pos.x + dx, pos.y + dy);
        if world.get_terrain(next) == Terrain::Fence {
            let to = crate::render::camera::tile_ground(world, next);
            for y in [0.75, 0.4] {
                let up = vec3(0.0, y, 0.0);
                lit.rod_in(&Mat4::IDENTITY, center + up, to + up, 0.085, col);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        block_height, block_span, fog_amount, is_cliff, mountain, open_faces, slope_light,
        tile_triangles,
    };
    use crate::render::lit::Faces;
    use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
    use crate::world::{Terrain, World};
    use driftmoor_core::heightfield::Heightfield;
    use macroquad::prelude::vec3;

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
        world.heights = std::sync::Arc::new(Heightfield::flat(MAP_WIDTH, MAP_HEIGHT));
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
        let span = |x: i32| block_span(&world, at(x)).unwrap();
        assert_eq!(span(1), (0.0, 2.2));
        let mid = open_faces(&world, at(1), span(1));
        assert!(
            !mid.has(Faces::POS_X) && !mid.has(Faces::NEG_X),
            "no seams along the run"
        );
        assert!(mid.has(Faces::POS_Z) && mid.has(Faces::NEG_Z) && mid.has(Faces::TOP));
        assert!(!mid.has(Faces::BOTTOM));
        assert!(
            open_faces(&world, at(0), span(0)).has(Faces::NEG_X),
            "the end of the wall is closed"
        );
        // A taller block beside a short one hides the short one's side, not the other way.
        let rock = block_height(&world, at(3)).unwrap();
        assert!(rock < 2.2);
        assert!(open_faces(&world, at(2), span(2)).has(Faces::POS_X));
        assert!(!open_faces(&world, at(3), span(3)).has(Faces::NEG_X));
    }

    #[test]
    fn castle_corners_and_towers_rise_above_the_walls() {
        let mut world = World::new();
        world.heights = std::sync::Arc::new(Heightfield::flat(MAP_WIDTH, MAP_HEIGHT));
        let mut set = |x: i32, y: i32, t: Terrain| {
            world.tiles[(y * MAP_WIDTH + x) as usize] = t;
        };
        for x in 298..310 {
            for y in 298..310 {
                set(x, y, Terrain::Grass);
            }
        }
        // An L of wall: a run east from the corner at (300, 300), and one south.
        for k in 0..5 {
            set(300 + k, 300, Terrain::CastleWall);
            set(300, 300 + k, Terrain::CastleWall);
        }
        let h = |x: i32, y: i32| block_height(&world, TilePos::new(x, y)).unwrap();
        assert!(
            h(300, 300) > h(302, 300) + 1.0,
            "the corner is no taller than the run"
        );
        assert_eq!(h(302, 300), h(300, 302), "runs are one height");
    }

    #[test]
    fn a_block_on_a_slope_reaches_down_to_its_lowest_corner() {
        let world = World::new();
        // A rock outcrop on raised, sloping ground.
        let pos = (0..MAP_HEIGHT)
            .step_by(2)
            .flat_map(|y| (0..MAP_WIDTH).step_by(2).map(move |x| TilePos::new(x, y)))
            .find(|&p| {
                let c = world.heights.tile_corners(p.x, p.y);
                let (lo, hi) = c
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
                world.get_terrain(p) == Terrain::Rock
                    && block_height(&world, p).is_some()
                    && lo > 0.1
                    && hi - lo > 0.05
            })
            .expect("a rock on a hillside");
        let (lo, hi) = block_span(&world, pos).unwrap();
        let corners = world.heights.tile_corners(pos.x, pos.y);
        assert!(corners.iter().all(|&c| lo <= c), "no gap under any corner");
        let ground = world.height_at(pos.x as f32 + 0.5, pos.y as f32 + 0.5);
        assert!((hi - ground - block_height(&world, pos).unwrap()).abs() < 1e-5);
    }

    #[test]
    fn slopes_are_shaded_and_flat_ground_is_not() {
        let flat = slope_light(
            vec3(0.0, 0.0, 0.0),
            vec3(1.0, 0.0, 0.0),
            vec3(1.0, 0.0, 1.0),
        );
        assert!((flat - 1.0).abs() < 1e-5);
        // A slope that faces away from the light (it comes from +y, +x, -z) is darker.
        // This one rises towards +x, so it faces -x.
        let away = slope_light(
            vec3(0.0, 0.0, 0.0),
            vec3(1.0, 0.6, 0.0),
            vec3(1.0, 0.6, 1.0),
        );
        assert!(away < 0.9, "{away}");
        let toward = slope_light(
            vec3(0.0, 0.6, 0.0),
            vec3(1.0, 0.0, 0.0),
            vec3(1.0, 0.0, 1.0),
        );
        assert!(toward > 1.0, "{toward}");
        // Winding does not matter: the normal always points up.
        let back = slope_light(
            vec3(1.0, 0.6, 1.0),
            vec3(1.0, 0.6, 0.0),
            vec3(0.0, 0.0, 0.0),
        );
        assert!((away - back).abs() < 1e-5);
    }

    #[test]
    fn tiles_fold_along_the_flatter_diagonal() {
        // A ridge from NW to SE: fold along it.
        assert_eq!(tile_triangles([1.0, 0.0, 1.0, 0.2]), [[0, 1, 2], [0, 2, 3]]);
        // A ridge from NE to SW.
        assert_eq!(tile_triangles([0.0, 1.0, 0.2, 1.0]), [[0, 1, 3], [1, 2, 3]]);
        // Each corner of the tile is used.
        for tris in [
            tile_triangles([0.0; 4]),
            tile_triangles([0.0, 1.0, 0.0, 1.0]),
        ] {
            let mut used: Vec<usize> = tris.concat();
            used.sort();
            used.dedup();
            assert_eq!(used, vec![0, 1, 2, 3]);
        }
    }

    #[test]
    fn mountains_are_raised_ground_and_lone_rocks_stay_blocks() {
        let world = World::new();
        let rock = |p: TilePos| world.get_terrain(p) == Terrain::Rock;
        // The range north of the white wolf pass is ground, high above the meadow.
        let pass = driftmoor_core::worldgen::at(2851, 3492);
        let peak = (pass.y - 60..pass.y - 10)
            .flat_map(|y| (pass.x - 8..=pass.x + 8).map(move |x| TilePos::new(x, y)))
            .filter(|&p| rock(p) && mountain(&world, p))
            .max_by(|a, b| {
                let h = |p: &TilePos| world.height_at(p.x as f32 + 0.5, p.y as f32 + 0.5);
                h(a).total_cmp(&h(b))
            })
            .expect("mountain rock in the range");
        assert!(world.height_at(peak.x as f32 + 0.5, peak.y as f32 + 0.5) > 2.5);
        assert_eq!(block_height(&world, peak), None, "no block on a mountain");
        // A rock with no rock beside it (a headstone, a pillar) is still a block.
        let lone = (0..crate::types::SURFACE_H)
            .flat_map(|y| (0..MAP_WIDTH).map(move |x| TilePos::new(x, y)))
            .find(|&p| {
                rock(p)
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .all(|(dx, dy)| !rock(TilePos::new(p.x + dx, p.y + dy)))
            })
            .expect("a lone rock");
        assert!(!mountain(&world, lone));
        assert!(block_height(&world, lone).is_some());
    }

    #[test]
    fn only_steep_rock_faces_are_cliffs() {
        let face = |rise: f32| {
            is_cliff(
                vec3(0.0, 0.0, 0.0),
                vec3(1.0, rise, 0.0),
                vec3(1.0, rise, 1.0),
            )
        };
        assert!(!face(0.0));
        // The steepest walkable step stays ground.
        assert!(!face(0.8));
        // A crag at a mountain's edge is a cliff.
        assert!(face(1.5));
    }
}
