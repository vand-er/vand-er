//! Walls on tile edges and the doors in them (see `driftmoor_core::walls`): thin slabs
//! along the border between two tiles, so both tiles stay open floor.

use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::sight::{STUB, Sight};
use crate::types::TilePos;
use crate::world::{Terrain, World};
use driftmoor_core::walls::{DoorState, Material, Side};
use macroquad::prelude::*;

/// How thick an edge wall is drawn.
const THICK: f32 = 0.16;

/// The two ends of the edge `side` of tile `pos`, on the ground (x, height, z).
fn edge_ends(world: &World, pos: TilePos, side: Side) -> (Vec3, Vec3) {
    let [nw, ne, se, sw] = world.heights.tile_corners(pos.x, pos.y);
    let (x, z) = (pos.x as f32, pos.y as f32);
    let (a, b) = match side {
        Side::N => (vec3(x, nw, z), vec3(x + 1.0, ne, z)),
        Side::E => (vec3(x + 1.0, ne, z), vec3(x + 1.0, se, z + 1.0)),
        Side::S => (vec3(x, sw, z + 1.0), vec3(x + 1.0, se, z + 1.0)),
        Side::W => (vec3(x, nw, z), vec3(x, sw, z + 1.0)),
    };
    (a, b)
}

/// How high above the ground a wall of `material` stands (with its cap).
fn wall_top(material: Material) -> f32 {
    match material {
        Material::Timber => 2.02,
        Material::Stone => 2.5,
        Material::Fence => 1.1,
    }
}

/// The walls on the north and west edges of `pos` (each edge is drawn once, by the tile
/// south or east of it). A wall that hides the player from the camera (`sight`) is cut
/// down to a stub.
pub(crate) fn draw_edge_walls(world: &World, pos: TilePos, lit: &mut LitBatch, sight: &Sight) {
    let edges = world.edges_at(pos);
    if edges & driftmoor_core::walls::WALLS == 0 {
        return;
    }
    let material = Material::of(edges);
    for side in [Side::N, Side::W] {
        if edges & side.bit() != 0 {
            let (a, b) = edge_ends(world, pos, side);
            let top = a.y.max(b.y) + wall_top(material);
            let cut = sight.blocked_by_edge(vec2(a.x, a.z), vec2(b.x, b.z), top);
            draw_wall(world, pos, side, material, cut, lit);
        }
    }
}

/// One wall slab along an edge, from its lower end up, a little longer than the edge so
/// walls meeting at a corner close it. A `cut` wall is only a low stub.
fn draw_wall(
    world: &World,
    pos: TilePos,
    side: Side,
    material: Material,
    cut: bool,
    lit: &mut LitBatch,
) {
    let (a, b) = edge_ends(world, pos, side);
    let low = a.y.min(b.y);
    let mid = (a + b) * 0.5;
    let along_x = matches!(side, Side::N | Side::S);
    let span = |len: f32, thick: f32| {
        if along_x {
            vec3(len, 0.0, thick)
        } else {
            vec3(thick, 0.0, len)
        }
    };
    let slab = |lit: &mut LitBatch, from: f32, to: f32, len: f32, thick: f32, col: Color| {
        let size = span(len, thick) + vec3(0.0, to - from, 0.0);
        lit.block(vec3(mid.x, from, mid.z), size, col);
    };
    if cut && material != Material::Fence {
        let (col, thick) = match material {
            Material::Timber => (crate::render::ground::house_look(pos).wall, THICK),
            _ => (pal::CASTLE_WALL, THICK * 1.4),
        };
        slab(lit, low - 0.05, mid.y + STUB, 1.0 + THICK, thick, col);
        return;
    }
    match material {
        Material::Timber => {
            // In the region's style: its wall colour, and an eave shaped by its roofs.
            let look = crate::render::ground::house_look(pos);
            let top = mid.y + 1.9;
            slab(lit, low - 0.05, top, 1.0 + THICK, THICK, look.wall);
            // What the wall is made of, its corners where it turns or stops.
            let along = |dx: i32, dy: i32| {
                world.edges_at(TilePos::new(pos.x + dx, pos.y + dy)) & side.bit() != 0
            };
            let (back, on) = if along_x {
                (along(-1, 0), along(1, 0))
            } else {
                (along(0, -1), along(0, 1))
            };
            let run = crate::render::wall_finish::Run {
                foot: vec3(mid.x, low - 0.05, mid.z),
                len: 1.0 + THICK,
                thick: THICK,
                high: top - (low - 0.05),
                along_x,
                corners: [!back, !on],
            };
            crate::render::wall_finish::draw(lit, &look, &run);
            let (over, thick, deep) = match look.roof_kind {
                pal::RoofKind::Tiled => (2.0, 0.12, 2.2),
                pal::RoofKind::Slate => (2.2, 0.16, 2.4),
                pal::RoofKind::Thatch => (3.0, 0.24, 3.2),
                pal::RoofKind::Turf => (2.6, 0.28, 3.0),
                pal::RoofKind::Flags => (2.0, 0.26, 2.6),
                pal::RoofKind::Flat => (1.0, 0.16, 1.0),
            };
            let (len, depth) = (1.0 + over * THICK, THICK * deep);
            slab(lit, top, top + thick, len, depth, look.roof);
        }
        Material::Stone => {
            let top = mid.y + 2.2;
            slab(
                lit,
                low - 0.05,
                top,
                1.0 + THICK,
                THICK * 1.4,
                pal::CASTLE_WALL,
            );
            // A merlon in the middle of each edge, gaps at the ends: a battlemented top.
            slab(lit, top, top + 0.3, 0.45, THICK * 1.4, pal::CASTLE_WALL);
        }
        Material::Fence => {
            for end in [a, b] {
                lit.block(end - vec3(0.0, 0.1, 0.0), vec3(0.14, 1.1, 0.14), pal::FENCE);
            }
            for y in [0.75, 0.4] {
                let up = vec3(0.0, y, 0.0);
                lit.rod_in(&Mat4::IDENTITY, a + up, b + up, 0.085, pal::FENCE);
            }
        }
    }
}

/// A door leaf on the `side` edge of `pos`, hung from the edge's left end (looking out).
/// Shut, it fills the doorway; open, it has swung 90 degrees into the room. Where houses
/// are curtained (the desert), a curtain hangs there instead (`draw_curtain`).
pub(crate) fn draw_door(
    lit: &mut LitBatch,
    world: &World,
    pos: TilePos,
    side: Side,
    state: DoorState,
) {
    let (a, b) = edge_ends(world, pos, side);
    let ground = a.y.min(b.y);
    if crate::render::ground::house_look(pos).curtained {
        draw_curtain(lit, a, b, ground, state);
        return;
    }
    let (ox, oz) = side.delta();
    let out = vec3(ox as f32, 0.0, oz as f32);
    // The hinge sits just inside the doorway at one end of the edge.
    let hinge = vec3(a.x, ground, a.z) + (b - a).with_y(0.0).normalize() * 0.06 - out * 0.06;
    let leaf_dir = if state == DoorState::Closed {
        (b - a).with_y(0.0).normalize()
    } else {
        -out
    };
    let turn = (-leaf_dir.z).atan2(leaf_dir.x);
    let m = Mat4::from_translation(hinge) * Mat4::from_rotation_y(turn);
    const LEN: f32 = 0.88;
    const HIGH: f32 = 1.75;
    lit.cube_in(
        &m,
        vec3(LEN / 2.0, HIGH / 2.0, 0.0),
        vec3(LEN, HIGH, 0.08),
        pal::HOUSE_DOOR,
    );
    // Two iron straps and a ring for a handle.
    for y in [0.35, 1.4] {
        lit.cube_in(
            &m,
            vec3(LEN * 0.4, y, 0.0),
            vec3(LEN * 0.7, 0.07, 0.1),
            pal::IRON_DARK,
        );
    }
    lit.cube_in(
        &m,
        vec3(LEN - 0.12, 0.9, 0.0),
        vec3(0.06, 0.1, 0.14),
        pal::BRASS,
    );
    // A lintel over the doorway, the colour of the wall beside it.
    let lintel = match world.get_terrain(pos) {
        Terrain::WoodFloor => crate::render::ground::house_look(pos).wall,
        _ => pal::CASTLE_WALL,
    };
    let mid = (a + b) * 0.5;
    let size = if matches!(side, Side::N | Side::S) {
        vec3(1.0 + THICK, 0.15, THICK)
    } else {
        vec3(THICK, 0.15, 1.0 + THICK)
    };
    lit.block(vec3(mid.x, ground + 1.8, mid.z), size, lintel);
}

/// A curtain on a pole across the doorway from `a` to `b`: drawn across it when shut,
/// gathered at one end when open. https://oldschool.runescape.wiki/w/Door
fn draw_curtain(lit: &mut LitBatch, a: Vec3, b: Vec3, ground: f32, state: DoorState) {
    let along = (b - a).with_y(0.0).normalize();
    let turn = (-along.z).atan2(along.x);
    let m = Mat4::from_translation(vec3(a.x, ground, a.z)) * Mat4::from_rotation_y(turn);
    const HIGH: f32 = 1.78;
    lit.cube_in(
        &m,
        vec3(0.5, HIGH, 0.0),
        vec3(1.0 + THICK, 0.06, 0.06),
        pal::CURTAIN_POLE,
    );
    let (from, to, deep) = if state == DoorState::Closed {
        (0.06, 0.94, 0.04)
    } else {
        (0.04, 0.24, 0.14)
    };
    let (mid, w) = ((from + to) * 0.5, to - from);
    let hang = HIGH - 0.1;
    lit.cube_in(
        &m,
        vec3(mid, 0.1 + hang * 0.5, 0.0),
        vec3(w, hang, deep),
        pal::CURTAIN,
    );
    // A woven stripe across it.
    lit.cube_in(
        &m,
        vec3(mid, 1.2, 0.0),
        vec3(w + 0.01, 0.12, deep + 0.01),
        pal::CURTAIN_STRIPE,
    );
}
