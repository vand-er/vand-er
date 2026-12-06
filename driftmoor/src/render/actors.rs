//! Characters and creatures: creature models, NPC weapons, hitsplats and names.

use crate::GameState;
use crate::assets;
use crate::assets::anim::{Act, Animator};
use crate::assets::creature_models::darker;
use crate::combat::NpcKind;
use crate::creatures;
use crate::render;
use crate::render::camera::world_to_screen;
use crate::render::camera::{interp_tile_vec3, on_ground, tile_ground};
use crate::render::effects::draw_firework;
use crate::render::lit::LitBatch;
use crate::render::palette as pal;
use crate::render::scene::Scene;
use crate::render::text as font;
use crate::tools::demo::Demo;
use crate::types::{EquipSlot, HitSplat, Skill, SplatKind, TICK_DURATION};
use crate::ui::in_game_view;
use crate::world::{ObjectKind, World};
use macroquad::prelude::*;
use std::collections::HashMap;

/// The weapon a humanoid NPC carries (None = fights with its fists).
pub(crate) fn npc_weapon(kind: NpcKind) -> Option<(assets::anim::WeaponShape, Color)> {
    use assets::anim::WeaponShape as W;
    let iron = pal::NPC_IRON;
    match kind {
        NpcKind::Guard => Some((W::Sword, iron)),
        NpcKind::Raider => Some((W::Scimitar, iron)),
        NpcKind::WarlordGrukk => Some((W::Greatsword, pal::GRUKK_BLADE)),
        NpcKind::Morvane => Some((W::Greataxe, pal::MORVANE_AXE)),
        NpcKind::Ulrich => Some((W::Flail, pal::ULRICH_FLAIL)),
        NpcKind::Kessa => Some((W::Spear, iron)),
        NpcKind::Creature(cr) => match cr.def().shape {
            creatures::Shape::Skeleton => Some((W::Sword, pal::SKELETON_SWORD)),
            creatures::Shape::Giant => Some((W::Club, pal::GIANT_CLUB)),
            _ => None,
        },
        _ => None,
    }
}
/// Non-humanoid models (animals, frogs, the dragon), drawn lit in the frame `model`
/// (feet at the origin, +x forward). Returns false for humanoids.
pub(crate) fn draw_creature_3d(
    kind: NpcKind,
    model: Mat4,
    body: Color,
    head: Color,
    scale: f32,
) -> bool {
    let mut b = LitBatch::new();
    b.frame = model;
    let handled = build_creature(&mut b, kind, body, head, scale);
    b.flush();
    handled
}

/// Adds a non-humanoid NPC's body to `b` (in its frame), or returns false for humanoids.
fn build_creature(b: &mut LitBatch, kind: NpcKind, body: Color, head: Color, scale: f32) -> bool {
    match kind {
        NpcKind::Cow => {
            let patch = pal::COW_PATCH;
            b.cube(vec3(0.0, 0.72, 0.0), vec3(1.15, 0.55, 0.6), body);
            b.cube(vec3(0.15, 0.73, 0.0), vec3(0.35, 0.56, 0.61), patch);
            b.cube(vec3(0.72, 0.85, 0.0), vec3(0.36, 0.36, 0.36), body);
            b.cube(
                vec3(0.92, 0.78, 0.0),
                vec3(0.08, 0.18, 0.26),
                pal::COW_MUZZLE,
            );
            b.cube(vec3(0.7, 1.08, 0.14), vec3(0.06, 0.12, 0.06), pal::HORN);
            b.cube(vec3(0.7, 1.08, -0.14), vec3(0.06, 0.12, 0.06), pal::HORN);
            for (x, z) in [(0.42, 0.2), (0.42, -0.2), (-0.42, 0.2), (-0.42, -0.2)] {
                leg(b, x, z, 0.46, 0.14, body);
            }
            true
        }
        NpcKind::Chicken => {
            let s = 1.0;
            b.cube(vec3(0.0, 0.32, 0.0) * s, vec3(0.38, 0.28, 0.26) * s, body);
            b.cube(vec3(0.2, 0.52, 0.0) * s, vec3(0.16, 0.18, 0.16) * s, body);
            b.cube(vec3(0.21, 0.64, 0.0) * s, vec3(0.1, 0.07, 0.05) * s, head);
            b.cube(
                vec3(0.3, 0.5, 0.0) * s,
                vec3(0.07, 0.04, 0.05) * s,
                pal::BEAK,
            );
            b.cube(vec3(-0.22, 0.42, 0.0) * s, vec3(0.1, 0.18, 0.18) * s, body);
            leg(b, 0.04 * s, 0.07 * s, 0.18 * s, 0.03 * s, pal::BEAK);
            leg(b, 0.04 * s, -0.07 * s, 0.18 * s, 0.03 * s, pal::BEAK);
            true
        }
        NpcKind::GiantFrog => {
            b.cube(vec3(0.0, 0.3, 0.0), vec3(0.8, 0.45, 0.7), body);
            b.cube(vec3(0.38, 0.5, 0.0), vec3(0.3, 0.3, 0.55), body);
            b.sphere(vec3(0.45, 0.68, 0.18), 0.09, pal::EYE_AMBER);
            b.sphere(vec3(0.45, 0.68, -0.18), 0.09, pal::EYE_AMBER);
            for z in [0.38, -0.38] {
                b.cube(vec3(-0.25, 0.15, z), vec3(0.45, 0.22, 0.18), body);
                b.cube(vec3(0.25, 0.1, z * 0.8), vec3(0.14, 0.2, 0.12), body);
            }
            true
        }
        NpcKind::Sheep => {
            let wool = pal::SHEEP_WOOL;
            let face = pal::SHEEP_FACE;
            b.cube(vec3(0.0, 0.62, 0.0), vec3(0.95, 0.55, 0.62), wool);
            b.cube(vec3(0.0, 0.92, 0.0), vec3(0.8, 0.12, 0.5), wool);
            b.cube(vec3(0.58, 0.82, 0.0), vec3(0.3, 0.3, 0.28), face);
            b.cube(vec3(0.5, 0.95, 0.0), vec3(0.18, 0.16, 0.36), wool);
            for (x, z) in [(0.3, 0.18), (0.3, -0.18), (-0.3, 0.18), (-0.3, -0.18)] {
                leg(b, x, z, 0.38, 0.11, face);
            }
            true
        }
        NpcKind::CinderHound => {
            let ember = pal::CINDER_EMBER;
            b.cube(vec3(0.0, 0.6, 0.0), vec3(0.95, 0.38, 0.38), body);
            b.cube(vec3(0.55, 0.78, 0.0), vec3(0.34, 0.3, 0.3), body);
            b.cube(vec3(0.76, 0.72, 0.0), vec3(0.16, 0.14, 0.18), head);
            b.cube(vec3(-0.58, 0.72, 0.0), vec3(0.3, 0.08, 0.08), ember);
            for z in [0.09, -0.09] {
                b.cube(vec3(0.6, 0.98, z), vec3(0.06, 0.14, 0.05), body);
                b.cube(vec3(0.71, 0.82, z * 0.9), vec3(0.03, 0.04, 0.03), ember);
            }
            for (x, z) in [(0.32, 0.13), (0.32, -0.13), (-0.32, 0.13), (-0.32, -0.13)] {
                leg(b, x, z, 0.42, 0.11, body);
            }
            true
        }
        NpcKind::MagmaGolem | NpcKind::Magmaw => {
            let s = if kind == NpcKind::Magmaw { 1.6 } else { 1.0 };
            let lava = pal::MAGMA;
            b.cube(vec3(0.0, 1.1, 0.0) * s, vec3(0.8, 0.9, 1.0) * s, body);
            b.cube(vec3(0.05, 1.2, 0.0) * s, vec3(0.82, 0.12, 0.6) * s, lava);
            b.cube(vec3(0.15, 1.75, 0.0) * s, vec3(0.45, 0.4, 0.45) * s, body);
            b.cube(vec3(0.38, 1.78, 0.1) * s, vec3(0.04, 0.06, 0.06) * s, lava);
            b.cube(vec3(0.38, 1.78, -0.1) * s, vec3(0.04, 0.06, 0.06) * s, lava);
            for z in [0.62, -0.62] {
                b.cube(vec3(0.1, 1.0, z) * s, vec3(0.32, 0.9, 0.3) * s, body);
                b.cube(vec3(0.1, 0.5, z) * s, vec3(0.36, 0.2, 0.34) * s, lava);
            }
            for z in [0.25, -0.25] {
                b.cube(vec3(0.0, 0.33, z) * s, vec3(0.34, 0.66, 0.32) * s, body);
            }
            true
        }
        NpcKind::Vyrnax => {
            let s = scale;
            b.cube(vec3(0.0, 1.0, 0.0) * s, vec3(1.9, 0.9, 1.0) * s, body);
            b.cube(vec3(1.15, 1.45, 0.0) * s, vec3(0.6, 0.35, 0.35) * s, body);
            b.cube(vec3(1.55, 1.6, 0.0) * s, vec3(0.6, 0.45, 0.5) * s, head);
            for z in [0.15, -0.15] {
                b.cube(
                    vec3(1.85, 1.75, z) * s,
                    vec3(0.08, 0.08, 0.08) * s,
                    pal::EYE_AMBER,
                );
            }
            b.cube(vec3(-1.4, 0.8, 0.0) * s, vec3(1.2, 0.3, 0.3) * s, body);
            // Wings a shade darker than the head, so they read apart from the body.
            let wing = darker(head, 0.75);
            for z in [1.0, -1.0] {
                b.cube(vec3(0.0, 1.6, 0.9 * z) * s, vec3(1.4, 0.08, 1.2) * s, wing);
            }
            for (x, z) in [(0.6, 0.35), (0.6, -0.35), (-0.6, 0.35), (-0.6, -0.35)] {
                leg(b, x * s, z * s, 0.6 * s, 0.25 * s, darker(body, 0.85));
            }
            true
        }
        NpcKind::Creature(cr) => {
            crate::assets::creature_models::draw_shape(b, cr.def().shape, body, head, scale)
        }
        _ => false,
    }
}

/// A square leg of height `h` and width `w` standing at (x, z) in the batch's frame.
fn leg(b: &mut LitBatch, x: f32, z: f32, h: f32, w: f32, c: Color) {
    b.cube(vec3(x, h * 0.5, z), vec3(w, h, w), c);
}

/// `head` is the top of the model above `world_pos` (see `npc_head_height`): the bar and
/// name sit just over it and the splats at mid-body.
pub(crate) fn draw_hitsplats_and_name(
    cam: &Camera3D,
    world_pos: Vec3,
    head: f32,
    label: Option<(&str, Color)>,
    overhead: Option<(&str, f32)>,
    hitsplats: &[HitSplat],
    hp_ratio: Option<f32>,
    trim: bool,
    chats: &mut Vec<OverheadChat>,
) {
    let Some(screen_head) = world_to_screen(cam, world_pos + vec3(0.0, head, 0.0)) else {
        return;
    };
    let sx = screen_head.x;
    let sy = screen_head.y;
    if !in_game_view(sx, sy) {
        return;
    }
    if let Some(ratio) = hp_ratio {
        let bw = 38.0;
        draw_rectangle(sx - bw * 0.5, sy - 10.0, bw, 5.0, pal::UI_HP_BAR_BACK);
        draw_rectangle(
            sx - bw * 0.5,
            sy - 10.0,
            bw * ratio.clamp(0.0, 1.0),
            5.0,
            pal::UI_HP_BAR_FILL,
        );
    }
    if let Some((name, col)) = label {
        // Whole pixels with a hard shadow, like the overhead chat.
        font::centred_hard_shadow(name, sx, sy - 14.0, 14.0, col);
    }
    if let Some((chat, age)) = overhead {
        // Laid out together after everyone, so lines don't overlap or leave the view.
        let styled = driftmoor_core::chat_effects::parse(chat);
        chats.push(OverheadChat {
            text: styled.text.to_string(),
            colour: styled.colour,
            motion: styled.motion,
            age,
            x: sx,
            y: sy - 30.0,
            w: font::measure(styled.text, 16.0),
        });
    }
    // Splats cluster round mid-body in up to four fixed slots, the newest kept
    // (OSRS wiki: Hitsplat): centre, above, then lower left and lower right.
    let Some(mid) = world_to_screen(cam, world_pos + vec3(0.0, head * 0.5, 0.0)) else {
        return;
    };
    const SLOTS: [(f32, f32); 4] = [(0.0, 0.0), (0.0, -22.0), (-17.0, 13.0), (17.0, 13.0)];
    let first = hitsplats.len().saturating_sub(SLOTS.len());
    for (splat, (dx, dy)) in hitsplats[first..].iter().zip(SLOTS) {
        draw_splat(mid.x.round() + dx, mid.y.round() + dy, splat, trim);
    }
}

/// One hitsplat: an outlined blot coloured by type (red damage, blue zero, green poison,
/// purple heal), a gold trim on a max hit, and the number centred with a shadow. Hits others
/// dealt are tinted darker and greyer, so the player's own stand out (OSRS wiki: Hitsplat).
fn draw_splat(x: f32, y: f32, splat: &HitSplat, trim: bool) {
    let col = match splat.kind {
        SplatKind::Poison => pal::UI_SPLAT_POISON,
        SplatKind::Heal => pal::UI_SPLAT_HEAL,
        _ if splat.damage == 0 => pal::UI_SPLAT_ZERO,
        _ => pal::UI_SPLAT_DAMAGE,
    };
    let (col, ink) = if splat.mine {
        (col, WHITE)
    } else {
        let grey = (col.r + col.g + col.b) / 3.0;
        let tint = |c: f32| (c * 0.55 + grey * 0.45) * 0.62;
        let ink = pal::UI_SPLAT_OTHERS_INK;
        // palette: computed (others' hits greyed)
        (Color::new(tint(col.r), tint(col.g), tint(col.b), 1.0), ink)
    };
    // A max hit gets a gold trim: a ring with four points (OSRS wiki: Hitsplat).
    if trim && splat.kind == SplatKind::MaxHit {
        let gold = pal::UI_SPLAT_MAX_TRIM;
        for k in 0..4 {
            let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
            let (dx, dy) = (a.cos(), a.sin());
            draw_triangle(
                vec2(x + dx * 17.0, y + dy * 17.0),
                vec2(x + dy * 6.0 + dx * 9.0, y - dx * 6.0 + dy * 9.0),
                vec2(x - dy * 6.0 + dx * 9.0, y + dx * 6.0 + dy * 9.0),
                gold,
            );
        }
        draw_circle(x, y, 13.5, gold);
    }
    // A blot: a disc with five lobes, drawn dark then coloured for an outline.
    let lobes = |r: f32, lobe: f32, c: Color| {
        draw_circle(x, y, r, c);
        for k in 0..5 {
            let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 5.0;
            draw_circle(x + a.cos() * r * 0.78, y + a.sin() * r * 0.78, lobe, c);
        }
    };
    lobes(11.5, 5.0, pal::UI_SPLAT_OUTLINE);
    lobes(10.0, 3.8, col);
    let n = splat.damage.to_string();
    font::centred_hard_shadow(&n, x, y + 5.0, 15.0, ink);
}

/// Animation state for everyone on screen, kept between frames.
pub(crate) struct Animators {
    pub(crate) player: Animator,
    pub(crate) npcs: HashMap<usize, Animator>,
    pub(crate) bots: HashMap<usize, Animator>,
}

impl Animators {
    pub(crate) fn new() -> Self {
        Animators {
            player: Animator::new(0.0, 0),
            npcs: HashMap::new(),
            bots: HashMap::new(),
        }
    }
}

/// Where an NPC is drawn: the centre of its footprint, between ticks, on the ground.
pub(crate) fn npc_world(world: &World, npc: &crate::combat::Npc, tick_alpha: f32) -> Vec3 {
    let (dx, dz) = crate::types::Footprint::centre_offset(npc.kind.size());
    on_ground(
        world,
        interp_tile_vec3(npc.prev_pos, npc.pos, tick_alpha) + vec3(dx, 0.0, dz),
    )
}

/// Where a bot is drawn between ticks, on the ground.
pub(crate) fn bot_world(world: &World, bot: &crate::bots::SimBot, tick_alpha: f32) -> Vec3 {
    on_ground(world, interp_tile_vec3(bot.prev_pos, bot.pos, tick_alpha))
}

/// How tall an NPC's model stands, in world units from its feet to the top of its head: the
/// health bar and name go just above it, the hitsplats at half of it.
pub(crate) fn npc_head_height(kind: NpcKind) -> f32 {
    match kind {
        NpcKind::Cow => 1.15,
        NpcKind::Chicken => 0.7,
        NpcKind::GiantFrog => 0.8,
        NpcKind::Sheep => 1.05,
        NpcKind::CinderHound => 1.05,
        NpcKind::MagmaGolem => 1.95,
        // Drawn at its own 1.6 size, not its footprint scale.
        NpcKind::Magmaw => 1.95 * 1.6,
        NpcKind::Vyrnax => 1.9 * npc_scale(kind),
        NpcKind::Creature(cr) => {
            let def = cr.def();
            crate::assets::creature_models::shape_height(def.shape) * def.scale
        }
        _ => PERSON_HEIGHT * npc_scale(kind),
    }
}

/// The top of a person-sized character model.
pub(crate) const PERSON_HEIGHT: f32 = 1.85;

/// How much bigger than a person an NPC is drawn.
fn npc_scale(kind: NpcKind) -> f32 {
    match kind {
        NpcKind::Magmaw => 2.10,
        NpcKind::WarlordGrukk => 1.85,
        NpcKind::Vyrnax => 1.65,
        NpcKind::LesserDemon => 1.35,
        NpcKind::Creature(cr) => cr.def().scale,
        _ => 1.0,
    }
}

/// The attack swing that suits a weapon's shape.
fn swing_for(shape: assets::anim::WeaponShape) -> assets::anim::Swing {
    use assets::anim::{Swing, WeaponShape};
    match shape {
        WeaponShape::Spear | WeaponShape::Dagger => Swing::Stab,
        WeaponShape::Flail | WeaponShape::Greataxe | WeaponShape::Club => Swing::Crush,
        _ => Swing::Slash,
    }
}

/// NPCs within view: creature models, or humanoids with a pose and weapon.
pub(crate) fn draw_npcs(state: &GameState, npc_anims: &mut HashMap<usize, Animator>, s: &Scene) {
    let (dt, tick_alpha, player_world, player_act, view_r) =
        (s.dt, s.tick_alpha, s.player_world, s.player_act, s.view_r);
    let now = get_time() as f32;
    for npc in &state.npcs {
        if !crate::render::scene::within_view(npc.pos, state.player_pos, view_r) {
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
            let d = na
                .dead_for
                .map_or(if is_new { 99.0 } else { 0.0 }, |d| d + dt);
            na.dead_for = Some(d);
            Some(d).filter(|d| *d < 2.0)
        };
        if !alive && death.is_none() {
            continue;
        }
        let stats = npc.kind.stats();
        let np = npc_world(&state.world, npc, tick_alpha);
        let talking_to =
            matches!(player_act, Act::Talk | Act::Bank) && state.action.target == Some(npc.pos);
        let face = (alive && (npc.target_player || talking_to)).then_some(player_world);
        na.update(dt, 0, np, face, &npc.hitsplats, state.tick_count);
        // The swing plays during the tick after the NPC's attack lands.
        let attack = (alive && npc.target_player && npc.attack_cooldown > 0)
            .then_some({
                (stats.attack_speed as f32 - npc.attack_cooldown as f32 + tick_alpha)
                    * TICK_DURATION
            })
            .filter(|s| (0.0..0.9).contains(s));
        let scale = npc_scale(npc.kind);
        let motion =
            assets::anim::CreatureMotion::compute(na, now, attack.map(|a| a / 0.9), death, npc.id);
        let (body_color, head_color) = render::palette::npc_colors(npc.kind);
        if !draw_creature_3d(
            npc.kind,
            motion.matrix(np, na.yaw),
            motion.tint(body_color),
            motion.tint(head_color),
            scale,
        ) {
            let weapon = npc_weapon(npc.kind);
            let look =
                assets::bodies::npc_look(npc.kind, npc.id, body_color, head_color, weapon, scale);
            let swing = weapon.map_or(assets::anim::Swing::Punch, |(shape, _)| swing_for(shape));
            let talk = if talking_to { Act::Talk } else { Act::None };
            let pose = assets::anim::npc_pose(
                na,
                talk,
                attack.map(|a| (swing, a)),
                death,
                weapon.is_some(),
                dt,
            );
            assets::anim::draw_humanoid(np, na.yaw, &look, &pose);
        }
    }
}

/// The bots, posed for whatever they are busy with.
pub(crate) fn draw_bots(
    state: &GameState,
    bot_anims: &mut HashMap<usize, Animator>,
    s: &Scene,
    demo: Option<&Demo>,
) {
    let (dt, tick_alpha, cam) = (s.dt, s.tick_alpha, &s.cam);
    for bot in &state.bots {
        if !crate::render::scene::within_view(bot.pos, state.player_pos, s.view_r)
            || state.bot_hidden(bot.id)
        {
            continue;
        }
        let bp = bot_world(&state.world, bot, tick_alpha);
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
            _ if bot.dying_ticks > 0 => Act::Death,
            Some(ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree) => Act::Chop,
            Some(
                ObjectKind::CopperRock
                | ObjectKind::TinRock
                | ObjectKind::IronRock
                | ObjectKind::CoalRock,
            ) => Act::Mine,
            Some(ObjectKind::FishingSpotNet) => Act::Fish,
            _ => Act::None,
        };
        let face = obj
            .map(|o| tile_ground(&state.world, o.pos))
            .or(foe.map(|n| tile_ground(&state.world, n.pos)))
            .or_else(|| demo.and_then(|d| d.bot_look(bot.id, bp, cam)));
        // A new sequence number restarts the animation: one for the death, one per object.
        let seq = if bot.dying_ticks > 0 {
            u32::MAX
        } else {
            obj.map_or(0, |o| o.id as u32 + 1)
        };
        ba.update(dt, seq, bp, face, &bot.hitsplats, state.tick_count);
        let weapon = bot
            .worn
            .iter()
            .find(|w| w.0 == EquipSlot::Weapon)
            .map(|w| w.1);
        let attack = foe.map(|_| {
            let s = (4.0 - bot.action_cooldown as f32 + tick_alpha) * TICK_DURATION;
            (assets::anim::swing_for(weapon), s.min(0.9))
        });
        let clothes = (
            render::palette::rgb(bot.shirt_color),
            render::palette::rgb(bot.legs_color),
        );
        let look = assets::appearance::bot_look(&bot.appearance, clothes, bot.worn.iter().copied());
        let pose = assets::anim::npc_pose(ba, act, attack, None, weapon.is_some(), dt);
        let rig = assets::anim::draw_humanoid(bp, ba.yaw, &look, &pose);
        if act != Act::None {
            assets::anim::draw_fx(act, ba.t, &rig, face);
        }
        if bot.level_up_firework_ticks > 0 {
            draw_firework(bp);
        }
    }
}

/// The player, in everything they wear.
pub(crate) fn draw_player(state: &GameState, player_anim: &mut Animator, s: &Scene) {
    let (dt, player_world, player_act, showing_death) =
        (s.dt, s.player_world, s.player_act, s.showing_death);
    let mut look = assets::appearance::look_for(
        &state.appearance,
        state.equipment.worn.iter().map(|(slot, w)| (*slot, w.id)),
    );
    // The head shows the axe or pickaxe actually in use, worn or carried.
    look.tools = assets::anim::ToolHeads::of(
        [Skill::Woodcutting, Skill::Mining]
            .into_iter()
            .filter_map(|skill| state.tool_in_use(skill)),
    );
    let pose_act = if player_act == Act::Death && !showing_death {
        Act::None
    } else {
        player_act
    };
    let pose = assets::anim::pose(pose_act, player_anim.t, player_anim, look.weapon.is_some());
    let pose = player_anim.settle(pose_act, pose, dt);
    let rig = assets::anim::draw_humanoid(player_world, player_anim.yaw, &look, &pose);
    assets::anim::draw_fx(
        pose_act,
        player_anim.t,
        &rig,
        state.action.target.map(|t| tile_ground(&state.world, t)),
    );
    if state.player_firework_ticks > 0 {
        draw_firework(player_world);
    }
}

/// Names, overhead text, hitsplats and health bars over everyone in view (drawn in screen space).
pub(crate) fn draw_labels(state: &GameState, s: &Scene) {
    let (cam, tick_alpha, view_r, player_world) = (&s.cam, s.tick_alpha, s.view_r, s.player_world);
    let trim = state.settings.max_hit_trim;
    let mut chats = Vec::new();
    // Seconds since a line with `left` ticks to go was said (lines last about 7 ticks).
    let said = |left: u8| (7u8.saturating_sub(left) as f32 + tick_alpha) * 0.6;
    for npc in &state.npcs {
        // A monster that just died keeps its killing hitsplat (and an empty bar) until the
        // splat fades.
        let dying = !npc.is_alive() && !npc.hitsplats.is_empty();
        if (!npc.is_alive() && !dying)
            || !crate::render::scene::within_view(npc.pos, state.player_pos, view_r)
        {
            continue;
        }
        let stats = npc.kind.stats();
        let np = npc_world(&state.world, npc, tick_alpha);
        // Only in combat: while it's being hit and for a few ticks after.
        let hp_r = if dying || npc.shows_hp_bar() {
            Some(npc.current_hp as f32 / stats.max_hp as f32)
        } else {
            None
        };
        draw_hitsplats_and_name(
            cam,
            np,
            npc_head_height(npc.kind),
            None,
            npc.overhead_text
                .as_ref()
                .map(|(s, left)| (s.as_str(), said(*left))),
            &npc.hitsplats,
            hp_r,
            trim,
            &mut chats,
        );
    }
    // Bots carry a name label as the Bot names option says (all, friends or none), and
    // always while fighting the player or under the mouse.
    let foe = state.bot_foe();
    let set = &state.settings;
    for bot in &state.bots {
        if !crate::render::scene::within_view(bot.pos, state.player_pos, view_r)
            || state.bot_hidden(bot.id)
        {
            continue;
        }
        let bp = bot_world(&state.world, bot, tick_alpha);
        let tag = format!("{} (level-{})", bot.name, bot.skills.combat_level());
        let named = set.bot_names.names(set.is_friend(bot.name))
            || foe == Some(bot.id)
            || state.ui.hovered_bot == Some(bot.id);
        // Overhead chat follows the Bot chat switch and the Public chat mode.
        let chat = (bot.overhead_text.as_ref())
            .filter(|_| set.bot_chatter && set.overhead_shows(bot.name))
            .map(|(s, left)| (s.as_str(), said(*left)));
        let hp_r = if bot.shows_hp_bar() {
            Some(bot.current_hp as f32 / bot.max_hp as f32)
        } else {
            None
        };
        draw_hitsplats_and_name(
            cam,
            bp,
            PERSON_HEIGHT,
            named.then_some((tag.as_str(), pal::UI_NAME_TAG)),
            chat,
            &bot.hitsplats,
            hp_r,
            trim,
            &mut chats,
        );
    }
    let max_hp = state.skills.get_level(Skill::Hitpoints);
    let player_hp_bar = if state.shows_hp_bar() {
        Some(state.player_hp as f32 / max_hp as f32)
    } else {
        None
    };
    draw_hitsplats_and_name(
        cam,
        player_world,
        PERSON_HEIGHT,
        None,
        state
            .player_overhead
            .as_ref()
            .map(|(s, left)| (s.as_str(), said(*left))),
        &state.player_hitsplats,
        player_hp_bar,
        trim,
        &mut chats,
    );
    if let Some(ward) = crate::types::Prayer::overhead(&state.active_prayers) {
        let chat = state.player_overhead.is_some();
        draw_ward_overhead(cam, player_world, ward, chat);
    }
    let view = crate::ui::frame::view_rect();
    let mut boxes: Vec<(f32, f32, f32)> = chats.iter().map(|c| (c.x, c.y, c.w)).collect();
    layout_overheads(&mut boxes, view.x, view.x + view.w);
    for (c, (x, y, w)) in chats.iter().zip(boxes) {
        // Whole pixels and a hard black shadow keep the pixel font crisp on any ground.
        let (x, y) = ((x - w * 0.5).round(), y.round());
        if y < view.y + 14.0 {
            continue;
        }
        draw_effect_text(c, x, y, w);
    }
}

/// An overhead line in its chat effect's colour and motion, letter by letter when it moves.
fn draw_effect_text(c: &OverheadChat, x: f32, y: f32, w: f32) {
    use driftmoor_core::chat_effects::{ChatMotion, colour_at, offset_at};
    let t = if matches!(c.motion, ChatMotion::Shake | ChatMotion::Slide) {
        c.age
    } else {
        get_time() as f32
    };
    let (r, g, b) = colour_at(c.colour, get_time() as f32);
    // palette: computed (the chat effect's colour from core)
    let col = Color::new(r, g, b, 1.0);
    if c.motion == ChatMotion::None {
        font::hard_shadow_text(&c.text, x, y, 16.0, col);
        return;
    }
    let mut cx = x;
    let mut buf = [0u8; 4];
    for (i, ch) in c.text.chars().enumerate() {
        let s: &str = ch.encode_utf8(&mut buf);
        let (dx, dy) = offset_at(c.motion, i, w, t);
        let (px, py) = ((cx + dx).round(), (y + dy).round());
        font::hard_shadow_text(s, px, py, 16.0, col);
        cx += font::measure(s, 16.0);
    }
}

/// One overhead chat line waiting to be placed: centre x, baseline y and width.
pub(crate) struct OverheadChat {
    /// The words, without effect prefixes.
    text: String,
    colour: driftmoor_core::chat_effects::ChatColour,
    motion: driftmoor_core::chat_effects::ChatMotion,
    /// Seconds since it was said.
    age: f32,
    x: f32,
    y: f32,
    w: f32,
}

/// Places overhead chat lines given as (centre x, baseline y, width): each is kept inside
/// `left..right` and moved up a line at a time until it clears the lines below it.
pub(crate) fn layout_overheads(lines: &mut [(f32, f32, f32)], left: f32, right: f32) {
    const LINE: f32 = 16.0;
    // The lowest line on screen (nearest the camera) keeps its place first.
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.sort_by(|&a, &b| lines[b].1.total_cmp(&lines[a].1));
    let mut placed: Vec<usize> = Vec::new();
    for i in order {
        let (mut x, mut y, w) = lines[i];
        x = x.clamp(
            left + w / 2.0 + 2.0,
            (right - w / 2.0 - 2.0).max(left + w / 2.0 + 2.0),
        );
        let hits = |x: f32, y: f32, p: &(f32, f32, f32)| {
            (y - p.1).abs() < LINE && (x - p.0).abs() < (w + p.2) / 2.0
        };
        for _ in 0..lines.len() {
            if !placed.iter().any(|&j| hits(x, y, &lines[j])) {
                break;
            }
            y -= LINE;
        }
        lines[i] = (x, y, w);
        placed.push(i);
    }
}

#[cfg(test)]
mod overhead_tests {
    use super::layout_overheads;

    #[test]
    fn overhead_lines_stay_in_view_and_apart() {
        // Two speakers side by side and one hanging off the left edge.
        let mut lines = [
            (200.0, 300.0, 120.0),
            (230.0, 302.0, 100.0),
            (5.0, 100.0, 80.0),
        ];
        layout_overheads(&mut lines, 0.0, 600.0);
        let [a, b, c] = lines;
        assert!((a.1 - b.1).abs() >= 16.0, "overlapping lines: {a:?} {b:?}");
        assert!(c.0 - c.2 / 2.0 >= 0.0, "line left the view: {c:?}");
        // A lone line in open space stays where it was.
        let mut one = [(300.0, 200.0, 50.0)];
        layout_overheads(&mut one, 0.0, 600.0);
        assert_eq!(one[0], (300.0, 200.0, 50.0));
    }
}

#[cfg(test)]
mod creature_tests {
    use super::*;
    use crate::creatures::Shape;

    /// Adds a model to a batch placed at `at`, returning whether it was handled.
    fn build(at: Vec3, add: impl FnOnce(&mut LitBatch) -> bool) -> (bool, LitBatch) {
        let mut b = LitBatch::new();
        b.frame = Mat4::from_translation(at);
        let handled = add(&mut b);
        (handled, b)
    }

    /// Creature and boss bodies are lit like the characters: built from shaded faces in
    /// their own frame, lighter on top than underneath.
    #[test]
    fn creature_and_boss_models_are_lit_in_their_frame() {
        let at = vec3(40.0, 0.0, 70.0);
        let mut models: Vec<(String, bool, LitBatch)> = Vec::new();
        for kind in [
            NpcKind::Cow,
            NpcKind::Chicken,
            NpcKind::GiantFrog,
            NpcKind::Sheep,
            NpcKind::CinderHound,
            NpcKind::MagmaGolem,
            NpcKind::Magmaw,
            NpcKind::Vyrnax,
        ] {
            let (handled, b) = build(at, |b| build_creature(b, kind, WHITE, WHITE, 1.5));
            models.push((format!("{kind:?}"), handled, b));
        }
        for shape in [
            Shape::Ghost,
            Shape::Quadruped,
            Shape::Bear,
            Shape::Dragon,
            Shape::Spider,
            Shape::Scorpion,
            Shape::Crab,
            Shape::Serpent,
            Shape::Blob,
            Shape::Bird,
            Shape::Demon,
            Shape::Bat,
            Shape::Insect,
        ] {
            let (handled, b) = build(at, |b| {
                crate::assets::creature_models::draw_shape(b, shape, WHITE, WHITE, 1.0)
            });
            models.push((format!("{shape:?}"), handled, b));
        }
        for (name, handled, b) in models {
            assert!(handled && b.faces() >= 6, "{name}: {} faces", b.faces());
            // Faces of one base colour, keyed by its hue: (brightest top, brightest underside).
            let mut tones: Vec<([i32; 3], f32, f32)> = Vec::new();
            for (pts, col) in b.triangles() {
                assert!(
                    pts.iter().all(|p| p.distance(at) < 8.0),
                    "{name} drawn away from its frame"
                );
                let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
                let k = col.r.max(col.g).max(col.b);
                if k < 0.05 || n.y.abs() < 0.9 {
                    continue;
                }
                let hue = [col.r, col.g, col.b].map(|c| (c / k * 20.0).round() as i32);
                let i = match tones.iter().position(|t| t.0 == hue) {
                    Some(i) => i,
                    None => {
                        tones.push((hue, 0.0, 0.0));
                        tones.len() - 1
                    }
                };
                if n.y > 0.0 {
                    tones[i].1 = tones[i].1.max(k);
                } else {
                    tones[i].2 = tones[i].2.max(k);
                }
            }
            let both: Vec<_> = tones.iter().filter(|t| t.1 > 0.0 && t.2 > 0.0).collect();
            assert!(
                !both.is_empty(),
                "{name} has no part with a top and an underside"
            );
            for (hue, top, under) in both {
                assert!(
                    *top > under * 1.4,
                    "{name} {hue:?}: top {top} vs underside {under}"
                );
            }
        }
        for humanoid in [Shape::Humanoid, Shape::Giant, Shape::Skeleton] {
            let (handled, _) = build(at, |b| {
                crate::assets::creature_models::draw_shape(b, humanoid, WHITE, WHITE, 1.0)
            });
            assert!(!handled, "{humanoid:?} uses the character model");
        }
    }
}

/// An original icon over the head while a Ward is on: a blue spark for Magic, a green
/// arrowhead for Missiles and a red pair of crossed blades for Melee. It sits above the
/// health bar, and above the overhead chat line when there is one.
fn draw_ward_overhead(cam: &Camera3D, world_pos: Vec3, ward: crate::types::Prayer, chat: bool) {
    use crate::types::Prayer;
    let Some(head) = world_to_screen(cam, world_pos + vec3(0.0, PERSON_HEIGHT, 0.0)) else {
        return;
    };
    let (x, y) = (head.x, head.y - if chat { 50.0 } else { 28.0 });
    if !in_game_view(x, y) {
        return;
    }
    let rim = pal::UI_WARD_RIM;
    draw_circle(x, y, 11.0, rim);
    match ward {
        Prayer::WardMagic => {
            let c = pal::UI_WARD_MAGIC;
            draw_circle(x, y, 9.0, pal::UI_WARD_MAGIC_BACK);
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4 * 2.0;
                let (dx, dy) = (a.cos() * 8.0, a.sin() * 8.0);
                draw_line(x - dx, y - dy, x + dx, y + dy, 2.0, c);
            }
            draw_circle(x, y, 3.0, WHITE);
        }
        Prayer::WardMissiles => {
            draw_circle(x, y, 9.0, pal::UI_WARD_MISSILES_BACK);
            let c = pal::UI_WARD_MISSILES;
            draw_triangle(
                vec2(x, y - 8.0),
                vec2(x - 6.0, y + 1.0),
                vec2(x + 6.0, y + 1.0),
                c,
            );
            draw_line(x, y, x, y + 8.0, 2.5, c);
        }
        _ => {
            draw_circle(x, y, 9.0, pal::UI_WARD_MELEE_BACK);
            let c = pal::UI_WARD_MELEE;
            draw_line(x - 6.0, y - 6.0, x + 6.0, y + 6.0, 2.5, c);
            draw_line(x + 6.0, y - 6.0, x - 6.0, y + 6.0, 2.5, c);
            draw_line(x - 6.0, y + 2.0, x - 2.0, y + 6.0, 2.0, c);
            draw_line(x + 6.0, y + 2.0, x + 2.0, y + 6.0, 2.0, c);
        }
    }
}
