//! One frame of the 3D view: where the player is drawn, the camera, and the world drawn
//! around them in order (terrain, objects, ground items, NPCs, bots, the player, projectiles).

use crate::assets::anim::{Act, Animator};
use crate::assets::item_models::ItemModels;
use crate::render::actors::{Animators, draw_bots, draw_npcs, draw_player};
use crate::render::camera::{interp_run_vec3, on_ground, tile_ground, tile_to_world_vec3};
use crate::render::effects::draw_tile_indicators;
use crate::render::objects::{draw_objects, draw_standards};
use crate::render::palette as pal;
use crate::render::terrain::draw_terrain;
use crate::tools::demo::Demo;
use crate::types::TilePos;
use crate::{GameState, render, ui::frame};
use driftmoor_core::floors::{FLOOR_HEIGHT, UpperFloor};
use macroquad::prelude::*;

/// What every drawing step of this frame shares.
pub(crate) struct Scene {
    pub(crate) cam: Camera3D,
    /// The player's drawn position (between tiles while walking).
    pub(crate) player_world: Vec3,
    pub(crate) player_act: Act,
    /// The death animation is showing (the player has not respawned yet).
    pub(crate) showing_death: bool,
    /// How far around the player the world is drawn, in tiles.
    pub(crate) view_r: i32,
    /// How far through the current tick this frame is, 0..1.
    pub(crate) tick_alpha: f32,
    pub(crate) dt: f32,
    /// The camera's line of sight to the player: walls and roofs across it are cut away.
    pub(crate) sight: render::sight::Sight,
}

/// Is `pos` inside the drawn square around the player, and in the same part of the map
/// (surface or one dungeon)? Anything else is skipped, as the terrain under it is not drawn.
pub(crate) fn within_view(pos: TilePos, player: TilePos, view_r: i32) -> bool {
    let (dx, dy) = (pos.x - player.x, pos.y - player.y);
    dx * dx + dy * dy <= view_r * view_r && crate::worldgen::same_area(pos, player)
}

impl Scene {
    pub(crate) fn new(
        state: &GameState,
        player_anim: &mut Animator,
        demo: Option<&Demo>,
        dt: f32,
        tick_alpha: f32,
    ) -> Self {
        let mut player_world = interp_run_vec3(
            state.player_prev_pos,
            state.player_mid_pos,
            state.player_pos,
            tick_alpha,
        );
        let player_act = state.action.act;
        // Visual-only placement: across the log balance or a shortcut (over the rock's
        // heights, since the player stays on the ground), lie where you fell.
        let mut sidle_face = None;
        if player_act.carries_player()
            && let Some(from) = state.action.from
        {
            let secs = if player_act == Act::Agility {
                2.0
            } else {
                player_act.period()
            };
            let k = (player_anim.t / secs).clamp(0.0, 1.0);
            let (a, b) = (
                tile_to_world_vec3(from),
                tile_to_world_vec3(state.player_pos),
            );
            player_world = a.lerp(b, k);
            // Side on along a ledge: look square to the way across.
            let along = (b - a).normalize_or_zero();
            if player_act == Act::Sidle {
                sidle_face = Some(vec3(-along.z, 0.0, along.x));
            }
        }
        // Standing on the ground: the camera, which looks at the player, follows the slope.
        player_world = on_ground(&state.world, player_world);
        let showing_death = player_act == Act::Death && state.player_prev_pos == state.player_pos;
        if showing_death && let Some(at) = state.action.target {
            player_world = tile_ground(&state.world, at);
        }
        let player_face = state
            .action
            .target
            // A player on the move faces the way they walk.
            .filter(|_| state.player_path.is_empty())
            .filter(|_| !matches!(player_act, Act::None | Act::Death | Act::Firemake))
            .map(|t| tile_ground(&state.world, t))
            .or_else(|| demo.and_then(|d| d.player_look(player_world, state.cam_yaw)));
        let player_face = sidle_face.map(|side| player_world + side).or(player_face);
        player_anim.update(
            dt,
            state.action.seq,
            player_world,
            player_face,
            &state.player_hitsplats,
            state.tick_count,
        );
        let cam_offset = vec3(
            state.cam_yaw.cos() * state.cam_pitch.cos() * state.cam_dist,
            state.cam_pitch.sin() * state.cam_dist,
            state.cam_yaw.sin() * state.cam_pitch.cos() * state.cam_dist,
        );
        let view = frame::view_rect();
        let cam = Camera3D {
            position: player_world + cam_offset,
            target: player_world + vec3(0.0, 0.8, 0.0),
            up: Vec3::Y,
            fovy: demo.map_or(0.78, |d| d.fovy()),
            aspect: Some(view.w / view.h),
            // GL viewports are measured from the bottom-left corner of the window.
            viewport: Some((
                view.x as i32,
                (screen_height() - view.y - view.h) as i32,
                view.w as i32,
                view.h as i32,
            )),
            ..Default::default()
        };
        // The player's view distance; a bare demo frame is wider and sees at least 40.
        let view_r = state.settings.view_distance as i32;
        let view_r = if frame::full_view() {
            view_r.max(40)
        } else {
            view_r
        };
        let sight = render::sight::Sight::new(cam.position, player_world);
        Scene {
            sight,
            cam,
            player_world,
            player_act,
            showing_death,
            view_r,
            tick_alpha,
            dt,
        }
    }
}

/// Draws the 3D world for this frame.
pub(crate) fn draw_world(
    state: &GameState,
    models: &mut ItemModels,
    anims: &mut Animators,
    s: &Scene,
    demo: Option<&Demo>,
) {
    let (cam, view_r) = (&s.cam, s.view_r);
    // Daylight sky above ground; darkness in the dungeons; each boss arena its own mood.
    // The ground fades into it.
    // Upstairs is open air: the building's surroundings show below.
    let upstairs = driftmoor_core::floors::floor_at(state.player_pos).map(|(_, f)| f);
    let fog = if upstairs.is_some() {
        pal::SKY
    } else if state.player_pos.y >= crate::worldgen::DUNGEON_Y {
        pal::DUNGEON_DARK
    } else if let Some(arena) = driftmoor_core::arenas::arena_at(state.player_pos) {
        crate::render::arenas::sky(arena.mood)
    } else {
        pal::SKY
    };
    clear_background(fog);
    if let Some(floor) = upstairs {
        draw_below(state, s, floor, fog);
    }
    set_camera(cam);
    draw_terrain(&state.world, state.player_pos, view_r, fog, &s.sight);
    draw_tile_indicators(
        &state.world,
        &state.player_path,
        &state.settings.display,
        state.ui.hovered_tile,
        state.player_pos,
    );
    render::markers::draw_markers(state, view_r, s.tick_alpha);
    draw_objects(&state.world, state.player_pos, view_r, fog);
    draw_standards(
        &state.world,
        &state.cw,
        s.player_world,
        state.player_pos,
        view_r,
    );
    for g in &state.world.ground_items {
        if !within_view(g.pos, state.player_pos, view_r) || state.settings.hides_pile(g) {
            continue;
        }
        let gp = tile_ground(&state.world, g.pos);
        models.draw_ground(g.stack, gp, g.id);
    }
    draw_npcs(state, &mut anims.npcs, s);
    draw_bots(state, &mut anims.bots, s, demo);
    draw_player(state, &mut anims.player, s);
    render::roofs::draw_roofs(
        &state.world,
        state.player_pos,
        state.settings.display.hide_roofs,
        &s.sight,
        view_r,
        fog,
    );
    for proj in &state.projectiles {
        render::effects::draw_projectile(&state.world, proj);
    }
}

/// Upstairs (OSRS planes 1-3): the ground around the building, drawn where it would be
/// below this floor (`FLOOR_HEIGHT` a plane down, under the floor's footprint) and greyed,
/// so the floor reads as standing above it. The floor itself is drawn after, on top.
fn draw_below(state: &GameState, s: &Scene, floor: &UpperFloor, fog: Color) {
    let (ox, oy) = floor.offset();
    // A surface point P shows at P + shift.
    let shift = vec3(ox as f32, -(floor.plane as f32) * FLOOR_HEIGHT, oy as f32);
    let cam = Camera3D {
        position: s.cam.position - shift,
        target: s.cam.target - shift,
        up: s.cam.up,
        fovy: s.cam.fovy,
        aspect: s.cam.aspect,
        viewport: s.cam.viewport,
        ..Default::default()
    };
    set_camera(&cam);
    let ground = floor.to_ground(state.player_pos);
    let sight = render::sight::Sight::new(cam.position, s.player_world - shift);
    draw_terrain(&state.world, ground, s.view_r, fog, &sight);
    draw_objects(&state.world, ground, s.view_r, fog);
    render::roofs::draw_roofs(
        &state.world,
        ground,
        state.settings.display.hide_roofs,
        &sight,
        s.view_r,
        fog,
    );
    // Grey it over in screen space; the depth it left keeps the floor on top of it.
    set_default_camera();
    let v = frame::view_rect();
    draw_rectangle(v.x, v.y, v.w, v.h, pal::BELOW_FLOOR_WASH);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_past_the_drawn_terrain_are_culled() {
        let me = TilePos { x: 100, y: 100 };
        assert!(within_view(TilePos { x: 118, y: 82 }, me, 26));
        assert!(
            !within_view(TilePos { x: 126, y: 80 }, me, 26),
            "the drawn area is round"
        );
        assert!(!within_view(TilePos { x: 127, y: 100 }, me, 26));
        assert!(!within_view(TilePos { x: 100, y: 60 }, me, 26));
    }
}
