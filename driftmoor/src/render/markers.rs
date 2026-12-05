//! Player markers in the world: outlined tiles (with labels), outlined objects and
//! highlighted monsters (a ring of their tiles and their name under them).

use crate::GameState;
use crate::render::camera::{tile_to_world_vec3, world_to_screen};
use crate::render::scene::within_view;
use crate::types::TilePos;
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

/// The marker colours' names, for the inventory's Tag options.
pub(crate) const COLOUR_NAMES: [&str; driftmoor_core::markers::TILE_COLOURS as usize] =
    ["green", "blue", "white", "red"];

pub(crate) fn tile_colour(index: u8) -> Color {
    TILE_COLOURS[index as usize % TILE_COLOURS.len()]
}

/// A square outline on the ground, `half` tiles out from `centre`, with a dark edge.
fn ground_square(centre: Vec3, half: f32, col: Color) {
    let c = centre + vec3(0.0, 0.03, 0.0);
    for (h, col) in [(half + 0.03, Color::new(0.0, 0.0, 0.0, 0.55)), (half, col)] {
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

/// The 3D part: tile and footprint outlines and object boxes (inside the 3D camera).
pub(crate) fn draw_markers(state: &GameState, view_r: i32, tick_alpha: f32) {
    let m = &state.settings.markers;
    let near = |p: TilePos| within_view(p, state.player_pos, view_r);
    for t in m.tiles.iter().filter(|t| near(t.pos)) {
        ground_square(tile_to_world_vec3(t.pos), 0.47, tile_colour(t.colour));
    }
    for &p in m.objects.iter().filter(|&&p| near(p)) {
        if state.world.object_at(p).is_none() {
            continue;
        }
        let c = tile_to_world_vec3(p);
        draw_cube_wires(
            c + vec3(0.0, 0.6, 0.0),
            vec3(0.96, 1.2, 0.96),
            OBJECT_COLOUR,
        );
        ground_square(c, 0.48, OBJECT_COLOUR);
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
            crate::render::actors::npc_world(n, tick_alpha),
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
        let w = measure_text(t, None, 15, 1.0).width;
        let (x, y) = ((at.x - w / 2.0).round(), at.y.round());
        draw_text(t, x + 1.0, y + 1.0, 15.0, Color::new(0.0, 0.0, 0.0, 0.8));
        draw_text(t, x, y, 15.0, col);
    };
    for t in m
        .tiles
        .iter()
        .filter(|t| !t.label.is_empty() && near(t.pos))
    {
        if let Some(p) = world_to_screen(cam, tile_to_world_vec3(t.pos)) {
            label(&t.label, p + vec2(0.0, 5.0), tile_colour(t.colour));
        }
    }
    for n in &state.npcs {
        let name = n.kind.stats().name;
        if !n.is_alive() || !near(n.pos) || !m.npc_tagged(name) {
            continue;
        }
        let at = crate::render::actors::npc_world(n, tick_alpha);
        if let Some(p) = world_to_screen(cam, at) {
            label(name, p + vec2(0.0, 18.0), NPC_COLOUR);
        }
    }
}
