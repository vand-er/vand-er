//! Passive and hostile mobs: spawning, AI, physics, combat, projectiles and rendering.

use crate::item::{Block, Item, ItemStack};
use crate::player::Player;
use crate::world::{Dimension, World};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MobKind {
    Pig,
    Sheep,
    Zombie,
    Skeleton,
    /// Squat powder-keg creature that sneaks up and detonates.
    Blastling,
    /// Underworld ghoul: neutral until one is struck, then the whole pack attacks.
    AshGhoul,
}

impl MobKind {
    pub fn max_health(self) -> i32 {
        match self {
            MobKind::Pig | MobKind::Sheep => 10,
            _ => 20,
        }
    }

    pub fn is_hostile(self) -> bool {
        matches!(
            self,
            MobKind::Zombie | MobKind::Skeleton | MobKind::Blastling
        )
    }

    pub fn move_speed(self) -> f32 {
        match self {
            MobKind::Pig | MobKind::Sheep => 1.8,
            MobKind::Zombie | MobKind::AshGhoul => 2.5,
            MobKind::Skeleton => 2.4,
            MobKind::Blastling => 2.3,
        }
    }

    pub fn height(self) -> f32 {
        match self {
            MobKind::Pig => 0.9,
            MobKind::Sheep => 1.25,
            MobKind::Blastling => 1.3,
            _ => 1.8,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            MobKind::Pig | MobKind::Sheep | MobKind::Blastling => 0.4,
            _ => 0.32,
        }
    }

    pub fn drop_loot(self) -> Option<(Item, u8)> {
        let n = rand::gen_range(1, 3);
        match self {
            MobKind::Pig => Some((Item::Porkchop, 1)),
            MobKind::Sheep => Some((Item::Block(Block::Wool), n)),
            MobKind::Zombie => Some((Item::Feather, n)),
            MobKind::Skeleton => Some((Item::Bone, n)),
            MobKind::Blastling => Some((Item::Gunpowder, n)),
            MobKind::AshGhoul => Some((Item::Coal, n)),
        }
    }
}

pub struct Arrow {
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
}

pub struct Mob {
    pub kind: MobKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub health: i32,
    pub hurt_timer: f32,
    pub attack_cooldown: f32,
    pub fuse_timer: f32,
    pub ai_timer: f32,
    pub wander_dir: Vec2,
    pub on_ground: bool,
    pub provoked: bool,
    pub knockback: Vec2,
    pub exploded: bool,
}

impl Mob {
    pub fn new(kind: MobKind, pos: Vec3) -> Self {
        Self {
            kind,
            pos,
            vel: Vec3::ZERO,
            yaw: rand::gen_range(0.0, std::f32::consts::TAU),
            health: kind.max_health(),
            hurt_timer: 0.0,
            attack_cooldown: 0.0,
            fuse_timer: 0.0,
            ai_timer: rand::gen_range(0.5, 2.5),
            wander_dir: Vec2::ZERO,
            on_ground: false,
            provoked: false,
            knockback: Vec2::ZERO,
            exploded: false,
        }
    }

    fn collides(&self, world: &World) -> bool {
        let r = self.kind.radius();
        let h = self.kind.height();
        let eps = 0.001;
        for x in (self.pos.x - r + eps).floor() as i32..=(self.pos.x + r - eps).floor() as i32 {
            for y in (self.pos.y + eps).floor() as i32..=(self.pos.y + h - eps).floor() as i32 {
                for z in
                    (self.pos.z - r + eps).floor() as i32..=(self.pos.z + r - eps).floor() as i32
                {
                    if world.get_block(x, y, z).is_solid() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Draws the mob as a few boxes, rotated to its heading and shaded by local light.
    pub fn draw(&self, world: &World) {
        let l = world.get_light(
            self.pos.x.floor() as i32,
            (self.pos.y + 0.5).floor() as i32,
            self.pos.z.floor() as i32,
        );
        let shade = crate::world::light_brightness(l);
        let flash = self.hurt_timer > 0.0;
        let tint = |c: Color| {
            if flash {
                Color::new(1.0, 0.25, 0.25, 1.0)
            } else {
                Color::new(c.r * shade, c.g * shade, c.b * shade, 1.0)
            }
        };

        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.push_model_matrix(Mat4::from_translation(self.pos) * Mat4::from_rotation_y(-self.yaw));
        let cube = |p: Vec3, s: Vec3, c: Color| draw_cube(p, s, None, tint(c));
        let eyes = |x: f32, y: f32, c: Color| {
            draw_cube(vec3(x, y, 0.1), vec3(0.04, 0.07, 0.08), None, c);
            draw_cube(vec3(x, y, -0.1), vec3(0.04, 0.07, 0.08), None, c);
        };

        match self.kind {
            MobKind::Pig => {
                let pink = Color::new(0.94, 0.62, 0.64, 1.0);
                cube(vec3(0.0, 0.5, 0.0), vec3(0.85, 0.45, 0.55), pink);
                cube(vec3(0.5, 0.6, 0.0), vec3(0.4, 0.4, 0.4), pink);
                cube(
                    vec3(0.72, 0.55, 0.0),
                    vec3(0.06, 0.16, 0.22),
                    Color::new(0.84, 0.48, 0.50, 1.0),
                );
                for (lx, lz) in [(0.25, 0.18), (0.25, -0.18), (-0.25, 0.18), (-0.25, -0.18)] {
                    cube(vec3(lx, 0.14, lz), vec3(0.16, 0.28, 0.16), pink);
                }
                eyes(0.71, 0.68, BLACK);
            }
            MobKind::Sheep => {
                let wool = Color::new(0.92, 0.92, 0.92, 1.0);
                let skin = Color::new(0.85, 0.72, 0.65, 1.0);
                cube(vec3(0.0, 0.72, 0.0), vec3(0.95, 0.6, 0.65), wool);
                cube(vec3(0.55, 0.95, 0.0), vec3(0.34, 0.36, 0.34), skin);
                for (lx, lz) in [(0.28, 0.2), (0.28, -0.2), (-0.28, 0.2), (-0.28, -0.2)] {
                    cube(vec3(lx, 0.22, lz), vec3(0.16, 0.44, 0.16), skin);
                }
                eyes(0.73, 1.0, BLACK);
            }
            MobKind::Zombie | MobKind::AshGhoul | MobKind::Skeleton => {
                let (skin, shirt, pants) = match self.kind {
                    MobKind::Zombie => (
                        Color::new(0.30, 0.58, 0.28, 1.0),
                        Color::new(0.18, 0.55, 0.62, 1.0),
                        Color::new(0.24, 0.22, 0.58, 1.0),
                    ),
                    MobKind::AshGhoul => (
                        Color::new(0.42, 0.40, 0.40, 1.0),
                        Color::new(0.30, 0.27, 0.27, 1.0),
                        Color::new(0.20, 0.18, 0.18, 1.0),
                    ),
                    _ => (
                        Color::new(0.84, 0.84, 0.82, 1.0),
                        Color::new(0.80, 0.80, 0.78, 1.0),
                        Color::new(0.78, 0.78, 0.76, 1.0),
                    ),
                };
                let thin = if self.kind == MobKind::Skeleton {
                    0.6
                } else {
                    1.0
                };
                cube(
                    vec3(0.0, 0.35, 0.12),
                    vec3(0.24 * thin, 0.7, 0.2 * thin),
                    pants,
                );
                cube(
                    vec3(0.0, 0.35, -0.12),
                    vec3(0.24 * thin, 0.7, 0.2 * thin),
                    pants,
                );
                cube(vec3(0.0, 1.05, 0.0), vec3(0.28, 0.7, 0.5), shirt);
                // Arms reach forward for zombies and ghouls.
                let reach = self.kind != MobKind::Skeleton || self.attack_cooldown > 1.6;
                let (ax, asx) = if reach {
                    (0.3, vec3(0.62, 0.2, 0.2))
                } else {
                    (0.0, vec3(0.2, 0.68, 0.2))
                };
                let ay = if reach { 1.3 } else { 1.06 };
                cube(vec3(ax, ay, 0.35), asx * vec3(1.0, 1.0, thin), skin);
                cube(vec3(ax, ay, -0.35), asx * vec3(1.0, 1.0, thin), skin);
                cube(vec3(0.0, 1.62, 0.0), vec3(0.46, 0.46, 0.46), skin);
                let eye_col = match self.kind {
                    MobKind::AshGhoul => Color::new(1.0, 0.45, 0.1, 1.0),
                    MobKind::Skeleton => Color::new(0.15, 0.15, 0.15, 1.0),
                    _ => Color::new(0.05, 0.1, 0.05, 1.0),
                };
                eyes(0.235, 1.66, eye_col);
            }
            MobKind::Blastling => {
                let pulse = if self.fuse_timer > 0.0 {
                    ((self.fuse_timer * 18.0).sin() * 0.5 + 0.5) * 0.6
                } else {
                    0.0
                };
                let body = Color::new(
                    (0.78 + pulse).min(1.0),
                    (0.58 + pulse).min(1.0),
                    (0.32 + pulse).min(1.0),
                    1.0,
                );
                let band = Color::new(0.35, 0.22, 0.12, 1.0);
                let swell = 1.0 + pulse * 0.15;
                cube(vec3(0.0, 0.5, 0.0), vec3(0.75, 0.8, 0.75) * swell, body);
                cube(vec3(0.0, 0.3, 0.0), vec3(0.78, 0.08, 0.78) * swell, band);
                cube(vec3(0.0, 0.7, 0.0), vec3(0.78, 0.08, 0.78) * swell, band);
                for (lx, lz) in [(0.2, 0.2), (0.2, -0.2), (-0.2, 0.2), (-0.2, -0.2)] {
                    cube(vec3(lx, 0.05, lz), vec3(0.18, 0.12, 0.18), band);
                }
                cube(
                    vec3(0.0, 1.0, 0.0),
                    vec3(0.06, 0.22, 0.06),
                    Color::new(0.2, 0.2, 0.2, 1.0),
                );
                let spark = if self.fuse_timer > 0.0 {
                    Color::new(1.0, 0.9, 0.3, 1.0)
                } else {
                    Color::new(0.8, 0.2, 0.1, 1.0)
                };
                draw_cube(vec3(0.0, 1.14, 0.0), vec3(0.1, 0.1, 0.1), None, spark);
                eyes(0.39, 0.55, BLACK);
            }
        }
        gl.pop_model_matrix();
    }
}

/// Things the main loop needs to react to (sounds, chest spill-over).
#[derive(Default)]
pub struct MobEvents {
    pub explosions: usize,
    pub player_hurt: bool,
    pub spilled: Vec<ItemStack>,
}

pub struct MobManager {
    pub mobs: Vec<Mob>,
    pub arrows: Vec<Arrow>,
    pub spawn_timer: f32,
}

impl MobManager {
    pub fn new() -> Self {
        Self {
            mobs: Vec::new(),
            arrows: Vec::new(),
            spawn_timer: 1.0,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        world: &mut World,
        player: &mut Player,
        is_night: bool,
    ) -> MobEvents {
        let mut ev = MobEvents::default();

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 2.5;
            self.try_spawn_near_player(world, player.pos, is_night);
        }

        let mut blasts: Vec<Vec3> = Vec::new();
        let target = player.pos;
        let daylight = !is_night && world.dimension == Dimension::Overworld;

        for mob in self.mobs.iter_mut() {
            mob.hurt_timer = (mob.hurt_timer - dt).max(0.0);
            mob.attack_cooldown = (mob.attack_cooldown - dt).max(0.0);

            let to_player = target - mob.pos;
            let dist = to_player.length();
            let aggro = (mob.kind.is_hostile() || mob.provoked) && dist < 16.0;

            let move_vec = if aggro {
                let dir2 = vec2(to_player.x, to_player.z).normalize_or_zero();
                mob.yaw = dir2.y.atan2(dir2.x);
                match mob.kind {
                    MobKind::Blastling => {
                        if dist < 2.6 {
                            mob.fuse_timer += dt;
                            if mob.fuse_timer >= 1.5 {
                                blasts.push(mob.pos + vec3(0.0, 0.5, 0.0));
                                mob.health = 0;
                                mob.exploded = true;
                            }
                            Vec2::ZERO
                        } else {
                            mob.fuse_timer = (mob.fuse_timer - dt).max(0.0);
                            dir2 * mob.kind.move_speed()
                        }
                    }
                    MobKind::Skeleton => {
                        if dist < 12.0 && mob.attack_cooldown <= 0.0 {
                            mob.attack_cooldown = 2.2;
                            let from = mob.pos + vec3(0.0, 1.5, 0.0);
                            let to = target + vec3(0.0, 1.2, 0.0);
                            let flat = vec2(to.x - from.x, to.z - from.z).length();
                            let aim = (to - from + vec3(0.0, flat * 0.06, 0.0)).normalize_or_zero();
                            self.arrows.push(Arrow {
                                pos: from + aim * 0.6,
                                vel: aim * 18.0,
                                age: 0.0,
                            });
                        }
                        if dist > 7.0 {
                            dir2 * mob.kind.move_speed()
                        } else if dist < 4.0 {
                            -dir2 * 1.5
                        } else {
                            Vec2::ZERO
                        }
                    }
                    MobKind::Zombie | MobKind::AshGhoul => {
                        if dist < 1.4 && (to_player.y).abs() < 1.8 && mob.attack_cooldown <= 0.0 {
                            mob.attack_cooldown = 1.0;
                            let dmg = if mob.kind == MobKind::AshGhoul { 5 } else { 3 };
                            if player.apply_damage(dmg) {
                                ev.player_hurt = true;
                                player.knockback(to_player, 5.0);
                            }
                        }
                        dir2 * mob.kind.move_speed()
                    }
                    // Provoked passive animals flee.
                    _ => -dir2 * mob.kind.move_speed() * 1.6,
                }
            } else {
                mob.fuse_timer = (mob.fuse_timer - dt).max(0.0);
                mob.ai_timer -= dt;
                if mob.ai_timer <= 0.0 {
                    mob.ai_timer = rand::gen_range(1.5, 4.5);
                    if rand::gen_range(0, 3) == 0 {
                        mob.wander_dir = Vec2::ZERO;
                    } else {
                        mob.yaw = rand::gen_range(0.0, std::f32::consts::TAU);
                        mob.wander_dir =
                            vec2(mob.yaw.cos(), mob.yaw.sin()) * mob.kind.move_speed() * 0.6;
                    }
                }
                mob.wander_dir
            };

            // Physics
            mob.knockback *= (-6.0 * dt).exp();
            mob.vel.x = move_vec.x + mob.knockback.x;
            mob.vel.z = move_vec.y + mob.knockback.y;
            let in_fluid = world
                .get_block(
                    mob.pos.x.floor() as i32,
                    (mob.pos.y + 0.4).floor() as i32,
                    mob.pos.z.floor() as i32,
                )
                .is_fluid();
            if in_fluid {
                mob.vel.y = (mob.vel.y + 14.0 * dt).min(2.0);
            } else {
                mob.vel.y = (mob.vel.y - 28.0 * dt).max(-40.0);
            }

            let mut bumped = false;
            mob.pos.x += mob.vel.x * dt;
            if mob.collides(world) {
                mob.pos.x -= mob.vel.x * dt;
                bumped = true;
            }
            mob.pos.z += mob.vel.z * dt;
            if mob.collides(world) {
                mob.pos.z -= mob.vel.z * dt;
                bumped = true;
            }
            if bumped && mob.on_ground {
                mob.vel.y = 8.4;
                mob.on_ground = false;
            }
            let prev_y = mob.pos.y;
            mob.pos.y += mob.vel.y * dt;
            if mob.collides(world) {
                if mob.vel.y < 0.0 {
                    mob.on_ground = true;
                }
                mob.pos.y = prev_y;
                mob.vel.y = 0.0;
            } else {
                mob.on_ground = false;
            }

            // Undead burn under open sky during the day.
            if daylight && matches!(mob.kind, MobKind::Zombie | MobKind::Skeleton) {
                let sky = world.get_sky_light(
                    mob.pos.x.floor() as i32,
                    (mob.pos.y + 1.5).floor() as i32,
                    mob.pos.z.floor() as i32,
                );
                if sky >= 15 && mob.hurt_timer <= 0.0 {
                    mob.health -= 1;
                    mob.hurt_timer = 0.5;
                }
            }
            if mob.pos.y < -10.0 {
                mob.health = 0;
                mob.exploded = true; // no loot from the void
            }
        }

        for center in blasts {
            let (centres, spilled) = world.explode(
                (
                    center.x.floor() as i32,
                    center.y.floor() as i32,
                    center.z.floor() as i32,
                ),
                2,
            );
            ev.explosions += 1;
            ev.spilled.extend(spilled);
            ev.player_hurt |= blast_damage(player, &centres, 5.0, 2.5);
        }

        // Loot & despawn
        let mut i = 0;
        while i < self.mobs.len() {
            let too_far = (self.mobs[i].pos - player.pos).length() > 64.0;
            if self.mobs[i].health <= 0 {
                if !self.mobs[i].exploded {
                    if let Some((item, count)) = self.mobs[i].kind.drop_loot() {
                        player.add_item(item, count);
                    }
                }
                self.mobs.swap_remove(i);
            } else if too_far {
                self.mobs.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // Arrows
        let mut a = 0;
        while a < self.arrows.len() {
            let arrow = &mut self.arrows[a];
            arrow.age += dt;
            arrow.vel.y -= 9.0 * dt;
            arrow.pos += arrow.vel * dt;
            let ap = arrow.pos;
            let hit_block = world
                .get_block(
                    ap.x.floor() as i32,
                    ap.y.floor() as i32,
                    ap.z.floor() as i32,
                )
                .is_solid();
            let hit_player = (ap.x - player.pos.x).abs() < 0.45
                && (ap.z - player.pos.z).abs() < 0.45
                && ap.y >= player.pos.y
                && ap.y <= player.pos.y + 1.8;
            if hit_player {
                let v = arrow.vel;
                if player.apply_damage(3) {
                    ev.player_hurt = true;
                    player.knockback(v, 3.0);
                }
                self.arrows.swap_remove(a);
            } else if hit_block || arrow.age > 5.0 {
                self.arrows.swap_remove(a);
            } else {
                a += 1;
            }
        }
        ev
    }

    /// Melee hit along the look ray. Returns true when a mob was struck.
    pub fn try_attack(
        &mut self,
        eye_pos: Vec3,
        look_dir: Vec3,
        damage: i32,
        max_dist: f32,
    ) -> bool {
        let mut best: Option<(usize, f32)> = None;
        for (idx, mob) in self.mobs.iter().enumerate() {
            let center = mob.pos + vec3(0.0, mob.kind.height() * 0.5, 0.0);
            let to_mob = center - eye_pos;
            let proj = to_mob.dot(look_dir);
            if proj > 0.0 && proj < best.map(|b| b.1).unwrap_or(max_dist) {
                let perp_sq = (to_mob - look_dir * proj).length_squared();
                let hit_r = mob.kind.radius() + 0.35;
                if perp_sq <= hit_r * hit_r {
                    best = Some((idx, proj));
                }
            }
        }
        let Some((idx, _)) = best else { return false };
        let mob = &mut self.mobs[idx];
        if mob.hurt_timer > 0.25 {
            return true; // still in the hit flash; swing connects but deals nothing
        }
        mob.health -= damage;
        mob.hurt_timer = 0.4;
        mob.knockback = vec2(look_dir.x, look_dir.z).normalize_or_zero() * 7.0;
        mob.vel.y = 5.0;
        mob.provoked = true;
        mob.fuse_timer = 0.0;
        if mob.kind == MobKind::AshGhoul {
            for m in self.mobs.iter_mut().filter(|m| m.kind == MobKind::AshGhoul) {
                m.provoked = true;
            }
        }
        true
    }

    /// Distance along the look ray to the nearest mob, for deciding whether a click hits a
    /// mob or the block behind it.
    pub fn nearest_hit_distance(
        &self,
        eye_pos: Vec3,
        look_dir: Vec3,
        max_dist: f32,
    ) -> Option<f32> {
        self.mobs
            .iter()
            .filter_map(|mob| {
                let center = mob.pos + vec3(0.0, mob.kind.height() * 0.5, 0.0);
                let to_mob = center - eye_pos;
                let proj = to_mob.dot(look_dir);
                let r = mob.kind.radius() + 0.35;
                (proj > 0.0
                    && proj < max_dist
                    && (to_mob - look_dir * proj).length_squared() <= r * r)
                    .then_some(proj)
            })
            .fold(None, |acc: Option<f32>, d| {
                Some(acc.map_or(d, |a| a.min(d)))
            })
    }

    fn try_spawn_near_player(&mut self, world: &World, ppos: Vec3, is_night: bool) {
        let angle = rand::gen_range(0.0, std::f32::consts::TAU);
        let dist = rand::gen_range(14.0, 30.0);
        let sx = (ppos.x + angle.cos() * dist).floor() as i32;
        let sz = (ppos.z + angle.sin() * dist).floor() as i32;
        if !world.is_loaded(sx, sz) {
            return;
        }

        let hostiles = self
            .mobs
            .iter()
            .filter(|m| m.kind.is_hostile() || m.kind == MobKind::AshGhoul)
            .count();
        let passives = self.mobs.len() - hostiles;

        // Pick a random standable spot in the column (not always the surface, so caves spawn too).
        let mut spots = Vec::new();
        for sy in 2..60 {
            let ground = world.get_block(sx, sy, sz);
            if ground.is_solid()
                && world.get_block(sx, sy + 1, sz) == Block::Air
                && world.get_block(sx, sy + 2, sz) == Block::Air
            {
                spots.push((sy, ground));
            }
        }
        if spots.is_empty() {
            return;
        }
        let (sy, ground) = spots[rand::gen_range(0, spots.len())];
        let light = world.get_light(sx, sy + 1, sz);

        let kind = match world.dimension {
            Dimension::Underworld => {
                if hostiles >= 10 || ground != Block::Cinderrock {
                    return;
                }
                MobKind::AshGhoul
            }
            Dimension::Overworld => {
                if light <= 7 {
                    if hostiles >= 12 {
                        return;
                    }
                    match rand::gen_range(0, 3) {
                        0 => MobKind::Zombie,
                        1 => MobKind::Skeleton,
                        _ => MobKind::Blastling,
                    }
                } else if ground == Block::Grass && !is_night && passives < 10 {
                    if rand::gen_range(0, 2) == 0 {
                        MobKind::Pig
                    } else {
                        MobKind::Sheep
                    }
                } else {
                    return;
                }
            }
        };
        let pos = vec3(sx as f32 + 0.5, (sy + 1) as f32, sz as f32 + 0.5);
        // Spawn small groups of animals.
        let group = if matches!(kind, MobKind::Pig | MobKind::Sheep) {
            rand::gen_range(1, 4)
        } else {
            1
        };
        for g in 0..group {
            self.mobs
                .push(Mob::new(kind, pos + vec3(g as f32 * 0.3, 0.0, 0.0)));
        }
    }
}

/// Damages the player from explosion centres. Returns true if the player was hurt.
pub fn blast_damage(player: &mut Player, centres: &[Vec3], range: f32, scale: f32) -> bool {
    let mut hurt = false;
    for &c in centres {
        let d = (player.pos + vec3(0.0, 0.9, 0.0) - c).length();
        if d < range {
            player.hurt_cooldown = 0.0;
            let dmg = ((range - d) * scale).ceil() as i32;
            if player.apply_damage(dmg) {
                player.knockback(player.pos - c, (range - d) * 2.0);
                hurt = true;
            }
        }
    }
    hurt
}
