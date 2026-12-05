//! Player markers in the world: outlined tiles (with labels), outlined objects and
//! highlighted monsters (a ring of their tiles and their name under them).

use crate::GameState;
use crate::render::camera::{tile_ground, tile_to_world_vec3, world_to_screen};
use crate::render::scene::within_view;
use crate::types::TilePos;
use crate::world::World;
use macroquad::prelude::*;

/// Tile marker colours, stepped through by "Recolour tile".
pub(crate) const TILE_COLOURS: [Color; driftmoor_core::markers::TILE_COLOURS as usize] = [
    Color::new(0.35, 1.0, 0.55, 1.0),
    Color::new(0.4, 0.63, 1.0, 1.0),
    Color::new(0.95, 0.95, 0.95, 1.0),
    Color::new(1.0, 0.35, 0.35, 1.0),
];
pub(crate) const OBJECT_COLOUR: Color = Color::new(1.0, 0.67, 0.16, 1.0);
pub(crate) const NPC_COLOUR: Color = Color::new(0.24, 0.9, 1.0, 1.0);
/// The route guide's dots.
const ROUTE_COLOUR: Color = Color::new(1.0, 0.85, 0.25, 1.0);
/// The quest guidance colour: the outline and arrow over a quest step's target.
pub(crate) const QUEST_COLOUR: Color = Color::new(0.85, 0.5, 1.0, 1.0);

/// The NPC the tracked quest step points at, while it is in view.
fn quest_npc(state: &GameState, view_r: i32) -> Option<&crate::combat::Npc> {
    let (_, id) = state.quest_target()?;
    let n = state.npcs.iter().find(|n| n.id == id)?;
    within_view(n.pos, state.player_pos, view_r).then_some(n)
}

/// The marker colours' names, for the inventory's Tag options.
pub(crate) const COLOUR_NAMES: [&str; driftmoor_core::markers::TILE_COLOURS as usize] =
    ["green", "blue", "white", "red"];

pub(crate) fn tile_colour(index: u8) -> Color {
    TILE_COLOURS[index as usize % TILE_COLOURS.len()]
}

/// A square outline on the ground, `half` tiles out from `centre` (only its x and z
/// count), with a dark edge. Each side follows the slope of the ground under it.
fn ground_square(world: &World, centre: Vec3, half: f32, col: Color) {
    let lift = |x: f32, z: f32| vec3(x, world.height_at(x, z) + 0.03, z);
    for (h, col) in [(half + 0.03, Color::new(0.0, 0.0, 0.0, 0.55)), (half, col)] {
        let corners = [(-h, -h), (h, -h), (h, h), (-h, h)];
        // Short pieces, so a side over several tiles bends with the ground.
        let pieces = (h * 4.0).ceil().max(1.0) as i32;
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            for k in 0..pieces {
                let (s, t) = (k as f32 / pieces as f32, (k + 1) as f32 / pieces as f32);
                let p = |u: f32| {
                    lift(
                        centre.x + a.0 + (b.0 - a.0) * u,
                        centre.z + a.1 + (b.1 - a.1) * u,
                    )
                };
                draw_line_3d(p(s), p(t), col);
            }
        }
    }
}

/// The 3D part: tile and footprint outlines and object boxes (inside the 3D camera).
pub(crate) fn draw_markers(state: &GameState, view_r: i32, tick_alpha: f32) {
    let m = &state.settings.markers;
    let near = |p: TilePos| within_view(p, state.player_pos, view_r);
    for t in m.tiles.iter().filter(|t| near(t.pos)) {
        ground_square(
            &state.world,
            tile_to_world_vec3(t.pos),
            0.47,
            tile_colour(t.colour),
        );
    }
    for &p in m.objects.iter().filter(|&&p| near(p)) {
        if state.world.object_at(p).is_none() {
            continue;
        }
        let c = tile_ground(&state.world, p);
        draw_cube_wires(
            c + vec3(0.0, 0.6, 0.0),
            vec3(0.96, 1.2, 0.96),
            OBJECT_COLOUR,
        );
        ground_square(&state.world, c, 0.48, OBJECT_COLOUR);
    }
    // The route guide: a dot on each tile of the way ahead.
    for &p in state.route.iter().take(60).filter(|&&p| near(p)) {
        let c = tile_ground(&state.world, p) + vec3(0.0, 0.05, 0.0);
        draw_cube(c, vec3(0.16, 0.02, 0.16), None, ROUTE_COLOUR);
    }
    if let Some(n) = quest_npc(state, view_r) {
        let half = n.kind.size() as f32 / 2.0 - 0.03;
        let at = crate::render::actors::npc_world(&state.world, n, tick_alpha);
        ground_square(&state.world, at, half + 0.04, QUEST_COLOUR);
        ground_square(&state.world, at, half - 0.04, QUEST_COLOUR);
    }
    if m.npcs.is_empty() {
        return;
    }
    for n in &state.npcs {
        if !n.is_alive() || !near(n.pos) || !m.npc_tagged(n.kind.stats().name) {
            continue;
        }
        let half = n.kind.size() as f32 / 2.0 - 0.03;
        ground_square(
            &state.world,
            crate::render::actors::npc_world(&state.world, n, tick_alpha),
            half,
            NPC_COLOUR,
        );
    }
}

/// The 2D part: tile labels and highlighted monsters' names (after the 3D world).
pub(crate) fn draw_marker_text(state: &GameState, cam: &Camera3D, view_r: i32, tick_alpha: f32) {
    let m = &state.settings.markers;
    let near = |p: TilePos| within_view(p, state.player_pos, view_r);
    let label = |t: &str, at: Vec2, col: Color| {
        crate::render::text::centred_shadow(t, at.x, at.y, 15.0, col);
    };
    for t in m
        .tiles
        .iter()
        .filter(|t| !t.label.is_empty() && near(t.pos))
    {
        if let Some(p) = world_to_screen(cam, tile_ground(&state.world, t.pos)) {
            label(&t.label, p + vec2(0.0, 5.0), tile_colour(t.colour));
        }
    }
    // Quest guidance: a bobbing arrow over the step's target.
    if let Some(n) = quest_npc(state, view_r) {
        let head = n.kind.size() as f32 * 1.7 + 0.5;
        let at =
            crate::render::actors::npc_world(&state.world, n, tick_alpha) + vec3(0.0, head, 0.0);
        if let Some(p) = world_to_screen(cam, at) {
            let bob = (get_time() * 4.0).sin() as f32 * 3.0;
            down_arrow(p + vec2(0.0, bob - 10.0), QUEST_COLOUR);
        }
    }
    for n in &state.npcs {
        let name = n.kind.stats().name;
        if !n.is_alive() || !near(n.pos) || !m.npc_tagged(name) {
            continue;
        }
        let at = crate::render::actors::npc_world(&state.world, n, tick_alpha);
        if let Some(p) = world_to_screen(cam, at) {
            label(name, p + vec2(0.0, 18.0), NPC_COLOUR);
        }
    }
}

/// A thick arrow pointing down at `tip`, with a dark edge.
pub(crate) fn down_arrow(tip: Vec2, col: Color) {
    let (w, h, stem_w, stem_h) = (11.0, 12.0, 4.0, 10.0);
    let head = [tip, tip + vec2(-w, -h), tip + vec2(w, -h)];
    let stem = Rect::new(
        tip.x - stem_w,
        tip.y - h - stem_h,
        stem_w * 2.0,
        stem_h + 1.0,
    );
    let dark = Color::new(0.0, 0.0, 0.0, 0.8);
    draw_rectangle(stem.x - 1.5, stem.y - 1.5, stem.w + 3.0, stem.h, dark);
    draw_triangle_lines(head[0], head[1], head[2], 3.0, dark);
    draw_rectangle(stem.x, stem.y, stem.w, stem.h, col);
    draw_triangle(head[0], head[1], head[2], col);
}
