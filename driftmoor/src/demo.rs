//! Scripted demo scenes for trailers and store-page screenshots.
//!
//! `DRIFTMOOR_DEMO=<scene> driftmoor` logs in a throwaway character, stages the scene
//! (see `SCENES`), then plays it in real time while a timeline drives the player and
//! the camera. It prints `DEMO-START` when the scene's clock starts (after a short
//! warm-up), so a screen recorder can start in sync, and exits after the scene.
//!
//! * `DRIFTMOOR_DEMO_SECS=8` how long the scene runs (default 8 s).
//! * `DRIFTMOOR_DEMO_SHOTS=2.5,4` also saves `<scene>-2.5.png`... at those times.
//! * `DRIFTMOOR_DEMO_OUT=<dir>` where the shots and the throwaway save go (default `.`).
//! * `DRIFTMOOR_DEMO_ZOOM=0.7` scales the scene's camera distances (smaller = closer).
//! * `DRIFTMOOR_DEMO_AT=x,y` (chop) the tile to look for a tree near.
//! * `DRIFTMOOR_DEMO_BOSS=<name>` (boss) which boss to fight (default Vyrnax).
//!
//! Nothing here runs unless `DRIFTMOOR_DEMO` is set.

use crate::GameState;
use crate::combat::NpcKind;
use crate::quests::{QuestId, QuestStatus};
use crate::types::{EquipSlot, ItemId, ItemStack, SidebarTab, Skill, TilePos};
use crate::world::ObjectKind;
use macroquad::prelude::*;

/// The scenes `DRIFTMOOR_DEMO` accepts.
pub const SCENES: &[&str] = &["town", "explore", "chop", "fish", "mine", "combat", "quest", "boss", "map"];

/// Seconds the scene runs before its clock starts (the world settles, bots spread out).
const WARMUP: f64 = 1.5;

pub struct Demo {
    scene: String,
    secs: f32,
    shots: Vec<f32>,
    out: std::path::PathBuf,
    /// When the scene was staged (game time).
    staged_at: Option<f64>,
    started: bool,
    /// Scene-specific memory: the object or NPC being worked on.
    target: Option<usize>,
    /// For the camera: where the scene's moves start from.
    base_yaw: f32,
    /// `DRIFTMOOR_DEMO_ZOOM`: scales every camera distance (0.7 = closer).
    zoom: f32,
}

impl Demo {
    pub fn from_env() -> Option<Self> {
        let scene = std::env::var("DRIFTMOOR_DEMO").ok()?;
        if !SCENES.contains(&scene.as_str()) {
            eprintln!("DRIFTMOOR_DEMO: unknown scene {scene:?}; one of {}", SCENES.join(", "));
            std::process::exit(2);
        }
        let secs = std::env::var("DRIFTMOOR_DEMO_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(8.0);
        let shots = std::env::var("DRIFTMOOR_DEMO_SHOTS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        let out = std::path::PathBuf::from(std::env::var_os("DRIFTMOOR_DEMO_OUT").unwrap_or_else(|| ".".into()));
        std::fs::create_dir_all(&out).ok()?;
        // The demo character lives with the shots, never with the player's saves.
        let data = out.join("demo-data");
        let _ = std::fs::remove_dir_all(&data);
        // SAFETY: called once at startup, before the game starts any threads of its own.
        unsafe { std::env::set_var("DRIFTMOOR_DATA_DIR", &data) };
        let zoom = std::env::var("DRIFTMOOR_DEMO_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        Some(Self { scene, secs, shots, out, staged_at: None, started: false, target: None, base_yaw: 0.0, zoom })
    }

    /// Seconds on the scene's clock (negative during the warm-up).
    fn clock(&self) -> f32 {
        self.staged_at.map(|s| (get_time() - s - WARMUP) as f32).unwrap_or(-1.0)
    }

    /// Called at the start of every in-game frame.
    pub fn before_frame(&mut self, g: &mut GameState) {
        if self.staged_at.is_none() {
            self.stage(g);
            self.staged_at = Some(get_time());
        }
        let t = self.clock();
        if t >= 0.0 && !self.started {
            self.started = true;
            println!("DEMO-START");
            use std::io::Write;
            let _ = std::io::stdout().flush();
        }
        // Nobody dies in a demo, and the guide never pops up.
        let max_hp = g.skills.get_level(Skill::Hitpoints);
        g.player_hp = g.player_hp.max(max_hp * 2 / 3);
        g.help.guide_page = None;
        g.run_energy = 100.0;
        self.script(g, t);
    }

    /// Called after the frame is drawn: saves shots and ends the demo.
    pub fn after_frame(&mut self) {
        let t = self.clock();
        if let Some(i) = self.shots.iter().position(|&s| t >= s) {
            let at = self.shots.remove(i);
            let file = self.out.join(format!("{}-{at}.png", self.scene));
            get_screen_data().export_png(&file.to_string_lossy());
        }
        if t >= self.secs && self.shots.is_empty() {
            println!("DEMO-END");
            std::process::exit(0);
        }
    }

    /// The nearest walkable tile to `p` (searching outwards).
    fn walkable_near(g: &GameState, p: TilePos) -> TilePos {
        (0..12)
            .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| TilePos::new(p.x + dx, p.y + dy))))
            .find(|t| g.world.is_tile_walkable(*t))
            .unwrap_or(p)
    }

    /// The object of a kind nearest to `near`, and a walkable tile beside it.
    fn object_near(g: &GameState, near: TilePos, want: impl Fn(ObjectKind) -> bool) -> Option<(usize, TilePos)> {
        g.world
            .objects
            .iter()
            .filter(|o| want(o.kind) && o.depleted_ticks == 0)
            .min_by_key(|o| o.pos.manhattan_distance(near))
            .map(|o| (o.id, o.pos))
    }

    fn label_pos(g: &GameState, name: &str) -> TilePos {
        g.world.labels.iter().find(|l| l.name == name).map(|l| l.pos).unwrap_or(crate::legacy::legacy(34, 107))
    }

    /// Points the camera from the side of the line from `from` to `to`.
    fn face(g: &mut GameState, from: TilePos, to: TilePos, offset: f32) {
        let d = (to.x - from.x, to.y - from.y);
        if d != (0, 0) {
            g.cam_yaw = (d.0 as f32).atan2(-(d.1 as f32)) + offset;
        }
    }

    /// A seasoned character with a mix of levels, gear and a quest under way.
    fn character(g: &mut GameState) {
        for (skill, lvl) in [
            (Skill::Attack, 42),
            (Skill::Strength, 45),
            (Skill::Defence, 38),
            (Skill::Hitpoints, 44),
            (Skill::Ranged, 30),
            (Skill::Magic, 33),
            (Skill::Prayer, 31),
            (Skill::Woodcutting, 47),
            (Skill::Fishing, 41),
            (Skill::Mining, 39),
            (Skill::Cooking, 36),
            (Skill::Smithing, 29),
            (Skill::Firemaking, 34),
            (Skill::Crafting, 22),
            (Skill::Fletching, 25),
            (Skill::Agility, 21),
            (Skill::Thieving, 19),
        ] {
            let need = crate::types::SkillSet::xp_for_level(lvl);
            let have = g.skills.get_xp(skill);
            if need > have {
                g.skills.add_xp(skill, need - have + 140);
            }
        }
        g.announce_level_ups();
        g.chat_log.retain(|m| !m.text.starts_with("Congratulations"));
        g.player_firework_ticks = 0;
        g.player_hp = g.skills.get_level(Skill::Hitpoints);
        g.prayer_points = g.skills.get_level(Skill::Prayer) as f32;
        for (slot, id) in [
            (EquipSlot::Weapon, ItemId::SteelScimitar),
            (EquipSlot::Head, ItemId::IronFullHelm),
            (EquipSlot::Body, ItemId::IronPlatebody),
            (EquipSlot::Legs, ItemId::IronPlatelegs),
            (EquipSlot::Shield, ItemId::WoodenShield),
        ] {
            g.equipment.worn.insert(slot, ItemStack { id, amount: 1 });
        }
        for (id, n) in [(ItemId::Shrimps, 4), (ItemId::Coins, 18_450), (ItemId::Egg, 1), (ItemId::BucketOfMilk, 1)] {
            g.inventory.add_or_overflow(id, n);
        }
        g.quests.harvest_feast = QuestStatus::InProgress;
        g.quests.wool_for_the_weaver = QuestStatus::Completed;
        g.quests.the_sealed_letter = QuestStatus::Completed;
        g.running = true;
        g.help.guide_page = None;
        g.help.guide_seen = true;
        g.chat_log.clear();
        g.log_game("Welcome to Driftmoor.");
        // A little of the bots' usual public chatter (their own lines, see bots.rs).
        let names: Vec<&'static str> = g.bots.iter().map(|b| b.name).collect();
        for (i, text) in [(1, "selling cowhides 100gp ea!"), (4, "anyone got food?"), (2, "selling willow logs 35gp ea"), (5, "buying wyrm bones 10k")] {
            if let Some(name) = names.get(i) {
                g.chat_log.push(crate::types::ChatMessage { sender: Some(name.to_string()), text: text.to_string(), is_trade: false, is_game: false });
            }
        }
    }

    /// Brings `n` bots to tiles around `at`, some with something to say.
    fn gather_bots(g: &mut GameState, at: TilePos, n: usize, lines: &[&str]) {
        let spots = [(3, 2), (-3, 3), (5, -2), (-4, -3), (1, 5), (6, 4), (-6, 1), (2, -5), (-2, 6), (7, -1)];
        for i in 0..n.min(g.bots.len()).min(spots.len()) {
            let p = Self::walkable_near(g, TilePos::new(at.x + spots[i].0, at.y + spots[i].1));
            let b = &mut g.bots[i];
            b.pos = p;
            b.prev_pos = p;
            b.path.clear();
            b.overhead_text = lines.get(i).map(|l| (l.to_string(), 12));
        }
    }

    fn stage(&mut self, g: &mut GameState) {
        Self::character(g);
        g.ui.active_tab = SidebarTab::Inventory;
        g.cam_pitch = 0.72;
        let zoom = self.zoom;
        let set_dist = |g: &mut GameState, d: f32| {
            g.cam_dist = d * zoom;
            g.cam_dist_target = d * zoom;
        };
        match self.scene.as_str() {
            "town" => {
                // Millbrook's courtyard, with the town's bots about.
                let at = Self::walkable_near(g, TilePos::new(848, 619));
                g.teleport_player(at);
                Self::gather_bots(g, at, 9, &["selling cowhides 100gp ea!", "", "str lvls?", "", "bank sale!", "", "almost next lvl!", "", "free armour trimming!!"]);
                g.ui.active_tab = SidebarTab::Skills;
                set_dist(g, 13.0);
                g.cam_pitch = 0.78;
                g.cam_yaw = 3.75;
                g.running = false;
            }
            "explore" => {
                // Down the river past Yarrowfort to where it meets the sea.
                let from = Self::walkable_near(g, TilePos::new(343, 672));
                g.teleport_player(from);
                let to = Self::walkable_near(g, TilePos::new(356, 694));
                g.player_path = g.world.find_path(from, to, false);
                set_dist(g, 10.0);
                g.cam_pitch = 0.55;
                g.cam_yaw = 1.0;
            }
            "chop" | "fish" | "mine" => {
                let (near, want): (TilePos, fn(ObjectKind) -> bool) = match self.scene.as_str() {
                    "chop" => (std::env::var("DRIFTMOOR_DEMO_AT").ok().and_then(|v| { let (x, y) = v.split_once(',')?; Some(TilePos::new(x.parse().ok()?, y.parse().ok()?)) }).unwrap_or(TilePos::new(745, 598)), |k| matches!(k, ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree)),
                    "fish" => (TilePos::new(866, 612), |k| k == ObjectKind::FishingSpotNet),
                    _ => (Self::label_pos(g, "Rimwick mine"), |k| matches!(k, ObjectKind::CopperRock | ObjectKind::TinRock | ObjectKind::IronRock)),
                };
                if let Some((id, pos)) = Self::object_near(g, near, want) {
                    let stand = [(-1, 0), (0, 1), (1, 0), (0, -1)]
                        .iter()
                        .map(|(dx, dy)| TilePos::new(pos.x + dx, pos.y + dy))
                        .find(|p| g.world.is_tile_walkable(*p))
                        .unwrap_or(pos);
                    // Start a couple of steps away so the clip opens with the walk up.
                    let start = Self::walkable_near(g, TilePos::new(stand.x + (stand.x - pos.x) * 3, stand.y + (stand.y - pos.y) * 3));
                    g.teleport_player(start);
                    self.target = Some(id);
                    Self::face(g, stand, pos, 0.6);
                }
                if self.scene == "chop" {
                    g.inventory.add_or_overflow(ItemId::BronzeAxe, 1);
                } else if self.scene == "fish" {
                    g.inventory.add_or_overflow(ItemId::SmallFishingNet, 1);
                } else {
                    g.inventory.add_or_overflow(ItemId::BronzePickaxe, 1);
                }
                g.ui.active_tab = SidebarTab::Skills;
                set_dist(g, 9.0);
                g.cam_pitch = if self.scene == "chop" { 0.42 } else { 0.62 };
            }
            "combat" => {
                let fields = Self::label_pos(g, "Goblin fields");
                let near = g
                    .npcs
                    .iter()
                    .filter(|n| n.kind == NpcKind::Goblin && n.is_alive())
                    .min_by_key(|n| n.pos.manhattan_distance(fields))
                    .map(|n| (n.id, n.pos));
                if let Some((id, pos)) = near {
                    let start = Self::walkable_near(g, TilePos::new(pos.x - 3, pos.y + 1));
                    g.teleport_player(start);
                    self.target = Some(id);
                    g.cam_yaw = side_on_yaw((start.x - pos.x) as f32, (start.y - pos.y) as f32);
                }
                g.ui.active_tab = SidebarTab::Combat;
                set_dist(g, 9.5);
                g.cam_pitch = 0.66;
            }
            "quest" => {
                let at = Self::walkable_near(g, crate::legacy::legacy(34, 107));
                g.teleport_player(at);
                Self::gather_bots(g, at, 4, &[]);
                g.ui.active_tab = SidebarTab::Quests;
                g.quests.wool_for_the_weaver = QuestStatus::InProgress;
                g.quests.goblin_truce = QuestStatus::Completed;
                g.inventory.add_or_overflow(ItemId::Wool, 4);
                set_dist(g, 14.0);
                g.cam_yaw = 0.9;
            }
            "boss" => {
                g.skills.add_xp(Skill::Hitpoints, 300_000);
                g.skills.add_xp(Skill::Strength, 300_000);
                g.skills.add_xp(Skill::Attack, 300_000);
                g.announce_level_ups();
                g.chat_log.retain(|m| !m.text.starts_with("Congratulations"));
                g.player_firework_ticks = 0;
                g.player_hp = g.skills.get_level(Skill::Hitpoints);
                g.equipment.worn.insert(EquipSlot::Shield, ItemStack { id: ItemId::AntiDragonShield, amount: 1 });
                g.equipment.worn.insert(EquipSlot::Weapon, ItemStack { id: ItemId::StarmetalScimitar, amount: 1 });
                g.equipment.worn.insert(EquipSlot::Body, ItemStack { id: ItemId::StarmetalPlatebody, amount: 1 });
                g.equipment.worn.insert(EquipSlot::Legs, ItemStack { id: ItemId::StarmetalPlatelegs, amount: 1 });
                g.equipment.worn.insert(EquipSlot::Head, ItemStack { id: ItemId::StarmetalFullHelm, amount: 1 });
                g.quests.harvest_feast = QuestStatus::Completed;
                g.quests.wyrmbane = QuestStatus::InProgress;
                for (id, n) in [(ItemId::FireRune, 600), (ItemId::AirRune, 400), (ItemId::MindRune, 200)] {
                    g.inventory.add_or_overflow(id, n);
                }
                let want = std::env::var("DRIFTMOOR_DEMO_BOSS").unwrap_or_else(|_| "Vyrnax".into());
                if let Some(n) = g.npcs.iter().find(|n| n.kind.stats().name.eq_ignore_ascii_case(&want)) {
                    let (id, pos) = (n.id, n.pos);
                    let start = Self::walkable_near(g, TilePos::new(pos.x - 7, pos.y + 1));
                    g.teleport_player(start);
                    self.target = Some(id);
                    g.cam_yaw = side_on_yaw((start.x - pos.x) as f32, (start.y - pos.y) as f32);
                }
                g.ui.active_tab = SidebarTab::Equipment;
                set_dist(g, 12.5);
                g.cam_pitch = 0.5;
            }
            "map" => {
                let at = Self::walkable_near(g, Self::label_pos(g, "Millbrook"));
                g.teleport_player(at);
                g.ui.world_map = Some(crate::ui::WorldMapView { zoom: 1.0, center: vec2(700.0, 520.0), drag_from: None });
            }
            _ => {}
        }
        self.base_yaw = g.cam_yaw;
    }

    /// The scene's timeline: what the player and the camera do at time `t`.
    fn script(&mut self, g: &mut GameState, t: f32) {
        let ease = |a: f32, b: f32, t0: f32, t1: f32| {
            let k = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            a + (b - a) * (k * k * (3.0 - 2.0 * k))
        };
        let t = t.max(0.0);
        match self.scene.as_str() {
            "town" => {
                // A slow orbit while the camera pulls back over the courtyard.
                g.cam_yaw = self.base_yaw + ease(0.0, 0.7, 0.0, self.secs);
                g.cam_dist_target = ease(13.0, 20.0, 0.3, self.secs * 0.8) * self.zoom;
                if t > 0.3 && g.player_path.is_empty() && g.player_pos.y > 611 {
                    let to = Self::walkable_near(g, TilePos::new(843, 610));
                    g.player_path = g.world.find_path(g.player_pos, to, false);
                }
            }
            "explore" => {
                // As if middle-dragging: swing round and tilt up, and zoom out smoothly.
                g.cam_yaw = self.base_yaw + ease(0.0, 1.5, 0.0, self.secs);
                g.cam_pitch = ease(0.55, 0.95, 0.5, self.secs - 0.5);
                g.cam_dist_target = ease(10.0, 30.0, 0.5, self.secs - 1.0) * self.zoom;
            }
            "chop" | "fish" | "mine" => {
                g.cam_yaw = self.base_yaw + ease(0.0, 0.5, 0.0, self.secs);
                if let Some(id) = self.target {
                    // Keep at it (pick another tree/rock if this one runs out).
                    let busy = g.pending_interaction.is_some() || !g.player_path.is_empty();
                    if !busy || t < 0.05 {
                        let depleted = g.world.objects.iter().find(|o| o.id == id).map(|o| o.depleted_ticks > 0).unwrap_or(true);
                        let id = if depleted {
                            let kind = g.world.objects.iter().find(|o| o.id == id).map(|o| o.kind);
                            Self::object_near(g, g.player_pos, |k| Some(k) == kind).map(|o| o.0).unwrap_or(id)
                        } else {
                            id
                        };
                        self.target = Some(id);
                        g.execute_action(crate::ui::ContextAction::InteractObject(id));
                    }
                }
                // Keep the inventory from filling up mid-clip.
                if g.inventory.slots.iter().all(|s| s.is_some()) {
                    if let Some(i) = g.inventory.slots.iter().rposition(|s| s.is_some_and(|s| matches!(s.id, ItemId::Logs | ItemId::OakLogs | ItemId::WillowLogs | ItemId::RawShrimps | ItemId::CopperOre | ItemId::TinOre | ItemId::IronOre))) {
                        g.inventory.slots[i] = None;
                    }
                }
            }
            "combat" | "boss" => {
                let dist = if self.scene == "boss" { (12.5, 10.0) } else { (9.5, 7.5) };
                g.cam_dist_target = ease(dist.0, dist.1, 0.0, self.secs) * self.zoom;
                // Look at the fight side-on, turning smoothly as the foe moves.
                if let Some(n) = self.target.and_then(|id| g.npcs.iter().find(|n| n.id == id)) {
                    let (dx, dy) = ((g.player_pos.x - n.pos.x) as f32, (g.player_pos.y - n.pos.y) as f32);
                    if dx != 0.0 || dy != 0.0 {
                        let want = side_on_yaw(dx, dy);
                        let diff = (want - self.base_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                        self.base_yaw += diff * (1.0 - (-1.5 * get_frame_time()).exp());
                    }
                }
                g.cam_yaw = self.base_yaw;
                let alive = |g: &GameState, id: usize| g.npcs.iter().any(|n| n.id == id && n.is_alive());
                if self.scene == "boss" {
                    let boss = self.target.and_then(|id| g.npcs.iter_mut().find(|n| n.id == id));
                    if let Some(n) = boss {
                        n.target_player = true;
                        // It stops a few steps off (its body is huge), and the
                        // fight stays at spell range so both stay in view.
                        if n.pos.chebyshev_distance(g.player_pos) <= 4 {
                            n.frozen_ticks = n.frozen_ticks.max(3);
                        }
                        if g.attack_cooldown == 0 && t > 0.2 {
                            g.execute_action(crate::ui::ContextAction::CastFlameBolt);
                        }
                    }
                } else if let Some(id) = self.target {
                    if !alive(g, id) {
                        // On to the next goblin.
                        self.target = g
                            .npcs
                            .iter()
                            .filter(|n| n.kind == NpcKind::Goblin && n.is_alive() && n.id != id)
                            .min_by_key(|n| n.pos.manhattan_distance(g.player_pos))
                            .map(|n| n.id);
                    } else if g.pending_interaction.is_none() || t < 0.05 {
                        g.execute_action(crate::ui::ContextAction::AttackNpc(id));
                    }
                }
                if self.scene == "boss" {
                    // The dragon fights all the way through the clip.
                    if let Some(n) = self.target.and_then(|id| g.npcs.iter_mut().find(|n| n.id == id)) {
                        let max = n.kind.stats().max_hp;
                        n.current_hp = n.current_hp.max(max / 3);
                    }
                }
            }
            "quest" => {
                g.cam_yaw = self.base_yaw + 0.08 * t;
                let journal = if t < 0.8 {
                    None
                } else if t < self.secs * 0.55 {
                    Some(QuestId::HarvestFeast)
                } else {
                    Some(QuestId::WoolForTheWeaver)
                };
                g.ui.quest_journal = journal;
            }
            "map" => {
                if let Some(m) = &mut g.ui.world_map {
                    m.zoom = ease(1.0, 1.9, 1.0, self.secs);
                    m.center = vec2(ease(700.0, 840.0, 1.0, self.secs), ease(520.0, 600.0, 1.0, self.secs));
                }
            }
            _ => {}
        }
    }
}

/// Camera heading that shows a fight from the side (a little to the player's front),
/// given the offset from the foe to the player in tiles.
fn side_on_yaw(dx: f32, dy: f32) -> f32 {
    dy.atan2(dx) + std::f32::consts::FRAC_PI_2 + 0.35
}
