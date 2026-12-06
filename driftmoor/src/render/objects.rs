//! World objects with their own models: ladders, ships, spirit trees and other transports.

use crate::banner_clash::{self, BannerClashMatch, CwTeam};
use crate::render::camera::tile_ground;
use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::trees::{self, TreeLook};
use crate::types::TilePos;
use crate::ui::clash_hud;
use crate::world::{ObjectKind, Terrain, TransportKind, TrapState, World};
use macroquad::prelude::*;

/// Ladders, ships, spirit trees and the rest of the travel objects.
pub(crate) fn draw_transport(b: &mut LitBatch, kind: TransportKind, p: Vec3) {
    match kind {
        TransportKind::LadderDown | TransportKind::LadderUp => {
            for z in [0.25, -0.25] {
                b.cube(p + vec3(0.0, 1.0, z), vec3(0.08, 2.0, 0.08), pal::WOOD);
            }
            for k in 0..6 {
                b.cube(
                    p + vec3(0.0, 0.2 + k as f32 * 0.32, 0.0),
                    vec3(0.06, 0.05, 0.5),
                    pal::WOOD,
                );
            }
        }
        TransportKind::Trapdoor => {
            b.cube(p + vec3(0.0, 0.04, 0.0), vec3(0.9, 0.08, 0.9), pal::WOOD);
            b.cube(p + vec3(0.0, 0.09, 0.0), vec3(0.15, 0.04, 0.15), pal::BRASS);
        }
        TransportKind::StairsDown | TransportKind::StairsUp => {
            for k in 0..4 {
                let h = 0.25 * (k + 1) as f32;
                b.cube(
                    p + vec3(-0.35 + k as f32 * 0.23, h / 2.0, 0.0),
                    vec3(0.23, h, 0.9),
                    pal::STONE,
                );
            }
        }
        TransportKind::CaveEntrance | TransportKind::CaveExit => {
            b.cube(p + vec3(0.0, 0.9, 0.0), vec3(1.0, 1.8, 1.0), pal::CAVE_ROCK);
            b.cube(
                p + vec3(0.0, 0.6, 0.0),
                vec3(1.02, 1.2, 0.6),
                pal::CAVE_MOUTH,
            );
        }
        // Ships need the world to find their water: see `draw_objects`.
        TransportKind::Gangplank => crate::render::vessels::draw_landing(b, p),
        TransportKind::SpiritTree => {
            b.cylinder(p, 0.3, 0.35, 2.0, pal::SPIRIT_TREE_BARK);
            b.sphere(p + vec3(0.0, 2.4, 0.0), 1.0, pal::SPIRIT_TREE_LEAVES);
            b.cube(
                p + vec3(0.32, 1.3, 0.0),
                vec3(0.05, 0.12, 0.3),
                pal::SPIRIT_TREE_MOUTH,
            );
            b.cube(
                p + vec3(0.32, 1.55, 0.12),
                vec3(0.05, 0.08, 0.08),
                pal::SPIRIT_TREE_EYES,
            );
            b.cube(
                p + vec3(0.32, 1.55, -0.12),
                vec3(0.05, 0.08, 0.08),
                pal::SPIRIT_TREE_EYES,
            );
        }
        TransportKind::FairyRing => {
            for k in 0..10 {
                let a = k as f32 * std::f32::consts::TAU / 10.0;
                b.sphere(
                    p + vec3(a.cos() * 0.45, 0.1, a.sin() * 0.45),
                    0.1,
                    pal::FAIRY_RING_MUSHROOM,
                );
            }
            b.cylinder(p, 0.4, 0.4, 0.02, pal::FAIRY_RING_GLOW);
        }
        TransportKind::Glider => crate::render::vessels::draw_glider(b, p),
        TransportKind::Canoe => {
            b.cube(p + vec3(0.0, 0.15, 0.0), vec3(1.6, 0.25, 0.4), pal::WOOD);
            b.cube(
                p + vec3(0.0, 0.25, 0.0),
                vec3(1.4, 0.06, 0.28),
                pal::CANOE_INSIDE,
            );
        }
        TransportKind::Carpet => {
            b.cube(p + vec3(0.0, 0.05, 0.0), vec3(1.0, 0.04, 0.7), pal::CARPET);
            b.cube(p + vec3(0.0, 0.07, 0.0), vec3(0.7, 0.04, 0.4), pal::BRASS);
        }
        TransportKind::Minecart => {
            b.cube(p + vec3(0.0, 0.45, 0.0), vec3(0.9, 0.5, 0.6), pal::MINECART);
            for (x, z) in [(0.3, 0.3), (0.3, -0.3), (-0.3, 0.3), (-0.3, -0.3)] {
                b.cylinder(p + vec3(x, 0.0, z), 0.12, 0.12, 0.2, pal::IRON_DARK);
            }
        }
        TransportKind::Balloon => {
            b.cube(p + vec3(0.0, 0.3, 0.0), vec3(0.7, 0.6, 0.7), pal::WOOD);
            b.sphere(p + vec3(0.0, 2.4, 0.0), 1.1, pal::BALLOON_SILK);
            for (x, z) in [(0.3, 0.3), (-0.3, -0.3)] {
                b.cube(p + vec3(x, 1.2, z), vec3(0.03, 1.4, 0.03), pal::WOOD);
            }
        }
        TransportKind::Obelisk => {
            b.cube(p + vec3(0.0, 1.3, 0.0), vec3(0.45, 2.6, 0.45), pal::OBELISK);
            b.cube(
                p + vec3(0.0, 2.7, 0.0),
                vec3(0.25, 0.25, 0.25),
                pal::OBELISK_GEM,
            );
        }
        TransportKind::Lever => {
            b.cube(p + vec3(0.0, 0.2, 0.0), vec3(0.4, 0.4, 0.3), pal::STONE);
            b.cube(
                p + vec3(0.1, 0.6, 0.0),
                vec3(0.06, 0.6, 0.06),
                pal::IRON_DARK,
            );
        }
        TransportKind::Portal => {
            b.cube(p + vec3(0.0, 1.1, 0.0), vec3(0.2, 2.2, 1.2), pal::STONE);
            b.cube(p + vec3(0.0, 1.0, 0.0), vec3(0.22, 1.7, 0.85), pal::PORTAL);
        }
    }
}

/// Every world object within `view_r` of `around`, or its empty version where one is
/// depleted, lit and gathered into a few meshes, fading into `fog` at the edge like the
/// ground.
pub(crate) fn draw_objects(world: &World, around: TilePos, view_r: i32, fog: Color) {
    let mut b = LitBatch::new();
    b.fog = fog;
    let t = get_time() as f32;
    for obj in &world.objects {
        if !crate::render::scene::within_view(obj.pos, around, view_r) {
            continue;
        }
        let (dx, dy) = ((obj.pos.x - around.x) as f32, (obj.pos.y - around.y) as f32);
        b.fog_amount = crate::render::terrain::fog_amount(dx.hypot(dy), view_r as f32);
        let p = tile_ground(world, obj.pos);
        if let Some(wares) = crate::render::market_stalls::wares_of(obj.kind) {
            let front = driftmoor_core::stalls::front(world, obj.pos);
            crate::render::market_stalls::draw_stall(wares, front, obj.depleted_ticks == 0, p);
        } else if obj.kind == ObjectKind::Transport(TransportKind::Gangplank) {
            match driftmoor_core::moorings::berth(world, obj.pos) {
                Some(berth) => crate::render::vessels::draw_ship(&mut b, berth, p),
                None => crate::render::vessels::draw_landing(&mut b, p),
            }
        } else if let ObjectKind::Shortcut(kind, i) = obj.kind {
            let dir = world.shortcuts.get(i as usize).map_or(Vec2::ZERO, |s| {
                let to = s.other_end(obj.pos);
                vec2((to.x - obj.pos.x) as f32, (to.y - obj.pos.y) as f32)
            });
            crate::render::shortcuts::draw_shortcut(&mut b, kind, dir, p);
        } else if let ObjectKind::Signpost(i) = obj.kind {
            crate::render::signposts::draw_signpost(&mut b, world.signposts.get(i as usize), p);
        } else if let (0, Some(look)) = (
            obj.depleted_ticks,
            trees::tree_look(world, obj.kind, obj.pos),
        ) {
            trees::draw_tree(&mut b, look, trees::snowy(world, obj.pos), p);
        } else if obj.depleted_ticks > 0 && obj.kind == ObjectKind::BuildingPlot {
            draw_built_piece(&mut b, p);
        } else if obj.depleted_ticks > 0 && ore_vein(obj.kind).is_some() {
            // A mined-out rock keeps its stone and loses its ore.
            crate::render::rocks::ore_rock(&mut b, p, None);
        } else if let (true, Some((r, ring))) = (obj.depleted_ticks > 0, stump_of(obj.kind)) {
            draw_stump(&mut b, p, r, ring);
        } else if obj.kind == ObjectKind::EssenceRock {
            // One model for each 2x2 outcrop, drawn from its south-west tile.
            if driftmoor_core::essence_mine::OUTCROPS.contains(&obj.pos) {
                crate::render::rocks::essence_outcrop(&mut b, p + vec3(0.5, 0.0, 0.5));
            }
        } else if let ObjectKind::Door(side, state) = obj.kind {
            crate::render::walls::draw_door(&mut b, world, obj.pos, side, state);
        } else if matches!(obj.kind, ObjectKind::GateClosed | ObjectKind::GateOpen) {
            let (east_west, stubs) = gate_line(world, obj.pos);
            draw_gate(
                &mut b,
                p,
                east_west,
                obj.kind == ObjectKind::GateOpen,
                stubs,
            );
        } else {
            draw_object_at(&mut b, obj.kind, p, t);
        }
    }
    b.flush();
}

/// A fire: two crossed logs, a warm glow on the ground and flames that flicker, each fire
/// out of step with the others.
fn draw_fire(b: &mut LitBatch, p: Vec3) {
    let log = pal::FIRE_LOG;
    b.cube(p + vec3(0.0, 0.06, 0.0), vec3(0.62, 0.11, 0.13), log);
    b.cube(p + vec3(0.0, 0.15, 0.0), vec3(0.13, 0.11, 0.62), log);
    b.cylinder(p + vec3(0.0, 0.012, 0.0), 0.62, 0.62, 0.01, pal::FIRE_GLOW);
    let t = get_time() as f32 + p.x * 1.7 + p.z * 2.3;
    let flick = |speed: f32, phase: f32| 0.82 + 0.18 * (t * speed + phase).sin();
    for (i, (dx, dz)) in [(0.0, 0.0), (0.12, 0.07), (-0.1, -0.08)]
        .into_iter()
        .enumerate()
    {
        let k = i as f32;
        let h = (0.75 - k * 0.18) * flick(9.0 + k * 3.0, k * 2.1);
        let base = p + vec3(dx, 0.18, dz);
        b.cone(base, 0.26 - k * 0.05, h, pal::FLAME_OUTER);
        b.cone(base, 0.14 - k * 0.03, h * 1.2, pal::FLAME_INNER);
    }
}

/// The essence cavern's way out: a ring of three leaning standing stones round a pale
/// swirl that slowly turns.
fn draw_essence_portal(b: &mut LitBatch, p: Vec3, t: f32) {
    for k in 0..3 {
        let a = k as f32 * std::f32::consts::TAU / 3.0 + 0.4;
        let at = p + vec3(a.cos() * 0.42, 0.0, a.sin() * 0.42);
        b.cube(
            at + vec3(0.0, 0.8, 0.0),
            vec3(0.18, 1.6, 0.18),
            pal::CAVE_ROCK,
        );
    }
    let spin = t * 0.8;
    for k in 0..4 {
        let a = spin + k as f32 * std::f32::consts::FRAC_PI_2;
        let r = 0.22 + 0.04 * k as f32;
        b.sphere(
            p + vec3(a.cos() * r, 0.9 + 0.12 * k as f32, a.sin() * r),
            0.13,
            pal::ESSENCE_PORTAL,
        );
    }
    b.ellipsoid(
        p + vec3(0.0, 1.0, 0.0),
        vec3(0.18, 0.6, 0.18),
        pal::ESSENCE_PORTAL,
    );
    b.cylinder(
        p + vec3(0.0, 0.01, 0.0),
        0.5,
        0.5,
        0.02,
        pal::ESSENCE_PORTAL,
    );
}

/// A building plot: a pegged-out square of boards with a sawhorse on it.
fn draw_building_plot(b: &mut LitBatch, p: Vec3) {
    let board = pal::PLOT_BOARD;
    for (dx, dz, w, d) in [
        (0.0, -0.42, 0.9, 0.06),
        (0.0, 0.42, 0.9, 0.06),
        (-0.42, 0.0, 0.06, 0.9),
        (0.42, 0.0, 0.06, 0.9),
    ] {
        b.cube(p + vec3(dx, 0.03, dz), vec3(w, 0.06, d), board);
    }
    let leg = pal::SAWHORSE_LEG;
    b.cube(p + vec3(0.0, 0.32, 0.0), vec3(0.5, 0.06, 0.08), board);
    for dx in [-0.2, 0.2] {
        b.cube(p + vec3(dx, 0.15, 0.0), vec3(0.05, 0.3, 0.22), leg);
    }
}

/// Finished furniture on a plot: a plank table.
fn draw_built_piece(b: &mut LitBatch, p: Vec3) {
    let top = pal::TABLE_TOP;
    let leg = pal::TABLE_LEG;
    b.cube(p + vec3(0.0, 0.48, 0.0), vec3(0.8, 0.07, 0.56), top);
    for (dx, dz) in [(-0.33, -0.22), (0.33, -0.22), (-0.33, 0.22), (0.33, 0.22)] {
        b.cube(p + vec3(dx, 0.22, dz), vec3(0.07, 0.45, 0.07), leg);
    }
}

/// A box centred `y` above the tile at `p`.
fn boxy(b: &mut LitBatch, p: Vec3, y: f32, size: Vec3, col: Color) {
    b.cube(p + vec3(0.0, y, 0.0), size, col);
}

/// The ore chunks in a mining rock, or `None` for anything that is not one.
fn ore_vein(kind: ObjectKind) -> Option<Color> {
    match kind {
        ObjectKind::CopperRock => Some(pal::COPPER_VEIN),
        ObjectKind::TinRock => Some(pal::TIN_VEIN),
        ObjectKind::IronRock => Some(pal::IRON_VEIN),
        ObjectKind::CoalRock => Some(pal::COAL_VEIN),
        _ => None,
    }
}

/// An object's model as it stands at clock time zero.
#[cfg(test)]
fn draw_object(b: &mut LitBatch, kind: ObjectKind, p: Vec3) {
    draw_object_at(b, kind, p, 0.0);
}

/// An object's model; `t` (the clock in seconds) moves the ones that flicker or ripple.
fn draw_object_at(b: &mut LitBatch, kind: ObjectKind, p: Vec3, t: f32) {
    match kind {
        // Without a world to place them in, trees take their usual look.
        ObjectKind::Tree => trees::draw_tree(b, TreeLook::Normal, false, p),
        ObjectKind::OakTree => trees::draw_tree(b, TreeLook::Oak, false, p),
        ObjectKind::WillowTree => trees::draw_tree(b, TreeLook::Willow, false, p),
        ObjectKind::CopperRock
        | ObjectKind::TinRock
        | ObjectKind::IronRock
        | ObjectKind::CoalRock => crate::render::rocks::ore_rock(b, p, ore_vein(kind)),
        ObjectKind::Transport(kind) => draw_transport(b, kind, p),
        ObjectKind::FishingSpotNet => draw_fishing_spot(b, p, t),
        ObjectKind::CookingRange => draw_range(b, p),
        ObjectKind::Furnace => draw_furnace(b, p, t),
        ObjectKind::BankBooth => boxy(b, p, 0.65, vec3(0.95, 1.3, 0.65), pal::BANK_BOOTH),
        ObjectKind::MarketBooth => {
            boxy(b, p, 0.70, vec3(0.95, 1.4, 0.75), pal::MARKET_BOOTH);
            boxy(b, p, 1.45, vec3(0.75, 0.12, 0.55), pal::BRASS);
        }
        ObjectKind::CryptChest => crate::render::arenas::draw_crypt_chest(b, p),
        ObjectKind::ArenaProp(prop) => crate::render::arenas::draw_prop(b, prop, p, t),
        ObjectKind::EmberPitEntrance => {
            b.cylinder(
                p + vec3(0.0, 0.02, 0.0),
                0.5,
                0.5,
                0.05,
                pal::EMBER_PIT_GLOW,
            );
            boxy(b, p, 0.3, vec3(0.9, 0.6, 0.9), pal::EMBER_PIT_RIM);
        }
        ObjectKind::KeepDoor => boxy(b, p, 0.95, vec3(0.95, 1.9, 0.25), pal::KEEP_DOOR),
        ObjectKind::Altar => {
            boxy(b, p, 0.55, vec3(0.95, 1.1, 0.65), pal::ALTAR_STONE);
            boxy(b, p, 1.12, vec3(0.75, 0.05, 0.45), pal::BRASS);
        }
        // `draw_objects` lines gates up with their fence; alone, one runs east-west.
        ObjectKind::GateClosed => draw_gate(b, p, true, false, [false; 2]),
        ObjectKind::GateOpen => draw_gate(b, p, true, true, [false; 2]),
        // Doors need the world to find their doorway: see `draw_objects`.
        ObjectKind::Door(..) => {}
        ObjectKind::TollGate => {
            // A barred gate across the north-south fence, with a red-painted top rail.
            boxy(b, p, 0.6, vec3(0.14, 1.2, 0.96), pal::TOLL_GATE);
            boxy(b, p, 1.25, vec3(0.2, 0.12, 1.0), pal::TOLL_GATE_RAIL);
        }
        ObjectKind::Fire => draw_fire(b, p),
        ObjectKind::Well => crate::render::water_features::draw_well(p),
        ObjectKind::Fountain(basin) => crate::render::water_features::draw_fountain(basin, p),
        ObjectKind::EssenceRock => crate::render::rocks::essence_outcrop(b, p),
        ObjectKind::EssencePortal => draw_essence_portal(b, p, t),
        ObjectKind::AirRunebindingAltar => {
            b.cylinder(p, 0.58, 0.52, 1.1, pal::ALTAR_STONE);
            b.sphere(p + vec3(0.0, 1.25, 0.0), 0.25, pal::AIR_ORB);
        }
        // Stalls are drawn by `draw_objects`, which knows which way they face.
        ObjectKind::SilkStall | ObjectKind::MarketStall(_) => {}
        // Signposts need their arms from the world: `draw_objects` draws them.
        ObjectKind::Signpost(_) => crate::render::signposts::draw_signpost(b, None, p),
        // `draw_objects` turns them to face across; alone, they face east.
        ObjectKind::Shortcut(kind, _) => {
            crate::render::shortcuts::draw_shortcut(b, kind, Vec2::X, p)
        }
        ObjectKind::AgilityLogBalance => boxy(b, p, 0.14, vec3(0.35, 0.24, 0.98), pal::WOOD),
        ObjectKind::FarmingHerbPatch => {
            boxy(b, p, 0.06, vec3(0.92, 0.12, 0.92), pal::HERB_PATCH_SOIL)
        }
        ObjectKind::BuildingPlot => draw_building_plot(b, p),
        ObjectKind::Anvil => draw_anvil(b, p),
        ObjectKind::BoxTrap(state) => {
            // A small wooden box; set, its lid is propped open on a stick.
            boxy(b, p, 0.12, vec3(0.42, 0.24, 0.30), pal::BOX_TRAP);
            match state {
                TrapState::Set => {
                    boxy(
                        b,
                        p + vec3(0.0, 0.0, -0.12),
                        0.38,
                        vec3(0.42, 0.04, 0.26),
                        pal::BOX_TRAP_LID,
                    );
                    boxy(
                        b,
                        p + vec3(0.0, 0.0, 0.04),
                        0.30,
                        vec3(0.03, 0.16, 0.03),
                        pal::BOX_TRAP_STICK,
                    );
                }
                TrapState::Caught => {
                    // Something moves inside: the closed lid sits askew.
                    boxy(
                        b,
                        p + vec3(0.03, 0.0, 0.0),
                        0.26,
                        vec3(0.44, 0.04, 0.32),
                        pal::BOX_TRAP_LID_SHUT,
                    );
                    boxy(
                        b,
                        p + vec3(0.0, 0.0, 0.17),
                        0.18,
                        vec3(0.08, 0.06, 0.04),
                        pal::BOX_TRAP_CATCH,
                    );
                }
                TrapState::Sprung => {
                    boxy(b, p, 0.26, vec3(0.44, 0.04, 0.32), pal::BOX_TRAP_LID);
                }
            }
        }
        ObjectKind::Grave => {
            // A small headstone on a mound of fresh earth.
            boxy(b, p, 0.05, vec3(0.55, 0.10, 0.80), pal::GRAVE_EARTH);
            boxy(
                b,
                p + vec3(0.0, 0.0, -0.32),
                0.38,
                vec3(0.50, 0.60, 0.14),
                pal::GRAVESTONE,
            );
        }
    }
}

/// A felled tree's stump while it grows back: the stump of that tree, with its cut face
/// tinted per tree (https://oldschool.runescape.wiki/w/Tree_stump), or `None` for anything
/// that is not a tree. As (trunk radius, cut-face colour).
fn stump_of(kind: ObjectKind) -> Option<(f32, Color)> {
    match kind {
        ObjectKind::Tree => Some((0.2, pal::RING_TREE)),
        ObjectKind::OakTree => Some((0.27, pal::RING_OAK)),
        ObjectKind::WillowTree => Some((0.25, pal::RING_WILLOW)),
        _ => None,
    }
}

/// A stump: a short trunk flaring at the foot, its pale cut face and a darker heart.
fn draw_stump(b: &mut LitBatch, p: Vec3, r: f32, ring: Color) {
    b.cylinder(p, r * 1.15, r, 0.32, pal::STUMP);
    b.cylinder(p + vec3(0.0, 0.32, 0.0), r * 0.88, r * 0.88, 0.01, ring);
    b.cylinder(
        p + vec3(0.0, 0.33, 0.0),
        r * 0.35,
        r * 0.35,
        0.008,
        pal::STUMP,
    );
}

/// A net fishing spot: a patch of churned water with rings of foam spreading out and
/// bubbles rising, each spot out of step with the others. `t` is the clock in seconds.
fn draw_fishing_spot(b: &mut LitBatch, p: Vec3, t: f32) {
    let t = t + p.x * 1.3 + p.z * 0.7;
    b.cylinder(
        p + vec3(0.0, 0.01, 0.0),
        0.28,
        0.28,
        0.02,
        pal::FISHING_FOAM,
    );
    // Three staggered rings of foam flecks, each growing and breaking up as it spreads.
    for k in 0..3 {
        let f = (t * 0.55 + k as f32 / 3.0).fract();
        let r = 0.14 + 0.34 * f;
        let size = 0.08 * (1.0 - f);
        for i in 0..12 {
            let a = (i as f32 + k as f32 * 0.5) * std::f32::consts::TAU / 12.0;
            let at = p + vec3(a.cos() * r, 0.03, a.sin() * r);
            b.cube(at, vec3(size, 0.015, size), pal::FISHING_FOAM);
        }
    }
    // Bubbles that rise a little and pop.
    for (i, (dx, dz)) in [(0.08, -0.05), (-0.12, 0.06), (0.02, 0.14)]
        .into_iter()
        .enumerate()
    {
        let f = (t * 0.9 + i as f32 * 0.37).fract();
        let at = p + vec3(dx, 0.04 + f * 0.14, dz);
        b.sphere(at, 0.045 * (1.0 - f * f), pal::FISHING_FOAM);
    }
}

/// A brick furnace: a tall body with mortar courses, a chimney and a glowing mouth that
/// flickers. `t` is the clock in seconds.
fn draw_furnace(b: &mut LitBatch, p: Vec3, t: f32) {
    boxy(b, p, 0.7, vec3(0.9, 1.4, 0.85), pal::BRICK);
    for y in [0.3, 0.62, 0.94, 1.26] {
        boxy(b, p, y, vec3(0.92, 0.025, 0.87), pal::MORTAR);
    }
    boxy(b, p, 1.45, vec3(0.96, 0.1, 0.9), pal::MORTAR);
    // The chimney at the back.
    let back = p + vec3(0.18, 0.0, -0.2);
    boxy(b, back, 1.95, vec3(0.32, 1.0, 0.32), pal::BRICK);
    boxy(b, back, 2.47, vec3(0.38, 0.06, 0.38), pal::MORTAR);
    // The mouth: a dark arch with the fire glowing inside.
    let t = t + p.x * 1.1 + p.z * 1.9;
    let glow = 0.8 + 0.2 * (t * 7.0).sin() * (t * 3.1).cos();
    let f = pal::FLAME_OUTER;
    // palette: computed (flickering furnace glow)
    let fire = Color::new(f.r * glow, f.g * glow, f.b, 1.0);
    b.cube(
        p + vec3(0.0, 0.42, 0.43),
        vec3(0.5, 0.46, 0.02),
        pal::IRON_DARK,
    );
    b.cube(p + vec3(0.0, 0.38, 0.44), vec3(0.4, 0.3, 0.02), fire);
    b.cube(
        p + vec3(0.0, 0.3, 0.445),
        vec3(0.3, 0.12, 0.02),
        pal::FLAME_INNER,
    );
}

/// A cooking range: a low iron stove with two hobs on top, an oven door and a stove pipe.
fn draw_range(b: &mut LitBatch, p: Vec3) {
    boxy(b, p, 0.36, vec3(0.92, 0.72, 0.7), pal::HEARTH_STONE);
    boxy(b, p, 0.74, vec3(0.96, 0.05, 0.74), pal::IRON_DARK);
    for dx in [-0.22, 0.22] {
        b.cylinder(p + vec3(dx, 0.765, 0.06), 0.15, 0.15, 0.02, pal::HOB);
        b.cylinder(
            p + vec3(dx, 0.785, 0.06),
            0.07,
            0.07,
            0.01,
            pal::FLAME_OUTER,
        );
    }
    // The oven door, with a slot of firelight and a brass handle.
    b.cube(
        p + vec3(0.0, 0.32, 0.355),
        vec3(0.6, 0.38, 0.02),
        pal::IRON_DARK,
    );
    b.cube(
        p + vec3(0.0, 0.2, 0.365),
        vec3(0.4, 0.06, 0.02),
        pal::FLAME_OUTER,
    );
    boxy(
        b,
        p + vec3(0.0, 0.0, 0.37),
        0.45,
        vec3(0.18, 0.04, 0.04),
        pal::BRASS,
    );
    // The stove pipe at the back, with a cap.
    b.cylinder(p + vec3(0.3, 0.765, -0.24), 0.07, 0.07, 1.0, pal::IRON_DARK);
    b.cylinder(
        p + vec3(0.3, 1.765, -0.24),
        0.11,
        0.11,
        0.06,
        pal::IRON_DARK,
    );
}

/// An anvil: a dark footing, a narrow waist, a wide face and a horn tapering to a point.
fn draw_anvil(b: &mut LitBatch, p: Vec3) {
    boxy(b, p, 0.08, vec3(0.62, 0.16, 0.46), pal::ANVIL_SHADE);
    boxy(b, p, 0.2, vec3(0.46, 0.08, 0.34), pal::ANVIL_SHADE);
    boxy(b, p, 0.34, vec3(0.28, 0.2, 0.22), pal::ANVIL_IRON);
    let top = p + vec3(-0.04, 0.0, 0.0);
    boxy(b, top, 0.5, vec3(0.62, 0.12, 0.32), pal::ANVIL_IRON);
    boxy(b, top, 0.565, vec3(0.6, 0.012, 0.3), pal::ANVIL_FACE);
    // The horn, in steps that narrow and drop towards the tip.
    let steps = [(0.1, 0.24, 0.1), (0.09, 0.16, 0.08), (0.08, 0.09, 0.06)];
    for (i, (len, w, h)) in steps.into_iter().enumerate() {
        let x = 0.32 + i as f32 * 0.09;
        let y = 0.52 - i as f32 * 0.008;
        boxy(
            b,
            p + vec3(x, 0.0, 0.0),
            y,
            vec3(len, h, w),
            pal::ANVIL_IRON,
        );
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

/// The unit direction a fence line runs in the world.
fn fence_line(east_west: bool) -> Vec3 {
    if east_west { Vec3::X } else { Vec3::Z }
}

/// A gate leaf's frame: origin on the ground at the hinge, local x running along the leaf.
/// Shut, the leaf lies along the fence line; open, it has swung 90 degrees about the
/// same hinge.
fn gate_frame(p: Vec3, east_west: bool, open: bool) -> Mat4 {
    use std::f32::consts::FRAC_PI_2;
    let line = fence_line(east_west);
    let turn = if east_west { 0.0 } else { -FRAC_PI_2 } - if open { FRAC_PI_2 } else { 0.0 };
    Mat4::from_translation(p - line * 0.44) * Mat4::from_rotation_y(turn)
}

/// A wooden field gate in the fence's colour: two posts, and a leaf of two rails, two
/// stiles and a diagonal brace, hung on iron straps from the hinge post. `stubs` runs rails
/// out to the fence tile on either side.
fn draw_gate(b: &mut LitBatch, p: Vec3, east_west: bool, open: bool, stubs: [bool; 2]) {
    let wood = crate::render::terrain::terrain_color(Terrain::Fence);
    let line = fence_line(east_west);
    let side = if east_west { Vec3::Z } else { Vec3::X };
    // The posts at the tile edges on the fence line, with rails out to the fence.
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        b.cube(
            p + line * (0.44 * s) + vec3(0.0, 0.65, 0.0),
            vec3(0.15, 1.3, 0.15),
            wood,
        );
        if stubs[k] {
            let rail = line * 0.5 + side * 0.08 + vec3(0.0, 0.09, 0.0);
            for y in [0.4, 0.75] {
                b.cube(p + line * (0.72 * s) + vec3(0.0, y, 0.0), rail, wood);
            }
        }
    }
    let m = gate_frame(p, east_west, open);
    const LEN: f32 = 0.8;
    let (lo, hi) = (0.3, 1.0);
    for y in [lo, hi] {
        b.cube_in(
            &m,
            vec3(0.08 + LEN / 2.0, y, 0.0),
            vec3(LEN, 0.1, 0.06),
            wood,
        );
        // An iron strap round the rail at the hinge.
        b.cube_in(
            &m,
            vec3(0.12, y, 0.0),
            vec3(0.16, 0.12, 0.08),
            pal::IRON_DARK,
        );
    }
    for x in [0.12, 0.04 + LEN] {
        b.cube_in(
            &m,
            vec3(x, (lo + hi) / 2.0, 0.0),
            vec3(0.08, hi - lo + 0.1, 0.06),
            wood,
        );
    }
    // The brace, from low by the hinge up to the latch end.
    b.rod_in(&m, vec3(0.16, lo, 0.0), vec3(LEN, hi, 0.0), 0.06, wood);
}

/// Banner Clash standards: one at each base, or on the back of the player carrying it home.
pub(crate) fn draw_standards(
    world: &World,
    cw: &BannerClashMatch,
    player_world: Vec3,
    player_pos: TilePos,
    view_r: i32,
) {
    let mut b = LitBatch::new();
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
            tile_ground(world, base)
        } else {
            continue;
        };
        b.cube(
            at + vec3(0.0, 1.2, 0.0),
            vec3(0.08, 2.4, 0.08),
            pal::STANDARD_POLE,
        );
        b.cube(at + vec3(0.32, 1.95, 0.0), vec3(0.6, 0.75, 0.04), col);
        b.cube(at + vec3(0.0, 2.43, 0.0), vec3(0.14, 0.1, 0.14), pal::BRASS);
    }
    b.flush();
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
        let at = tile_ground(world, obj.pos) + vec3(0.0, 0.9, 0.0);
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
        let at = tile_ground(world, g.pos) + vec3(0.0, 0.45, 0.0);
        if let Some(p) = crate::render::camera::world_to_screen(cam, at) {
            pie(p, 6.0, left);
        }
    }
}

/// The colour for loot of a value tier (see `world::value_tier`), or the highlight colour.
pub(crate) fn loot_color(tier: u8, highlighted: bool) -> Color {
    if highlighted {
        return pal::UI_LOOT_HIGHLIGHT;
    }
    pal::UI_LOOT_TIERS[(tier as usize).min(3)]
}

/// The colour a pile is labelled and listed in.
pub(crate) fn pile_color(
    g: &driftmoor_core::world::GroundItem,
    settings: &driftmoor_core::settings::Settings,
) -> Color {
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
        let at = tile_ground(world, pos) + vec3(0.0, 0.35, 0.0);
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
    draw_circle(c.x, c.y, r + 1.5, pal::UI_PIE_BACK);
    let fill = pal::UI_PIE_FILL;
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

    /// Every kind of object in the world is built from lit faces in the batch (a raw
    /// macroquad draw call would need a window and panic here), with something to see.
    #[test]
    fn every_world_object_is_built_from_lit_faces() {
        let world = World::new();
        let mut kinds: Vec<ObjectKind> = Vec::new();
        for o in &world.objects {
            // Fires flicker by the clock, which needs a window; wells, fountains and
            // stalls build their own lit meshes (render::water_features, market_stalls);
            // doors are hung in their doorway by render::walls.
            let own = matches!(
                o.kind,
                ObjectKind::Fire
                    | ObjectKind::Well
                    | ObjectKind::Fountain(_)
                    | ObjectKind::Door(..)
            ) || crate::render::market_stalls::wares_of(o.kind).is_some();
            if !own && !kinds.contains(&o.kind) {
                kinds.push(o.kind);
            }
        }
        assert!(kinds.len() > 20, "only {} kinds", kinds.len());
        for kind in kinds {
            let mut b = LitBatch::new();
            draw_object(&mut b, kind, Vec3::ZERO);
            assert!(b.faces() >= 6, "{kind:?} has {} faces", b.faces());
        }
        let mut b = LitBatch::new();
        draw_built_piece(&mut b, Vec3::ZERO);
        assert!(b.faces() > 0);
    }

    /// A felled tree leaves its own stump, with a cut face tinted per tree (#48).
    #[test]
    fn each_tree_leaves_its_own_stump() {
        let trees = [
            ObjectKind::Tree,
            ObjectKind::OakTree,
            ObjectKind::WillowTree,
        ];
        let rings: Vec<Color> = trees
            .into_iter()
            .map(|k| {
                stump_of(k)
                    .unwrap_or_else(|| panic!("{k:?} leaves no stump"))
                    .1
            })
            .collect();
        for i in 0..rings.len() {
            for j in i + 1..rings.len() {
                assert_ne!(rings[i], rings[j], "stump rings differ per tree");
            }
        }
        assert!(stump_of(ObjectKind::CopperRock).is_none());
        let mut b = LitBatch::new();
        draw_stump(&mut b, Vec3::ZERO, 0.2, pal::RING_TREE);
        assert!(b.faces() > 0);
    }

    /// An open gate has swung 90 degrees about the same hinge it hangs on shut (#116).
    #[test]
    fn an_open_gate_has_swung_90_degrees_about_its_hinge() {
        for east_west in [true, false] {
            let shut = gate_frame(Vec3::ZERO, east_west, false);
            let open = gate_frame(Vec3::ZERO, east_west, true);
            let hinge = shut.transform_point3(Vec3::ZERO);
            assert!(hinge.distance(open.transform_point3(Vec3::ZERO)) < 1e-5);
            let (a, b) = (
                shut.transform_vector3(Vec3::X),
                open.transform_vector3(Vec3::X),
            );
            assert!(a.dot(b).abs() < 1e-5, "open is at right angles to shut");
            let line = fence_line(east_west);
            assert!(a.dot(line) > 0.999, "shut, the leaf lies along the fence");
            assert!(
                hinge.dot(line) < -0.4,
                "hung on the post at one end of the gap"
            );
            // The latch end of a shut leaf reaches across the gap to the other post.
            let latch = shut.transform_point3(vec3(0.84, 0.0, 0.0));
            assert!(latch.dot(line) > 0.35);
        }
    }
}
