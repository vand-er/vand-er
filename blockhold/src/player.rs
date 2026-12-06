//! Player physics (AABB collision, swimming, fall/lava damage), inventory, armor and furnace.

use crate::item::{Block, Item, ItemStack};
use crate::world::World;
use macroquad::prelude::*;

pub const GRAVITY: f32 = 28.0;
pub const JUMP_VELOCITY: f32 = 8.8;
pub const PLAYER_HEIGHT: f32 = 1.75;
pub const PLAYER_EYE_HEIGHT: f32 = 1.62;
pub const PLAYER_RADIUS: f32 = 0.3;
pub const MAX_HEALTH: i32 = 20;
const MOUSE_SENSITIVITY: f32 = 0.0028;

pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub health: i32,
    pub fall_distance: f32,
    pub lava_tick: f32,
    pub hurt_cooldown: f32,
    pub hurt_flash: f32,
    pub selected_slot: usize,
    /// 0..9 hotbar, 9..36 main inventory.
    pub inventory: [Option<ItemStack>; 36],
    /// Helmet, chestplate, leggings, boots.
    pub armor: [Option<ItemStack>; 4],
    pub crafting_grid: [Option<ItemStack>; 9],
    pub furnace_input: Option<ItemStack>,
    pub furnace_fuel: Option<ItemStack>,
    pub furnace_output: Option<ItemStack>,
    pub furnace_burn_remaining: f32,
    pub furnace_burn_total: f32,
    pub furnace_cook_progress: f32,
    pub portal_timer: f32,
    pub spawn_point: Vec3,
    pub deaths: u32,
}

impl Player {
    pub fn new(pos: Vec3) -> Self {
        let mut inventory = [None; 36];
        inventory[0] = Some(ItemStack::new(Item::Block(Block::Log), 8));
        inventory[1] = Some(ItemStack::new(Item::Block(Block::Torch), 8));
        Self {
            pos,
            vel: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: false,
            health: MAX_HEALTH,
            fall_distance: 0.0,
            lava_tick: 0.0,
            hurt_cooldown: 0.0,
            hurt_flash: 0.0,
            selected_slot: 0,
            inventory,
            armor: [None; 4],
            crafting_grid: [None; 9],
            furnace_input: None,
            furnace_fuel: None,
            furnace_output: None,
            furnace_burn_remaining: 0.0,
            furnace_burn_total: 0.0,
            furnace_cook_progress: 0.0,
            portal_timer: 0.0,
            spawn_point: pos,
            deaths: 0,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.pos + vec3(0.0, PLAYER_EYE_HEIGHT, 0.0)
    }

    pub fn forward(&self) -> Vec3 {
        vec3(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    pub fn held(&self) -> Option<ItemStack> {
        self.inventory[self.selected_slot]
    }

    /// Adds items to the inventory; returns how many did not fit.
    pub fn add_item(&mut self, item: Item, mut amount: u8) -> u8 {
        let max_s = item.max_stack();
        if max_s > 1 {
            for slot in self.inventory.iter_mut().flatten() {
                if slot.item == item && slot.count < max_s {
                    let add = (max_s - slot.count).min(amount);
                    slot.count += add;
                    amount -= add;
                    if amount == 0 {
                        return 0;
                    }
                }
            }
        }
        for slot in self.inventory.iter_mut() {
            if slot.is_none() {
                let put = amount.min(max_s);
                *slot = Some(ItemStack::new(item, put));
                amount -= put;
                if amount == 0 {
                    return 0;
                }
            }
        }
        amount
    }

    /// Puts a whole stack back (keeps durability).
    pub fn add_stack(&mut self, stack: ItemStack) {
        if stack.item.max_stack() == 1 {
            if let Some(slot) = self.inventory.iter_mut().find(|s| s.is_none()) {
                *slot = Some(stack);
            }
        } else {
            self.add_item(stack.item, stack.count);
        }
    }

    pub fn consume_held(&mut self) {
        if let Some(mut s) = self.inventory[self.selected_slot] {
            s.count -= 1;
            self.inventory[self.selected_slot] = if s.count == 0 { None } else { Some(s) };
        }
    }

    pub fn damage_held_item(&mut self) {
        if let Some(mut stack) = self.inventory[self.selected_slot] {
            if stack.durability > 0 {
                stack.durability -= 1;
                self.inventory[self.selected_slot] = if stack.durability == 0 {
                    None
                } else {
                    Some(stack)
                };
            }
        }
    }

    pub fn armor_defense(&self) -> i32 {
        let mut total = 0;
        for (idx, piece) in self.armor.iter().enumerate() {
            if let Some(ItemStack {
                item: Item::Armor(slot, tier),
                ..
            }) = piece
            {
                if *slot as usize == idx {
                    total += slot.defense_points(*tier);
                }
            }
        }
        total.min(20)
    }

    /// Applies damage after armor (4% per armor point, up to 80%) and wears armor down.
    /// Returns true when damage was actually taken (not in the post-hit grace period).
    pub fn apply_damage(&mut self, raw_damage: i32) -> bool {
        if self.hurt_cooldown > 0.0 || raw_damage <= 0 {
            return false;
        }
        let def = self.armor_defense();
        let reduced = ((raw_damage as f32) * (1.0 - def as f32 * 0.04)).ceil() as i32;
        self.health = (self.health - reduced.max(1)).max(0);
        self.hurt_cooldown = 0.5;
        self.hurt_flash = 0.3;
        for piece in self.armor.iter_mut() {
            if let Some(mut st) = *piece {
                st.durability = st.durability.saturating_sub(1);
                *piece = if st.durability == 0 { None } else { Some(st) };
            }
        }
        true
    }

    pub fn knockback(&mut self, dir: Vec3, strength: f32) {
        let flat = vec2(dir.x, dir.z).normalize_or_zero();
        self.vel += vec3(flat.x * strength, 4.0, flat.y * strength);
        self.on_ground = false;
    }

    pub fn respawn(&mut self) {
        // Hardcore-ish Alpha rules: you lose your inventory on death.
        self.inventory = [None; 36];
        self.armor = [None; 4];
        self.crafting_grid = [None; 9];
        self.health = MAX_HEALTH;
        self.pos = self.spawn_point;
        self.vel = Vec3::ZERO;
        self.fall_distance = 0.0;
        self.deaths += 1;
    }

    /// Mouse look, movement and physics. Returns true when the player has stood in a
    /// portal long enough to travel.
    pub fn update(&mut self, dt: f32, world: &World) -> bool {
        self.hurt_cooldown = (self.hurt_cooldown - dt).max(0.0);
        self.hurt_flash = (self.hurt_flash - dt).max(0.0);

        let md = mouse_delta_position();
        let (dx_px, dy_px) = (md.x * screen_width() * 0.5, md.y * screen_height() * 0.5);
        self.yaw -= dx_px * MOUSE_SENSITIVITY;
        self.pitch = (self.pitch + dy_px * MOUSE_SENSITIVITY).clamp(-1.55, 1.55);

        let flat_forward = vec3(self.yaw.cos(), 0.0, self.yaw.sin());
        let right = vec3(-flat_forward.z, 0.0, flat_forward.x);

        let mut move_dir = Vec3::ZERO;
        if is_key_down(KeyCode::W) {
            move_dir += flat_forward;
        }
        if is_key_down(KeyCode::S) {
            move_dir -= flat_forward;
        }
        if is_key_down(KeyCode::D) {
            move_dir += right;
        }
        if is_key_down(KeyCode::A) {
            move_dir -= right;
        }

        let feet = world.get_block(
            self.pos.x.floor() as i32,
            (self.pos.y + 0.2).floor() as i32,
            self.pos.z.floor() as i32,
        );
        let body = world.get_block(
            self.pos.x.floor() as i32,
            (self.pos.y + 0.9).floor() as i32,
            self.pos.z.floor() as i32,
        );
        let in_water = feet == Block::Water || body == Block::Water;
        let in_lava = feet == Block::Lava || body == Block::Lava;

        if in_lava {
            self.lava_tick += dt;
            if self.lava_tick >= 0.5 {
                self.lava_tick = 0.0;
                self.hurt_cooldown = 0.0;
                self.apply_damage(4);
            }
        } else {
            self.lava_tick = 0.0;
        }

        let sneaking = is_key_down(KeyCode::LeftShift);
        let sprinting = is_key_down(KeyCode::LeftControl) && !sneaking;
        let speed = if in_lava {
            1.8
        } else if in_water {
            2.8
        } else if sneaking {
            1.6
        } else if sprinting {
            6.8
        } else {
            4.6
        };
        if move_dir.length_squared() > 0.0 {
            move_dir = move_dir.normalize() * speed;
        }

        // Horizontal velocity eases toward input so knockback carries a little.
        let blend = if self.on_ground || in_water || in_lava {
            1.0 - (-14.0 * dt).exp()
        } else {
            1.0 - (-3.0 * dt).exp()
        };
        self.vel.x += (move_dir.x - self.vel.x) * blend;
        self.vel.z += (move_dir.z - self.vel.z) * blend;

        if in_water || in_lava {
            self.fall_distance = 0.0;
            if is_key_down(KeyCode::Space) {
                self.vel.y = (self.vel.y + 18.0 * dt).min(3.6);
            } else {
                self.vel.y = (self.vel.y - GRAVITY * 0.25 * dt).max(-2.5);
            }
        } else {
            if is_key_down(KeyCode::Space) && self.on_ground {
                self.vel.y = JUMP_VELOCITY;
                self.on_ground = false;
            }
            self.vel.y = (self.vel.y - GRAVITY * dt).max(-50.0);
        }

        // Axis-separated collision, with sneak preventing walking off ledges.
        let old = self.pos;
        self.pos.x += self.vel.x * dt;
        if self.collides(world) || (sneaking && self.on_ground && !self.supported(world)) {
            self.pos.x = old.x;
            self.vel.x = 0.0;
        }
        self.pos.z += self.vel.z * dt;
        if self.collides(world) || (sneaking && self.on_ground && !self.supported(world)) {
            self.pos.z = old.z;
            self.vel.z = 0.0;
        }

        let prev_y = self.pos.y;
        self.pos.y += self.vel.y * dt;
        if self.collides(world) {
            if self.vel.y < 0.0 {
                self.on_ground = true;
                if self.fall_distance > 3.2 {
                    let dmg = (self.fall_distance - 3.0).floor() as i32;
                    self.hurt_cooldown = 0.0;
                    self.apply_damage(dmg);
                }
                self.fall_distance = 0.0;
                // Snap feet onto the top of the block we landed in.
                let snapped = self.pos.y.floor() + 1.0;
                self.pos.y = if snapped <= prev_y + 1e-3 {
                    snapped
                } else {
                    prev_y
                };
                if self.collides(world) {
                    self.pos.y = prev_y;
                }
            } else {
                self.pos.y = prev_y;
            }
            self.vel.y = 0.0;
        } else {
            self.on_ground = false;
            if self.pos.y < prev_y && !(in_water || in_lava) {
                self.fall_distance += prev_y - self.pos.y;
            }
        }

        if self.pos.y < -20.0 {
            self.hurt_cooldown = 0.0;
            self.apply_damage(4);
        }

        if body == Block::Portal || feet == Block::Portal {
            self.portal_timer += dt;
            if self.portal_timer >= 2.0 {
                self.portal_timer = 0.0;
                return true;
            }
        } else {
            self.portal_timer = 0.0;
        }
        false
    }

    fn supported(&self, world: &World) -> bool {
        let y = (self.pos.y - 0.05).floor() as i32;
        for (dx, dz) in [
            (-PLAYER_RADIUS, -PLAYER_RADIUS),
            (PLAYER_RADIUS, -PLAYER_RADIUS),
            (-PLAYER_RADIUS, PLAYER_RADIUS),
            (PLAYER_RADIUS, PLAYER_RADIUS),
        ] {
            if world
                .get_block(
                    (self.pos.x + dx).floor() as i32,
                    y,
                    (self.pos.z + dz).floor() as i32,
                )
                .is_solid()
            {
                return true;
            }
        }
        false
    }

    pub fn collides(&self, world: &World) -> bool {
        Self::aabb_hits(world, self.pos)
    }

    pub fn aabb_hits(world: &World, pos: Vec3) -> bool {
        let eps = 0.001;
        let min_x = (pos.x - PLAYER_RADIUS + eps).floor() as i32;
        let max_x = (pos.x + PLAYER_RADIUS - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + PLAYER_HEIGHT - eps).floor() as i32;
        let min_z = (pos.z - PLAYER_RADIUS + eps).floor() as i32;
        let max_z = (pos.z + PLAYER_RADIUS - eps).floor() as i32;
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                for z in min_z..=max_z {
                    if world.get_block(x, y, z).is_solid() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Whether a block placed at `b` would overlap the player.
    pub fn intersects_block(&self, b: [i32; 3]) -> bool {
        let (bx, by, bz) = (b[0] as f32, b[1] as f32, b[2] as f32);
        self.pos.x + PLAYER_RADIUS > bx
            && self.pos.x - PLAYER_RADIUS < bx + 1.0
            && self.pos.y + PLAYER_HEIGHT > by
            && self.pos.y < by + 1.0
            && self.pos.z + PLAYER_RADIUS > bz
            && self.pos.z - PLAYER_RADIUS < bz + 1.0
    }
}
