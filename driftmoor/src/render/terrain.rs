//! The ground: one mesh over the corner heights (`World::heights`), coloured by terrain and
//! blended at the corners, each triangle shaded by its slope (steep rock faces darker, as
//! cliffs), fading into fog at the edge, with walls, rock outcrops, fences and wheat raised.
//! Mountains are the ground itself (`worldgen::heights`), with a few boulders on them.
//! Water is a flat, see-through sheet a little below its banks, drawn over the bed and the
//! banks that slope into it, so the shoreline is wherever the ground meets the water.

use crate::render::ground;
use crate::render::lit::{self, Faces, LitBatch};
use crate::render::palette as pal;
use crate::render::sight::{STUB, Sight};
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{Terrain, World};
use driftmoor_core::heightfield::{Deck, Heightfield};
use driftmoor_core::worldgen::heights;
use macroquad::prelude::*;

/// Draws the ground within `view_r` of `around` (a circle, in the player's own area) as one
/// mesh over the corner heights, whose corners blend the colours of the tiles that meet
/// there, then the raised tiles (walls, rocks, fences, wheat). The last few tiles fade into
/// `fog`, so the drawn world has no hard edge. Walls that hide the player from the camera
/// (`sight`) are cut down to stubs.
/// https://oldschool.runescape.wiki/w/Graphics_settings (draw distance)
pub(crate) fn draw_terrain(world: &World, around: TilePos, view_r: i32, fog: Color, sight: &Sight) {
    let min_x = (around.x - view_r).max(0);
    let max_x = (around.x + view_r).min(MAP_WIDTH - 1);
    let min_y = (around.y - view_r).max(0);
    let max_y = (around.y + view_r).min(MAP_HEIGHT - 1);
    let shown = |pos: TilePos| {
        let (dx, dy) = (pos.x - around.x, pos.y - around.y);
        dx * dx + dy * dy <= view_r * view_r && crate::worldgen::same_area(pos, around)
    };
    let upstairs = driftmoor_core::floors::floor_at(around).is_some();
    let centre = vec2(around.x as f32 + 0.5, around.y as f32 + 0.5);
    let fade = |x: f32, z: f32| fog_amount(vec2(x, z).distance(centre), view_r as f32);
    let mut ground = GroundMesh::default();
    let mut water = GroundMesh::default();
    let time = get_time() as f32;
    let mut lit = LitBatch::new();
    lit.fog = fog;
    // Each corner between open ground is blended once and shared by its four tiles.
    let span = max_x - min_x + 2;
    let mut tints: Vec<Option<Color>> = vec![None; (span * (max_y - min_y + 2)).max(0) as usize];
    let mut styles = ground::StyleField::default();
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            let pos = TilePos::new(tx, ty);
            if !shown(pos) {
                continue;
            }
            let terrain = world.get_terrain(pos);
            // Upstairs, the rock round a floor's room is open air (the ground shows below).
            if upstairs && terrain == Terrain::CaveWall {
                continue;
            }
            let under_water = matches!(terrain, Terrain::Water | Terrain::Bridge)
                && world.heights.water_level(tx, ty).is_some();
            let trench = ditch_trench(world, pos);
            let ground_col = if under_water {
                Some(pal::WATER_BED)
            } else if let Some(col) = trench {
                Some(col)
            } else if terrain == Terrain::BlightDitch {
                // Filled in where a road crosses it: the road runs on over the causeway.
                ground_color(Terrain::DirtPath)
            } else if terrain == Terrain::Rock && standing_stone(world, pos) {
                // A standing stone stands in the snow round it.
                ground_color(Terrain::Snow)
            } else {
                ground_color(terrain)
            };
            if let Some(base) = ground_col {
                let mut corner_of = |base: Color, blend: bool, cx: i32, cy: i32| {
                    let c = if under_water {
                        // The bank's own colour wherever the bed rises out of the water.
                        corner_color(world, base, cx, cy, |t| {
                            !matches!(t, Terrain::Water | Terrain::Bridge)
                        })
                    } else if blend {
                        let k = ((cy - min_y) * span + (cx - min_x)) as usize;
                        *tints[k].get_or_insert_with(|| biome_corner(world, base, cx, cy))
                    } else {
                        corner_color(world, base, cx, cy, |_| false)
                    };
                    styles.tinted(c, cx, cy)
                };
                let grid = [(tx, ty), (tx + 1, ty), (tx + 1, ty + 1), (tx, ty + 1)];
                // Dug earth keeps a crisp edge where the trench meets the ground.
                let blend = blends(terrain) && trench.is_none();
                let corners = grid.map(|(cx, cy)| corner_of(base, blend, cx, cy));
                let fades = grid.map(|(cx, cy)| fade(cx as f32, cy as f32));
                // A bend in a path is cut on the diagonal, half to each ground.
                let cut = if under_water || trench.is_some() {
                    None
                } else {
                    ground::cut_corner(|dx, dy| world.get_terrain(TilePos::new(tx + dx, ty + dy)))
                };
                let cut = cut.and_then(|(k, other)| {
                    let base = ground_color(other)?;
                    let blend = blends(other);
                    Some((k, grid.map(|(cx, cy)| corner_of(base, blend, cx, cy))))
                });
                let heights = world.heights.tile_corners(tx, ty);
                ground.quad(tx as f32, ty as f32, heights, (corners, cut), fades, fog);
                if let Some(level) = world.heights.water_level(tx, ty)
                    && heights.iter().any(|&h| h < level)
                {
                    let (x, z) = (tx as f32, ty as f32);
                    water.water(x, z, level, heights, fades, fog, time);
                }
            }
            lit.fog_amount = fade(tx as f32 + 0.5, ty as f32 + 0.5);
            draw_tile(world, pos, &mut lit, sight);
            crate::render::walls::draw_edge_walls(world, pos, &mut lit, sight);
        }
    }
    ground.flush();
    lit.flush();
    water.flush();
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
pub(crate) fn blends(t: Terrain) -> bool {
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

/// The colour of a tile's corner at grid point (cx, cy): the average of the tiles that
/// touch it and `join` the blend (or `base` if none do), with a gentle low-frequency
/// variation so large fields are not flat.
fn corner_color(
    world: &World,
    base: Color,
    cx: i32,
    cy: i32,
    join: impl Fn(Terrain) -> bool,
) -> Color {
    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
        let t = world.get_terrain(TilePos::new(cx + dx, cy + dy));
        if join(t)
            && let Some(c) = ground_color(t)
        {
            sum += vec3(c.r, c.g, c.b);
            n += 1.0;
        }
    }
    corner_tint(if n > 0.0 { Some(sum / n) } else { None }, base, cx, cy)
}

/// How far, in tiles either side of a corner, open ground blends its colour: a band a few
/// tiles wide where two kinds of ground meet, so snow, sand and ash fade into the grass
/// instead of stopping at a tile edge.
const BLEND_R: i32 = 2;

/// The colour of the corner (cx, cy) of open ground: the blending ground within `BLEND_R`
/// tiles, the four tiles touching it counting three times as much as the ring round them,
/// with the same gentle variation as `corner_color`.
pub(crate) fn biome_corner(world: &World, base: Color, cx: i32, cy: i32) -> Color {
    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    for dy in -BLEND_R..BLEND_R {
        for dx in -BLEND_R..BLEND_R {
            let t = world.get_terrain(TilePos::new(cx + dx, cy + dy));
            if blends(t)
                && let Some(c) = ground_color(t)
            {
                let near = (-1..=0).contains(&dx) && (-1..=0).contains(&dy);
                let w = if near { 3.0 } else { 1.0 };
                sum += vec3(c.r, c.g, c.b) * w;
                n += w;
            }
        }
    }
    corner_tint(if n > 0.0 { Some(sum / n) } else { None }, base, cx, cy)
}

/// A corner's blended colour `avg` (or `base` if nothing blended), with a gentle
/// variation (`ground::ground_noise`) so large fields are not flat.
fn corner_tint(avg: Option<Vec3>, base: Color, cx: i32, cy: i32) -> Color {
    let avg = avg.unwrap_or(vec3(base.r, base.g, base.b)) * ground::ground_noise(cx, cy);
    // palette: computed (the blended corner)
    Color::new(avg.x, avg.y, avg.z, 1.0)
}

/// The dug earth of the Blightlands ditch on `pos`, if the tile is part of its trench:
/// the dark floor on the ditch itself, the lighter walls on the open ground either side
/// that slopes down into it (`heights::in_ditch`). None elsewhere, and on a crossing.
fn ditch_trench(world: &World, pos: TilePos) -> Option<Color> {
    let terrain = world.get_terrain(pos);
    if terrain != Terrain::BlightDitch && !blends(terrain) {
        return None;
    }
    let at = |x: i32, y: i32| world.get_terrain(TilePos::new(x, y));
    if !heights::in_ditch(at, pos.x, pos.y) {
        return None;
    }
    Some(if terrain == Terrain::BlightDitch {
        pal::BLIGHT_DITCH
    } else {
        pal::DITCH_BANK
    })
}

/// The ground under a tile, or None where a wall stands on it.
fn ground_color(terrain: Terrain) -> Option<Color> {
    match terrain {
        Terrain::CaveWall | Terrain::CastleWall | Terrain::HouseWall => None,
        Terrain::Rock => Some(pal::MOUNTAIN),
        Terrain::Fence => Some(terrain_color(Terrain::Grass)),
        Terrain::Wheat => Some(pal::WHEAT_GROUND),
        t => Some(terrain_color(t)),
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

/// A tile's corner colours, and the corner and colours of the half cut off it, if any.
type Colours = ([Color; 4], Option<(usize, [Color; 4])>);

/// Ground triangles gathered into meshes of up to 800 tiles each.
#[derive(Default)]
struct GroundMesh {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl GroundMesh {
    /// Tile (x, z) with corner heights `h`, corner colours `c` and corner fog amounts
    /// `fades`, all in the order NW, NE, SE, SW. `c.1`, if set, cuts the tile on the
    /// diagonal (`ground::cut_corner`): the half towards corner k takes the other colours.
    fn quad(&mut self, x: f32, z: f32, h: [f32; 4], c: Colours, fades: [f32; 4], fog: Color) {
        // Macroquad clamps a draw call to 5,000 indices: 800 tiles use 4,800.
        if self.i.len() + 12 > 4800 {
            self.flush();
        }
        let at = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(dx, dz)| vec3(x + dx, 0.0, z + dz));
        let p: [Vec3; 4] = std::array::from_fn(|k| at[k] + vec3(0.0, h[k], 0.0));
        let (own, cut) = c;
        let Some((k, other)) = cut else {
            for tri in tile_triangles(h) {
                self.triangle(tri.map(|i| (p[i], own[i], fades[i])), fog);
            }
            return;
        };
        // Four triangles round the middle of the tile, which lies on the fold, so each one
        // is in the plane of one of the two fold triangles and the surface is unchanged.
        let mid_h = if Heightfield::folds_nw_se(h) {
            (h[0] + h[2]) / 2.0
        } else {
            (h[1] + h[3]) / 2.0
        };
        let mid = vec3(x + 0.5, mid_h, z + 0.5);
        let mid_fade = fades.iter().sum::<f32>() / 4.0;
        // The cut runs between the corners either side of corner k.
        let (e1, e2) = ((k + 1) % 4, (k + 3) % 4);
        for q in 0..4 {
            let col = if q == k || q == e2 { other } else { own };
            let centre = mix(col[e1], col[e2], 0.5);
            let (a, b) = (q, (q + 1) % 4);
            self.triangle(
                [
                    (p[a], col[a], fades[a]),
                    (p[b], col[b], fades[b]),
                    (mid, centre, mid_fade),
                ],
                fog,
            );
        }
    }

    /// One ground triangle: each point with its colour and fog amount, lit by its slope.
    fn triangle(&mut self, pts: [(Vec3, Color, f32); 3], fog: Color) {
        let k = slope_light(pts[0].0, pts[1].0, pts[2].0);
        let cliff = is_cliff(pts[0].0, pts[1].0, pts[2].0);
        for (q, col, fade) in pts {
            let col = if cliff { pal::CLIFF } else { col };
            // palette: computed (the corner colour lit by the slope)
            let lit = Color::new(col.r * k, col.g * k, col.b * k, 1.0);
            let col = mix(lit, fog, fade);
            self.i.push(self.v.len() as u16);
            self.v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
        }
    }

    /// A sheet of water at height `level` over tile (x, z), whose ground has corner heights
    /// `h`: pale over the shallows where the bank slopes in, deep blue over the bed, so a
    /// band of shallows follows every shore. Each of its two triangles drifts in brightness
    /// over `time` (seconds) on its own, so open water ripples in facets. The sheet is opaque (the tone stands for what shows through
    /// it), so nothing has to be sorted and the canvas stays opaque on the web. `fades` are
    /// the corner fog amounts. All in the order NW, NE, SE, SW.
    #[allow(clippy::too_many_arguments)]
    fn water(
        &mut self,
        x: f32,
        z: f32,
        level: f32,
        h: [f32; 4],
        fades: [f32; 4],
        fog: Color,
        time: f32,
    ) {
        if self.i.len() + 6 > 4800 {
            self.flush();
        }
        let at = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(dx, dz)| vec3(x + dx, level, z + dz));
        for tri in tile_triangles(h) {
            let mid = (at[tri[0]] + at[tri[1]] + at[tri[2]]) / 3.0;
            let k = ripple(mid.x, mid.z, time);
            for corner in tri {
                let col = mix(water_tone(level - h[corner], k), fog, fades[corner]);
                let q = at[corner];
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

/// The colour of water `depth` deep over the ground, at
/// brightness `k` (`ripple`): the shallows by a bank are pale, open water deep blue.
pub(crate) fn water_tone(depth: f32, k: f32) -> Color {
    let t = (depth / SHALLOWS).clamp(0.0, 1.0);
    let c = mix(pal::WATER_SHALLOW, pal::WATER, t);
    // palette: computed (the water's tone, by depth and ripple)
    Color::new(c.r * k, c.g * k, c.b * k, 1.0)
}

/// How deep the water gets before it shows no trace of the ground under it.
const SHALLOWS: f32 = 0.3;

/// The tone of the water at (x, z) at `time` seconds: within a few percent of its colour,
/// drifting in slow, broad swells.
pub(crate) fn ripple(x: f32, z: f32, time: f32) -> f32 {
    let a = (time * 0.7 + x * 0.9 + z * 0.55).sin();
    let b = (time * 0.43 - x * 0.35 + z * 0.8).sin();
    1.0 + 0.05 * a * b + 0.03 * a
}

/// A tile's base colour (the ground mesh adds the blending and variation).
pub(crate) fn terrain_color(terrain: Terrain) -> Color {
    match terrain {
        Terrain::Grass => pal::GRASS,
        Terrain::DirtPath => pal::DIRT_PATH,
        Terrain::StoneFloor => pal::STONE_FLOOR,
        Terrain::Water => pal::WATER,
        Terrain::Sand => pal::SAND,
        Terrain::Bridge => pal::BRIDGE,
        Terrain::CastleWall => pal::CASTLE_WALL,
        Terrain::BlightAsh => pal::BLIGHT_ASH,
        Terrain::BlightDitch => pal::BLIGHT_DITCH,
        Terrain::DarkGrass => pal::DARK_GRASS,
        Terrain::Swamp => pal::SWAMP,
        Terrain::Wheat => pal::WHEAT,
        Terrain::WoodFloor => pal::WOOD_FLOOR,
        Terrain::Rock => pal::ROCK,
        Terrain::HouseWall => pal::HOUSE_WALL,
        Terrain::Fence => pal::FENCE,
        Terrain::Snow => pal::SNOW,
        Terrain::Lava => pal::LAVA,
        Terrain::CaveFloor => pal::CAVE_FLOOR,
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
        Terrain::CastleWall => {
            crate::render::keeps::wall_height(world, pos).or(Some(if castle_corner(world, pos) {
                CASTLE_TOWER
            } else {
                CASTLE_WALL
            }))
        }
        Terrain::HouseWall => Some(1.9),
        Terrain::Rock
            if mountain(world, pos) || foot_of_mountain(world, pos) || ash_outcrop(world, pos) =>
        {
            None
        }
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

/// Whether the wall block on `pos` hides the player from the camera (`sight`), so it is
/// cut down to a stub. Only walls are cut, not rock.
fn cut_away(world: &World, pos: TilePos, sight: Option<&Sight>) -> bool {
    let Some(sight) = sight else {
        return false;
    };
    if !matches!(
        world.get_terrain(pos),
        Terrain::CastleWall | Terrain::HouseWall
    ) {
        return false;
    }
    let Some((_, top)) = block_span(world, pos) else {
        return false;
    };
    let lo = vec2(pos.x as f32, pos.y as f32);
    sight.blocked_by_box(lo, lo + Vec2::ONE, top + 0.4)
}

/// The faces of the block spanning `span` on `pos` that can be seen: not its underside,
/// and not a side pressed against a block that covers it from bottom to top (and is not
/// cut away). A straight run of wall reads as one solid mass, shaded by the light instead
/// of outlined.
fn open_faces(world: &World, pos: TilePos, span: (f32, f32), sight: Option<&Sight>) -> Faces {
    let mut faces = Faces::ALL.without(Faces::BOTTOM);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let next = TilePos::new(pos.x + dx, pos.y + dy);
        if block_span(world, next).is_some_and(|(lo, hi)| lo <= span.0 && hi >= span.1)
            && !cut_away(world, next, sight)
        {
            faces = faces.without(Faces::side(dx, dy));
        }
    }
    faces
}

/// The solid block on the tile, `width` wide, with its covered faces left out.
fn solid(
    lit: &mut LitBatch,
    world: &World,
    pos: TilePos,
    width: f32,
    col: Color,
    sight: Option<&Sight>,
) {
    let Some(span) = block_span(world, pos) else {
        return;
    };
    let (lo, hi) = span;
    let center = vec3(pos.x as f32 + 0.5, (lo + hi) / 2.0, pos.y as f32 + 0.5);
    let faces = open_faces(world, pos, span, sight);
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
fn draw_tile(world: &World, pos: TilePos, lit: &mut LitBatch, sight: &Sight) {
    let terrain = world.get_terrain(pos);
    let col = terrain_color(terrain);
    let center = crate::render::camera::tile_ground(world, pos);
    let sight = Some(sight);
    if cut_away(world, pos, sight)
        && let Some((lo, _)) = block_span(world, pos)
    {
        // A wall in the way of the camera: a low stub along its foot.
        let h = center.y + STUB - lo;
        let col = if terrain == Terrain::HouseWall {
            ground::house_look(pos).wall
        } else {
            col
        };
        lit.block(vec3(center.x, lo, center.z), vec3(1.0, h, 1.0), col);
        return;
    }
    match terrain {
        Terrain::CaveWall => solid(lit, world, pos, 1.0, col, sight),
        Terrain::CastleWall => {
            solid(lit, world, pos, 1.0, col, sight);
            // Battlements: a merlon on every other tile, so the top reads as notched.
            if let Some((_, top)) = block_span(world, pos)
                && (pos.x + pos.y).rem_euclid(2) == 0
            {
                lit.block(vec3(center.x, top, center.z), vec3(0.62, 0.36, 0.62), col);
            }
            if let Some((_, top)) = block_span(world, pos) {
                crate::render::keeps::draw_extras(world, pos, top, col, lit);
            }
        }
        Terrain::HouseWall => draw_house_wall(world, pos, center, lit, sight),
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
        Terrain::Rock if standing_stone(world, pos) => draw_standing_stone(world, pos, lit),
        // A lone rock on the Blightlands' ash: a weathered boulder, not a block.
        Terrain::Rock if ash_outcrop(world, pos) => {
            let scale = crate::render::seed::Seeded::tile(pos.x ^ 0x2c1f, pos.y).range(1.1, 1.45);
            crate::render::rocks::boulder(lit, center, scale, pal::ASH_STONE);
        }
        // Old bones, stones and dead tufts on the ash, where nothing else stands.
        Terrain::BlightAsh if world.is_tile_walkable(pos) && ditch_trench(world, pos).is_none() => {
            let ground = |x: f32, z: f32| world.height_at(x, z);
            crate::render::deadland::ash_litter(lit, pos.x, pos.y, ground);
        }
        Terrain::BlightDitch if ditch_trench(world, pos).is_some() => {
            let ground = |x: f32, z: f32| world.height_at(x, z);
            crate::render::deadland::ditch_stones(lit, pos.x, pos.y, ground);
        }
        // Rock outcrops stand a little apart, so each reads as its own boulder.
        Terrain::Rock => solid(lit, world, pos, 0.96, col, sight),
        Terrain::Bridge => draw_deck(world, pos, col, lit),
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

/// A house wall in its region's style (`ground::house_look`): the wall, and along its top
/// an eave shaped by how the region roofs its houses.
fn draw_house_wall(
    world: &World,
    pos: TilePos,
    center: Vec3,
    lit: &mut LitBatch,
    sight: Option<&Sight>,
) {
    let look = ground::house_look(pos);
    solid(lit, world, pos, 1.0, look.wall, sight);
    let mut faces = Faces::ALL;
    let wall = |dx: i32, dy: i32| {
        world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy)) == Terrain::HouseWall
    };
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if wall(dx, dy) {
            faces = faces.without(Faces::side(dx, dy));
        }
    }
    // What the wall is made of, its corners where the run of wall turns or stops.
    let along_x = wall(1, 0) || wall(-1, 0);
    let (back, on) = if along_x {
        (wall(-1, 0), wall(1, 0))
    } else {
        (wall(0, -1), wall(0, 1))
    };
    if let Some((low, _)) = block_span(world, pos) {
        let run = crate::render::wall_finish::Run {
            foot: vec3(center.x, low, center.z),
            len: 1.0,
            thick: 1.0,
            high: center.y + 1.88 - low,
            along_x,
            corners: [!back, !on],
        };
        crate::render::wall_finish::draw(lit, &look, &run);
    }
    // (width, thickness) of the eave.
    let (width, thick) = match look.roof_kind {
        pal::RoofKind::Tiled => (1.08, 0.14),
        pal::RoofKind::Slate => (1.1, 0.18),
        pal::RoofKind::Thatch => (1.18, 0.26),
        pal::RoofKind::Turf => (1.12, 0.3),
        pal::RoofKind::Flags => (1.08, 0.28),
        pal::RoofKind::Flat => (1.0, 0.16),
    };
    lit.cube_faces_in(
        &Mat4::IDENTITY,
        center + vec3(0.0, 1.88 + thick / 2.0, 0.0),
        vec3(width, thick, width),
        look.roof,
        faces,
    );
}

/// Whether the rock on `pos` is a lone outcrop on the Blightlands' ash: no rock beside it
/// and ash round it.
fn ash_outcrop(world: &World, pos: TilePos) -> bool {
    let at = |dx: i32, dy: i32| world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy));
    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    at(0, 0) == Terrain::Rock
        && sides.iter().all(|&(dx, dy)| at(dx, dy) != Terrain::Rock)
        && sides
            .iter()
            .any(|&(dx, dy)| at(dx, dy) == Terrain::BlightAsh)
}

/// Whether the rock on `pos` is a standing stone: a lone rock (no rock round it) on snow,
/// like the ring on Frostpeak's summit.
fn standing_stone(world: &World, pos: TilePos) -> bool {
    let at = |dx: i32, dy: i32| world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy));
    let lone =
        (-1..=1).all(|dy| (-1..=1).all(|dx| (dx, dy) == (0, 0) || at(dx, dy) != Terrain::Rock));
    lone && [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|&(dx, dy)| at(dx, dy) == Terrain::Snow)
}

/// A standing stone: a rough slab, narrower at the top, turned and leaning a little by the
/// tile's seed, with snow lying on its head. It stands on the tile's lowest corner.
fn draw_standing_stone(world: &World, pos: TilePos, lit: &mut LitBatch) {
    let mut s = crate::render::seed::Seeded::tile(pos.x ^ 0x51a7, pos.y);
    let corners = world.heights.tile_corners(pos.x, pos.y);
    let low = corners.iter().copied().fold(f32::MAX, f32::min);
    let base = vec3(pos.x as f32 + 0.5, low, pos.y as f32 + 0.5);
    let m = Mat4::from_translation(base)
        * Mat4::from_rotation_y(s.range(0.0, std::f32::consts::TAU))
        * Mat4::from_rotation_z(s.range(-0.07, 0.07))
        * Mat4::from_rotation_x(s.range(-0.05, 0.05));
    let rise = world.height_at(base.x, base.z) - low;
    let (w, d) = (s.range(0.56, 0.7), s.range(0.34, 0.42));
    let h = rise + s.range(1.7, 2.3);
    let lower = h * 0.62;
    let stone = pal::STANDING_STONE;
    lit.cube_in(&m, vec3(0.0, lower / 2.0, 0.0), vec3(w, lower, d), stone);
    let top = h - lower;
    let shoulder = s.range(-0.06, 0.06);
    lit.cube_in(
        &m,
        vec3(shoulder, lower + top / 2.0, 0.0),
        vec3(w * 0.8, top, d * 0.86),
        stone,
    );
    lit.cube_in(
        &m,
        vec3(shoulder, h + 0.04, 0.0),
        vec3(w * 0.84, 0.1, d * 0.9),
        pal::SNOW_CAP,
    );
}

/// The deck of a bridge or pier over water (`Heightfield::deck`): planks laid across the
/// way it runs, on a slab that follows the deck's corners, so a bridge climbs its end
/// ramps to the raised span. A beam closes each edge that is not against more deck, and
/// posts carry it down to the bed. Bridge tiles away from the water are drawn as ground.
fn draw_deck(world: &World, pos: TilePos, col: Color, lit: &mut LitBatch) {
    let Some(deck) = world.heights.deck(pos.x, pos.y) else {
        return;
    };
    let (x0, z0) = (pos.x as f32, pos.y as f32);
    let top = |u: f32, v: f32| vec3(x0 + u, deck.height_at(u, v), z0 + v);
    // Planks across the way the deck runs, some a little older; a plank's tone follows
    // its place along the deck, so it runs unbroken across a wide bridge.
    let along = if deck.along_x { pos.x } else { pos.y };
    let mut seed = crate::render::seed::Seeded::tile(along ^ 0x0b1d, deck.along_x as i32);
    for k in 0..PLANKS {
        let (a, b) = (k as f32 / PLANKS as f32, (k + 1) as f32 / PLANKS as f32);
        let pts = if deck.along_x {
            [top(a, 0.0), top(a, 1.0), top(b, 1.0), top(b, 0.0)]
        } else {
            [top(0.0, a), top(0.0, b), top(1.0, b), top(1.0, a)]
        };
        let tone = if seed.int(0, 2) == 0 {
            pal::BRIDGE_PLANK
        } else {
            col
        };
        facing(lit, pts, Vec3::Y, tone);
    }
    // A beam down each open edge, as deep as the slab.
    let down = vec3(0.0, -DECK, 0.0);
    for (dx, dy, a, b) in DECK_EDGES {
        if world.heights.deck(pos.x + dx, pos.y + dy).is_some() {
            continue;
        }
        let (p, q) = (top(a.0, a.1), top(b.0, b.1));
        let out = vec3(dx as f32, 0.0, dy as f32);
        facing(lit, [p, q, q + down, p + down], out, pal::BRIDGE_BEAM);
    }
    for (k, (cx, cy)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
        let (cx, cy) = (pos.x + cx, pos.y + cy);
        if let Some(height) = deck_post(world, pos, cx, cy) {
            let underside = deck.corners[k] - DECK;
            let bed = world.heights.corner(cx, cy);
            let inset = vec3(
                if cx == pos.x { 0.1 } else { -0.1 },
                0.0,
                if cy == pos.y { 0.1 } else { -0.1 },
            );
            let foot = vec3(cx as f32, bed - 0.05, cy as f32) + inset;
            let size = vec3(POST, underside + height - foot.y, POST);
            lit.block(foot, size, pal::BRIDGE_POST);
        }
    }
    if deck.bridge {
        draw_rails(world, pos, &deck, lit);
    }
}

/// The edges of a deck tile, each as its side (dx, dy) and its two ends as fractions of
/// the tile, west to east or north to south.
const DECK_EDGES: [(i32, i32, (f32, f32), (f32, f32)); 4] = [
    (0, -1, (0.0, 0.0), (1.0, 0.0)),
    (1, 0, (1.0, 0.0), (1.0, 1.0)),
    (0, 1, (0.0, 1.0), (1.0, 1.0)),
    (-1, 0, (0.0, 0.0), (0.0, 1.0)),
];

/// Whether bridge tile (x, y) carries a rail on its side (dx, dy): a bridge deck whose
/// neighbour that way is no deck and no ground to step onto (the water, a rock).
fn railed(world: &World, x: i32, y: i32, dx: i32, dy: i32) -> bool {
    let next = TilePos::new(x + dx, y + dy);
    world.heights.deck(x, y).is_some_and(|d| d.bridge)
        && world.heights.deck(next.x, next.y).is_none()
        && !world.get_terrain(next).is_walkable()
}

/// The rails along a bridge's sides over the water: a post at each corner (a taller,
/// stouter one where the rail ends at a bank) and a top and a middle rail between them
/// that follow the deck up its ramps. The ends that meet land stay open.
fn draw_rails(world: &World, pos: TilePos, deck: &Deck, lit: &mut LitBatch) {
    let (x0, z0) = (pos.x as f32, pos.y as f32);
    for (dx, dy, a, b) in DECK_EDGES {
        if !railed(world, pos.x, pos.y, dx, dy) {
            continue;
        }
        // On the deck, just inside its edge.
        let inset = vec3(dx as f32, 0.0, dy as f32) * -0.07;
        let at = |(u, v): (f32, f32)| vec3(x0 + u, deck.height_at(u, v), z0 + v) + inset;
        let (p, q) = (at(a), at(b));
        for (y, w) in [(RAIL, 0.09), (RAIL * 0.5, 0.07)] {
            let up = vec3(0.0, y, 0.0);
            lit.rod_in(&Mat4::IDENTITY, p + up, q + up, w, pal::BRIDGE_RAIL);
        }
        // A post at the first end, and at the second where the rail stops; the next tile
        // along sets its own first post.
        let (sx, sy) = ((b.0 - a.0) as i32, (b.1 - a.1) as i32);
        let ends = |ox: i32, oy: i32| !railed(world, pos.x + ox, pos.y + oy, dx, dy);
        for (end, last, open) in [(p, false, ends(-sx, -sy)), (q, true, ends(sx, sy))] {
            if last && !open {
                continue;
            }
            let (size, h) = if open {
                (0.17, RAIL + 0.16)
            } else {
                (0.12, RAIL + 0.04)
            };
            let base = end - vec3(0.0, 0.05, 0.0);
            lit.block(base, vec3(size, h + 0.05, size), pal::BRIDGE_BEAM);
        }
    }
}

/// How high a bridge's top rail runs above its deck.
const RAIL: f32 = 0.6;

/// How thick a bridge deck is.
const DECK: f32 = 0.22;
/// Planks across each deck tile.
const PLANKS: i32 = 3;
/// How thick the posts under a deck are.
const POST: f32 = 0.16;

/// Whether deck tile `pos` sets a post at its corner (cx, cy), and how far above the
/// deck's underside the post reaches: the outer corners of a deck stand on posts every
/// other tile, over the water only; every other post of a pier stands up through the
/// planks as a mooring post. Each corner is set by one tile only.
fn deck_post(world: &World, pos: TilePos, cx: i32, cy: i32) -> Option<f32> {
    if (cx + cy) % 2 != 0 {
        return None;
    }
    let around = [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)];
    let decks = around.map(|(x, y)| world.heights.deck(x, y));
    let owner = around.iter().zip(decks).find_map(|(&p, d)| d.map(|_| p))?;
    if owner != (pos.x, pos.y) || decks.iter().all(Option::is_some) {
        return None;
    }
    let deck = decks.iter().flatten().next()?;
    let over_water = around.iter().all(|&(x, y)| {
        let t = world.get_terrain(TilePos::new(x, y));
        t == Terrain::Water || world.heights.deck(x, y).is_some()
    });
    if !over_water {
        return None;
    }
    let mooring = !deck.bridge && (cx + cy) % 4 == 0;
    Some(if mooring { DECK + 0.28 } else { 0.0 })
}

/// A quad through `pts`, wound so that its lit side faces `out`.
fn facing(lit: &mut LitBatch, mut pts: [Vec3; 4], out: Vec3, col: Color) {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    if n.dot(out) < 0.0 {
        pts.reverse();
    }
    lit.quad(pts, col);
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
        DECK, ash_outcrop, biome_corner, block_height, block_span, ditch_trench, draw_deck,
        draw_standing_stone, draw_tile, fog_amount, ground_color, heights, is_cliff, mountain,
        open_faces, pal, ripple, slope_light, standing_stone, tile_triangles, water_tone,
    };
    use crate::render::lit::{Faces, LitBatch};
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

    /// A world of flat ground with a river on x 300..306 around row 300, crossed by a
    /// bridge 4 tiles long on row 300 whose deck ramps up from its banks to 0.4.
    fn bridge_world() -> World {
        use driftmoor_core::heightfield::Deck;
        let mut world = World::new();
        for y in 297..=303 {
            for x in 298..=307 {
                let t = if !(300..306).contains(&x) {
                    Terrain::Grass
                } else if y == 300 && (301..305).contains(&x) {
                    Terrain::Bridge
                } else if y == 300 {
                    Terrain::Grass
                } else {
                    Terrain::Water
                };
                world.tiles[(y * MAP_WIDTH + x) as usize] = t;
            }
        }
        let rise = |cx: i32| [0.0, 0.2, 0.4, 0.2, 0.0][(cx - 301) as usize];
        world.heights =
            std::sync::Arc::new(Heightfield::flat(MAP_WIDTH, MAP_HEIGHT).with_surfaces(
                |_, _| None,
                |x, y| {
                    (y == 300 && (301..305).contains(&x)).then(|| Deck {
                        corners: [rise(x), rise(x + 1), rise(x + 1), rise(x)],
                        along_x: true,
                        bridge: true,
                    })
                },
            ));
        world
    }

    #[test]
    fn a_bridge_deck_is_planked_along_its_ramp_with_beams_and_posts() {
        let world = bridge_world();
        let mut lit = LitBatch::new();
        draw_deck(&world, TilePos::new(302, 300), pal::BRIDGE, &mut lit);
        // Up to the deck's top (the rails above it aside): three planks, a beam down each
        // side over the water (none against the next deck tile), and one post (every other
        // corner, each set once) under it, two triangles a face.
        let low = |b: &LitBatch, top: f32| {
            let tris = b.triangles();
            tris.iter()
                .filter(|(p, _)| p.iter().all(|v| v.y <= top + 1e-4))
                .count()
        };
        assert_eq!(low(&lit, 0.4), 2 * (3 + 2 + 5));
        let tris = lit.triangles();
        let up: Vec<f32> = tris
            .iter()
            .filter(|(p, _)| (p[1] - p[0]).cross(p[2] - p[0]).normalize().y > 0.9)
            .filter(|(p, _)| {
                p.iter()
                    .all(|v| v.y > 0.4 - DECK + 0.01 && v.y <= 0.4 + 1e-4)
            })
            .flat_map(|(p, _)| p.iter().map(|v| v.y))
            .collect();
        // The planks (above the post's head) climb from 0.2 on the west edge to the span's 0.4 on the east edge.
        let (lo, hi) = up
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
        assert!(
            (lo - 0.2).abs() < 1e-5 && (hi - 0.4).abs() < 1e-5,
            "{lo} {hi}"
        );
        // Every face of the deck is lit from its outer side: none faces down into the water.
        assert!(
            tris.iter()
                .filter(|(p, _)| p.iter().all(|v| v.y <= 0.4 + 1e-4))
                .all(|(p, _)| (p[1] - p[0]).cross(p[2] - p[0]).normalize().y > -0.1),
            "a face is wound inwards"
        );
        // The post reaches from the ground up to the deck's underside.
        let post_top = 0.4 - DECK;
        assert!(
            tris.iter()
                .any(|(p, c)| *c != pal::BRIDGE && p.iter().all(|v| (v.y - post_top).abs() < 1e-5)),
            "no post under the deck"
        );
        // The end tile closes its bank side too.
        let mut end = LitBatch::new();
        draw_deck(&world, TilePos::new(301, 300), pal::BRIDGE, &mut end);
        assert_eq!(low(&end, 0.2), 2 * (3 + 3 + 5));
    }

    #[test]
    fn a_bridge_is_railed_along_the_water_and_open_at_its_banks() {
        let mut world = bridge_world();
        let mut lit = LitBatch::new();
        for x in 301..305 {
            draw_deck(&world, TilePos::new(x, 300), pal::BRIDGE, &mut lit);
        }
        let tris = lit.triangles();
        let rails: Vec<_> = tris
            .iter()
            .filter(|(p, _)| p.iter().all(|v| v.y > 0.5))
            .collect();
        // Rails run the length of both sides, just inside the deck's edges, and follow
        // the deck up its ramps: higher over the span than at the ends.
        for (side, near) in [("north", 300.0), ("south", 301.0)] {
            let along: Vec<_> = rails
                .iter()
                .flat_map(|(p, _)| p.iter())
                .filter(|v| (v.z - near).abs() < 0.2)
                .collect();
            let (west, east) = along
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.x), b.max(v.x)));
            assert!(west < 301.1 && east > 304.9, "{side} rail {west}..{east}");
            let top_at = |x: f32| {
                along
                    .iter()
                    .filter(|v| (v.x - x).abs() < 0.1)
                    .map(|v| v.y)
                    .fold(f32::MIN, f32::max)
            };
            assert!(top_at(303.0) > top_at(301.5) + 0.2, "{side} rail is flat");
        }
        // Nothing crosses onto the banks: the ends stay open to walk on to.
        let all = tris.iter().flat_map(|(p, _)| p.iter());
        assert!(all.clone().all(|v| (300.9..=305.1).contains(&v.x)));
        // Stout end posts stand taller where the rails meet the banks.
        let newel = all
            .filter(|v| v.x < 301.3)
            .map(|v| v.y)
            .fold(f32::MIN, f32::max);
        assert!(newel > 0.7, "end post {newel}");

        // A pier has no rails, only its mooring posts.
        let heights = world.heights.clone();
        world.heights =
            std::sync::Arc::new(Heightfield::flat(MAP_WIDTH, MAP_HEIGHT).with_surfaces(
                |_, _| None,
                |x, y| {
                    heights
                        .deck(x, y)
                        .map(|d| driftmoor_core::heightfield::Deck { bridge: false, ..d })
                },
            ));
        let mut pier = LitBatch::new();
        for x in 301..305 {
            draw_deck(&world, TilePos::new(x, 300), pal::BRIDGE, &mut pier);
        }
        let high = pier.triangles();
        assert!(
            high.iter().all(|(p, _)| p.iter().all(|v| v.y < 0.4 + 0.3)),
            "a pier is railed"
        );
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
        let mid = open_faces(&world, at(1), span(1), None);
        assert!(
            !mid.has(Faces::POS_X) && !mid.has(Faces::NEG_X),
            "no seams along the run"
        );
        assert!(mid.has(Faces::POS_Z) && mid.has(Faces::NEG_Z) && mid.has(Faces::TOP));
        assert!(!mid.has(Faces::BOTTOM));
        assert!(
            open_faces(&world, at(0), span(0), None).has(Faces::NEG_X),
            "the end of the wall is closed"
        );
        // A taller block beside a short one hides the short one's side, not the other way.
        let rock = block_height(&world, at(3)).unwrap();
        assert!(rock < 2.2);
        assert!(open_faces(&world, at(2), span(2), None).has(Faces::POS_X));
        assert!(!open_faces(&world, at(3), span(3), None).has(Faces::NEG_X));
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
    fn grass_a_tile_off_the_snow_is_already_frosted() {
        let world = World::new();
        let at = |x: i32, y: i32| world.get_terrain(TilePos::new(x, y));
        let grass = ground_color(Terrain::Grass).unwrap();
        // A corner whose own four tiles are grass, with snow one tile further out.
        let mut checked = 0;
        for cy in 220..300 {
            for cx in 380..520 {
                let own = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                    .iter()
                    .all(|(dx, dy)| at(cx + dx, cy + dy) == Terrain::Grass);
                let ring_snow = (-2..2)
                    .flat_map(|dy| (-2..2).map(move |dx| (dx, dy)))
                    .filter(|&(dx, dy)| at(cx + dx, cy + dy) == Terrain::Snow)
                    .count();
                let all_grass = (-2..2)
                    .flat_map(|dy| (-2..2).map(move |dx| (dx, dy)))
                    .all(|(dx, dy)| at(cx + dx, cy + dy) == Terrain::Grass);
                let c = biome_corner(&world, grass, cx, cy);
                if own && ring_snow >= 3 {
                    // Paler (bluer) than the grass round it, but still more green than snow.
                    assert!(c.b > grass.b * 1.2, "{cx},{cy}: {c:?}");
                    assert!(c.g > c.b, "{cx},{cy}: {c:?}");
                    checked += 1;
                } else if all_grass {
                    assert!((c.b - grass.b).abs() < 0.03, "{cx},{cy}: {c:?}");
                }
            }
        }
        assert!(checked > 20, "{checked} corners by the snow");
    }

    #[test]
    fn the_ditch_is_dug_earth_with_path_causeways_and_the_ash_beyond_is_littered() {
        let world = World::new();
        let y = crate::world::BLIGHT_DITCH_Y;
        let at = |x: i32, y: i32| world.get_terrain(TilePos::new(x, y));
        // The trench: a dark floor between lighter dug walls, nothing like lava.
        let x = 800;
        assert_eq!(
            ditch_trench(&world, TilePos::new(x, y)),
            Some(pal::BLIGHT_DITCH)
        );
        assert_eq!(
            ditch_trench(&world, TilePos::new(x, y + 1)),
            Some(pal::DITCH_BANK)
        );
        assert_eq!(
            ditch_trench(&world, TilePos::new(x, y - 1)),
            Some(pal::DITCH_BANK)
        );
        assert_eq!(ditch_trench(&world, TilePos::new(x, y - 4)), None);
        assert!(pal::BLIGHT_DITCH.r < 0.3 && pal::BLIGHT_DITCH.g > pal::BLIGHT_DITCH.b);
        // Where a road crosses, the ditch is a level causeway drawn as the road.
        let crossing = (crate::world::BLIGHT_WEST..=crate::world::BLIGHT_EAST)
            .find(|&x| heights::ditch_crossing(at, x, y))
            .expect("a road crosses the ditch");
        assert_eq!(ditch_trench(&world, TilePos::new(crossing, y)), None);
        assert_eq!(world.heights.tile_corners(crossing, y), [0.0; 4]);
        // Beyond it, dead trees stand on the ash and lone rocks are boulders, not blocks.
        let ash = |p: &TilePos| world.get_terrain(*p) == Terrain::BlightAsh;
        let north = (y - 120..y - 4).flat_map(|y| (700..900).map(move |x| TilePos::new(x, y)));
        let dead = world
            .objects
            .iter()
            .filter(|o| o.kind == crate::world::ObjectKind::Tree && ash(&o.pos))
            .filter(|o| {
                crate::render::trees::tree_look(&world, o.kind, o.pos)
                    == Some(crate::render::trees::TreeLook::Dead)
            })
            .count();
        assert!(dead > 100, "{dead} dead trees on the ash");
        let outcrops: Vec<TilePos> = north.filter(|&p| ash_outcrop(&world, p)).collect();
        assert!(!outcrops.is_empty());
        for p in outcrops {
            assert_eq!(block_height(&world, p), None);
            let mut b = LitBatch::new();
            // A camera straight over the far corner of the map: nothing is cut away.
            let sight =
                crate::render::sight::Sight::new(vec3(-9.0, 50.0, -9.0), vec3(-9.0, 0.0, -9.0));
            draw_tile(&world, p, &mut b, &sight);
            assert!(b.faces() > 20, "a lumpy boulder at {p:?}");
        }
    }

    #[test]
    fn frostpeaks_ring_is_standing_stones_in_the_snow() {
        let world = World::new();
        let summit = TilePos::new(678, 401);
        let ring: Vec<TilePos> = (-3..=3)
            .flat_map(|dy| (-3..=3).map(move |dx| TilePos::new(summit.x + dx, summit.y + dy)))
            .filter(|&p| world.get_terrain(p) == Terrain::Rock)
            .collect();
        assert!(ring.len() >= 6, "{} stones", ring.len());
        for &p in &ring {
            assert!(standing_stone(&world, p), "{p:?}");
            // Built of slabs (a stone, its head and its snow), not one plain box.
            let mut b = LitBatch::new();
            draw_standing_stone(&world, p, &mut b);
            assert!(b.faces() >= 15);
        }
        // Rock away from snow is not.
        let lone = (0..crate::types::SURFACE_H)
            .flat_map(|y| (0..MAP_WIDTH).map(move |x| TilePos::new(x, y)))
            .find(|&p| {
                world.get_terrain(p) == Terrain::Rock
                    && !mountain(&world, p)
                    && !standing_stone(&world, p)
            });
        assert!(lone.is_some());
    }

    #[test]
    fn water_is_pale_over_the_shallows_and_deep_over_the_bed() {
        let lum = |c: macroquad::prelude::Color| 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
        let (shallow, deep) = (water_tone(0.02, 1.0), water_tone(0.4, 1.0));
        assert!(lum(shallow) > lum(deep) + 0.1);
        assert_eq!(water_tone(0.4, 1.0), water_tone(2.0, 1.0));
        // The ripple only nudges the tone.
        for t in [0.0, 1.3, 7.9] {
            assert!((0.9..1.1).contains(&ripple(3.5, 8.2, t)));
        }
    }

    #[test]
    fn what_stands_in_the_water_floats_and_its_bed_lies_below() {
        let world = World::new();
        let water = (0..crate::types::SURFACE_H)
            .step_by(3)
            .flat_map(|y| (0..MAP_WIDTH).step_by(3).map(move |x| TilePos::new(x, y)))
            .find(|&p| {
                (-1..=1).all(|dy| {
                    (-1..=1).all(|dx| {
                        world.get_terrain(TilePos::new(p.x + dx, p.y + dy)) == Terrain::Water
                    })
                })
            })
            .expect("open water");
        let level = world.heights.water_level(water.x, water.y).unwrap();
        let on = crate::render::camera::tile_ground(&world, water);
        assert_eq!(on.y, level, "a fishing spot floats on the water");
        let bed = world.height_at(water.x as f32 + 0.5, water.y as f32 + 0.5);
        assert!(bed < level - 0.3, "bed {bed} under water at {level}");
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
