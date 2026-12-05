// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use driftmoor_core::{
    banner_clash, bots, clues, combat, creatures, economy, event, items, keep, legacy, projectiles, pvm, quests, random_events, rng, skilling_expanded, special_combat, spells, trade, types, world, worldgen,
};

mod render;
use render::actors::{draw_creature_3d, draw_hitsplats_and_name, npc_weapon};
use render::camera::{interp_tile_vec3, screen_pick, screen_ray_to_ground, tile_to_world_vec3, world_to_screen};
use render::effects::draw_firework;
use render::objects::draw_transport;
mod assets;
mod tools;
mod audio;
mod clash_hud;
#[cfg(test)]
mod feature_tests;
mod frame;
mod save;
mod sim;
use sim::state::{GameState, PendingInteraction};
mod help;
mod login;
#[cfg(test)]
mod tests;
mod xp_drops;
mod ui;
#[cfg(test)]
mod worldgen_tests;

use assets::anim::Act;
use banner_clash::CwTeam;
use combat::{Npc, NpcKind};
use macroquad::prelude::*;
use types::{
    ChatMessage, EquipSlot, MAP_HEIGHT, MAP_WIDTH,
    Skill, TICK_DURATION, TilePos,
};
use sim::command::Command;
use ui::{
    MenuOption, RightClickMenu, draw_hud_and_handle_ui, in_game_view,
};
use world::{ObjectKind, Terrain};

/// Seconds between autosaves.
#[cfg(not(target_arch = "wasm32"))]
const AUTOSAVE_SECS: f64 = 60.0;
/// In a browser, closing the tab gives the game no chance to save, so save more often.
#[cfg(target_arch = "wasm32")]
const AUTOSAVE_SECS: f64 = 15.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Driftmoor".to_string(),
        // Fixed frame: the interface is laid out for exactly this size.
        window_width: frame::FRAME_W as i32,
        window_height: frame::FRAME_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    crate::rng::seed((macroquad::miniquad::date::now() * 1000.0) as u64);
    // Building the world takes a moment: show a message first (in a browser nothing
    // appears at all until a frame has been presented).
    for _ in 0..2 {
        clear_background(Color::from_rgba(20, 16, 12, 255));
        let msg = "Driftmoor - building the world...";
        let size = measure_text(msg, None, 28, 1.0);
        let ink = Color::from_rgba(230, 220, 190, 255);
        draw_text(msg, (screen_width() - size.width) / 2.0, screen_height() / 2.0, 28.0, ink);
        next_frame().await;
    }
    let mut state = GameState::new().await;
    let mut models = assets::item_models::ItemModels::new();
    let mut icons_built = false;
    state.creative = tools::creative::enabled_by_env();
    state.creative_labels = state.creative;
    let mut tour = tools::tour::Tour::from_env();
    let mut demo = tools::demo::Demo::from_env();
    let mut tick_accumulator = 0.0f32;
    // Closing the window saves first.
    prevent_quit();
    let mut login = Some(login::LoginScreen::new());
    let mut next_autosave = 0.0f64;
    let mut player_anim = assets::anim::Animator::new(0.0, 0);
    let mut npc_anims: std::collections::HashMap<usize, assets::anim::Animator> = Default::default();
    let mut bot_anims: std::collections::HashMap<usize, assets::anim::Animator> = Default::default();
    loop {
        if !icons_built {
            models.build_icons(&assets::item_models::all_items());
            icons_built = true;
        }
        if let Some(screen) = &mut login {
            if is_quit_requested() {
                break;
            }
            let shot = tour.as_mut().is_some_and(|t| t.before_login_frame(screen, &state));
            let mut choice = screen.frame(&state.world, &mut state.ui.world_map_tex);
            if let Some(t) = &mut tour {
                if shot {
                    t.after_frame();
                } else if choice.is_none() {
                    choice = Some(login::LoginChoice::Play { name: "Tourist".to_string(), data: None });
                }
            }
            if let Some(d) = demo.as_ref().filter(|_| choice.is_none()) {
                choice = Some(login::LoginChoice::Play { name: d.name(), data: None });
            }
            if let Some(login::LoginChoice::Play { name, data }) = choice {
                state.start_session(name, data);
                // A fresh character (or the same one, re-logged) starts its animation afresh.
                player_anim = assets::anim::Animator::new(0.0, 0);
                npc_anims.clear();
                bot_anims.clear();
                login = None;
                tick_accumulator = 0.0;
                next_autosave = get_time() + AUTOSAVE_SECS;
            }
            next_frame().await;
            continue;
        }
        if is_quit_requested() {
            state.apply_command(Command::Logout);
            break;
        }
        if get_time() >= next_autosave {
            next_autosave = get_time() + AUTOSAVE_SECS;
            state.autosave();
        }
        if let Some(d) = &mut demo {
            d.before_frame(&mut state);
        }
        if let Some(t) = &mut tour {
            t.before_frame(&mut state);
            if t.showing_gallery() {
                tools::tour::Tour::draw_gallery(&models);
                t.after_frame();
                next_frame().await;
                continue;
            }
            if t.showing_world_map() {
                tools::tour::Tour::draw_world_map(&state.world);
                t.after_frame();
                next_frame().await;
                continue;
            }
        }
        let dt = get_frame_time().min(0.1);
        tick_accumulator += dt;
        while tick_accumulator >= TICK_DURATION {
            tick_accumulator -= TICK_DURATION;
            state.game_tick();
        }
        let tick_alpha = (tick_accumulator / TICK_DURATION).clamp(0.0, 1.0);
        state.projectiles.retain_mut(|p| p.update(dt));
        if is_key_pressed(KeyCode::F5) {
            state.apply_command(Command::SaveGame);
        }
        if is_key_pressed(KeyCode::F9) {
            state.apply_command(Command::LoadGame);
        }
        if is_key_pressed(KeyCode::F1) {
            state.help.toggle_controls();
        }
        if is_key_pressed(KeyCode::Escape) {
            // Close the topmost thing: a menu, a help window, the map, then other windows.
            if state.ui.context_menu.take().is_some() || state.help.close_top() {
            } else if state.ui.world_map.take().is_some() {
            } else if state.ui.typing_chat {
                state.ui.typing_chat = false;
                state.ui.chat_input.clear();
            } else {
                state.close_windows();
            }
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::R) {
            state.running = !state.running;
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::W) {
            state.ui.world_map = match state.ui.world_map {
                Some(_) => None,
                None => Some(ui::WorldMapView {
                    zoom: 1.0,
                    center: vec2(state.player_pos.x as f32, state.player_pos.y as f32),
                    drag_from: None,
                }),
            };
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::F) {
            // On the world map: the whole continent at once, and back.
            let home = vec2(state.player_pos.x as f32, state.player_pos.y.min(types::SURFACE_H - 1) as f32);
            if let Some(map) = &mut state.ui.world_map {
                map.toggle_whole(home);
            }
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::M) {
            state.apply_command(Command::ToggleMuteMusic);
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::H) {
            state.apply_command(Command::ToggleLeaderboard);
        }
        if is_key_pressed(KeyCode::Enter) {
            if state.ui.typing_chat {
                let text = state.ui.chat_input.trim().to_string();
                if state.creative && tools::creative::chat_command(&mut state, &text) {
                    // A creative-mode command, not chat.
                } else if !text.is_empty() {
                    state.player_overhead = Some((text.clone(), 7));
                    state.chat_log.push(ChatMessage {
                        sender: Some(state.profile.clone()),
                        text: text.clone(),
                        is_trade: text.to_lowercase().contains("selling")
                            || text.to_lowercase().contains("buying"),
                        is_game: false,
                    });
                    let lower = text.to_lowercase();
                    if lower.contains("wc lvl")
                        || lower.contains("fish lvl")
                        || lower.contains("mining lvl")
                    {
                        for bot in &mut state.bots {
                            if bot.pos.chebyshev_distance(state.player_pos) <= 14 {
                                let lvl = if lower.contains("wc") {
                                    bot.skills.get_level(Skill::Woodcutting)
                                } else if lower.contains("fish") {
                                    bot.skills.get_level(Skill::Fishing)
                                } else {
                                    bot.skills.get_level(Skill::Mining)
                                };
                                bot.say(&format!("{}", lvl), &mut state.chat_log, false);
                                break;
                            }
                        }
                    }
                }
                state.ui.chat_input.clear();
                state.ui.typing_chat = false;
            } else {
                state.ui.typing_chat = true;
            }
        } else if state.ui.typing_chat {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && state.ui.chat_input.len() < 75 {
                    state.ui.chat_input.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                state.ui.chat_input.pop();
            }
        } else {
            if is_key_down(KeyCode::Left) {
                state.cam_yaw -= 1.8 * dt;
            }
            if is_key_down(KeyCode::Right) {
                state.cam_yaw += 1.8 * dt;
            }
            if is_key_down(KeyCode::Up) {
                state.cam_pitch = render::camera::clamp_pitch(state.cam_pitch + 1.2 * dt);
            }
            if is_key_down(KeyCode::Down) {
                state.cam_pitch = render::camera::clamp_pitch(state.cam_pitch - 1.2 * dt);
            }
            // Keyboard zoom: +/- or Page Up/Down, held for a steady glide.
            let zoom_in = is_key_down(KeyCode::Equal) || is_key_down(KeyCode::KpAdd) || is_key_down(KeyCode::PageUp);
            let zoom_out = is_key_down(KeyCode::Minus) || is_key_down(KeyCode::KpSubtract) || is_key_down(KeyCode::PageDown);
            if zoom_in != zoom_out {
                let notches = if zoom_in { 8.0 * dt } else { -8.0 * dt };
                state.cam_dist_target = render::camera::zoom_target(state.cam_dist_target, notches);
            }
        }
        {
            // Mouse camera: the wheel zooms and a middle-button drag turns and tilts,
            // but only over the open 3D view (scrolling a panel or window never zooms).
            let mouse = Vec2::from(mouse_position());
            let view_free = in_game_view(mouse.x, mouse.y)
                && !state.ui.bank_open
                && !state.ui.shop_open
                && !state.ui.market_open
                && !state.ui.leaderboard_open
                && state.ui.world_map.is_none()
                && state.ui.quest_journal.is_none()
                && state.active_trade.is_none()
                && state.ui.context_menu.is_none()
                && !state.help.blocks_mouse(mouse);
            let wheel = mouse_wheel().1;
            if view_free && wheel.abs() > 0.01 {
                // Some platforms report whole notches, others pixels: keep one step per event.
                state.cam_dist_target = render::camera::zoom_target(state.cam_dist_target, wheel.signum());
            }
            if is_mouse_button_pressed(MouseButton::Middle) && view_free {
                state.cam_drag_from = Some(mouse);
            }
            // End the drag when the button is up, or when the cursor has left the
            // window (a release out there may never reach us, which left it stuck).
            let in_window = mouse.x >= 0.0 && mouse.y >= 0.0 && mouse.x < screen_width() && mouse.y < screen_height();
            if !is_mouse_button_down(MouseButton::Middle) || !in_window {
                state.cam_drag_from = None;
            }
            if let Some(from) = state.cam_drag_from {
                let d = mouse - from;
                (state.cam_yaw, state.cam_pitch) = render::camera::drag_rotate(state.cam_yaw, state.cam_pitch, d.x, d.y);
                state.cam_drag_from = Some(mouse);
            }
            state.cam_dist = render::camera::ease_dist(state.cam_dist, state.cam_dist_target, dt);
        }
        let mut player_world = interp_tile_vec3(state.player_prev_pos, state.player_pos, tick_alpha);
        let player_act = state.action.act;
        // Visual-only placement: walk across the log balance, lie where you fell.
        if player_act == Act::Agility {
            if let Some(from) = state.action.from {
                let k = (player_anim.t / 2.0).clamp(0.0, 1.0);
                player_world = tile_to_world_vec3(from).lerp(tile_to_world_vec3(state.player_pos), k);
            }
        }
        let showing_death = player_act == Act::Death && state.player_prev_pos == state.player_pos;
        if showing_death {
            if let Some(at) = state.action.target {
                player_world = tile_to_world_vec3(at);
            }
        }
        let player_face = state
            .action
            .target
            .filter(|_| !matches!(player_act, Act::None | Act::Death | Act::Firemake))
            .map(tile_to_world_vec3)
            .or_else(|| demo.as_ref().and_then(|d| d.player_look(player_world, state.cam_yaw)));
        player_anim.update(dt, state.action.seq, player_world, player_face, &state.player_hitsplats, state.tick_count);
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
            fovy: demo.as_ref().map_or(0.78, |d| d.fovy()),
            aspect: Some(view.w / view.h),
            // GL viewports are measured from the bottom-left corner.
            viewport: Some((
                view.x as i32,
                (frame::FRAME_H - view.y - view.h) as i32,
                view.w as i32,
                view.h as i32,
            )),
            ..Default::default()
        };
        if state.creative {
            tools::creative::handle_keys(&mut state, &cam);
        }
        // Daylight sky above ground; darkness in the dungeons.
        if state.player_pos.y >= crate::worldgen::DUNGEON_Y {
            clear_background(Color::from_rgba(8, 7, 6, 255));
        } else {
            clear_background(Color::from_rgba(112, 150, 196, 255));
        }
        set_camera(&cam);
        // A bare demo frame is wider and sees further.
        let view_r = if frame::full_view() { 40 } else { 26 };
        let min_x = (state.player_pos.x - view_r).max(0);
        let max_x = (state.player_pos.x + view_r).min(MAP_WIDTH - 1);
        let min_y = (state.player_pos.y - view_r).max(0);
        let max_y = (state.player_pos.y + view_r).min(MAP_HEIGHT - 1);
        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                let pos = TilePos::new(tx, ty);
                let terrain = state.world.get_terrain(pos);
                let checker = if (tx + ty) % 2 == 0 { 0.0 } else { 0.03 };
                let col = match terrain {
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
                };
                let center = vec3(tx as f32 + 0.5, 0.0, ty as f32 + 0.5);
                if terrain == Terrain::CaveWall {
                    // Only draw cave walls that face open floor (the rest is solid rock).
                    let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(dx, dy)| state.world.get_terrain(TilePos::new(tx + dx, ty + dy)) != Terrain::CaveWall);
                    if open {
                        let h = 1.8 + ((tx * 5 + ty * 3) % 4) as f32 * 0.2;
                        draw_cube(center + vec3(0.0, h / 2.0, 0.0), vec3(1.0, h, 1.0), None, col);
                        draw_cube_wires(center + vec3(0.0, h / 2.0, 0.0), vec3(1.0, h, 1.0), Color::new(0.12, 0.11, 0.1, 1.0));
                    }
                } else if terrain == Terrain::CastleWall {
                    draw_cube(center + vec3(0.0, 1.1, 0.0), vec3(1.0, 2.2, 1.0), None, col);
                    draw_cube_wires(center + vec3(0.0, 1.1, 0.0), vec3(1.0, 2.2, 1.0), DARKGRAY);
                } else if terrain == Terrain::HouseWall {
                    // Plaster panel with a timber frame.
                    draw_cube(
                        center + vec3(0.0, 0.95, 0.0),
                        vec3(1.0, 1.9, 1.0),
                        None,
                        col,
                    );
                    draw_cube_wires(
                        center + vec3(0.0, 0.95, 0.0),
                        vec3(1.0, 1.9, 1.0),
                        Color::new(0.33, 0.2, 0.1, 1.0),
                    );
                    draw_cube(
                        center + vec3(0.0, 1.95, 0.0),
                        vec3(1.08, 0.14, 1.08),
                        None,
                        Color::new(0.5, 0.18, 0.12, 1.0),
                    );
                } else if terrain == Terrain::Rock {
                    let h = 0.9 + ((tx * 7 + ty * 13) % 5) as f32 * 0.22;
                    draw_plane(
                        center,
                        vec2(0.5, 0.5),
                        None,
                        Color::new(0.33, 0.31, 0.28, 1.0),
                    );
                    draw_cube(
                        center + vec3(0.0, h / 2.0, 0.0),
                        vec3(0.96, h, 0.96),
                        None,
                        col,
                    );
                    draw_cube_wires(
                        center + vec3(0.0, h / 2.0, 0.0),
                        vec3(0.96, h, 0.96),
                        Color::new(0.28, 0.26, 0.24, 1.0),
                    );
                } else if terrain == Terrain::Fence {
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
                    let fence = |dx: i32, dy: i32| {
                        state.world.get_terrain(TilePos::new(tx + dx, ty + dy)) == Terrain::Fence
                    };
                    for (dx, dy) in [(1, 0), (0, 1)] {
                        if fence(dx, dy) {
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
                } else if terrain == Terrain::Wheat {
                    draw_plane(
                        center,
                        vec2(0.5, 0.5),
                        None,
                        Color::new(0.5, 0.42, 0.22, 1.0),
                    );
                    draw_cube(
                        center + vec3(0.0, 0.3, 0.0),
                        vec3(0.85, 0.6, 0.85),
                        None,
                        col,
                    );
                } else {
                    draw_plane(center, vec2(0.5, 0.5), None, col);
                }
            }
        }
        if let Some(&dest) = state.player_path.back() {
            let dpos = tile_to_world_vec3(dest);
            draw_cube_wires(dpos + vec3(0.0, 0.05, 0.0), vec3(0.9, 0.1, 0.9), YELLOW);
        }
        for obj in &state.world.objects {
            if (obj.pos.x - state.player_pos.x).abs() > view_r
                || (obj.pos.y - state.player_pos.y).abs() > view_r
            {
                continue;
            }
            let p = tile_to_world_vec3(obj.pos);
            if obj.depleted_ticks > 0 {
                draw_cylinder(p + vec3(0.0, 0.15, 0.0), 0.28, 0.32, 0.30, None, BROWN);
                continue;
            }
            match obj.kind {
                ObjectKind::Tree => {
                    draw_cylinder(p + vec3(0.0, 0.6, 0.0), 0.18, 0.22, 1.2, None, BROWN);
                    draw_sphere(p + vec3(0.0, 1.65, 0.0), 0.78, None, DARKGREEN);
                }
                ObjectKind::OakTree => {
                    draw_cylinder(p + vec3(0.0, 0.7, 0.0), 0.26, 0.32, 1.4, None, BROWN);
                    draw_sphere(
                        p + vec3(0.0, 1.95, 0.0),
                        1.05,
                        None,
                        Color::from_rgba(32, 110, 32, 255),
                    );
                }
                ObjectKind::WillowTree => {
                    draw_cylinder(p + vec3(0.0, 0.65, 0.0), 0.24, 0.30, 1.3, None, BROWN);
                    draw_sphere(
                        p + vec3(0.0, 1.75, 0.0),
                        0.95,
                        None,
                        Color::from_rgba(65, 130, 48, 255),
                    );
                }
                ObjectKind::CopperRock => {
                    draw_sphere(
                        p + vec3(0.0, 0.35, 0.0),
                        0.45,
                        None,
                        Color::from_rgba(185, 105, 55, 255),
                    );
                }
                ObjectKind::TinRock => {
                    draw_sphere(
                        p + vec3(0.0, 0.35, 0.0),
                        0.45,
                        None,
                        Color::from_rgba(175, 180, 185, 255),
                    );
                }
                ObjectKind::IronRock => {
                    draw_sphere(
                        p + vec3(0.0, 0.35, 0.0),
                        0.45,
                        None,
                        Color::from_rgba(90, 58, 50, 255),
                    );
                }
                ObjectKind::CoalRock => {
                    draw_sphere(p + vec3(0.0, 0.35, 0.0), 0.45, None, Color::from_rgba(70, 68, 66, 255));
                    draw_sphere(p + vec3(0.12, 0.55, 0.1), 0.14, None, Color::from_rgba(25, 25, 28, 255));
                    draw_sphere(p + vec3(-0.15, 0.45, -0.1), 0.12, None, Color::from_rgba(25, 25, 28, 255));
                }
                ObjectKind::Transport(kind) => draw_transport(kind, p),
                ObjectKind::FishingSpotNet => {
                    draw_cylinder(p + vec3(0.0, 0.05, 0.0), 0.42, 0.42, 0.06, None, SKYBLUE);
                }
                ObjectKind::CookingRange | ObjectKind::Furnace => {
                    draw_cube(
                        p + vec3(0.0, 0.55, 0.0),
                        vec3(0.85, 1.1, 0.85),
                        None,
                        DARKGRAY,
                    );
                    draw_cube(
                        p + vec3(0.0, 0.45, 0.44),
                        vec3(0.45, 0.45, 0.05),
                        None,
                        ORANGE,
                    );
                }
                ObjectKind::BankBooth => {
                    draw_cube(
                        p + vec3(0.0, 0.65, 0.0),
                        vec3(0.95, 1.3, 0.65),
                        None,
                        Color::from_rgba(130, 90, 45, 255),
                    );
                }
                ObjectKind::MarketBooth => {
                    draw_cube(
                        p + vec3(0.0, 0.70, 0.0),
                        vec3(0.95, 1.4, 0.75),
                        None,
                        Color::from_rgba(45, 85, 145, 255),
                    );
                    draw_cube(p + vec3(0.0, 1.45, 0.0), vec3(0.75, 0.12, 0.55), None, GOLD);
                }
                ObjectKind::CryptChest => {
                    draw_cube(
                        p + vec3(0.0, 0.45, 0.0),
                        vec3(0.90, 0.90, 0.65),
                        None,
                        Color::from_rgba(115, 85, 145, 255),
                    );
                    draw_cube(p + vec3(0.0, 0.92, 0.0), vec3(0.75, 0.08, 0.50), None, GOLD);
                }
                ObjectKind::EmberPitEntrance => {
                    draw_cylinder(
                        p + vec3(0.0, 0.02, 0.0),
                        0.5,
                        0.5,
                        0.05,
                        None,
                        Color::from_rgba(255, 110, 30, 255),
                    );
                    draw_cube(
                        p + vec3(0.0, 0.3, 0.0),
                        vec3(0.9, 0.6, 0.9),
                        None,
                        Color::from_rgba(60, 35, 30, 255),
                    );
                }
                ObjectKind::KeepDoor => {
                    draw_cube(
                        p + vec3(0.0, 0.95, 0.0),
                        vec3(0.95, 1.9, 0.25),
                        None,
                        Color::from_rgba(95, 75, 55, 255),
                    );
                }
                ObjectKind::Altar => {
                    draw_cube(
                        p + vec3(0.0, 0.55, 0.0),
                        vec3(0.95, 1.1, 0.65),
                        None,
                        LIGHTGRAY,
                    );
                    draw_cube(p + vec3(0.0, 1.12, 0.0), vec3(0.75, 0.05, 0.45), None, GOLD);
                }
                ObjectKind::GateClosed => {
                    draw_cube(p + vec3(0.0, 0.65, 0.0), vec3(0.95, 1.3, 0.16), None, BROWN);
                }
                ObjectKind::GateOpen => {
                    draw_cube(
                        p + vec3(-0.42, 0.65, 0.42),
                        vec3(0.16, 1.3, 0.90),
                        None,
                        BROWN,
                    );
                }
                ObjectKind::Fire => {
                    draw_cylinder(p + vec3(0.0, 0.05, 0.0), 0.0, 0.30, 0.65, None, ORANGE);
                    draw_cylinder(p + vec3(0.0, 0.05, 0.0), 0.0, 0.18, 0.9, None, YELLOW);
                }
                ObjectKind::AirRunebindingAltar => {
                    draw_cylinder(p + vec3(0.0, 0.55, 0.0), 0.52, 0.58, 1.1, None, LIGHTGRAY);
                    draw_sphere(p + vec3(0.0, 1.25, 0.0), 0.25, None, SKYBLUE);
                }
                ObjectKind::SilkStall => {
                    draw_cube(
                        p + vec3(0.0, 0.55, 0.0),
                        vec3(0.95, 1.1, 0.75),
                        None,
                        Color::from_rgba(145, 55, 145, 255),
                    );
                }
                ObjectKind::AgilityLogBalance => {
                    draw_cube(
                        p + vec3(0.0, 0.14, 0.0),
                        vec3(0.35, 0.24, 0.98),
                        None,
                        BROWN,
                    );
                }
                ObjectKind::FarmingHerbPatch => {
                    draw_cube(
                        p + vec3(0.0, 0.06, 0.0),
                        vec3(0.92, 0.12, 0.92),
                        None,
                        Color::from_rgba(75, 52, 32, 255),
                    );
                }
                ObjectKind::Anvil => {
                    draw_cube(
                        p + vec3(0.0, 0.40, 0.0),
                        vec3(0.70, 0.80, 0.40),
                        None,
                        Color::from_rgba(55, 55, 62, 255),
                    );
                }
            }
        }
        // Banner Clash standards: one at each base, or on the back of the player
        // carrying it home.
        for (team, base, col) in [
            (CwTeam::Azure, banner_clash::AZURE_BASE_POS, clash_hud::AZURE_COLOR),
            (CwTeam::Crimson, banner_clash::CRIMSON_BASE_POS, clash_hud::CRIMSON_COLOR),
        ] {
            let carried = state.cw.active && state.cw.player_has_enemy_flag && state.cw.player_team != team;
            let at = if carried {
                player_world + vec3(0.0, 0.5, 0.0)
            } else if base.chebyshev_distance(state.player_pos) <= view_r {
                tile_to_world_vec3(base)
            } else {
                continue;
            };
            draw_cube(at + vec3(0.0, 1.2, 0.0), vec3(0.08, 2.4, 0.08), None, Color::from_rgba(90, 62, 35, 255));
            draw_cube(at + vec3(0.32, 1.95, 0.0), vec3(0.6, 0.75, 0.04), None, col);
            draw_cube(at + vec3(0.0, 2.43, 0.0), vec3(0.14, 0.1, 0.14), None, GOLD);
        }
        for g in &state.world.ground_items {
            let gp = tile_to_world_vec3(g.pos);
            models.draw_ground(g.stack.id, gp, g.id);
        }
        let now = get_time() as f32;
        for npc in &state.npcs {
            if npc.pos.chebyshev_distance(state.player_pos) > view_r {
                continue;
            }
            let alive = npc.is_alive();
            let is_new = !npc_anims.contains_key(&npc.id);
            let na = npc_anims
                .entry(npc.id)
                .or_insert_with(|| assets::anim::Animator::new(0.6 + (npc.id % 7) as f32, npc.id));
            // Seconds since it died (the corpse falls and fades, then vanishes).
            let death = if alive {
                na.dead_for = None;
                None
            } else {
                let d = na.dead_for.map_or(if is_new { 99.0 } else { 0.0 }, |d| d + dt);
                na.dead_for = Some(d);
                Some(d).filter(|d| *d < 2.0)
            };
            if !alive && death.is_none() {
                continue;
            }
            let stats = npc.kind.stats();
            let np = interp_tile_vec3(npc.prev_pos, npc.pos, tick_alpha);
            let talking_to =
                matches!(player_act, Act::Talk | Act::Bank) && state.action.target == Some(npc.pos);
            let face = (alive && (npc.target_player || talking_to)).then_some(player_world);
            na.update(dt, 0, np, face, &npc.hitsplats, state.tick_count);
            // The swing plays during the tick after the NPC's attack lands.
            let attack = (alive && npc.target_player && npc.attack_cooldown > 0)
                .then(|| {
                    (stats.attack_speed as f32 - npc.attack_cooldown as f32 + tick_alpha) * TICK_DURATION
                })
                .filter(|s| (0.0..0.9).contains(s));
            let scale = match npc.kind {
                NpcKind::Magmaw => 2.10,
                NpcKind::WarlordGrukk => 1.85,
                NpcKind::Vyrnax => 1.65,
                NpcKind::LesserDemon => 1.35,
                NpcKind::Creature(cr) => cr.def().scale,
                _ => 1.0,
            };
            let motion = assets::anim::CreatureMotion::compute(na, now, attack.map(|a| a / 0.9), death, npc.id);
            let (body_color, head_color) = render::palette::npc_colors(npc.kind);
            if !draw_creature_3d(
                npc.kind,
                motion.matrix(np, na.yaw),
                motion.tint(body_color),
                motion.tint(head_color),
                scale,
            ) {
                let weapon = npc_weapon(npc.kind);
                let look = assets::anim::Look {
                    shirt: body_color,
                    legs: DARKGRAY,
                    skin: head_color,
                    hair: Color::from_rgba(60, 45, 30, 255),
                    weapon,
                    shield: None,
                    scale,
                };
                let swing = weapon.map_or(assets::anim::Swing::Punch, |(shape, _)| match shape {
                    assets::anim::WeaponShape::Spear | assets::anim::WeaponShape::Dagger => assets::anim::Swing::Stab,
                    assets::anim::WeaponShape::Flail | assets::anim::WeaponShape::Greataxe | assets::anim::WeaponShape::Club => {
                        assets::anim::Swing::Crush
                    }
                    _ => assets::anim::Swing::Slash,
                });
                let talk = if talking_to { Act::Talk } else { Act::None };
                let pose = assets::anim::npc_pose(na, talk, attack.map(|a| (swing, a)), death, weapon.is_some(), dt);
                assets::anim::draw_humanoid(np, na.yaw, &look, &pose);
            }
        }
        for bot in &state.bots {
            let bp = interp_tile_vec3(bot.prev_pos, bot.pos, tick_alpha);
            let ba = bot_anims
                .entry(bot.id)
                .or_insert_with(|| assets::anim::Animator::new(1.0, bot.id));
            // What the bot is busy with: an adjacent skilling spot or monster.
            let still = bot.prev_pos == bot.pos && bot.path.is_empty();
            let obj = bot
                .target_obj_id
                .and_then(|id| state.world.objects.iter().find(|o| o.id == id))
                .filter(|o| still && o.pos.chebyshev_distance(bot.pos) <= 1);
            let foe = bot
                .target_npc_id
                .and_then(|id| state.npcs.iter().find(|n| n.id == id && n.is_alive()))
                .filter(|n| still && n.pos.chebyshev_distance(bot.pos) <= 1);
            let act = match obj.map(|o| o.kind) {
                Some(ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree) => Act::Chop,
                Some(
                    ObjectKind::CopperRock | ObjectKind::TinRock | ObjectKind::IronRock | ObjectKind::CoalRock,
                ) => Act::Mine,
                Some(ObjectKind::FishingSpotNet) => Act::Fish,
                _ => Act::None,
            };
            let face = obj
                .map(|o| tile_to_world_vec3(o.pos))
                .or(foe.map(|n| tile_to_world_vec3(n.pos)))
                .or_else(|| demo.as_ref().and_then(|d| d.bot_look(bot.id, bp, &cam)));
            let seq = obj.map_or(0, |o| o.id as u32 + 1);
            ba.update(dt, seq, bp, face, &bot.hitsplats, state.tick_count);
            let attack = foe.map(|_| {
                let s = (4.0 - bot.action_cooldown as f32 + tick_alpha) * TICK_DURATION;
                (assets::anim::Swing::Slash, s.min(0.9))
            });
            let look = assets::anim::Look {
                shirt: render::palette::rgb(bot.shirt_color),
                legs: render::palette::rgb(bot.legs_color),
                skin: Color::from_rgba(225, 185, 150, 255),
                hair: Color::from_rgba(70 + (bot.id % 5) as u8 * 30, 50, 30, 255),
                weapon: Some((assets::anim::WeaponShape::Sword, render::palette::rgb(bot.weapon_color))),
                shield: bot.has_shield.then_some(render::palette::rgb(bot.weapon_color)),
                scale: 1.0,
            };
            let pose = assets::anim::npc_pose(ba, act, attack, None, true, dt);
            let rig = assets::anim::draw_humanoid(bp, ba.yaw, &look, &pose);
            if act != Act::None {
                assets::anim::draw_fx(act, ba.t, &rig, face);
            }
            if bot.level_up_firework_ticks > 0 {
                draw_firework(bp);
            }
        }
        let weapon_id = state.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
        let look = assets::anim::Look {
            shirt: Color::from_rgba(45, 95, 50, 255),
            legs: Color::from_rgba(75, 55, 40, 255),
            skin: Color::from_rgba(230, 190, 155, 255),
            hair: Color::from_rgba(95, 62, 32, 255),
            weapon: weapon_id.map(|id| (assets::anim::weapon_shape(id), render::palette::item_color(id))),
            shield: state.equipment.worn.get(&EquipSlot::Shield).map(|s| render::palette::item_color(s.id)),
            scale: 1.0,
        };
        let pose_act = if player_act == Act::Death && !showing_death {
            Act::None
        } else {
            player_act
        };
        let pose = assets::anim::pose(pose_act, player_anim.t, &player_anim, look.weapon.is_some());
        let pose = player_anim.settle(pose_act, pose, dt);
        let mut draw_at = player_world;
        if pose_act == Act::Firemake && state.action.target == Some(state.player_pos) {
            // Kneel just behind the new fire rather than in it.
            draw_at -= player_anim.forward() * 0.6;
        }
        let rig = assets::anim::draw_humanoid(draw_at, player_anim.yaw, &look, &pose);
        assets::anim::draw_fx(pose_act, player_anim.t, &rig, state.action.target.map(tile_to_world_vec3));
        if state.player_firework_ticks > 0 {
            draw_firework(player_world);
        }
        for proj in &state.projectiles {
            render::effects::draw_projectile(proj);
        }
        let (mx, my) = mouse_position();
        let window_open = state.ui.bank_open
            || state.ui.shop_open
            || state.ui.market_open
            || state.ui.leaderboard_open
            || state.ui.world_map.is_some()
            || state.ui.quest_journal.is_some()
            || state.active_trade.is_some();
        let in_viewport =
            in_game_view(mx, my) && !window_open && !state.help.blocks_mouse(vec2(mx, my));
        if in_viewport {
            if let Some(hovered_tile) = screen_ray_to_ground(&cam, mx, my) {
                let mut options: Vec<MenuOption> = Vec::new();
                for g in state
                    .world
                    .ground_items
                    .iter()
                    .filter(|g| g.pos == hovered_tile)
                {
                    options.push(MenuOption {
                        label: "Take ".to_string(),
                        target_name: g.stack.id.def().name.to_string(),
                        target_color: Color::from_rgba(255, 144, 64, 255),
                        action: Command::TakeGroundItem(g.id),
                    });
                }
                let mouse = vec2(mx, my);
                let npc_hit = |n: &Npc| {
                    n.pos == hovered_tile
                        || screen_pick(
                            &cam,
                            interp_tile_vec3(n.prev_pos, n.pos, tick_alpha),
                            1.7,
                            mouse,
                        )
                };
                // Examine options go last, after "Walk here".
                let mut examines: Vec<MenuOption> = Vec::new();
                for npc in state.npcs.iter().filter(|n| n.is_alive() && npc_hit(n)) {
                    let stats = npc.kind.stats();
                    examines.push(MenuOption {
                        label: "Examine ".to_string(),
                        target_name: stats.name.to_string(),
                        target_color: YELLOW,
                        action: Command::Examine(help::npc_examine(npc.kind)),
                    });
                    if stats.attackable {
                        options.push(MenuOption {
                            label: "Attack ".to_string(),
                            target_name: format!("{} (level-{})", stats.name, stats.combat_level),
                            target_color: YELLOW,
                            action: Command::AttackNpc(npc.id),
                        });
                    } else {
                        options.push(MenuOption {
                            label: "Talk-to ".to_string(),
                            target_name: stats.name.to_string(),
                            target_color: YELLOW,
                            action: Command::TalkNpc(npc.id),
                        });
                    }
                }
                for bot in state.bots.iter().filter(|b| {
                    b.pos == hovered_tile
                        || screen_pick(
                            &cam,
                            interp_tile_vec3(b.prev_pos, b.pos, tick_alpha),
                            1.7,
                            mouse,
                        )
                }) {
                    if state.world.is_blightlands(state.player_pos) || state.cw.active {
                        options.push(MenuOption {
                            label: "Attack ".to_string(),
                            target_name: format!(
                                "{} (level-{})",
                                bot.name,
                                bot.skills.combat_level()
                            ),
                            target_color: RED,
                            action: Command::AttackBot(bot.id),
                        });
                    }
                    options.push(MenuOption {
                        label: "Trade with ".to_string(),
                        target_name: format!("{} (level-{})", bot.name, bot.skills.combat_level()),
                        target_color: WHITE,
                        action: Command::TradeWithBot(bot.id),
                    });
                }
                let picked_obj = state.world.object_at(hovered_tile).or_else(|| {
                    state.world.objects.iter().find(|o| {
                        o.pos.chebyshev_distance(hovered_tile) <= 3
                            && o.kind.blocks_movement()
                            && screen_pick(&cam, tile_to_world_vec3(o.pos), 1.2, mouse)
                    })
                });
                if let Some(obj) = picked_obj {
                    if obj.depleted_ticks == 0 {
                        // Say up front when the player's level is too low.
                        let short = help::object_requirement(obj.kind)
                            .filter(|&(skill, lvl)| state.skills.get_level(skill) < lvl)
                            .map(|(skill, lvl)| format!(" (needs {} {})", skill.name(), lvl))
                            .unwrap_or_default();
                        options.push(MenuOption {
                            label: format!("{} ", obj.kind.default_action()),
                            target_name: format!("{}{}", obj.kind.name(), short),
                            target_color: if short.is_empty() { SKYBLUE } else { Color::new(1.0, 0.45, 0.35, 1.0) },
                            action: Command::InteractObject(obj.id),
                        });
                    }
                    examines.push(MenuOption {
                        label: "Examine ".to_string(),
                        target_name: obj.kind.name().to_string(),
                        target_color: SKYBLUE,
                        action: Command::Examine(help::object_examine(obj.kind)),
                    });
                }
                options.push(MenuOption {
                    label: "Walk here".to_string(),
                    target_name: String::new(),
                    target_color: WHITE,
                    action: Command::WalkHere(hovered_tile),
                });
                options.extend(examines);
                state.ui.hover_text = format!("{}{}", options[0].label, options[0].target_name);
                if is_mouse_button_pressed(MouseButton::Left) && state.ui.context_menu.is_none() {
                    let primary = options[0].action.clone();
                    state.apply_command(primary);
                } else if is_mouse_button_pressed(MouseButton::Right) {
                    state.ui.context_menu = Some(RightClickMenu {
                        x: mx.min(frame::VIEW_X + frame::VIEW_W - 252.0),
                        y: my
                            .min(frame::VIEW_Y + frame::VIEW_H - 24.0 - 22.0 * options.len().max(8) as f32)
                            .max(frame::VIEW_Y),
                        options,
                    });
                }
            }
        }
        set_default_camera();
        for npc in &state.npcs {
            if !npc.is_alive() || npc.pos.chebyshev_distance(state.player_pos) > view_r {
                continue;
            }
            let stats = npc.kind.stats();
            let np = interp_tile_vec3(npc.prev_pos, npc.pos, tick_alpha);
            let hp_r = if npc.current_hp < stats.max_hp || npc.target_player {
                Some(npc.current_hp as f32 / stats.max_hp as f32)
            } else {
                None
            };
            draw_hitsplats_and_name(
                &cam,
                np,
                None,
                npc.overhead_text.as_ref().map(|(s, _)| s.as_str()),
                &npc.hitsplats,
                hp_r,
            );
        }
        for bot in &state.bots {
            let bp = interp_tile_vec3(bot.prev_pos, bot.pos, tick_alpha);
            let tag = format!("{} (lvl-{})", bot.name, bot.skills.combat_level());
            let hp_r = if bot.current_hp < bot.max_hp {
                Some(bot.current_hp as f32 / bot.max_hp as f32)
            } else {
                None
            };
            draw_hitsplats_and_name(
                &cam,
                bp,
                Some((&tag, Color::from_rgba(235, 235, 235, 220))),
                bot.overhead_text.as_ref().map(|(s, _)| s.as_str()),
                &bot.hitsplats,
                hp_r,
            );
        }
        let max_hp = state.skills.get_level(Skill::Hitpoints);
        let player_hp_bar = if state.player_hp < max_hp {
            Some(state.player_hp as f32 / max_hp as f32)
        } else {
            None
        };
        draw_hitsplats_and_name(
            &cam,
            player_world,
            None,
            state.player_overhead.as_ref().map(|(s, _)| s.as_str()),
            &state.player_hitsplats,
            player_hp_bar,
        );
        if state.creative {
            tools::creative::draw_overlay(&state, &cam);
        }
        let region = state.world.current_region(state.player_pos);
        // A bare demo frame (banner art) draws the world only, no interface.
        let bare = frame::full_view();
        let ui_action = if bare {
            None
        } else {
            draw_hud_and_handle_ui(
                &mut state.ui,
                &models,
                &state.world,
                state.player_pos,
                &state.npcs,
                &state.bots,
                &state.skills,
                state.player_hp,
                state.prayer_points,
                state.run_energy,
                &mut state.running,
                &state.inventory,
                &state.equipment,
                &state.bank,
                &state.shop,
                &state.market,
                state.active_trade.as_ref(),
                &state.active_prayers,
                state.combat_style,
                &state.quests,
                &state.chat_log,
                region,
                state.music_muted,
                state.spec.spec_energy,
                state.spec.spec_armed,
                state.cam_yaw,
            )
        };
        if let Some(ui_action) = ui_action {
            let logout = matches!(ui_action, Command::Logout);
            state.apply_command(ui_action);
            if logout {
                login = Some(login::LoginScreen::new());
            }
        }
        state.help.update_region(region);
        // The tracker and area banner stay out of the way of the map and the quest journal.
        let view_covered = bare || state.ui.world_map.is_some() || state.ui.quest_journal.is_some();
        state.help.draw(&state.quests, &state.inventory, view_covered);
        if !view_covered {
            clash_hud::draw_clash_hud(&state.cw);
        }
        state.xp_drops.check(&state.skills);
        if !view_covered {
            state.xp_drops.draw(dt);
        }
        if std::mem::take(&mut state.ui.reset_camera) {
            state.cam_yaw = 0.78;
        }
        if let Some(t) = &mut tour {
            t.after_frame();
        }
        if let Some(d) = &mut demo {
            d.after_frame(&cam, player_world);
        }
        state.play_events();
        next_frame().await;
    }
}
