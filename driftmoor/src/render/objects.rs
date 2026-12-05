//! World objects with their own models: ladders, ships, spirit trees and other transports.

use crate::banner_clash::{self, BannerClashMatch, CwTeam};
use crate::ui::clash_hud;
use crate::render::camera::tile_to_world_vec3;
use crate::render::palette as pal;
use crate::types::TilePos;
use crate::world::{ObjectKind, Terrain, TransportKind, TrapState, World};
use macroquad::prelude::*;

/// Ladders, ships, spirit trees and the rest of the travel objects.
pub(crate) fn draw_transport(kind: TransportKind, p: Vec3) {
    match kind {
        TransportKind::LadderDown | TransportKind::LadderUp => {
            for z in [0.25, -0.25] {
                draw_cube(p + vec3(0.0, 1.0, z), vec3(0.08, 2.0, 0.08), None, pal::WOOD);
            }
            for k in 0..6 {
                draw_cube(
                    p + vec3(0.0, 0.2 + k as f32 * 0.32, 0.0),
                    vec3(0.06, 0.05, 0.5),
                    None,
                    pal::WOOD,
                );
            }
        }
        TransportKind::Trapdoor => {
            draw_cube(p + vec3(0.0, 0.04, 0.0), vec3(0.9, 0.08, 0.9), None, pal::WOOD);
            draw_cube(p + vec3(0.0, 0.09, 0.0), vec3(0.15, 0.04, 0.15), None, pal::BRASS);
        }
        TransportKind::StairsDown | TransportKind::StairsUp => {
            for k in 0..4 {
                let h = 0.25 * (k + 1) as f32;
                draw_cube(
                    p + vec3(-0.35 + k as f32 * 0.23, h / 2.0, 0.0),
                    vec3(0.23, h, 0.9),
                    None,
                    pal::STONE,
                );
            }
        }
        TransportKind::CaveEntrance | TransportKind::CaveExit => {
            draw_cube(
                p + vec3(0.0, 0.9, 0.0),
                vec3(1.0, 1.8, 1.0),
                None,
                Color::from_rgba(90, 84, 76, 255),
            );
            draw_cube(
                p + vec3(0.0, 0.6, 0.0),
                vec3(1.02, 1.2, 0.6),
                None,
                Color::from_rgba(10, 8, 8, 255),
            );
        }
        TransportKind::Gangplank => {
            draw_cube(p + vec3(0.0, 0.12, 0.0), vec3(0.6, 0.08, 1.0), None, pal::WOOD);
            draw_cylinder(p + vec3(0.0, 0.0, 0.0), 0.06, 0.06, 2.6, None, pal::WOOD);
            draw_cube(
                p + vec3(0.0, 1.9, 0.25),
                vec3(0.04, 1.2, 0.7),
                None,
                Color::from_rgba(235, 230, 215, 255),
            );
        }
        TransportKind::SpiritTree => {
            draw_cylinder(p, 0.35, 0.3, 2.0, None, Color::from_rgba(95, 75, 55, 255));
            draw_sphere(
                p + vec3(0.0, 2.4, 0.0),
                1.0,
                None,
                Color::from_rgba(60, 120, 70, 255),
            );
            draw_cube(
                p + vec3(0.32, 1.3, 0.0),
                vec3(0.05, 0.12, 0.3),
                None,
                Color::from_rgba(30, 20, 15, 255),
            );
            draw_cube(
                p + vec3(0.32, 1.55, 0.12),
                vec3(0.05, 0.08, 0.08),
                None,
                Color::from_rgba(150, 255, 150, 255),
            );
            draw_cube(
                p + vec3(0.32, 1.55, -0.12),
                vec3(0.05, 0.08, 0.08),
                None,
                Color::from_rgba(150, 255, 150, 255),
            );
        }
        TransportKind::FairyRing => {
            for k in 0..10 {
                let a = k as f32 * std::f32::consts::TAU / 10.0;
                draw_sphere(
                    p + vec3(a.cos() * 0.45, 0.1, a.sin() * 0.45),
                    0.1,
                    None,
                    Color::from_rgba(230, 210, 240, 255),
                );
            }
            draw_cylinder(
                p,
                0.4,
                0.4,
                0.02,
                None,
                Color::from_rgba(170, 120, 220, 120),
            );
        }
        TransportKind::Glider => {
            draw_cube(p + vec3(0.0, 0.9, 0.0), vec3(0.4, 0.2, 0.25), None, pal::WOOD);
            draw_cube(
                p + vec3(0.0, 1.05, 0.0),
                vec3(0.6, 0.04, 2.2),
                None,
                Color::from_rgba(230, 220, 190, 255),
            );
            draw_cube(p + vec3(0.0, 0.45, 0.0), vec3(0.1, 0.9, 0.1), None, pal::WOOD);
        }
        TransportKind::Canoe => {
            draw_cube(p + vec3(0.0, 0.15, 0.0), vec3(1.6, 0.25, 0.4), None, pal::WOOD);
            draw_cube(
                p + vec3(0.0, 0.25, 0.0),
                vec3(1.4, 0.06, 0.28),
                None,
                Color::from_rgba(60, 40, 22, 255),
            );
        }
        TransportKind::Carpet => {
            draw_cube(
                p + vec3(0.0, 0.05, 0.0),
                vec3(1.0, 0.04, 0.7),
                None,
                Color::from_rgba(170, 40, 50, 255),
            );
            draw_cube(p + vec3(0.0, 0.07, 0.0), vec3(0.7, 0.04, 0.4), None, pal::BRASS);
        }
        TransportKind::Minecart => {
            draw_cube(
                p + vec3(0.0, 0.45, 0.0),
                vec3(0.9, 0.5, 0.6),
                None,
                Color::from_rgba(90, 90, 95, 255),
            );
            for (x, z) in [(0.3, 0.3), (0.3, -0.3), (-0.3, 0.3), (-0.3, -0.3)] {
                draw_cylinder(p + vec3(x, 0.0, z), 0.12, 0.12, 0.2, None, pal::IRON_DARK);
            }
        }
        TransportKind::Balloon => {
            draw_cube(p + vec3(0.0, 0.3, 0.0), vec3(0.7, 0.6, 0.7), None, pal::WOOD);
            draw_sphere(
                p + vec3(0.0, 2.4, 0.0),
                1.1,
                None,
                Color::from_rgba(200, 60, 60, 255),
            );
            for (x, z) in [(0.3, 0.3), (-0.3, -0.3)] {
                draw_cube(p + vec3(x, 1.2, z), vec3(0.03, 1.4, 0.03), None, pal::WOOD);
            }
        }
        TransportKind::Obelisk => {
            draw_cube(
                p + vec3(0.0, 1.3, 0.0),
                vec3(0.45, 2.6, 0.45),
                None,
                Color::from_rgba(70, 60, 80, 255),
            );
            draw_cube(
                p + vec3(0.0, 2.7, 0.0),
                vec3(0.25, 0.25, 0.25),
                None,
                Color::from_rgba(150, 90, 220, 255),
            );
        }
        TransportKind::Lever => {
            draw_cube(p + vec3(0.0, 0.2, 0.0), vec3(0.4, 0.4, 0.3), None, pal::STONE);
            draw_cube(
                p + vec3(0.1, 0.6, 0.0),
                vec3(0.06, 0.6, 0.06),
                None,
                pal::IRON_DARK,
            );
        }
        TransportKind::Portal => {
            draw_cube(p + vec3(0.0, 1.1, 0.0), vec3(0.2, 2.2, 1.2), None, pal::STONE);
            draw_cube(
                p + vec3(0.0, 1.0, 0.0),
                vec3(0.22, 1.7, 0.85),
                None,
                Color::from_rgba(120, 80, 220, 200),
            );
        }
    }
}

/// Every world object within `view_r` of `around`, or its empty version where one is
/// depleted.
pub(crate) fn draw_objects(world: &World, around: TilePos, view_r: i32) {
    for obj in &world.objects {
        if !crate::render::scene::within_view(obj.pos, around, view_r) {
            continue;
        }
        let p = tile_to_world_vec3(obj.pos);
        match obj.kind {
            _ if obj.depleted_ticks > 0 => draw_depleted(obj.kind, p),
            ObjectKind::GateClosed | ObjectKind::GateOpen => {
                draw_gate(world, obj.pos, p, obj.kind == ObjectKind::GateOpen)
            }
            kind => draw_object(kind, p),
        }
    }
}

/// A fire: two crossed logs, a warm glow on the ground and flames that flicker, each fire
/// out of step with the others.
fn draw_fire(p: Vec3) {
    let log = Color::from_rgba(92, 58, 30, 255);
    draw_cube(p + vec3(0.0, 0.06, 0.0), vec3(0.62, 0.11, 0.13), None, log);
    draw_cube(p + vec3(0.0, 0.15, 0.0), vec3(0.13, 0.11, 0.62), None, log);
    draw_cylinder(
        p + vec3(0.0, 0.012, 0.0),
        0.62,
        0.62,
        0.01,
        None,
        pal::FIRE_GLOW,
    );
    let t = get_time() as f32 + p.x * 1.7 + p.z * 2.3;
    let flick = |speed: f32, phase: f32| 0.82 + 0.18 * (t * speed + phase).sin();
    for (i, (dx, dz)) in [(0.0, 0.0), (0.12, 0.07), (-0.1, -0.08)].into_iter().enumerate() {
        let k = i as f32;
        let h = (0.75 - k * 0.18) * flick(9.0 + k * 3.0, k * 2.1);
        let base = p + vec3(dx, 0.18, dz);
        draw_cylinder(base, 0.0, 0.26 - k * 0.05, h, None, pal::FLAME_OUTER);
        draw_cylinder(base, 0.0, 0.14 - k * 0.03, h * 1.2, None, pal::FLAME_INNER);
    }
}

/// A building plot: a pegged-out square of boards with a sawhorse on it.
fn draw_building_plot(p: Vec3) {
    let board = Color::from_rgba(150, 112, 66, 255);
    for (dx, dz, w, d) in [
        (0.0, -0.42, 0.9, 0.06),
        (0.0, 0.42, 0.9, 0.06),
        (-0.42, 0.0, 0.06, 0.9),
        (0.42, 0.0, 0.06, 0.9),
    ] {
        draw_cube(p + vec3(dx, 0.03, dz), vec3(w, 0.06, d), None, board);
    }
    let leg = Color::from_rgba(112, 80, 46, 255);
    draw_cube(p + vec3(0.0, 0.32, 0.0), vec3(0.5, 0.06, 0.08), None, board);
    for dx in [-0.2, 0.2] {
        draw_cube(p + vec3(dx, 0.15, 0.0), vec3(0.05, 0.3, 0.22), None, leg);
    }
}

/// Finished furniture on a plot: a plank table.
fn draw_built_piece(p: Vec3) {
    let top = Color::from_rgba(176, 130, 80, 255);
    let leg = Color::from_rgba(120, 86, 50, 255);
    draw_cube(p + vec3(0.0, 0.48, 0.0), vec3(0.8, 0.07, 0.56), None, top);
    for (dx, dz) in [(-0.33, -0.22), (0.33, -0.22), (-0.33, 0.22), (0.33, 0.22)] {
        draw_cube(p + vec3(dx, 0.22, dz), vec3(0.07, 0.45, 0.07), None, leg);
    }
}

/// A box centred `y` above the tile at `p`.
fn boxy(p: Vec3, y: f32, size: Vec3, col: Color) {
    draw_cube(p + vec3(0.0, y, 0.0), size, None, col);
}

fn rock(p: Vec3, col: Color) {
    draw_sphere(p + vec3(0.0, 0.35, 0.0), 0.45, None, col);
}

fn draw_object(kind: ObjectKind, p: Vec3) {
    let rgb = |r, g, b| Color::from_rgba(r, g, b, 255);
    match kind {
        ObjectKind::Tree => {
            draw_cylinder(p + vec3(0.0, 0.6, 0.0), 0.18, 0.22, 1.2, None, pal::BARK);
            draw_sphere(p + vec3(0.0, 1.65, 0.0), 0.78, None, pal::LEAVES);
        }
        ObjectKind::OakTree => {
            draw_cylinder(p + vec3(0.0, 0.7, 0.0), 0.26, 0.32, 1.4, None, pal::BARK);
            draw_sphere(p + vec3(0.0, 1.95, 0.0), 1.05, None, pal::OAK_LEAVES);
        }
        ObjectKind::WillowTree => {
            draw_cylinder(p + vec3(0.0, 0.65, 0.0), 0.24, 0.30, 1.3, None, pal::BARK);
            draw_sphere(p + vec3(0.0, 1.75, 0.0), 0.95, None, pal::WILLOW_LEAVES);
        }
        ObjectKind::CopperRock => rock(p, rgb(185, 105, 55)),
        ObjectKind::TinRock => rock(p, rgb(175, 180, 185)),
        ObjectKind::IronRock => rock(p, rgb(90, 58, 50)),
        ObjectKind::CoalRock => {
            rock(p, rgb(70, 68, 66));
            draw_sphere(p + vec3(0.12, 0.55, 0.1), 0.14, None, rgb(25, 25, 28));
            draw_sphere(p + vec3(-0.15, 0.45, -0.1), 0.12, None, rgb(25, 25, 28));
        }
        ObjectKind::Transport(kind) => draw_transport(kind, p),
        ObjectKind::FishingSpotNet => draw_fishing_spot(p),
        ObjectKind::CookingRange => draw_range(p),
        ObjectKind::Furnace => draw_furnace(p),
        ObjectKind::BankBooth => boxy(p, 0.65, vec3(0.95, 1.3, 0.65), rgb(130, 90, 45)),
        ObjectKind::MarketBooth => {
            boxy(p, 0.70, vec3(0.95, 1.4, 0.75), rgb(45, 85, 145));
            boxy(p, 1.45, vec3(0.75, 0.12, 0.55), pal::BRASS);
        }
        ObjectKind::CryptChest => {
            boxy(p, 0.45, vec3(0.90, 0.90, 0.65), rgb(115, 85, 145));
            boxy(p, 0.92, vec3(0.75, 0.08, 0.50), pal::BRASS);
        }
        ObjectKind::EmberPitEntrance => {
            draw_cylinder(
                p + vec3(0.0, 0.02, 0.0),
                0.5,
                0.5,
                0.05,
                None,
                rgb(255, 110, 30),
            );
            boxy(p, 0.3, vec3(0.9, 0.6, 0.9), rgb(60, 35, 30));
        }
        ObjectKind::KeepDoor => boxy(p, 0.95, vec3(0.95, 1.9, 0.25), rgb(95, 75, 55)),
        ObjectKind::Altar => {
            boxy(p, 0.55, vec3(0.95, 1.1, 0.65), pal::ALTAR_STONE);
            boxy(p, 1.12, vec3(0.75, 0.05, 0.45), pal::BRASS);
        }
        ObjectKind::GateClosed => gate_model(p, true, false, [false; 2]),
        ObjectKind::GateOpen => gate_model(p, true, true, [false; 2]),
        ObjectKind::Waystone(_) => {
            // A tall grey standing stone with a pale blue rune band.
            boxy(p, 0.75, vec3(0.42, 1.5, 0.3), rgb(120, 122, 128));
            boxy(p, 1.55, vec3(0.32, 0.16, 0.24), rgb(105, 107, 112));
            boxy(p, 1.0, vec3(0.44, 0.1, 0.32), rgb(120, 190, 235));
        }
        ObjectKind::TollGate => {
            // A barred gate across the north-south fence, with a red-painted top rail.
            boxy(p, 0.6, vec3(0.14, 1.2, 0.96), rgb(150, 112, 70));
            boxy(p, 1.25, vec3(0.2, 0.12, 1.0), rgb(170, 40, 30));
        }
        ObjectKind::Fire => draw_fire(p),
        ObjectKind::AirRunebindingAltar => {
            draw_cylinder(p + vec3(0.0, 0.55, 0.0), 0.52, 0.58, 1.1, None, pal::ALTAR_STONE);
            draw_sphere(p + vec3(0.0, 1.25, 0.0), 0.25, None, pal::AIR_ORB);
        }
        ObjectKind::SilkStall => draw_stall(p, true),
        ObjectKind::AgilityLogBalance => boxy(p, 0.14, vec3(0.35, 0.24, 0.98), pal::WOOD),
        ObjectKind::FarmingHerbPatch => boxy(p, 0.06, vec3(0.92, 0.12, 0.92), rgb(75, 52, 32)),
        ObjectKind::BuildingPlot => draw_building_plot(p),
        ObjectKind::Anvil => draw_anvil(p),
        ObjectKind::BoxTrap(state) => {
            // A small wooden box; set, its lid is propped open on a stick.
            boxy(p, 0.12, vec3(0.42, 0.24, 0.30), rgb(122, 86, 50));
            match state {
                TrapState::Set => {
                    boxy(p + vec3(0.0, 0.0, -0.12), 0.38, vec3(0.42, 0.04, 0.26), rgb(140, 100, 60));
                    boxy(p + vec3(0.0, 0.0, 0.04), 0.30, vec3(0.03, 0.16, 0.03), rgb(84, 55, 30));
                }
                TrapState::Caught => {
                    // Something moves inside: the closed lid sits askew.
                    boxy(p + vec3(0.03, 0.0, 0.0), 0.26, vec3(0.44, 0.04, 0.32), rgb(150, 110, 66));
                    boxy(p + vec3(0.0, 0.0, 0.17), 0.18, vec3(0.08, 0.06, 0.04), rgb(165, 145, 130));
                }
                TrapState::Sprung => {
                    boxy(p, 0.26, vec3(0.44, 0.04, 0.32), rgb(140, 100, 60));
                }
            }
        }
        ObjectKind::Grave => {
            // A small headstone on a mound of fresh earth.
            boxy(p, 0.05, vec3(0.55, 0.10, 0.80), rgb(92, 66, 44));
            boxy(
                p + vec3(0.0, 0.0, -0.32),
                0.38,
                vec3(0.50, 0.60, 0.14),
                rgb(150, 150, 140),
            );
        }
    }
}

/// What a depleted object looks like while it grows back: a felled tree leaves a stump, a
/// mined rock is the same rock with its ore gone, and a robbed stall is an empty counter
/// (https://oldschool.runescape.wiki/w/Rocks_(empty), /w/Tree_stump).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Depleted {
    /// A stump of the given radius with a cut ring of the given colour.
    Stump(f32, Color),
    EmptyRock,
    EmptyStall,
    /// A building plot shows the furniture built on it.
    BuiltPiece,
    /// Anything else keeps its normal model.
    Unchanged,
}

fn depleted_look(kind: ObjectKind) -> Depleted {
    match kind {
        ObjectKind::Tree => Depleted::Stump(0.2, pal::RING_TREE),
        ObjectKind::OakTree => Depleted::Stump(0.27, pal::RING_OAK),
        ObjectKind::WillowTree => Depleted::Stump(0.25, pal::RING_WILLOW),
        ObjectKind::CopperRock
        | ObjectKind::TinRock
        | ObjectKind::IronRock
        | ObjectKind::CoalRock => Depleted::EmptyRock,
        ObjectKind::SilkStall => Depleted::EmptyStall,
        ObjectKind::BuildingPlot => Depleted::BuiltPiece,
        _ => Depleted::Unchanged,
    }
}

fn draw_depleted(kind: ObjectKind, p: Vec3) {
    match depleted_look(kind) {
        Depleted::Stump(r, ring) => {
            draw_cylinder(p, r, r * 1.15, 0.32, None, pal::STUMP);
            // The pale cut face, with a darker heart.
            draw_cylinder(p + vec3(0.0, 0.32, 0.0), r * 0.88, r * 0.88, 0.01, None, ring);
            let heart = r * 0.35;
            draw_cylinder(p + vec3(0.0, 0.33, 0.0), heart, heart, 0.008, None, pal::STUMP);
        }
        Depleted::EmptyRock => {
            rock(p, pal::EMPTY_ROCK);
            // A few loose chips where the ore was.
            for (dx, dz) in [(0.38, 0.22), (-0.3, 0.36), (0.12, -0.42)] {
                let size = vec3(0.1, 0.08, 0.08);
                boxy(p + vec3(dx, 0.0, dz), 0.04, size, pal::EMPTY_ROCK);
            }
        }
        Depleted::EmptyStall => draw_stall(p, false),
        Depleted::BuiltPiece => draw_built_piece(p),
        Depleted::Unchanged => draw_object(kind, p),
    }
}

/// A market stall: a wooden counter under a cloth awning, with bolts of silk on it while
/// stocked.
fn draw_stall(p: Vec3, stocked: bool) {
    boxy(p, 0.36, vec3(0.95, 0.72, 0.55), pal::WOOD);
    boxy(p, 0.74, vec3(1.0, 0.05, 0.62), pal::STALL_TOP);
    for (dx, dz) in [(-0.45, -0.3), (0.45, -0.3), (-0.45, 0.3), (0.45, 0.3)] {
        draw_cube(p + vec3(dx, 0.8, dz), vec3(0.06, 1.6, 0.06), None, pal::WOOD);
    }
    boxy(p, 1.62, vec3(1.08, 0.06, 0.78), pal::SILK_AWNING);
    boxy(p + vec3(0.0, 0.0, 0.39), 1.54, vec3(1.08, 0.14, 0.03), pal::SILK_AWNING);
    if stocked {
        let bolts = [pal::SILK_AWNING, pal::SILK_ROSE, pal::SILK_CREAM];
        for (i, col) in bolts.into_iter().enumerate() {
            let dx = -0.3 + i as f32 * 0.3;
            boxy(p + vec3(dx, 0.0, 0.0), 0.83, vec3(0.24, 0.14, 0.42), col);
        }
    }
}

/// A net fishing spot: a patch of pale churned water with rings spreading out and bubbles
/// rising, each spot out of step with the others.
fn draw_fishing_spot(p: Vec3) {
    let t = get_time() as f32 + p.x * 1.3 + p.z * 0.7;
    let foam = |a: f32| {
        let c = pal::FISHING_FOAM;
        Color::new(c.r, c.g, c.b, a)
    };
    draw_cylinder(p + vec3(0.0, 0.02, 0.0), 0.3, 0.3, 0.02, None, foam(0.55));
    // Three staggered rings of foam flecks, each growing and fading.
    for k in 0..3 {
        let f = (t * 0.55 + k as f32 / 3.0).fract();
        let r = 0.12 + 0.36 * f;
        let size = 0.07 * (1.0 - 0.5 * f);
        for i in 0..12 {
            let a = (i as f32 + k as f32 * 0.5) * std::f32::consts::TAU / 12.0;
            draw_cube(
                p + vec3(a.cos() * r, 0.04 + k as f32 * 0.004, a.sin() * r),
                vec3(size, 0.015, size),
                None,
                foam(0.9 * (1.0 - f)),
            );
        }
    }
    // Bubbles that rise a little and pop.
    for (i, (dx, dz)) in [(0.08, -0.05), (-0.12, 0.06), (0.02, 0.14)].into_iter().enumerate() {
        let f = (t * 0.9 + i as f32 * 0.37).fract();
        let at = p + vec3(dx, 0.04 + f * 0.16, dz);
        draw_sphere(at, 0.035 + 0.02 * f, None, foam(1.0 - f));
    }
}

/// A brick furnace: a tall body with mortar courses, a chimney and a glowing mouth that
/// flickers.
fn draw_furnace(p: Vec3) {
    boxy(p, 0.7, vec3(0.9, 1.4, 0.85), pal::BRICK);
    for y in [0.3, 0.62, 0.94, 1.26] {
        boxy(p, y, vec3(0.92, 0.025, 0.87), pal::MORTAR);
    }
    boxy(p, 1.45, vec3(0.96, 0.1, 0.9), pal::MORTAR);
    // The chimney at the back.
    let back = p + vec3(0.18, 0.0, -0.2);
    boxy(back, 1.95, vec3(0.32, 1.0, 0.32), pal::BRICK);
    boxy(back, 2.47, vec3(0.38, 0.06, 0.38), pal::MORTAR);
    // The mouth: a dark arch with the fire glowing inside.
    let t = get_time() as f32 + p.x * 1.1 + p.z * 1.9;
    let glow = 0.8 + 0.2 * (t * 7.0).sin() * (t * 3.1).cos();
    let f = pal::FLAME_OUTER;
    let fire = Color::new(f.r * glow, f.g * glow, f.b, 1.0);
    draw_cube(p + vec3(0.0, 0.42, 0.43), vec3(0.5, 0.46, 0.02), None, pal::IRON_DARK);
    draw_cube(p + vec3(0.0, 0.38, 0.44), vec3(0.4, 0.3, 0.02), None, fire);
    draw_cube(p + vec3(0.0, 0.3, 0.445), vec3(0.3, 0.12, 0.02), None, pal::FLAME_INNER);
}

/// A cooking range: a low iron stove with two hobs on top, an oven door and a stove pipe.
fn draw_range(p: Vec3) {
    boxy(p, 0.36, vec3(0.92, 0.72, 0.7), pal::HEARTH_STONE);
    boxy(p, 0.74, vec3(0.96, 0.05, 0.74), pal::IRON_DARK);
    for dx in [-0.22, 0.22] {
        draw_cylinder(p + vec3(dx, 0.77, 0.06), 0.15, 0.15, 0.02, None, pal::HOB);
        draw_cylinder(p + vec3(dx, 0.79, 0.06), 0.07, 0.07, 0.01, None, pal::FLAME_OUTER);
    }
    // The oven door, with a slot of firelight and a brass handle.
    draw_cube(p + vec3(0.0, 0.32, 0.355), vec3(0.6, 0.38, 0.02), None, pal::IRON_DARK);
    draw_cube(p + vec3(0.0, 0.2, 0.365), vec3(0.4, 0.06, 0.02), None, pal::FLAME_OUTER);
    boxy(p + vec3(0.0, 0.0, 0.37), 0.45, vec3(0.18, 0.04, 0.04), pal::BRASS);
    // The stove pipe at the back, with a cap.
    draw_cylinder(p + vec3(0.3, 0.76, -0.24), 0.07, 0.07, 1.0, None, pal::IRON_DARK);
    draw_cylinder(p + vec3(0.3, 1.76, -0.24), 0.11, 0.11, 0.06, None, pal::IRON_DARK);
}

/// An anvil: a dark footing, a narrow waist, a wide face and a horn tapering to a point.
fn draw_anvil(p: Vec3) {
    boxy(p, 0.08, vec3(0.62, 0.16, 0.46), pal::ANVIL_SHADE);
    boxy(p, 0.2, vec3(0.46, 0.08, 0.34), pal::ANVIL_SHADE);
    boxy(p, 0.34, vec3(0.28, 0.2, 0.22), pal::ANVIL_IRON);
    let top = p + vec3(-0.04, 0.0, 0.0);
    boxy(top, 0.5, vec3(0.62, 0.12, 0.32), pal::ANVIL_IRON);
    boxy(top, 0.565, vec3(0.6, 0.012, 0.3), pal::ANVIL_FACE);
    // The horn, in steps that narrow and drop towards the tip.
    let steps = [(0.1, 0.24, 0.1), (0.09, 0.16, 0.08), (0.08, 0.09, 0.06)];
    for (i, (len, w, h)) in steps.into_iter().enumerate() {
        let x = 0.32 + i as f32 * 0.09;
        let y = 0.52 - i as f32 * 0.008;
        boxy(p + vec3(x, 0.0, 0.0), y, vec3(len, h, w), pal::ANVIL_IRON);
    }
}

/// Whether the fence runs east-west through a gate (the default), and whether a fence
/// tile sits on either side of it along that line (west/north, east/south).
fn gate_line(world: &World, pos: TilePos) -> (bool, [bool; 2]) {
    let at = |dx: i32, dy: i32| world.get_terrain(TilePos::new(pos.x + dx, pos.y + dy));
    let fence = |dx: i32, dy: i32| at(dx, dy) == Terrain::Fence;
    let solid = |dx: i32, dy: i32| !at(dx, dy).is_walkable();
    let east_west = solid(-1, 0) || solid(1, 0) || !(solid(0, -1) || solid(0, 1));
    if east_west {
        (true, [fence(-1, 0), fence(1, 0)])
    } else {
        (false, [fence(0, -1), fence(0, 1)])
    }
}

fn draw_gate(world: &World, pos: TilePos, p: Vec3, open: bool) {
    let (east_west, stubs) = gate_line(world, pos);
    gate_model(p, east_west, open, stubs);
}

/// The unit direction a fence line runs in the world, and the direction across it.
fn fence_axes(east_west: bool) -> (Vec3, Vec3) {
    if east_west {
        (Vec3::X, Vec3::Z)
    } else {
        (Vec3::Z, Vec3::X)
    }
}

/// Where a gate's leaf hangs: its hinge (relative to the tile centre), the unit direction
/// the leaf runs from the hinge, and the direction across it. Closed, the leaf lies along
/// the fence line; open, it has swung 90 degrees about the same hinge.
fn gate_frame(east_west: bool, open: bool) -> (Vec3, Vec3, Vec3) {
    let (line, side) = fence_axes(east_west);
    let hinge = line * -0.44;
    if open {
        (hinge, side, line)
    } else {
        (hinge, line, side)
    }
}

/// A wooden field gate in the fence's colour: two posts, and a leaf of two rails, two
/// stiles and a diagonal brace, hung on iron straps from the hinge post. `stubs` runs rails
/// out to the fence tile on either side.
fn gate_model(p: Vec3, east_west: bool, open: bool, stubs: [bool; 2]) {
    let wood = crate::render::terrain::terrain_color(Terrain::Fence, 0.0);
    let (line, side) = fence_axes(east_west);
    // The posts at the tile edges on the fence line, with rails out to the fence.
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let post = p + line * (0.44 * s);
        draw_cube(post + vec3(0.0, 0.65, 0.0), vec3(0.15, 1.3, 0.15), None, wood);
        if stubs[k] {
            let rail = line * 0.5 + side * 0.08 + vec3(0.0, 0.09, 0.0);
            for y in [0.4, 0.75] {
                draw_cube(p + line * (0.72 * s) + vec3(0.0, y, 0.0), rail, None, wood);
            }
        }
    }
    let (hinge, along, across) = gate_frame(east_west, open);
    let (ua, uc) = (along.abs(), across.abs());
    // One straight piece of the leaf, centred `u` out from the hinge.
    let piece = |u: f32, y: f32, len: f32, h: f32, col: Color| {
        let size = ua * len + uc * 0.06 + vec3(0.0, h, 0.0);
        draw_cube(p + hinge + along * u + vec3(0.0, y, 0.0), size, None, col);
    };
    const LEN: f32 = 0.8;
    let (lo, hi) = (0.3, 1.0);
    for y in [lo, hi] {
        piece(0.08 + LEN / 2.0, y, LEN, 0.1, wood);
    }
    for u in [0.12, 0.04 + LEN] {
        piece(u, (lo + hi) / 2.0, 0.08, hi - lo + 0.1, wood);
    }
    // The brace, from low by the hinge up to the latch end, in short steps.
    for i in 0..8 {
        let f = (i as f32 + 0.5) / 8.0;
        piece(0.16 + f * (LEN - 0.16), lo + f * (hi - lo), 0.11, 0.1, wood);
    }
    for y in [lo, hi] {
        piece(0.1, y, 0.16, 0.06, pal::IRON_DARK);
    }
}

/// Banner Clash standards: one at each base, or on the back of the player carrying it home.
pub(crate) fn draw_standards(
    cw: &BannerClashMatch,
    player_world: Vec3,
    player_pos: TilePos,
    view_r: i32,
) {
    for (team, base, col) in [
        (
            CwTeam::Azure,
            banner_clash::AZURE_BASE_POS,
            clash_hud::AZURE_COLOR,
        ),
        (
            CwTeam::Crimson,
            banner_clash::CRIMSON_BASE_POS,
            clash_hud::CRIMSON_COLOR,
        ),
    ] {
        let carried = cw.active && cw.player_has_enemy_flag && cw.player_team != team;
        let at = if carried {
            player_world + vec3(0.0, 0.5, 0.0)
        } else if base.chebyshev_distance(player_pos) <= view_r {
            tile_to_world_vec3(base)
        } else {
            continue;
        };
        draw_cube(
            at + vec3(0.0, 1.2, 0.0),
            vec3(0.08, 2.4, 0.08),
            None,
            Color::from_rgba(90, 62, 35, 255),
        );
        draw_cube(at + vec3(0.32, 1.95, 0.0), vec3(0.6, 0.75, 0.04), None, col);
        draw_cube(at + vec3(0.0, 2.43, 0.0), vec3(0.14, 0.1, 0.14), None, pal::BRASS);
    }
}

/// A pie over each depleted tree, rock or stall in view, emptying as it grows back (the
/// Display page's Respawn timers).
/// https://github.com/runelite/runelite/wiki/Mining
pub(crate) fn draw_respawn_timers(world: &World, around: TilePos, view_r: i32, cam: &Camera3D) {
    for obj in &world.objects {
        let left = obj.respawn_left();
        if left <= 0.0 || !crate::render::scene::within_view(obj.pos, around, view_r) {
            continue;
        }
        let at = tile_to_world_vec3(obj.pos) + vec3(0.0, 0.9, 0.0);
        if let Some(p) = crate::render::camera::world_to_screen(cam, at) {
            pie(p, 9.0, left);
        }
    }
}

/// A small pie over each dropped pile that empties until the pile vanishes
/// (fixed spawns and hidden cheap piles get none).
pub(crate) fn draw_ground_timers(
    world: &World,
    around: TilePos,
    view_r: i32,
    cam: &Camera3D,
    settings: &driftmoor_core::settings::Settings,
) {
    for g in &world.ground_items {
        let left = g.despawn_left();
        if left <= 0.0
            || settings.hides_pile(g)
            || !crate::render::scene::within_view(g.pos, around, view_r)
        {
            continue;
        }
        let at = tile_to_world_vec3(g.pos) + vec3(0.0, 0.45, 0.0);
        if let Some(p) = crate::render::camera::world_to_screen(cam, at) {
            pie(p, 6.0, left);
        }
    }
}

/// The colour for loot of a value tier (see `world::value_tier`), or the highlight colour.
pub(crate) fn loot_color(tier: u8, highlighted: bool) -> Color {
    if highlighted {
        return Color::from_rgba(255, 110, 200, 255);
    }
    match tier {
        0 => Color::from_rgba(240, 236, 222, 255),
        1 => Color::from_rgba(110, 185, 255, 255),
        2 => Color::from_rgba(130, 240, 130, 255),
        _ => Color::from_rgba(255, 160, 40, 255),
    }
}

/// The colour a pile is labelled and listed in.
pub(crate) fn pile_color(g: &driftmoor_core::world::GroundItem, settings: &driftmoor_core::settings::Settings) -> Color {
    let lit = settings.loot_highlight.contains(&g.stack.id);
    loot_color(driftmoor_core::world::value_tier(g.value()), lit)
}

/// "Name (xN) (N gp)" over each visible pile, stacked per tile with the richest on top.
pub(crate) fn draw_loot_labels(
    world: &World,
    around: TilePos,
    view_r: i32,
    cam: &Camera3D,
    settings: &driftmoor_core::settings::Settings,
) {
    let mut tiles: Vec<(TilePos, Vec<&driftmoor_core::world::GroundItem>)> = Vec::new();
    for g in &world.ground_items {
        if settings.hides_pile(g) || !crate::render::scene::within_view(g.pos, around, view_r) {
            continue;
        }
        match tiles.iter_mut().find(|t| t.0 == g.pos) {
            Some(t) => t.1.push(g),
            None => tiles.push((g.pos, vec![g])),
        }
    }
    // (text, colour) per line, and (centre x, baseline y, width) for the layout.
    let mut texts: Vec<(String, Color)> = Vec::new();
    let mut boxes: Vec<(f32, f32, f32)> = Vec::new();
    for (pos, mut piles) in tiles {
        let at = tile_to_world_vec3(pos) + vec3(0.0, 0.35, 0.0);
        let Some(p) = crate::render::camera::world_to_screen(cam, at) else {
            continue;
        };
        piles.sort_by_key(|g| std::cmp::Reverse(g.value()));
        // Identical piles share a line: "Bones (x3)".
        let mut lines: Vec<(crate::types::ItemId, u64, Color, u64)> = Vec::new();
        for g in piles {
            match lines.iter_mut().find(|l| l.0 == g.stack.id) {
                Some(l) => {
                    l.1 += g.stack.amount as u64;
                    l.3 += g.value();
                }
                None => lines.push((
                    g.stack.id,
                    g.stack.amount as u64,
                    pile_color(g, settings),
                    g.value(),
                )),
            }
        }
        // The richest line goes on top, so lay the tile's lines out from the bottom.
        let n = lines.len();
        for (k, (id, amount, color, value)) in lines.into_iter().enumerate() {
            let mut text = id.def().name.to_string();
            if amount > 1 {
                text += &format!(" (x{})", driftmoor_core::text::commas(amount));
            }
            // Coins are their own value.
            if value > 0 && id != crate::types::ItemId::Coins {
                text += &format!(" ({} gp)", driftmoor_core::text::short_gp(value));
            }
            let w = crate::render::text::measure(&text, 14.0);
            boxes.push((p.x, p.y - 6.0 - (n - 1 - k) as f32 * 0.01, w));
            texts.push((text, color));
        }
    }
    // Lines that would overlap (on one tile or neighbouring ones) are moved up a line.
    let view = crate::ui::frame::view_rect();
    crate::render::actors::layout_overheads(&mut boxes, view.x, view.x + view.w);
    for ((text, color), (x, y, w)) in texts.iter().zip(boxes) {
        let (x, y) = ((x - w / 2.0).round(), y.round());
        if y < view.y + 14.0 || y > view.y + view.h {
            continue;
        }
        crate::render::text::hard_shadow_text(text, x, y, 14.0, *color);
    }
}

/// A filled share `frac` of a circle at `c`, clockwise from the top, on a dark disc.
fn pie(c: Vec2, r: f32, frac: f32) {
    draw_circle(c.x, c.y, r + 1.5, Color::new(0.0, 0.0, 0.0, 0.55));
    let fill = Color::new(1.0, 0.85, 0.2, 0.85);
    let steps = (frac * 32.0).ceil() as i32;
    let ang = |k: f32| -std::f32::consts::FRAC_PI_2 + k * std::f32::consts::TAU;
    for i in 0..steps {
        let a0 = ang(i as f32 / 32.0);
        let a1 = ang(((i + 1) as f32 / 32.0).min(frac));
        draw_triangle(
            c,
            c + vec2(a0.cos(), a0.sin()) * r,
            c + vec2(a1.cos(), a1.sin()) * r,
            fill,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depleted_objects_look_like_empty_versions_of_themselves() {
        // Each felled tree leaves its own stump, with a cut face tinted per tree.
        let trees = [ObjectKind::Tree, ObjectKind::OakTree, ObjectKind::WillowTree];
        let rings: Vec<Color> = trees
            .into_iter()
            .map(|k| match depleted_look(k) {
                Depleted::Stump(_, ring) => ring,
                other => panic!("{k:?} left {other:?}, not a stump"),
            })
            .collect();
        for i in 0..rings.len() {
            for j in i + 1..rings.len() {
                assert_ne!(rings[i], rings[j], "stump rings differ per tree");
            }
        }
        for k in [
            ObjectKind::CopperRock,
            ObjectKind::TinRock,
            ObjectKind::IronRock,
            ObjectKind::CoalRock,
        ] {
            assert_eq!(depleted_look(k), Depleted::EmptyRock, "{k:?}");
        }
        assert_eq!(depleted_look(ObjectKind::SilkStall), Depleted::EmptyStall);
        assert_eq!(depleted_look(ObjectKind::BuildingPlot), Depleted::BuiltPiece);
    }

    #[test]
    fn an_open_gate_has_swung_90_degrees_about_its_hinge() {
        for east_west in [true, false] {
            let (hinge, shut, _) = gate_frame(east_west, false);
            let (open_hinge, open, _) = gate_frame(east_west, true);
            assert_eq!(hinge, open_hinge, "the leaf turns about the same hinge");
            assert_eq!(shut.dot(open), 0.0, "open is at right angles to shut");
            let line = if east_west { Vec3::X } else { Vec3::Z };
            assert_eq!(shut, line, "shut, the leaf lies along the fence");
            assert!(hinge.dot(line) < -0.4, "hinged on the post at one end of the gap");
        }
    }
}
