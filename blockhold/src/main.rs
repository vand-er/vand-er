//! Blockhold — an Alpha-era style voxel survival sandbox written in Rust with macroquad.
//!
//! Controls are listed in README.md and in the pause screen (Esc).

// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod atlas;
mod audio;
mod item;
mod mob;
mod player;
mod save;
mod world;

use atlas::{TILE_SIZE, TextureAtlas};
use audio::SoundBank;
use item::{Block, Item, ItemStack, compute_break_stats, fuel_ticks, match_recipe, smelt_result};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use mob::{MobManager, blast_damage};
use player::{MAX_HEALTH, Player};
use world::{Dimension, World};

const DAY_LENGTH: f32 = 1200.0; // 20 minutes: 10 day, 10 night
const REACH: f32 = 5.0;
const VIEW_DISTANCES: [(i32, &str); 4] = [(5, "Far"), (4, "Normal"), (2, "Short"), (1, "Tiny")];

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiMode {
    None,
    Inventory,
    Workbench,
    Furnace,
    Chest((i32, i32, i32)),
    Paused,
}

fn window_conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Blockhold".to_owned(),
            window_width: 1280,
            window_height: 720,
            ..Default::default()
        },
        // A chunk mesh can hold up to 65k vertices; let one mesh fit in one draw call.
        draw_call_vertex_capacity: 65536,
        draw_call_index_capacity: 98304,
        ..Default::default()
    }
}

const FOG_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
varying highp float dist;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    vec4 p = Projection * Model * vec4(position, 1.0);
    gl_Position = p;
    dist = p.w;
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const FOG_FRAGMENT: &str = r#"#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
varying highp float dist;
uniform sampler2D Texture;
uniform vec4 FogColor;
uniform vec2 FogRange;
void main() {
    vec4 c = color * texture2D(Texture, uv);
    if (c.a < 0.05) discard;
    float f = clamp((dist - FogRange.x) / (FogRange.y - FogRange.x), 0.0, 1.0);
    gl_FragColor = vec4(mix(c.rgb, FogColor.rgb, f), c.a);
}"#;

fn fog_material(depth_write: bool) -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: FOG_VERTEX,
            fragment: FOG_FRAGMENT,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("FogColor", UniformType::Float4),
                UniformDesc::new("FogRange", UniformType::Float2),
            ],
            ..Default::default()
        },
    )
    .expect("fog shader failed to compile")
}

struct Game {
    atlas: TextureAtlas,
    sounds: SoundBank,
    overworld: World,
    under: World,
    dim: Dimension,
    player: Player,
    ow_mobs: MobManager,
    under_mobs: MobManager,
    ui: UiMode,
    held: Option<ItemStack>,
    mining_target: Option<[i32; 3]>,
    mining_progress: f32,
    swing: f32,
    world_time: f32,
    view_idx: usize,
    status: Option<(String, f32)>,
    show_debug: bool,
    primed_tnt: Vec<([i32; 3], f32)>,
}

impl Game {
    fn world(&self) -> &World {
        match self.dim {
            Dimension::Overworld => &self.overworld,
            Dimension::Underworld => &self.under,
        }
    }

    fn world_and_mobs(&mut self) -> (&mut World, &mut MobManager) {
        match self.dim {
            Dimension::Overworld => (&mut self.overworld, &mut self.ow_mobs),
            Dimension::Underworld => (&mut self.under, &mut self.under_mobs),
        }
    }

    fn say(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), 3.0));
    }

    fn view_distance(&self) -> i32 {
        VIEW_DISTANCES[self.view_idx].0
    }

    fn is_night(&self) -> bool {
        self.world_time > DAY_LENGTH * 0.5
    }

    /// 0 at midnight, 1 at noon, smooth dawn and dusk.
    fn daylight(&self) -> f32 {
        let t = self.world_time / DAY_LENGTH; // 0 = sunrise, 0.25 noon, 0.5 sunset, 0.75 midnight
        let s = (t * std::f32::consts::TAU).sin();
        ((s + 0.2) / 0.4).clamp(0.0, 1.0)
    }

    fn set_ui(&mut self, mode: UiMode) {
        if mode == UiMode::None {
            self.return_loose_items();
        }
        self.ui = mode;
        let grabbed = mode == UiMode::None;
        set_cursor_grab(grabbed);
        show_mouse(!grabbed);
    }

    /// When a screen closes, items left on the cursor or in the crafting grid go back.
    fn return_loose_items(&mut self) {
        if let Some(h) = self.held.take() {
            self.player.add_stack(h);
        }
        for i in 0..9 {
            if let Some(s) = self.player.crafting_grid[i].take() {
                self.player.add_stack(s);
            }
        }
    }

    fn travel_through_portal(&mut self) {
        let (x, z) = (
            self.player.pos.x.floor() as i32,
            self.player.pos.z.floor() as i32,
        );
        self.dim = match self.dim {
            Dimension::Overworld => Dimension::Underworld,
            Dimension::Underworld => Dimension::Overworld,
        };
        let (target, _) = self.world_and_mobs();
        target.ensure_loaded_around(x, z, 1);
        let arrival =
            find_portal_near(target, x, z).unwrap_or_else(|| target.create_arrival_portal(x, z));
        self.player.pos = arrival;
        self.player.vel = Vec3::ZERO;
        self.player.fall_distance = 0.0;
        self.player.portal_timer = -3.0;
        self.mining_target = None;
        let name = if self.dim == Dimension::Underworld {
            "the Underworld"
        } else {
            "the Overworld"
        };
        self.say(format!("Entered {name}"));
    }
}

/// Looks for an existing portal near (x, z) and returns a standing spot beside it.
fn find_portal_near(world: &World, x: i32, z: i32) -> Option<Vec3> {
    for r in 0..=12i32 {
        for dx in -r..=r {
            for dz in -r..=r {
                if dx.abs() != r && dz.abs() != r {
                    continue;
                }
                for y in 1..62 {
                    if world.get_block(x + dx, y, z + dz) == Block::Portal
                        && world.get_block(x + dx, y - 1, z + dz) == Block::Obsidian
                    {
                        for (ox, oz) in [(0, 2), (0, -2), (2, 0), (-2, 0)] {
                            let p = vec3(
                                (x + dx + ox) as f32 + 0.5,
                                y as f32,
                                (z + dz + oz) as f32 + 0.5,
                            );
                            if !Player::aabb_hits(world, p)
                                && world.get_block(x + dx + ox, y - 1, z + dz + oz).is_solid()
                            {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn find_spawn(world: &mut World) -> Vec3 {
    // Walk outward from the origin until we find dry land.
    for r in 0..64 {
        for (dx, dz) in [(r, 0), (0, r), (-r, 0), (0, -r)] {
            let (x, z) = (8 + dx * 4, 8 + dz * 4);
            world.ensure_loaded_around(x, z, 0);
            let y = world.surface_height(x, z);
            if world.get_block(x, y, z) == Block::Grass && y > world::SEA_LEVEL {
                return vec3(x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5);
            }
        }
    }
    vec3(8.5, 50.0, 8.5)
}

#[macroquad::main(window_conf)]
async fn main() {
    let atlas = TextureAtlas::generate();
    let sounds = SoundBank::init().await;
    let opaque_mat = fog_material(true);
    let translucent_mat = fog_material(false);

    let seed = (macroquad::miniquad::date::now() * 1000.0) as u64 as u32;
    rand::srand(seed as u64);
    let mut overworld = World::new(seed, Dimension::Overworld);
    let under = World::new(seed.wrapping_mul(31).wrapping_add(7), Dimension::Underworld);
    let spawn = find_spawn(&mut overworld);

    let mut g = Game {
        atlas,
        sounds,
        overworld,
        under,
        dim: Dimension::Overworld,
        player: Player::new(spawn),
        ow_mobs: MobManager::new(),
        under_mobs: MobManager::new(),
        ui: UiMode::None,
        held: None,
        mining_target: None,
        mining_progress: 0.0,
        swing: 0.0,
        world_time: 60.0,
        view_idx: 1,
        status: Some((
            "Welcome! Punch a tree, press E to craft. Esc for help.".into(),
            6.0,
        )),
        show_debug: false,
        primed_tnt: Vec::new(),
    };
    g.set_ui(UiMode::None);

    loop {
        let dt = get_frame_time().min(0.05);
        update(&mut g, dt);
        render(&g, &opaque_mat, &translucent_mat);
        draw_ui(&mut g);
        next_frame().await;
    }
}

// =====================================================================================
// Update
// =====================================================================================

fn update(g: &mut Game, dt: f32) {
    if g.ui != UiMode::Paused {
        g.world_time = (g.world_time + dt) % DAY_LENGTH;
    }
    if let Some((_, t)) = &mut g.status {
        *t -= dt;
        if *t <= 0.0 {
            g.status = None;
        }
    }
    g.swing = (g.swing - dt * 4.0).max(0.0);

    handle_global_keys(g);
    update_furnace(&mut g.player, dt);

    let sky = if g.dim == Dimension::Overworld {
        4 + (g.daylight() * 11.0).round() as u8
    } else {
        15
    };
    let view = g.view_distance();
    let paused = g.ui == UiMode::Paused;
    let is_night = g.is_night();

    {
        let pos = g.player.pos;
        let (world, _) = g.world_and_mobs();
        world.set_sky_level(sky);
        world.update_chunks(pos, view);
        if !paused {
            world.tick_simulation(dt);
        }
    }
    if paused {
        return;
    }

    // Player & mobs keep simulating while inventory screens are open (as in the original era).
    let portal = if g.ui == UiMode::None {
        let world = match g.dim {
            Dimension::Overworld => &g.overworld,
            Dimension::Underworld => &g.under,
        };
        g.player.update(dt, world)
    } else {
        g.player.hurt_cooldown = (g.player.hurt_cooldown - dt).max(0.0);
        g.player.hurt_flash = (g.player.hurt_flash - dt).max(0.0);
        false
    };
    if portal {
        g.travel_through_portal();
    }

    let events = {
        let (world, mobs) = match g.dim {
            Dimension::Overworld => (&mut g.overworld, &mut g.ow_mobs),
            Dimension::Underworld => (&mut g.under, &mut g.under_mobs),
        };
        mobs.update(dt, world, &mut g.player, is_night)
    };
    if events.player_hurt {
        g.sounds.play_hit();
    }
    for _ in 0..events.explosions {
        g.sounds.play_explode();
    }
    for s in events.spilled {
        g.player.add_stack(s);
    }

    update_tnt(g, dt);

    if g.player.health <= 0 {
        if g.dim != Dimension::Overworld {
            g.dim = Dimension::Overworld;
        }
        g.player.respawn();
        g.overworld
            .ensure_loaded_around(g.player.pos.x as i32, g.player.pos.z as i32, 1);
        g.held = None;
        g.set_ui(UiMode::None);
        g.say("You died! Your items were lost.");
    }

    if g.ui == UiMode::None {
        handle_world_interaction(g, dt);
    }
}

fn handle_global_keys(g: &mut Game) {
    if is_key_pressed(KeyCode::Escape) {
        let next = if g.ui == UiMode::None {
            UiMode::Paused
        } else {
            UiMode::None
        };
        g.set_ui(next);
    }
    if is_key_pressed(KeyCode::E) {
        match g.ui {
            UiMode::None => g.set_ui(UiMode::Inventory),
            UiMode::Paused => {}
            _ => g.set_ui(UiMode::None),
        }
    }
    if is_key_pressed(KeyCode::F) {
        g.view_idx = (g.view_idx + 1) % VIEW_DISTANCES.len();
        g.say(format!("Render distance: {}", VIEW_DISTANCES[g.view_idx].1));
    }
    if is_key_pressed(KeyCode::F3) {
        g.show_debug = !g.show_debug;
    }
    if is_key_pressed(KeyCode::F5) {
        let path = save::save_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let path_str = path.to_string_lossy().to_string();
        let r = save::save_game(
            &path_str,
            g.dim,
            g.world_time,
            &g.player,
            &g.overworld,
            &g.under,
        );
        match r {
            Ok(_) => g.say(format!("World saved to {path_str}")),
            Err(e) => g.say(format!("Save failed: {e}")),
        }
    }
    if is_key_pressed(KeyCode::F9) {
        let path = save::save_path().to_string_lossy().to_string();
        match save::load_game(&path, &mut g.player, &mut g.overworld, &mut g.under) {
            Ok((dim, t)) => {
                g.dim = dim;
                g.world_time = t;
                g.ow_mobs = MobManager::new();
                g.under_mobs = MobManager::new();
                g.primed_tnt.clear();
                g.held = None;
                g.set_ui(UiMode::None);
                g.say("World loaded");
            }
            Err(e) => g.say(format!("Load failed: {e}")),
        }
    }
    if g.ui == UiMode::None {
        let keys = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        for (i, &key) in keys.iter().enumerate() {
            if is_key_pressed(key) {
                g.player.selected_slot = i;
            }
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            let step = if wheel > 0.0 { 8 } else { 1 };
            g.player.selected_slot = (g.player.selected_slot + step) % 9;
        }
    }
}

fn handle_world_interaction(g: &mut Game, dt: f32) {
    let eye = g.player.eye();
    let look = g.player.forward();
    let held = g.player.held();

    let (hit, mob_dist) = {
        let (world, mobs) = g.world_and_mobs();
        (
            world.raycast(eye, look, REACH),
            mobs.nearest_hit_distance(eye, look, REACH),
        )
    };
    let block_dist = hit.map(|(b, _)| {
        (vec3(b[0] as f32 + 0.5, b[1] as f32 + 0.5, b[2] as f32 + 0.5) - eye).length()
    });
    let mob_first = match (mob_dist, block_dist) {
        (Some(m), Some(b)) => m < b,
        (Some(_), None) => true,
        _ => false,
    };

    // ---- Left click: attack or mine
    if is_mouse_button_pressed(MouseButton::Left) {
        g.swing = 1.0;
        if mob_first {
            let dmg = held.map(|s| s.item.melee_damage()).unwrap_or(1);
            let (_, mobs) = g.world_and_mobs();
            if mobs.try_attack(eye, look, dmg, REACH) {
                g.sounds.play_hit();
                if matches!(held.map(|s| s.item), Some(Item::Tool(..))) {
                    g.player.damage_held_item();
                }
            }
            g.mining_target = None;
            g.mining_progress = 0.0;
        }
    }

    if is_mouse_button_down(MouseButton::Left) && !mob_first {
        if let Some((bp, _)) = hit {
            let target = g.world().get_block(bp[0], bp[1], bp[2]);
            let (req, can_harvest) = compute_break_stats(target, held);
            if g.mining_target != Some(bp) {
                g.mining_target = Some(bp);
                g.mining_progress = 0.0;
            }
            g.mining_progress += dt;
            g.swing = g.swing.max(0.6);
            if g.mining_progress >= req {
                let mut drops: Vec<ItemStack> = Vec::new();
                {
                    let (world, _) = g.world_and_mobs();
                    if target == Block::Chest {
                        drops.extend(world.take_chest_contents((bp[0], bp[1], bp[2])));
                    }
                    world.set_block(bp[0], bp[1], bp[2], Block::Air);
                    // Torches and saplings pop off when their support is removed.
                    let above = world.get_block(bp[0], bp[1] + 1, bp[2]);
                    if matches!(above, Block::Torch | Block::Sapling) {
                        world.set_block(bp[0], bp[1] + 1, bp[2], Block::Air);
                        drops.push(ItemStack::new(Item::Block(above), 1));
                    }
                }
                if can_harvest {
                    if let Some((drop, cnt)) = target.drop_item() {
                        g.player.add_item(drop, cnt);
                    }
                }
                for d in drops {
                    g.player.add_stack(d);
                }
                if matches!(held.map(|s| s.item), Some(Item::Tool(..))) && target.hardness() > 0.2 {
                    g.player.damage_held_item();
                }
                g.sounds.play_dig();
                g.mining_target = None;
                g.mining_progress = 0.0;
            }
        } else {
            g.mining_target = None;
            g.mining_progress = 0.0;
        }
    } else {
        g.mining_target = None;
        g.mining_progress = 0.0;
    }

    // ---- Right click: eat, use, place
    if !is_mouse_button_pressed(MouseButton::Right) {
        return;
    }
    g.swing = 1.0;

    if let Some((bp, normal)) = hit {
        let target = g.world().get_block(bp[0], bp[1], bp[2]);
        let sneaking = is_key_down(KeyCode::LeftShift);
        if !sneaking {
            match target {
                Block::Furnace => return g.set_ui(UiMode::Furnace),
                Block::Chest => return g.set_ui(UiMode::Chest((bp[0], bp[1], bp[2]))),
                Block::CraftingTable => return g.set_ui(UiMode::Workbench),
                _ => {}
            }
        }

        let place = [bp[0] + normal[0], bp[1] + normal[1], bp[2] + normal[2]];
        match held.map(|s| s.item) {
            Some(Item::FlintAndSteel) => {
                if target == Block::Tnt {
                    if !g.primed_tnt.iter().any(|(p, _)| *p == bp) {
                        g.primed_tnt.push((bp, 3.0));
                    }
                    g.player.damage_held_item();
                    g.sounds.play_pop();
                } else {
                    let (world, _) = g.world_and_mobs();
                    if world.try_ignite_portal(place[0], place[1], place[2]) {
                        g.player.damage_held_item();
                        g.sounds.play_explode();
                        g.say("The portal hums to life");
                    }
                }
                return;
            }
            Some(Item::Block(b)) => {
                let (world, _) = g.world_and_mobs();
                let dest = world.get_block(place[0], place[1], place[2]);
                if !(dest.is_replaceable() || dest.is_fluid()) || place[1] < 1 || place[1] >= 63 {
                    return;
                }
                let below = world.get_block(place[0], place[1] - 1, place[2]);
                let ok = match b {
                    Block::Sapling => matches!(below, Block::Grass | Block::Dirt),
                    Block::Torch => below.is_solid() || normal[1] == 0,
                    _ => true,
                };
                if !ok || (b.is_solid() && g.player.intersects_block(place)) {
                    return;
                }
                let (world, _) = g.world_and_mobs();
                world.set_block(place[0], place[1], place[2], b);
                g.player.consume_held();
                g.sounds.play_pop();
                return;
            }
            _ => {}
        }
    }

    // Eating works whether or not you're looking at a block.
    if let Some(stack) = held {
        let heal = stack.item.heal_amount();
        if heal > 0 && g.player.health < MAX_HEALTH {
            g.player.health = (g.player.health + heal).min(MAX_HEALTH);
            g.player.consume_held();
            g.sounds.play_eat();
        }
    }
}

fn update_tnt(g: &mut Game, dt: f32) {
    let mut ready = Vec::new();
    g.primed_tnt.retain_mut(|(p, t)| {
        *t -= dt;
        if *t <= 0.0 {
            ready.push(*p);
            false
        } else {
            true
        }
    });
    for p in ready {
        let (centres, spilled) = {
            let (world, _) = g.world_and_mobs();
            if world.get_block(p[0], p[1], p[2]) != Block::Tnt {
                continue;
            }
            world.explode((p[0], p[1], p[2]), 3)
        };
        g.sounds.play_explode();
        if blast_damage(&mut g.player, &centres, 7.0, 3.0) {
            g.sounds.play_hit();
        }
        // Explosions hurt mobs too.
        let (_, mobs) = g.world_and_mobs();
        for m in mobs.mobs.iter_mut() {
            for c in &centres {
                let d = (m.pos - *c).length();
                if d < 6.0 {
                    m.health -= ((6.0 - d) * 4.0) as i32;
                    m.hurt_timer = 0.4;
                }
            }
        }
        for s in spilled {
            g.player.add_stack(s);
        }
    }
}

fn update_furnace(player: &mut Player, dt: f32) {
    const COOK_TIME: f32 = 5.0;
    player.furnace_burn_remaining = (player.furnace_burn_remaining - dt).max(0.0);

    let result = player.furnace_input.and_then(|inp| smelt_result(inp.item));
    let can_smelt = match result {
        Some(res) => match player.furnace_output {
            None => true,
            Some(out) => out.item == res && out.count < res.max_stack(),
        },
        None => false,
    };

    if can_smelt && player.furnace_burn_remaining <= 0.0 {
        if let Some(mut fuel) = player.furnace_fuel {
            let ticks = fuel_ticks(fuel.item);
            if ticks > 0.0 {
                player.furnace_burn_remaining = ticks;
                player.furnace_burn_total = ticks;
                fuel.count -= 1;
                player.furnace_fuel = if fuel.count == 0 { None } else { Some(fuel) };
            }
        }
    }

    if can_smelt && player.furnace_burn_remaining > 0.0 {
        player.furnace_cook_progress += dt;
        if player.furnace_cook_progress >= COOK_TIME {
            player.furnace_cook_progress = 0.0;
            let res = result.unwrap();
            if let Some(mut inp) = player.furnace_input {
                inp.count -= 1;
                player.furnace_input = if inp.count == 0 { None } else { Some(inp) };
            }
            match &mut player.furnace_output {
                None => player.furnace_output = Some(ItemStack::new(res, 1)),
                Some(out) => out.count += 1,
            }
        }
    } else {
        player.furnace_cook_progress = (player.furnace_cook_progress - dt * 2.0).max(0.0);
    }
}

// =====================================================================================
// Rendering
// =====================================================================================

fn sky_color(g: &Game) -> Color {
    match g.dim {
        Dimension::Underworld => Color::new(0.20, 0.06, 0.05, 1.0),
        Dimension::Overworld => {
            let d = g.daylight();
            let day = vec3(0.53, 0.71, 1.0);
            let night = vec3(0.02, 0.03, 0.08);
            let c = night.lerp(day, d);
            Color::new(c.x, c.y, c.z, 1.0)
        }
    }
}

fn render(g: &Game, opaque_mat: &Material, translucent_mat: &Material) {
    let world = g.world();
    let sky = sky_color(g);
    clear_background(sky);

    let eye = g.player.eye();
    let look = g.player.forward();
    set_camera(&Camera3D {
        position: eye,
        up: vec3(0.0, 1.0, 0.0),
        target: eye + look,
        fovy: 70f32.to_radians(),
        z_far: 400.0,
        ..Default::default()
    });

    // Sun and moon (drawn before terrain, without fog).
    if g.dim == Dimension::Overworld {
        let ang = g.world_time / DAY_LENGTH * std::f32::consts::TAU;
        let sun_dir = vec3(ang.cos(), ang.sin(), 0.25).normalize();
        // Far beyond the terrain, so nearer geometry always wins the depth test.
        draw_cube(
            eye + sun_dir * 150.0,
            vec3(14.0, 14.0, 14.0),
            None,
            Color::new(1.0, 0.95, 0.6, 1.0),
        );
        draw_cube(
            eye - sun_dir * 150.0,
            vec3(9.0, 9.0, 9.0),
            None,
            Color::new(0.85, 0.85, 0.95, 1.0),
        );
    }

    let view = g.view_distance();
    let fog_end = view as f32 * 16.0;
    let fog_start = fog_end * 0.55;
    for mat in [opaque_mat, translucent_mat] {
        mat.set_uniform("FogColor", vec4(sky.r, sky.g, sky.b, 1.0));
        mat.set_uniform("FogRange", vec2(fog_start, fog_end));
    }

    gl_use_material(opaque_mat);
    world.draw(g.player.pos, view, &g.atlas.texture, false);

    let mobs = match g.dim {
        Dimension::Overworld => &g.ow_mobs,
        Dimension::Underworld => &g.under_mobs,
    };
    for mob in &mobs.mobs {
        mob.draw(world);
    }
    for arrow in &mobs.arrows {
        let dir = arrow.vel.normalize_or_zero();
        for i in 0..4 {
            draw_cube(
                arrow.pos - dir * (i as f32 * 0.12),
                vec3(0.06, 0.06, 0.06),
                None,
                Color::new(0.55, 0.4, 0.25, 1.0),
            );
        }
    }
    for (p, t) in &g.primed_tnt {
        if (*t * 6.0) as i32 % 2 == 0 {
            let c = vec3(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5);
            draw_cube(
                c,
                vec3(1.02, 1.02, 1.02),
                None,
                Color::new(1.0, 1.0, 1.0, 0.5),
            );
        }
    }

    // Selection outline and break progress. Lines need the default (line) pipeline.
    if g.ui == UiMode::None {
        if let Some((b, _)) = world.raycast(eye, look, REACH) {
            let c = vec3(b[0] as f32 + 0.5, b[1] as f32 + 0.5, b[2] as f32 + 0.5);
            gl_use_default_material();
            draw_cube_wires(c, vec3(1.004, 1.004, 1.004), Color::new(0.0, 0.0, 0.0, 0.8));
            gl_use_material(opaque_mat);
            if g.mining_target == Some(b) && g.mining_progress > 0.0 {
                let (req, _) =
                    compute_break_stats(world.get_block(b[0], b[1], b[2]), g.player.held());
                let ratio = (g.mining_progress / req).clamp(0.0, 1.0);
                draw_cube(
                    c,
                    vec3(1.01, 1.01, 1.01),
                    None,
                    Color::new(0.0, 0.0, 0.0, ratio * 0.6),
                );
            }
        }
    }

    gl_use_material(translucent_mat);
    world.draw(g.player.pos, view, &g.atlas.texture, true);
    gl_use_default_material();

    set_default_camera();

    // Underwater / in-lava tint.
    let head = world.get_block(
        eye.x.floor() as i32,
        eye.y.floor() as i32,
        eye.z.floor() as i32,
    );
    if head == Block::Water {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.1, 0.2, 0.7, 0.4),
        );
    } else if head == Block::Lava {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.9, 0.3, 0.0, 0.7),
        );
    }
    if g.player.hurt_flash > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.8, 0.0, 0.0, g.player.hurt_flash),
        );
    }
    if g.player.portal_timer > 0.0 {
        let a = (g.player.portal_timer / 2.0).min(1.0) * 0.6;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.2, 0.8, 0.7, a),
        );
    }
}

// =====================================================================================
// HUD & inventory screens
// =====================================================================================

const SLOT: f32 = 40.0;

/// Mouse interaction for one slot. `accept` filters what may be placed in the slot.
fn click_slot(
    held: &mut Option<ItemStack>,
    slot: &mut Option<ItemStack>,
    accept: &dyn Fn(Item) -> bool,
    right: bool,
) {
    match (*held, *slot) {
        (None, None) => {}
        (None, Some(s)) => {
            if right && s.count > 1 {
                let take = s.count.div_ceil(2);
                *held = Some(ItemStack { count: take, ..s });
                *slot = Some(ItemStack {
                    count: s.count - take,
                    ..s
                });
            } else {
                *held = Some(s);
                *slot = None;
            }
        }
        (Some(h), None) => {
            if !accept(h.item) {
                return;
            }
            if right && h.count > 1 {
                *slot = Some(ItemStack { count: 1, ..h });
                *held = Some(ItemStack {
                    count: h.count - 1,
                    ..h
                });
            } else {
                *slot = Some(h);
                *held = None;
            }
        }
        (Some(h), Some(s)) => {
            if h.item == s.item && s.item.max_stack() > 1 {
                let space = s.item.max_stack() - s.count;
                let mv = if right {
                    1.min(space)
                } else {
                    space.min(h.count)
                };
                if mv == 0 {
                    return;
                }
                *slot = Some(ItemStack {
                    count: s.count + mv,
                    ..s
                });
                *held = if h.count == mv {
                    None
                } else {
                    Some(ItemStack {
                        count: h.count - mv,
                        ..h
                    })
                };
            } else if accept(h.item) {
                std::mem::swap(held, slot);
            }
        }
    }
}

struct Ui<'a> {
    tex: &'a Texture2D,
    mouse: Vec2,
    left: bool,
    right: bool,
    hover: Option<Item>,
}

impl<'a> Ui<'a> {
    fn new(tex: &'a Texture2D) -> Self {
        let (mx, my) = mouse_position();
        Self {
            tex,
            mouse: vec2(mx, my),
            left: is_mouse_button_pressed(MouseButton::Left),
            right: is_mouse_button_pressed(MouseButton::Right),
            hover: None,
        }
    }

    /// Draws a slot and returns Some(is_right_click) when clicked.
    fn slot(&mut self, x: f32, y: f32, stack: Option<ItemStack>) -> Option<bool> {
        draw_slot(x, y, SLOT, stack, self.tex, false);
        let inside = self.mouse.x >= x
            && self.mouse.x < x + SLOT
            && self.mouse.y >= y
            && self.mouse.y < y + SLOT;
        if inside {
            draw_rectangle(
                x + 2.0,
                y + 2.0,
                SLOT - 4.0,
                SLOT - 4.0,
                Color::new(1.0, 1.0, 1.0, 0.25),
            );
            self.hover = stack.map(|s| s.item);
            if self.left {
                return Some(false);
            }
            if self.right {
                return Some(true);
            }
        }
        None
    }
}

fn draw_slot(x: f32, y: f32, size: f32, stack: Option<ItemStack>, tex: &Texture2D, selected: bool) {
    draw_rectangle(x, y, size, size, Color::new(0.30, 0.30, 0.30, 0.85));
    draw_rectangle_lines(
        x,
        y,
        size,
        size,
        if selected { 4.0 } else { 2.0 },
        if selected {
            WHITE
        } else {
            Color::new(0.15, 0.15, 0.15, 1.0)
        },
    );
    if let Some(s) = stack {
        draw_item_icon(x + 4.0, y + 4.0, size - 8.0, s, tex);
    }
}

fn draw_item_icon(x: f32, y: f32, size: f32, stack: ItemStack, tex: &Texture2D) {
    let slot = stack.item.icon_slot();
    let src = Rect::new(
        ((slot % 16) * TILE_SIZE) as f32,
        ((slot / 16) * TILE_SIZE) as f32,
        TILE_SIZE as f32,
        TILE_SIZE as f32,
    );
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(src),
            ..Default::default()
        },
    );
    if stack.count > 1 {
        let t = format!("{}", stack.count);
        draw_text(
            &t,
            x + size - 9.0 * t.len() as f32 + 3.0,
            y + size + 3.0,
            20.0,
            BLACK,
        );
        draw_text(
            &t,
            x + size - 9.0 * t.len() as f32 + 2.0,
            y + size + 2.0,
            20.0,
            WHITE,
        );
    }
    let max_d = stack.item.max_durability();
    if max_d > 0 && stack.durability < max_d {
        let ratio = stack.durability as f32 / max_d as f32;
        let col = Color::new(1.0 - ratio, ratio, 0.0, 1.0);
        draw_rectangle(x + 1.0, y + size - 3.0, size - 2.0, 3.0, BLACK);
        draw_rectangle(x + 1.0, y + size - 3.0, (size - 2.0) * ratio, 2.0, col);
    }
}

fn draw_ui(g: &mut Game) {
    let (sw, sh) = (screen_width(), screen_height());
    let cx = sw / 2.0;
    let cy = sh / 2.0;

    if g.ui == UiMode::None {
        draw_rectangle(cx - 9.0, cy - 1.0, 18.0, 2.0, WHITE);
        draw_rectangle(cx - 1.0, cy - 9.0, 2.0, 18.0, WHITE);
    }

    // Held item in hand (bottom right), bobbing with swings.
    if let Some(s) = g.player.held() {
        let swing = (g.swing * std::f32::consts::PI).sin();
        draw_item_icon(
            sw - 260.0 - swing * 40.0,
            sh - 230.0 + swing * 30.0,
            150.0,
            ItemStack { count: 1, ..s },
            &g.atlas.texture,
        );
    }

    // Hotbar, hearts, armor
    let hotbar_w = SLOT * 9.0;
    let hx = cx - hotbar_w / 2.0;
    let hy = sh - SLOT - 10.0;
    for i in 0..9 {
        draw_slot(
            hx + i as f32 * SLOT,
            hy,
            SLOT,
            g.player.inventory[i],
            &g.atlas.texture,
            i == g.player.selected_slot,
        );
    }
    for h in 0..10 {
        let x = hx + h as f32 * 18.0;
        let y = hy - 22.0;
        draw_rectangle(x, y, 16.0, 16.0, Color::new(0.1, 0.1, 0.1, 0.8));
        let hp = (h + 1) * 2;
        if g.player.health >= hp {
            draw_rectangle(x + 2.0, y + 2.0, 12.0, 12.0, RED);
        } else if g.player.health == hp - 1 {
            draw_rectangle(x + 2.0, y + 2.0, 6.0, 12.0, RED);
        }
    }
    let armor = g.player.armor_defense();
    if armor > 0 {
        for a in 0..10 {
            let x = hx + hotbar_w - 180.0 + a as f32 * 18.0;
            let y = hy - 22.0;
            draw_rectangle(x, y, 16.0, 16.0, Color::new(0.1, 0.1, 0.1, 0.8));
            if armor >= (a + 1) * 2 {
                draw_rectangle(x + 2.0, y + 2.0, 12.0, 12.0, LIGHTGRAY);
            } else if armor == (a + 1) * 2 - 1 {
                draw_rectangle(x + 2.0, y + 2.0, 6.0, 12.0, LIGHTGRAY);
            }
        }
    }
    if let Some(s) = g.player.held() {
        if g.ui == UiMode::None {
            let name = s.item.name();
            let w = measure_text(name, None, 22, 1.0).width;
            draw_text(name, cx - w / 2.0, hy - 32.0, 22.0, WHITE);
        }
    }

    draw_text("Blockhold", 10.0, 24.0, 26.0, WHITE);
    if let Some((msg, _)) = &g.status {
        draw_text(msg, 10.0, 50.0, 22.0, YELLOW);
    }
    if g.show_debug {
        let p = g.player.pos;
        let world = g.world();
        let lines = [
            format!("FPS {}", get_fps()),
            format!("XYZ {:.1} {:.1} {:.1}", p.x, p.y, p.z),
            format!("Dimension {:?}  Chunks {}", g.dim, world.chunks.len()),
            format!(
                "Time {:.0}/{:.0} {}",
                g.world_time,
                DAY_LENGTH,
                if g.is_night() { "night" } else { "day" }
            ),
            format!(
                "Light {}  Mobs {}",
                world.get_light(p.x.floor() as i32, (p.y + 0.5) as i32, p.z.floor() as i32),
                match g.dim {
                    Dimension::Overworld => g.ow_mobs.mobs.len(),
                    Dimension::Underworld => g.under_mobs.mobs.len(),
                }
            ),
        ];
        for (i, l) in lines.iter().enumerate() {
            draw_text(l, 10.0, 76.0 + i as f32 * 20.0, 20.0, WHITE);
        }
    }

    match g.ui {
        UiMode::None => {}
        UiMode::Paused => draw_pause(),
        _ => draw_container_screen(g),
    }
}

fn draw_pause() {
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
    let lines = [
        "Paused - press Esc to resume",
        "",
        "WASD move   Space jump/swim   Shift sneak   Ctrl sprint",
        "Left click: mine / attack    Right click: place / use / eat",
        "Right click a Crafting Table, Furnace or Chest to open it",
        "E inventory   1-9 / wheel hotbar   F render distance",
        "F3 debug   F5 save   F9 load",
        "",
        "In menus: left click picks up/places a stack, right click splits/places one",
        "Rift portal: 4x5 obsidian frame, light the inside with Flint and Steel",
        "(Flint and Steel = Iron Ingot + Coal)",
    ];
    for (i, l) in lines.iter().enumerate() {
        let size = if i == 0 { 34.0 } else { 22.0 };
        let w = measure_text(l, None, size as u16, 1.0).width;
        draw_text(
            l,
            sw / 2.0 - w / 2.0,
            sh / 2.0 - 140.0 + i as f32 * 28.0,
            size,
            WHITE,
        );
    }
}

fn draw_container_screen(g: &mut Game) {
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
    let pw = 9.0 * SLOT + 40.0;
    let ph = 420.0;
    let px = (sw - pw) / 2.0;
    let py = (sh - ph) / 2.0;
    draw_rectangle(px, py, pw, ph, Color::new(0.78, 0.78, 0.78, 1.0));
    draw_rectangle_lines(px, py, pw, ph, 4.0, Color::new(0.3, 0.3, 0.3, 1.0));

    let tex = g.atlas.texture.clone();
    let mut ui = Ui::new(&tex);
    let any = |_: Item| true;
    let player = &mut g.player;
    let held = &mut g.held;

    let crafting = |ui: &mut Ui,
                    player: &mut Player,
                    held: &mut Option<ItemStack>,
                    cells: &[usize],
                    cols: usize,
                    gx: f32,
                    gy: f32| {
        for (n, &idx) in cells.iter().enumerate() {
            let sx = gx + (n % cols) as f32 * SLOT;
            let sy = gy + (n / cols) as f32 * SLOT;
            if let Some(right) = ui.slot(sx, sy, player.crafting_grid[idx]) {
                click_slot(held, &mut player.crafting_grid[idx], &any, right);
            }
        }
        let rows = cells.len() / cols;
        let ox = gx + cols as f32 * SLOT + 50.0;
        let oy = gy + (rows as f32 * SLOT - SLOT) / 2.0;
        draw_text("=>", ox - 38.0, oy + 27.0, 28.0, DARKGRAY);
        let result = match_recipe(&player.crafting_grid);
        if ui.slot(ox, oy, result).is_some() {
            if let Some(res) = result {
                let fits = match *held {
                    None => true,
                    Some(h) => {
                        h.item == res.item
                            && h.item.max_stack() > 1
                            && h.count + res.count <= h.item.max_stack()
                    }
                };
                if fits {
                    *held = Some(match *held {
                        None => res,
                        Some(h) => ItemStack {
                            count: h.count + res.count,
                            ..h
                        },
                    });
                    for slot in player.crafting_grid.iter_mut() {
                        if let Some(s) = slot {
                            s.count -= 1;
                            if s.count == 0 {
                                *slot = None;
                            }
                        }
                    }
                }
            }
        }
    };

    match g.ui {
        UiMode::Inventory => {
            draw_text("Inventory", px + 16.0, py + 26.0, 24.0, BLACK);
            for a in 0..4 {
                let sx = px + 20.0;
                let sy = py + 36.0 + a as f32 * SLOT;
                if let Some(right) = ui.slot(sx, sy, player.armor[a]) {
                    let accept =
                        move |it: Item| matches!(it, Item::Armor(slot, _) if slot as usize == a);
                    click_slot(held, &mut player.armor[a], &accept, right);
                }
            }
            draw_text("Crafting", px + 160.0, py + 56.0, 20.0, DARKGRAY);
            crafting(
                &mut ui,
                player,
                held,
                &[0, 1, 3, 4],
                2,
                px + 160.0,
                py + 66.0,
            );
        }
        UiMode::Workbench => {
            draw_text("Crafting Table", px + 16.0, py + 26.0, 24.0, BLACK);
            crafting(
                &mut ui,
                player,
                held,
                &[0, 1, 2, 3, 4, 5, 6, 7, 8],
                3,
                px + 60.0,
                py + 40.0,
            );
        }
        UiMode::Furnace => {
            draw_text("Furnace", px + 16.0, py + 26.0, 24.0, BLACK);
            let (ix, iy) = (px + 110.0, py + 40.0);
            let (fx, fy) = (px + 110.0, py + 120.0);
            let (ox, oy) = (px + 250.0, py + 80.0);
            if let Some(r) = ui.slot(ix, iy, player.furnace_input) {
                click_slot(held, &mut player.furnace_input, &any, r);
            }
            if let Some(r) = ui.slot(fx, fy, player.furnace_fuel) {
                click_slot(
                    held,
                    &mut player.furnace_fuel,
                    &|it| fuel_ticks(it) > 0.0,
                    r,
                );
            }
            if let Some(r) = ui.slot(ox, oy, player.furnace_output) {
                click_slot(held, &mut player.furnace_output, &|_| false, r);
            }
            // Flame (fuel left) and arrow (cook progress)
            let flame = if player.furnace_burn_total > 0.0 {
                player.furnace_burn_remaining / player.furnace_burn_total
            } else {
                0.0
            };
            draw_rectangle(ix + 10.0, iy + 48.0, 20.0, 22.0, DARKGRAY);
            draw_rectangle(
                ix + 10.0,
                iy + 48.0 + 22.0 * (1.0 - flame),
                20.0,
                22.0 * flame,
                ORANGE,
            );
            draw_rectangle(ix + 60.0, oy + 14.0, 70.0, 12.0, DARKGRAY);
            draw_rectangle(
                ix + 60.0,
                oy + 14.0,
                70.0 * (player.furnace_cook_progress / 5.0).clamp(0.0, 1.0),
                12.0,
                WHITE,
            );
        }
        UiMode::Chest(pos) => {
            draw_text("Chest", px + 16.0, py + 26.0, 24.0, BLACK);
            let world = match g.dim {
                Dimension::Overworld => &mut g.overworld,
                Dimension::Underworld => &mut g.under,
            };
            let inv = world.chests.entry(pos).or_insert([None; 27]);
            for i in 0..27 {
                let sx = px + 20.0 + (i % 9) as f32 * SLOT;
                let sy = py + 40.0 + (i / 9) as f32 * SLOT;
                if let Some(r) = ui.slot(sx, sy, inv[i]) {
                    click_slot(held, &mut inv[i], &any, r);
                }
            }
        }
        UiMode::None | UiMode::Paused => {}
    }

    // Player inventory (3 rows) + hotbar
    let base_y = py + ph - 4.0 * SLOT - 30.0;
    for row in 0..4 {
        for col in 0..9 {
            let idx = if row < 3 { 9 + row * 9 + col } else { col };
            let sx = px + 20.0 + col as f32 * SLOT;
            let sy = base_y + row as f32 * SLOT + if row == 3 { 8.0 } else { 0.0 };
            if let Some(r) = ui.slot(sx, sy, player.inventory[idx]) {
                click_slot(held, &mut player.inventory[idx], &any, r);
            }
        }
    }

    if let Some(item) = ui.hover {
        if held.is_none() {
            let name = item.name();
            let w = measure_text(name, None, 20, 1.0).width;
            draw_rectangle(
                ui.mouse.x + 12.0,
                ui.mouse.y - 22.0,
                w + 10.0,
                24.0,
                Color::new(0.1, 0.0, 0.15, 0.9),
            );
            draw_text(name, ui.mouse.x + 17.0, ui.mouse.y - 4.0, 20.0, WHITE);
        }
    }
    if let Some(stack) = *held {
        draw_item_icon(ui.mouse.x - 16.0, ui.mouse.y - 16.0, 32.0, stack, &tex);
    }
}
