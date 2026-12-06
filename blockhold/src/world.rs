//! Chunked voxel world: terrain generation for both dimensions, meshing, BFS lighting,
//! fluid flow, sapling growth, explosions, portals and per-block chest storage.

use crate::atlas::TextureAtlas;
use crate::item::{Block, ItemStack};
use macroquad::prelude::*;
use noise::{NoiseFn, Perlin};
use std::collections::{HashMap, HashSet, VecDeque};

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_HEIGHT: usize = 64;
const CS: i32 = CHUNK_SIZE as i32;
const CH: i32 = CHUNK_HEIGHT as i32;

/// Chunks generated per frame while walking, and meshes rebuilt per frame.
const GEN_PER_FRAME: usize = 3;
const MESH_PER_FRAME: usize = 8;

pub const SEA_LEVEL: i32 = 22;

/// Maps a 0..15 light level to a vertex brightness multiplier.
pub fn light_brightness(level: u8) -> f32 {
    0.06 + 0.94 * 0.82_f32.powi(15 - level.min(15) as i32)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dimension {
    Overworld,
    Underworld,
}

pub type ChestInv = [Option<ItemStack>; 27];
type Blocks = [[[Block; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];
type Light = [[[u8; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];

pub struct Chunk {
    pub blocks: Blocks,
    /// Packed light: high nibble = sky light, low nibble = block light.
    pub light: Light,
    pub opaque: Vec<Mesh>,
    pub translucent: Vec<Mesh>,
    pub dirty: bool,
}

fn chunk_of(wx: i32, wz: i32) -> (i32, i32) {
    (wx.div_euclid(CS), wz.div_euclid(CS))
}

fn local(wx: i32, wz: i32) -> (usize, usize) {
    (wx.rem_euclid(CS) as usize, wz.rem_euclid(CS) as usize)
}

impl Chunk {
    pub fn empty(blocks: Blocks) -> Self {
        Self {
            blocks,
            light: [[[0u8; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE],
            opaque: Vec::new(),
            translucent: Vec::new(),
            dirty: true,
        }
    }

    pub fn generate(cx: i32, cz: i32, perlin: &Perlin, dim: Dimension) -> Self {
        let mut blocks = [[[Block::Air; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];
        match dim {
            Dimension::Overworld => gen_overworld(cx, cz, perlin, &mut blocks),
            Dimension::Underworld => gen_underworld(cx, cz, perlin, &mut blocks),
        }
        Self::empty(blocks)
    }
}

pub fn terrain_height(perlin: &Perlin, wx: f64, wz: f64) -> i32 {
    let n1 = perlin.get([wx * 0.02, wz * 0.02]);
    let n2 = perlin.get([wx * 0.06, wz * 0.06]) * 0.35;
    ((n1 + n2) * 13.0 + 26.0).clamp(5.0, (CHUNK_HEIGHT - 8) as f64) as i32
}

fn gen_overworld(cx: i32, cz: i32, perlin: &Perlin, blocks: &mut Blocks) {
    for x in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            let wx = (cx * CS + x as i32) as f64;
            let wz = (cz * CS + z as i32) as f64;
            let height = terrain_height(perlin, wx, wz);
            let beach = height <= SEA_LEVEL + 1;

            for y in 0..CH {
                let wy = y as f64;
                let cave_a = perlin.get([wx * 0.055, wy * 0.075, wz * 0.055]);
                let cave_b = perlin.get([wx * 0.055 + 100.0, wy * 0.075, wz * 0.055 + 100.0]);
                let is_cave =
                    y > 2 && y < height - 2 && (cave_a * cave_a + cave_b * cave_b) < 0.018;

                let b = if y == 0 {
                    Block::Bedrock
                } else if is_cave {
                    if y <= 6 { Block::Lava } else { Block::Air }
                } else if y < height - 3 {
                    let ore_n = perlin.get([wx * 0.22 + 31.7, wy * 0.22, wz * 0.22 - 12.3]);
                    if y < 14 && ore_n > 0.62 {
                        Block::DiamondOre
                    } else if y < 32 && ore_n > 0.52 {
                        Block::IronOre
                    } else if ore_n > 0.45 {
                        Block::CoalOre
                    } else {
                        Block::Stone
                    }
                } else if y < height {
                    if beach { Block::Sand } else { Block::Dirt }
                } else if y == height {
                    if beach { Block::Sand } else { Block::Grass }
                } else if y <= SEA_LEVEL {
                    Block::Water
                } else {
                    Block::Air
                };
                blocks[x][y as usize][z] = b;
            }

            // Trees, kept away from chunk edges so they never need neighbour chunks.
            let h = height as usize;
            if !beach
                && (3..CHUNK_SIZE - 3).contains(&x)
                && (3..CHUNK_SIZE - 3).contains(&z)
                && h + 7 < CHUNK_HEIGHT
                && blocks[x][h][z] == Block::Grass
            {
                let tree_n = perlin.get([wx * 0.73 + 0.5, wz * 0.73 + 0.5]);
                if tree_n > 0.55 {
                    blocks[x][h][z] = Block::Dirt;
                    for lx in (x - 2)..=(x + 2) {
                        for lz in (z - 2)..=(z + 2) {
                            for ly in (h + 3)..=(h + 6) {
                                let edge = (lx as i32 - x as i32).abs() == 2
                                    && (lz as i32 - z as i32).abs() == 2;
                                let top = ly >= h + 5;
                                let r = if top { 1 } else { 2 };
                                if (lx as i32 - x as i32).abs() <= r
                                    && (lz as i32 - z as i32).abs() <= r
                                    && !edge
                                    && blocks[lx][ly][lz] == Block::Air
                                {
                                    blocks[lx][ly][lz] = Block::Leaves;
                                }
                            }
                        }
                    }
                    for ty in 1..=5 {
                        blocks[x][h + ty][z] = Block::Log;
                    }
                }
            }
        }
    }
}

fn gen_underworld(cx: i32, cz: i32, perlin: &Perlin, blocks: &mut Blocks) {
    let lava_sea = 14;
    for x in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            let wx = (cx * CS + x as i32) as f64;
            let wz = (cz * CS + z as i32) as f64;
            for y in 0..CH {
                if y == 0 || y == CH - 1 {
                    blocks[x][y as usize][z] = Block::Bedrock;
                    continue;
                }
                let wy = y as f64;
                // Bias toward solid near floor and ceiling so caverns form in the middle.
                let bias = ((wy - 32.0) / 32.0).powi(2) * 0.6;
                let cavern = perlin.get([wx * 0.04, wy * 0.06, wz * 0.04]) + bias;
                blocks[x][y as usize][z] = if cavern > -0.05 {
                    let glow = perlin.get([wx * 0.18, wy * 0.18, wz * 0.18]);
                    if y > 40 && glow > 0.55 {
                        Block::Glowshard
                    } else {
                        Block::Cinderrock
                    }
                } else if y <= lava_sea {
                    Block::Lava
                } else {
                    Block::Air
                };
            }
        }
    }
}

const FACES: [([i32; 3], [[f32; 3]; 4], f32); 6] = [
    (
        [0, 1, 0],
        [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]],
        1.0,
    ),
    (
        [0, -1, 0],
        [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
        0.5,
    ),
    (
        [0, 0, 1],
        [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]],
        0.8,
    ),
    (
        [0, 0, -1],
        [[1., 0., 0.], [0., 0., 0.], [0., 1., 0.], [1., 1., 0.]],
        0.8,
    ),
    (
        [1, 0, 0],
        [[1., 0., 1.], [1., 0., 0.], [1., 1., 0.], [1., 1., 1.]],
        0.65,
    ),
    (
        [-1, 0, 0],
        [[0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.]],
        0.65,
    ),
];
const FACE_UVS: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];

/// Accumulates quads, starting a new mesh whenever u16 indices would overflow.
struct MeshBuilder {
    meshes: Vec<Mesh>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl MeshBuilder {
    fn new() -> Self {
        Self {
            meshes: Vec::new(),
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn quad(&mut self, corners: [Vec3; 4], uv_min: Vec2, uv_max: Vec2, color: Color) {
        if self.vertices.len() + 4 > u16::MAX as usize {
            self.flush();
        }
        let start = self.vertices.len() as u16;
        for i in 0..4 {
            let u = if FACE_UVS[i][0] == 0.0 {
                uv_min.x
            } else {
                uv_max.x
            };
            let v = if FACE_UVS[i][1] == 0.0 {
                uv_min.y
            } else {
                uv_max.y
            };
            self.vertices
                .push(Vertex::new2(corners[i], vec2(u, v), color));
        }
        self.indices
            .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    }

    fn flush(&mut self) {
        if !self.vertices.is_empty() {
            self.meshes.push(Mesh {
                vertices: std::mem::take(&mut self.vertices),
                indices: std::mem::take(&mut self.indices),
                texture: None,
            });
        }
    }

    fn finish(mut self) -> Vec<Mesh> {
        self.flush();
        self.meshes
    }
}

pub struct World {
    pub chunks: HashMap<(i32, i32), Chunk>,
    pub perlin: Perlin,
    pub dimension: Dimension,
    pub fluid_queue: VecDeque<(i32, i32, i32, Block, u8)>,
    pub fluid_timer: f32,
    pub saplings: Vec<(i32, i32, i32, f32)>,
    pub chests: HashMap<(i32, i32, i32), ChestInv>,
    /// Maximum sky light this frame (15 at noon, dimmer at night).
    pub sky_level: u8,
}

impl World {
    pub fn new(seed: u32, dimension: Dimension) -> Self {
        Self {
            chunks: HashMap::new(),
            perlin: Perlin::new(seed),
            dimension,
            fluid_queue: VecDeque::new(),
            fluid_timer: 0.0,
            saplings: Vec::new(),
            chests: HashMap::new(),
            sky_level: 15,
        }
    }

    // ---------------------------------------------------------------- block access

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> Block {
        if !(0..CH).contains(&wy) {
            return Block::Air;
        }
        let (lx, lz) = local(wx, wz);
        match self.chunks.get(&chunk_of(wx, wz)) {
            Some(c) => c.blocks[lx][wy as usize][lz],
            None => Block::Air,
        }
    }

    pub fn is_loaded(&self, wx: i32, wz: i32) -> bool {
        self.chunks.contains_key(&chunk_of(wx, wz))
    }

    /// Writes a block without lighting or simulation side effects. Marks neighbours dirty
    /// when the block sits on a chunk border so their faces get rebuilt.
    fn set_block_raw(&mut self, wx: i32, wy: i32, wz: i32, block: Block) -> bool {
        if !(1..CH).contains(&wy) {
            return false;
        }
        let key = chunk_of(wx, wz);
        let (lx, lz) = local(wx, wz);
        let Some(chunk) = self.chunks.get_mut(&key) else {
            return false;
        };
        chunk.blocks[lx][wy as usize][lz] = block;
        chunk.dirty = true;
        let mut neighbours = Vec::new();
        if lx == 0 {
            neighbours.push((key.0 - 1, key.1));
        }
        if lx == CHUNK_SIZE - 1 {
            neighbours.push((key.0 + 1, key.1));
        }
        if lz == 0 {
            neighbours.push((key.0, key.1 - 1));
        }
        if lz == CHUNK_SIZE - 1 {
            neighbours.push((key.0, key.1 + 1));
        }
        for n in neighbours {
            if let Some(c) = self.chunks.get_mut(&n) {
                c.dirty = true;
            }
        }
        true
    }

    /// Player/gameplay block edit: updates lighting, wakes fluids, tracks saplings & chests.
    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, block: Block) {
        let old = self.get_block(wx, wy, wz);
        if !self.set_block_raw(wx, wy, wz, block) {
            return;
        }
        if old == Block::Chest && block != Block::Chest {
            self.chests.remove(&(wx, wy, wz));
        }
        match block {
            Block::Sapling => self.saplings.push((wx, wy, wz, 15.0)),
            Block::Chest => {
                self.chests.entry((wx, wy, wz)).or_insert([None; 27]);
            }
            Block::Water => self.fluid_queue.push_back((wx, wy, wz, block, 5)),
            Block::Lava => self.fluid_queue.push_back((wx, wy, wz, block, 3)),
            _ => {}
        }
        self.wake_fluids_around(wx, wy, wz);
        let (cx, cz) = chunk_of(wx, wz);
        self.relight_around(cx, cz);
    }

    fn wake_fluids_around(&mut self, wx: i32, wy: i32, wz: i32) {
        for (dx, dy, dz) in [(0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
            let nb = self.get_block(wx + dx, wy + dy, wz + dz);
            if nb.is_fluid() {
                let spread = if nb == Block::Water { 5 } else { 3 };
                self.fluid_queue
                    .push_back((wx + dx, wy + dy, wz + dz, nb, spread));
            }
        }
    }

    /// Removes and returns a chest's contents (used when the chest is broken).
    pub fn take_chest_contents(&mut self, pos: (i32, i32, i32)) -> Vec<ItemStack> {
        self.chests
            .remove(&pos)
            .map(|inv| inv.iter().flatten().copied().collect())
            .unwrap_or_default()
    }

    pub fn surface_height(&self, wx: i32, wz: i32) -> i32 {
        for y in (0..CH - 1).rev() {
            let b = self.get_block(wx, y, wz);
            if b.is_solid() || b.is_fluid() {
                return y;
            }
        }
        0
    }

    // ---------------------------------------------------------------- simulation

    /// Fluid flow, water/lava mixing and sapling growth.
    pub fn tick_simulation(&mut self, dt: f32) {
        let mut grown = Vec::new();
        for (i, sap) in self.saplings.iter_mut().enumerate() {
            sap.3 -= dt;
            if sap.3 <= 0.0 {
                grown.push(i);
            }
        }
        for idx in grown.into_iter().rev() {
            let (sx, sy, sz, _) = self.saplings.swap_remove(idx);
            if self.get_block(sx, sy, sz) == Block::Sapling {
                self.grow_tree(sx, sy, sz);
            }
        }

        self.fluid_timer += dt;
        if self.fluid_timer < 0.25 {
            return;
        }
        self.fluid_timer = 0.0;

        let mut touched: HashSet<(i32, i32)> = HashSet::new();
        let batch = self.fluid_queue.len().min(96);
        for _ in 0..batch {
            let Some((x, y, z, fluid, steps)) = self.fluid_queue.pop_front() else {
                break;
            };
            if self.get_block(x, y, z) != fluid {
                continue;
            }
            let other = if fluid == Block::Water {
                Block::Lava
            } else {
                Block::Water
            };

            if y > 1 {
                let below = self.get_block(x, y - 1, z);
                if below.is_replaceable() {
                    if self.set_block_raw(x, y - 1, z, fluid) {
                        touched.insert(chunk_of(x, z));
                        self.fluid_queue.push_back((x, y - 1, z, fluid, steps));
                    }
                    continue;
                } else if below == other {
                    self.set_block_raw(
                        x,
                        y - 1,
                        z,
                        if below == Block::Lava {
                            Block::Obsidian
                        } else {
                            Block::Stone
                        },
                    );
                    touched.insert(chunk_of(x, z));
                    continue;
                }
            }

            if steps > 1 {
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, nz) = (x + dx, z + dz);
                    let nb = self.get_block(nx, y, nz);
                    if nb.is_replaceable() {
                        if self.set_block_raw(nx, y, nz, fluid) {
                            touched.insert(chunk_of(nx, nz));
                            self.fluid_queue.push_back((nx, y, nz, fluid, steps - 1));
                        }
                    } else if nb == other {
                        self.set_block_raw(nx, y, nz, Block::Cobblestone);
                        touched.insert(chunk_of(nx, nz));
                    }
                }
            }
        }
        if !touched.is_empty() {
            let region: Vec<(i32, i32)> = touched.into_iter().collect();
            self.relight_chunks(&region);
        }
    }

    fn grow_tree(&mut self, wx: i32, wy: i32, wz: i32) {
        if wy + 7 >= CH {
            return;
        }
        for lx in (wx - 2)..=(wx + 2) {
            for lz in (wz - 2)..=(wz + 2) {
                for ly in (wy + 2)..=(wy + 5) {
                    let r = if ly >= wy + 4 { 1 } else { 2 };
                    if (lx - wx).abs() <= r
                        && (lz - wz).abs() <= r
                        && self.get_block(lx, ly, lz) == Block::Air
                    {
                        self.set_block_raw(lx, ly, lz, Block::Leaves);
                    }
                }
            }
        }
        for ty in 0..5 {
            self.set_block_raw(wx, wy + ty, wz, Block::Log);
        }
        let (cx, cz) = chunk_of(wx, wz);
        self.relight_around(cx, cz);
    }

    /// Spherical explosion. Chains into any TNT caught in the blast.
    /// Returns the centres of every detonation (for damage) and items from broken chests.
    pub fn explode(&mut self, center: (i32, i32, i32), radius: i32) -> (Vec<Vec3>, Vec<ItemStack>) {
        let mut pending = vec![center];
        let mut centres = Vec::new();
        let mut spilled = Vec::new();
        let mut touched: HashSet<(i32, i32)> = HashSet::new();
        while let Some((cx, cy, cz)) = pending.pop() {
            if centres.len() > 24 {
                break;
            }
            centres.push(vec3(cx as f32 + 0.5, cy as f32 + 0.5, cz as f32 + 0.5));
            let r2 = radius * radius + radius / 2;
            for dx in -radius..=radius {
                for dy in -radius..=radius {
                    for dz in -radius..=radius {
                        if dx * dx + dy * dy + dz * dz > r2 {
                            continue;
                        }
                        let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                        let b = self.get_block(x, y, z);
                        match b {
                            Block::Air
                            | Block::Bedrock
                            | Block::Obsidian
                            | Block::Water
                            | Block::Lava => {}
                            _ => {
                                if b == Block::Tnt && (x, y, z) != (cx, cy, cz) {
                                    pending.push((x, y, z));
                                }
                                if b == Block::Chest {
                                    spilled.extend(self.take_chest_contents((x, y, z)));
                                }
                                if self.set_block_raw(x, y, z, Block::Air) {
                                    touched.insert(chunk_of(x, z));
                                }
                            }
                        }
                    }
                }
            }
            for dx in -radius - 1..=radius + 1 {
                for dz in -radius - 1..=radius + 1 {
                    for dy in -radius - 1..=radius + 1 {
                        let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                        if self.get_block(x, y, z).is_fluid()
                            && (dx.abs() > radius - 1
                                || dy.abs() > radius - 1
                                || dz.abs() > radius - 1)
                        {
                            let b = self.get_block(x, y, z);
                            self.fluid_queue.push_back((
                                x,
                                y,
                                z,
                                b,
                                if b == Block::Water { 5 } else { 3 },
                            ));
                        }
                    }
                }
            }
        }
        let mut region: HashSet<(i32, i32)> = HashSet::new();
        for (x, z) in touched {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    region.insert((x + dx, z + dz));
                }
            }
        }
        let region: Vec<(i32, i32)> = region.into_iter().collect();
        self.relight_chunks(&region);
        (centres, spilled)
    }

    // ---------------------------------------------------------------- portals

    /// Lights a 2x3 portal inside an obsidian frame (4 wide x 5 tall, either axis)
    /// when `(wx, wy, wz)` is one of the interior cells.
    pub fn try_ignite_portal(&mut self, wx: i32, wy: i32, wz: i32) -> bool {
        for axis_x in [true, false] {
            for off_h in [0, -1] {
                for off_v in [0, -1, -2] {
                    let (ox, oy, oz) = if axis_x {
                        (wx + off_h, wy + off_v, wz)
                    } else {
                        (wx, wy + off_v, wz + off_h)
                    };
                    if self.portal_frame_ok(ox, oy, oz, axis_x) {
                        for h in 0..2 {
                            for v in 0..3 {
                                let (px, pz) = if axis_x { (ox + h, oz) } else { (ox, oz + h) };
                                self.set_block_raw(px, oy + v, pz, Block::Portal);
                            }
                        }
                        let (cx, cz) = chunk_of(ox, oz);
                        self.relight_around(cx, cz);
                        return true;
                    }
                }
            }
        }
        false
    }

    fn portal_frame_ok(&self, ox: i32, oy: i32, oz: i32, axis_x: bool) -> bool {
        let at = |h: i32, v: i32| {
            if axis_x {
                self.get_block(ox + h, oy + v, oz)
            } else {
                self.get_block(ox, oy + v, oz + h)
            }
        };
        for h in 0..2 {
            for v in 0..3 {
                if !at(h, v).is_replaceable() {
                    return false;
                }
            }
            if at(h, -1) != Block::Obsidian || at(h, 3) != Block::Obsidian {
                return false;
            }
        }
        (0..3).all(|v| at(-1, v) == Block::Obsidian && at(2, v) == Block::Obsidian)
    }

    /// Builds a lit portal with a small clearing near (wx, wz) and returns where
    /// the player should stand (just in front of it, not inside it).
    pub fn create_arrival_portal(&mut self, wx: i32, wz: i32) -> Vec3 {
        self.ensure_loaded_around(wx, wz, 1);
        let base_y = match self.dimension {
            Dimension::Overworld => (self.surface_height(wx, wz) + 1).clamp(SEA_LEVEL + 1, CH - 8),
            Dimension::Underworld => 24,
        };
        // Clear a 6x6x5 room and lay an obsidian floor.
        for dx in -2..=3 {
            for dz in -2..=3 {
                self.set_block_raw(wx + dx, base_y - 1, wz + dz, Block::Obsidian);
                for dy in 0..5 {
                    self.set_block_raw(wx + dx, base_y + dy, wz + dz, Block::Air);
                }
            }
        }
        for h in -1..=2 {
            for v in -1..=3 {
                let frame = h == -1 || h == 2 || v == -1 || v == 3;
                self.set_block_raw(
                    wx + h,
                    base_y + v,
                    wz,
                    if frame {
                        Block::Obsidian
                    } else {
                        Block::Portal
                    },
                );
            }
        }
        let (cx, cz) = chunk_of(wx, wz);
        self.relight_around(cx, cz);
        vec3(wx as f32 + 1.0, base_y as f32, wz as f32 + 2.5)
    }

    // ---------------------------------------------------------------- lighting

    /// Effective light 0..15 at a block, respecting the current sky level.
    pub fn get_light(&self, wx: i32, wy: i32, wz: i32) -> u8 {
        if wy < 0 {
            return 0;
        }
        if wy >= CH {
            return self.sky_level;
        }
        let (lx, lz) = local(wx, wz);
        match self.chunks.get(&chunk_of(wx, wz)) {
            Some(c) => {
                let p = c.light[lx][wy as usize][lz];
                (p >> 4).min(self.sky_level).max(p & 0x0F)
            }
            None => self.sky_level,
        }
    }

    /// Raw sky light (ignores time of day) — used for undead burning in daylight.
    pub fn get_sky_light(&self, wx: i32, wy: i32, wz: i32) -> u8 {
        if !(0..CH).contains(&wy) {
            return 15;
        }
        let (lx, lz) = local(wx, wz);
        self.chunks
            .get(&chunk_of(wx, wz))
            .map(|c| c.light[lx][wy as usize][lz] >> 4)
            .unwrap_or(15)
    }

    /// Changes the time-of-day light level; all meshes are rebuilt gradually.
    pub fn set_sky_level(&mut self, level: u8) {
        if level != self.sky_level {
            self.sky_level = level;
            for c in self.chunks.values_mut() {
                c.dirty = true;
            }
        }
    }

    pub fn relight_around(&mut self, cx: i32, cz: i32) {
        let mut region = Vec::with_capacity(9);
        for dx in -1..=1 {
            for dz in -1..=1 {
                region.push((cx + dx, cz + dz));
            }
        }
        self.relight_chunks(&region);
    }

    /// Recomputes sky and block light from scratch for the given chunks, seeding the
    /// flood fill with light that bleeds in from loaded neighbours.
    pub fn relight_chunks(&mut self, region: &[(i32, i32)]) {
        let set: HashSet<(i32, i32)> = region
            .iter()
            .copied()
            .filter(|k| self.chunks.contains_key(k))
            .collect();
        let mut sun_q: VecDeque<(i32, i32, i32, u8)> = VecDeque::new();
        let mut blk_q: VecDeque<(i32, i32, i32, u8)> = VecDeque::new();
        let base_sun: u8 = if self.dimension == Dimension::Underworld {
            7
        } else {
            0
        };
        let open_sky = self.dimension == Dimension::Overworld;

        for &(cx, cz) in &set {
            let chunk = self.chunks.get_mut(&(cx, cz)).unwrap();
            chunk.dirty = true;
            for x in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    let mut exposed = open_sky;
                    for y in (0..CHUNK_HEIGHT).rev() {
                        let b = chunk.blocks[x][y][z];
                        if !b.is_transparent() {
                            exposed = false;
                        }
                        let sun = if exposed { 15 } else { base_sun };
                        let emit = b.light_emission();
                        chunk.light[x][y][z] = (sun << 4) | emit;
                        let wx = cx * CS + x as i32;
                        let wz = cz * CS + z as i32;
                        if exposed {
                            // Only cells next to something darker need to spread sunlight.
                            let edge =
                                x == 0 || z == 0 || x == CHUNK_SIZE - 1 || z == CHUNK_SIZE - 1;
                            let shaded = edge
                                || [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(
                                    |(dx, dz)| {
                                        let nx = (x as i32 + dx) as usize;
                                        let nz = (z as i32 + dz) as usize;
                                        (y..CHUNK_HEIGHT)
                                            .any(|yy| !chunk.blocks[nx][yy][nz].is_transparent())
                                    },
                                );
                            if shaded || y == 0 {
                                sun_q.push_back((wx, y as i32, wz, 15));
                            }
                        }
                        if emit > 1 {
                            blk_q.push_back((wx, y as i32, wz, emit));
                        }
                    }
                }
            }
        }

        // Seed from neighbouring chunks' border cells so light crosses into the region.
        for &(cx, cz) in &set {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nk = (cx + dx, cz + dz);
                if set.contains(&nk) {
                    continue;
                }
                let Some(nc) = self.chunks.get(&nk) else {
                    continue;
                };
                for i in 0..CHUNK_SIZE {
                    let (lx, lz) = match (dx, dz) {
                        (1, 0) => (0, i),
                        (-1, 0) => (CHUNK_SIZE - 1, i),
                        (0, 1) => (i, 0),
                        _ => (i, CHUNK_SIZE - 1),
                    };
                    for y in 0..CHUNK_HEIGHT {
                        let p = nc.light[lx][y][lz];
                        let wx = nk.0 * CS + lx as i32;
                        let wz = nk.1 * CS + lz as i32;
                        if (p >> 4) > 1 {
                            sun_q.push_back((wx, y as i32, wz, p >> 4));
                        }
                        if (p & 0x0F) > 1 {
                            blk_q.push_back((wx, y as i32, wz, p & 0x0F));
                        }
                    }
                }
            }
        }

        self.flood(&mut sun_q, true);
        self.flood(&mut blk_q, false);
    }

    fn flood(&mut self, q: &mut VecDeque<(i32, i32, i32, u8)>, sky: bool) {
        const DIRS: [(i32, i32, i32); 6] = [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];
        while let Some((x, y, z, level)) = q.pop_front() {
            if level <= 1 {
                continue;
            }
            for (dx, dy, dz) in DIRS {
                let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                if !(0..CH).contains(&ny) {
                    continue;
                }
                let (lx, lz) = local(nx, nz);
                let Some(c) = self.chunks.get_mut(&chunk_of(nx, nz)) else {
                    continue;
                };
                let b = c.blocks[lx][ny as usize][lz];
                if !b.is_transparent() {
                    continue;
                }
                let atten = if sky && (b == Block::Leaves || b == Block::Water) {
                    2
                } else {
                    1
                };
                let next = level.saturating_sub(atten);
                let cur = c.light[lx][ny as usize][lz];
                let cur_v = if sky { cur >> 4 } else { cur & 0x0F };
                if next > cur_v {
                    c.light[lx][ny as usize][lz] = if sky {
                        (next << 4) | (cur & 0x0F)
                    } else {
                        (cur & 0xF0) | next
                    };
                    c.dirty = true;
                    q.push_back((nx, ny, nz, next));
                }
            }
        }
    }

    // ---------------------------------------------------------------- streaming & meshing

    /// Synchronously generates every chunk within `radius` chunks of a block position.
    pub fn ensure_loaded_around(&mut self, wx: i32, wz: i32, radius: i32) {
        let (pcx, pcz) = chunk_of(wx, wz);
        let mut new = Vec::new();
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let k = (pcx + dx, pcz + dz);
                if !self.chunks.contains_key(&k) {
                    self.chunks
                        .insert(k, Chunk::generate(k.0, k.1, &self.perlin, self.dimension));
                    new.push(k);
                }
            }
        }
        if !new.is_empty() {
            self.after_generate(&new);
        }
    }

    fn after_generate(&mut self, new: &[(i32, i32)]) {
        for &(cx, cz) in new {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(c) = self.chunks.get_mut(&(cx + dx, cz + dz)) {
                    c.dirty = true;
                }
            }
        }
        self.relight_chunks(new);
    }

    /// Streams in nearby chunks (closest first) and rebuilds a budget of dirty meshes.
    pub fn update_chunks(&mut self, player_pos: Vec3, view_distance: i32) {
        let (pcx, pcz) = chunk_of(player_pos.x.floor() as i32, player_pos.z.floor() as i32);
        let gen_radius = view_distance + 1;

        let mut missing = Vec::new();
        for dx in -gen_radius..=gen_radius {
            for dz in -gen_radius..=gen_radius {
                let k = (pcx + dx, pcz + dz);
                if !self.chunks.contains_key(&k) {
                    missing.push((dx * dx + dz * dz, k));
                }
            }
        }
        missing.sort_unstable();
        let new: Vec<(i32, i32)> = missing
            .into_iter()
            .take(GEN_PER_FRAME)
            .map(|(_, k)| k)
            .collect();
        for &k in &new {
            self.chunks
                .insert(k, Chunk::generate(k.0, k.1, &self.perlin, self.dimension));
        }
        if !new.is_empty() {
            self.after_generate(&new);
        }

        let mut dirty: Vec<(i32, (i32, i32))> = self
            .chunks
            .iter()
            .filter(|&(&(cx, cz), c)| {
                c.dirty && (cx - pcx).abs() <= view_distance && (cz - pcz).abs() <= view_distance
            })
            .map(|(&(cx, cz), _)| ((cx - pcx).pow(2) + (cz - pcz).pow(2), (cx, cz)))
            .collect();
        dirty.sort_unstable();
        for (_, coord) in dirty.into_iter().take(MESH_PER_FRAME) {
            let (opaque, translucent) = self.build_mesh(coord.0, coord.1);
            if let Some(c) = self.chunks.get_mut(&coord) {
                c.opaque = opaque;
                c.translucent = translucent;
                c.dirty = false;
            }
        }
    }

    /// Fast block/light lookup for meshing: stays inside the chunk when possible.
    fn sample(&self, chunk: &Chunk, cx: i32, cz: i32, x: i32, y: i32, z: i32) -> (Block, u8) {
        if !(0..CH).contains(&y) {
            return (Block::Air, self.sky_level);
        }
        if (0..CS).contains(&x) && (0..CS).contains(&z) {
            let p = chunk.light[x as usize][y as usize][z as usize];
            let l = (p >> 4).min(self.sky_level).max(p & 0x0F);
            (chunk.blocks[x as usize][y as usize][z as usize], l)
        } else {
            let (wx, wz) = (cx * CS + x, cz * CS + z);
            (self.get_block(wx, y, wz), self.get_light(wx, y, wz))
        }
    }

    fn build_mesh(&self, cx: i32, cz: i32) -> (Vec<Mesh>, Vec<Mesh>) {
        let Some(chunk) = self.chunks.get(&(cx, cz)) else {
            return (Vec::new(), Vec::new());
        };
        let mut opaque = MeshBuilder::new();
        let mut translucent = MeshBuilder::new();
        let ox = (cx * CS) as f32;
        let oz = (cz * CS) as f32;

        for x in 0..CS {
            for y in 0..CH {
                for z in 0..CS {
                    let block = chunk.blocks[x as usize][y as usize][z as usize];
                    if block == Block::Air {
                        continue;
                    }
                    let base = vec3(ox + x as f32, y as f32, oz + z as f32);

                    if block.is_cross_sprite() {
                        let (_, l) = self.sample(chunk, cx, cz, x, y, z);
                        let l = l.max(block.light_emission());
                        let br = light_brightness(l);
                        let col = Color::new(br, br, br, 1.0);
                        let (uv0, uv1) = TextureAtlas::uv_rect(block.texture_slot(2));
                        let (a, b) = (0.15, 0.85);
                        let quads = [
                            [
                                vec3(a, 0., a),
                                vec3(b, 0., b),
                                vec3(b, 1., b),
                                vec3(a, 1., a),
                            ],
                            [
                                vec3(a, 0., b),
                                vec3(b, 0., a),
                                vec3(b, 1., a),
                                vec3(a, 1., b),
                            ],
                        ];
                        for q in quads {
                            opaque.quad(q.map(|c| base + c), uv0, uv1, col);
                        }
                        continue;
                    }

                    for (face_idx, (normal, corners, shade)) in FACES.iter().enumerate() {
                        let (nb, nl) =
                            self.sample(chunk, cx, cz, x + normal[0], y + normal[1], z + normal[2]);
                        let visible = if block.is_fluid() || block.is_translucent() {
                            nb != block && nb.is_transparent()
                        } else {
                            nb.is_transparent()
                                && !(block == Block::Leaves
                                    && nb == Block::Leaves
                                    && face_idx % 2 == 1)
                        };
                        if !visible {
                            continue;
                        }
                        let l = if block.light_emission() > 0 { 15 } else { nl };
                        let br = light_brightness(l) * shade;
                        let col = Color::new(br, br, br, 1.0);
                        let (uv0, uv1) = TextureAtlas::uv_rect(block.texture_slot(face_idx));
                        let mut quad = corners.map(|c| base + vec3(c[0], c[1], c[2]));
                        // Water surfaces sit slightly below the block top.
                        if block == Block::Water && nb != Block::Water {
                            for v in quad.iter_mut() {
                                if v.y > base.y + 0.5
                                    && self.get_block(cx * CS + x, y + 1, cz * CS + z)
                                        != Block::Water
                                {
                                    v.y -= 0.12;
                                }
                            }
                        }
                        if block.is_translucent() {
                            translucent.quad(quad, uv0, uv1, col);
                        } else {
                            opaque.quad(quad, uv0, uv1, col);
                        }
                    }
                }
            }
        }
        (opaque.finish(), translucent.finish())
    }

    // ---------------------------------------------------------------- picking

    /// Voxel DDA raycast. Returns (hit block, face normal) for the first targetable block.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<([i32; 3], [i32; 3])> {
        let mut cell = [
            origin.x.floor() as i32,
            origin.y.floor() as i32,
            origin.z.floor() as i32,
        ];
        let d = [dir.x, dir.y, dir.z];
        let o = [origin.x, origin.y, origin.z];
        let mut step = [0i32; 3];
        let mut t_max = [f32::INFINITY; 3];
        let mut t_delta = [f32::INFINITY; 3];
        for i in 0..3 {
            if d[i] > 0.0 {
                step[i] = 1;
                t_max[i] = ((cell[i] + 1) as f32 - o[i]) / d[i];
                t_delta[i] = 1.0 / d[i];
            } else if d[i] < 0.0 {
                step[i] = -1;
                t_max[i] = (o[i] - cell[i] as f32) / -d[i];
                t_delta[i] = -1.0 / d[i];
            }
        }
        loop {
            let axis = if t_max[0] < t_max[1] {
                if t_max[0] < t_max[2] { 0 } else { 2 }
            } else if t_max[1] < t_max[2] {
                1
            } else {
                2
            };
            if t_max[axis] > max_dist {
                return None;
            }
            cell[axis] += step[axis];
            t_max[axis] += t_delta[axis];
            let mut normal = [0i32; 3];
            normal[axis] = -step[axis];
            let b = self.get_block(cell[0], cell[1], cell[2]);
            if !matches!(b, Block::Air | Block::Water | Block::Lava | Block::Portal) {
                return Some((cell, normal));
            }
        }
    }

    pub fn draw(
        &self,
        player_pos: Vec3,
        view_distance: i32,
        texture: &Texture2D,
        translucent_pass: bool,
    ) {
        let (pcx, pcz) = chunk_of(player_pos.x.floor() as i32, player_pos.z.floor() as i32);
        for (&(cx, cz), chunk) in &self.chunks {
            if (cx - pcx).abs() > view_distance || (cz - pcz).abs() > view_distance {
                continue;
            }
            let meshes = if translucent_pass {
                &chunk.translucent
            } else {
                &chunk.opaque
            };
            for mesh in meshes {
                draw_mesh_textured(mesh, texture);
            }
        }
    }
}

/// Like `draw_mesh`, but takes the atlas texture as a parameter so chunk meshes don't each
/// need their own handle.
fn draw_mesh_textured(mesh: &Mesh, texture: &Texture2D) {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.texture(Some(texture));
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(&mesh.vertices, &mesh.indices);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_world() -> World {
        let mut w = World::new(42, Dimension::Overworld);
        let mut blocks = [[[Block::Air; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                blocks[x][0][z] = Block::Bedrock;
                for y in 1..30 {
                    blocks[x][y][z] = Block::Stone;
                }
                blocks[x][30][z] = Block::Grass;
            }
        }
        for cx in -1..=1 {
            for cz in -1..=1 {
                w.chunks.insert((cx, cz), Chunk::empty(blocks));
            }
        }
        let all: Vec<_> = w.chunks.keys().copied().collect();
        w.relight_chunks(&all);
        w
    }

    #[test]
    fn generation_has_bedrock_and_surface() {
        let mut w = World::new(7, Dimension::Overworld);
        w.ensure_loaded_around(0, 0, 1);
        assert_eq!(w.chunks.len(), 9);
        assert_eq!(w.get_block(3, 0, 3), Block::Bedrock);
        assert!(w.surface_height(3, 3) > 3);
        let mut u = World::new(7, Dimension::Underworld);
        u.ensure_loaded_around(0, 0, 0);
        assert_eq!(u.get_block(1, CH - 1, 1), Block::Bedrock);
    }

    #[test]
    fn sunlight_and_torchlight() {
        let mut w = flat_world();
        assert_eq!(w.get_light(5, 31, 5), 15);
        // Dig a covered pit: it should be dark, then lit by a torch.
        for y in 25..30 {
            w.set_block(5, y, 5, Block::Air);
        }
        w.set_block(5, 30, 5, Block::Stone);
        assert!(
            w.get_light(5, 25, 5) < 4,
            "pit light {}",
            w.get_light(5, 25, 5)
        );
        w.set_block(5, 25, 5, Block::Torch);
        assert!(w.get_light(5, 27, 5) >= 12);
        // Night caps sky light but not block light.
        w.set_sky_level(4);
        assert_eq!(w.get_light(8, 31, 8), 4);
        assert!(w.get_light(5, 27, 5) >= 12);
    }

    #[test]
    fn light_crosses_chunk_borders() {
        let mut w = flat_world();
        // Tunnel across the x=0 chunk border, roofed, with a torch on one side.
        for x in -4..4 {
            w.set_block(x, 29, 3, Block::Air);
        }
        w.set_block(-3, 29, 3, Block::Torch);
        assert!(w.get_light(1, 29, 3) >= 10, "got {}", w.get_light(1, 29, 3));
    }

    #[test]
    fn portal_ignites_in_both_axes() {
        for axis_x in [true, false] {
            let mut w = flat_world();
            let at = |h: i32| if axis_x { (2 + h, 4) } else { (4, 2 + h) };
            for h in -1..=2 {
                for v in -1..=3 {
                    let frame = h == -1 || h == 2 || v == -1 || v == 3;
                    let (x, z) = at(h);
                    w.set_block(
                        x,
                        31 + v,
                        z,
                        if frame { Block::Obsidian } else { Block::Air },
                    );
                }
            }
            let (x, z) = at(1);
            assert!(w.try_ignite_portal(x, 33, z));
            let (x, z) = at(0);
            assert_eq!(w.get_block(x, 31, z), Block::Portal);
        }
    }

    #[test]
    fn arrival_portal_is_walkable() {
        let mut w = World::new(9, Dimension::Underworld);
        let p = w.create_arrival_portal(0, 0);
        assert!(!crate::player::Player::aabb_hits(&w, p));
        assert!(
            w.get_block(p.x.floor() as i32, p.y as i32 - 1, p.z.floor() as i32)
                .is_solid()
        );
        assert_eq!(w.get_block(0, 24, 0), Block::Portal);
    }

    #[test]
    fn explosion_carves_and_chains() {
        let mut w = flat_world();
        w.set_block(0, 29, 0, Block::Tnt);
        w.set_block(3, 29, 0, Block::Tnt);
        w.set_block(1, 29, 0, Block::Chest);
        w.chests.get_mut(&(1, 29, 0)).unwrap()[0] =
            Some(ItemStack::new(crate::item::Item::Coal, 5));
        let (centres, spilled) = w.explode((0, 29, 0), 3);
        assert_eq!(centres.len(), 2, "second TNT should chain");
        assert_eq!(w.get_block(0, 29, 0), Block::Air);
        assert_eq!(w.get_block(6, 29, 0), Block::Air);
        assert_eq!(w.get_block(0, 0, 0), Block::Bedrock);
        assert_eq!(spilled.len(), 1);
    }

    #[test]
    fn water_flows_and_lava_makes_obsidian() {
        let mut w = flat_world();
        w.set_block(0, 31, 0, Block::Water);
        for _ in 0..20 {
            w.tick_simulation(0.3);
        }
        assert_eq!(w.get_block(2, 31, 0), Block::Water);
        assert_eq!(w.get_block(9, 31, 0), Block::Air, "spread is bounded");
        // Pour lava next to the pool.
        w.set_block(5, 31, 0, Block::Lava);
        for _ in 0..20 {
            w.tick_simulation(0.3);
        }
        let mixed = (2..8).any(|x| {
            matches!(
                w.get_block(x, 31, 0),
                Block::Cobblestone | Block::Obsidian | Block::Stone
            )
        });
        assert!(mixed);
    }

    #[test]
    fn sapling_grows() {
        let mut w = flat_world();
        w.set_block(3, 31, 3, Block::Sapling);
        w.tick_simulation(16.0);
        assert_eq!(w.get_block(3, 31, 3), Block::Log);
        assert_eq!(w.get_block(3, 35, 3), Block::Log);
        assert_eq!(w.get_block(4, 34, 4), Block::Leaves);
    }

    #[test]
    fn raycast_hits_face() {
        let w = flat_world();
        let hit = w.raycast(vec3(2.5, 33.0, 2.5), vec3(0.0, -1.0, 0.0), 5.0);
        assert_eq!(hit, Some(([2, 30, 2], [0, 1, 0])));
        assert_eq!(
            w.raycast(vec3(2.5, 40.0, 2.5), vec3(0.0, 1.0, 0.0), 5.0),
            None
        );
    }

    #[test]
    fn meshing_splits_large_chunks() {
        let mut w = World::new(1, Dimension::Overworld);
        // Checkerboard is the worst case for face count.
        let mut blocks = [[[Block::Air; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_HEIGHT {
                for z in 0..CHUNK_SIZE {
                    if (x + y + z) % 2 == 0 {
                        blocks[x][y][z] = Block::Stone;
                    }
                }
            }
        }
        w.chunks.insert((0, 0), Chunk::empty(blocks));
        let (opaque, _) = w.build_mesh(0, 0);
        assert!(opaque.len() > 1);
        assert!(opaque.iter().all(|m| m.vertices.len() <= u16::MAX as usize));
    }
}
