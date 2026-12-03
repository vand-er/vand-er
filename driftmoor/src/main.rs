// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod anim;
mod anim_tour;
mod audio;
mod banner_clash;
mod bots;
mod camera;
mod clues;
mod combat;
mod creative;
mod demo;
mod creature_models;
mod creatures;
mod legacy;
mod economy;
#[cfg(test)]
mod feature_tests;
mod frame;
mod icons;
mod item_models;
mod items;
mod keep;
mod landscape;
mod projectiles;
mod pvm;
mod quests;
mod random_events;
mod save;
mod help;
mod login;
mod spells;
mod skilling_expanded;
mod special_combat;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod inspect;
mod tour;
mod xp_drops;
mod trade;
mod types;
mod ui;
mod world;
mod worldgen;

use anim::Act;
use audio::SoundBank;
use banner_clash::{BannerClashMatch, CwTeam};
use bots::SimBot;
use clues::ClueState;
use combat::{Npc, NpcKind, calculate_melee_hit, calculate_npc_melee_hit};
use economy::{GeneralStore, TradingPost};
use items::{Equipment, Inventory};
use keep::KeepState;
use macroquad::prelude::*;
use projectiles::{Projectile, ProjectileKind};
use pvm::PvmState;
use quests::{QuestLog, QuestStatus};
use save::SaveData;
use std::collections::{HashSet, VecDeque};
use trade::TradeSession;
use types::{
    ChatMessage, CombatStyle, EquipSlot, HitSplat, ItemId, ItemStack, MAP_HEIGHT, MAP_WIDTH,
    Prayer, Skill, SkillSet, TICK_DURATION, TilePos,
};
use ui::{
    ContextAction, MenuOption, RightClickMenu, UiState, draw_hud_and_handle_ui, in_game_view,
};
use legacy::legacy;
use world::{TransportKind, ObjectKind, Terrain, World};

/// Seconds between autosaves.
#[cfg(not(target_arch = "wasm32"))]
const AUTOSAVE_SECS: f64 = 60.0;
/// In a browser, closing the tab gives the game no chance to save, so save more often.
#[cfg(target_arch = "wasm32")]
const AUTOSAVE_SECS: f64 = 15.0;

/// Ticks between spell casts.
const SPELL_ATTACK_SPEED: u8 = 5;

#[derive(Debug, Clone)]
enum PendingInteraction {
    Object(usize),
    AttackNpc(usize),
    AttackBot(usize),
    TradeBot(usize),
    TalkNpc(usize),
    TakeGroundItem(usize),
}

struct GameState {
    world: World,
    npcs: Vec<Npc>,
    bots: Vec<SimBot>,
    projectiles: Vec<Projectile>,
    clues: ClueState,
    pvm: PvmState,
    cw: BannerClashMatch,
    keep: KeepState,
    active_trade: Option<TradeSession>,
    player_pos: TilePos,
    player_prev_pos: TilePos,
    player_path: VecDeque<TilePos>,
    player_hp: u32,
    prayer_points: f32,
    run_energy: f32,
    running: bool,
    skills: SkillSet,
    inventory: Inventory,
    equipment: Equipment,
    bank: Vec<ItemStack>,
    /// The shop currently being browsed (a copy of `shops[shop_index]`, kept live).
    shop: GeneralStore,
    /// Every shop in the world; index 0 is Millbrook's general store.
    shops: Vec<GeneralStore>,
    shop_keepers: Vec<TilePos>,
    shop_index: usize,
    /// The transport stop the player last used (for the destination menu).
    travel_from: Option<usize>,
    market: TradingPost,
    active_prayers: HashSet<Prayer>,
    combat_style: CombatStyle,
    quests: QuestLog,
    attack_cooldown: u8,
    pending_interaction: Option<PendingInteraction>,
    player_hitsplats: Vec<HitSplat>,
    player_overhead: Option<(String, u8)>,
    player_firework_ticks: u8,
    chat_log: Vec<ChatMessage>,
    ui: UiState,
    cam_yaw: f32,
    cam_pitch: f32,
    cam_dist: f32,
    /// The distance the camera is easing toward (the wheel and +/- change this).
    cam_dist_target: f32,
    /// Where the mouse was last frame while the middle button drags the camera.
    cam_drag_from: Option<Vec2>,
    sfx: SoundBank,
    music_muted: bool,
    spec: special_combat::SpecialState,
    random_events: random_events::RandomEventManager,
    known_levels: std::collections::HashMap<Skill, u32>,
    /// NPC ids are never reused, so stale references can't retarget a new NPC.
    next_npc_id: usize,
    /// Where the bank/shop/Trading Post window was opened; walking away closes it.
    window_anchor: Option<TilePos>,
    /// Ticks until a laid box trap springs (None when no trap is set).
    laid_trap: Option<u8>,
    /// Ticks until the player has finished crossing an agility obstacle.
    agility_ticks: u8,
    /// Creative mode (`DRIFTMOOR_CREATIVE=1`): no-clip, no damage, teleporting.
    creative: bool,
    /// Creative mode: coordinates and names drawn over the world.
    creative_labels: bool,
    /// The character (save profile) being played.
    profile: String,
    /// False until a character has been picked, so the first login can reuse the world.
    session_started: bool,
    /// Getting-started guide, controls panel and area banner.
    help: help::HelpState,
    /// What the player is visibly doing (drives the animation).
    action: anim::ActionState,
    /// Game ticks since start (lets the renderer tell fresh hitsplats from old ones).
    tick_count: u64,
    /// "+25 Woodcutting XP" drops floating over the game view.
    xp_drops: xp_drops::XpDrops,
}

/// What a brand-new character carries: an OSRS-style starter kit and an empty bank.
fn starter_kit() -> (Inventory, Equipment, Vec<ItemStack>) {
    let mut inventory = Inventory::default();
    for (id, n) in [
        (ItemId::BronzeAxe, 1),
        (ItemId::BronzePickaxe, 1),
        (ItemId::SmallFishingNet, 1),
        (ItemId::Tinderbox, 1),
        (ItemId::Shortbow, 1),
        (ItemId::BronzeArrow, 30),
        (ItemId::AirRune, 30),
        (ItemId::MindRune, 15),
        (ItemId::WaterRune, 6),
        (ItemId::EarthRune, 4),
        (ItemId::Baguette, 2),
        (ItemId::Shrimps, 3),
        (ItemId::Coins, 25),
    ] {
        inventory.add_or_overflow(id, n);
    }
    let mut equipment = Equipment::default();
    for (slot, id) in [
        (EquipSlot::Weapon, ItemId::BronzeSword),
        (EquipSlot::Shield, ItemId::WoodenShield),
    ] {
        equipment.worn.insert(slot, ItemStack { id, amount: 1 });
    }
    (inventory, equipment, Vec::new())
}

impl GameState {
    async fn new() -> Self {
        let sfx = SoundBank::load().await;
        sfx.start_music();
        Self::with_sound(sfx)
    }

    /// A game with no window or audio, driven entirely through `execute_action` and
    /// `game_tick` (used by the feature tests).
    #[cfg(test)]
    fn new_headless() -> Self {
        Self::with_sound(SoundBank::silent())
    }

    fn with_sound(sfx: SoundBank) -> Self {
        let world = World::new();
        let world_shops = world.shops.clone();
        let mut npcs = Vec::new();
        let mut next_npc_id = 1;

        let spawns = [
            // Millbrook & Fenwick
            (NpcKind::Cook, legacy(21, 112)),
            (NpcKind::Guildmaster, legacy(33, 104)),
            (NpcKind::Pell, legacy(31, 105)),
            (NpcKind::Shopkeeper, legacy(36, 104)),
            (NpcKind::Banker, legacy(12, 122)),
            (NpcKind::Banker, legacy(16, 122)),
            (NpcKind::Man, legacy(34, 105)),
            (NpcKind::Woman, legacy(36, 109)),
            (NpcKind::Man, legacy(38, 103)),
            (NpcKind::Goblin, legacy(53, 105)),
            (NpcKind::Goblin, legacy(55, 109)),
            (NpcKind::Goblin, legacy(58, 106)),
            (NpcKind::Goblin, legacy(54, 112)),
            (NpcKind::Cow, legacy(62, 86)),
            (NpcKind::Cow, legacy(66, 88)),
            (NpcKind::Cow, legacy(71, 87)),
            (NpcKind::Cow, legacy(68, 93)),
            (NpcKind::Cow, legacy(61, 94)),
            (NpcKind::Chicken, legacy(51, 95)),
            (NpcKind::Chicken, legacy(53, 97)),
            (NpcKind::GiantFrog, legacy(31, 140)),
            (NpcKind::GiantFrog, legacy(35, 141)),
            // Raiders' Camp, Edgemere, Ashford Square & Trading Post
            (NpcKind::Orrin, legacy(35, 33)),
            (NpcKind::Raider, legacy(26, 58)),
            (NpcKind::Raider, legacy(30, 62)),
            (NpcKind::Raider, legacy(28, 63)),
            (NpcKind::Guard, legacy(82, 60)),
            (NpcKind::Guard, legacy(92, 62)),
            (NpcKind::Guard, legacy(96, 58)),
            (NpcKind::Banker, legacy(78, 55)),
            (NpcKind::Banker, legacy(82, 55)),
            (NpcKind::Banker, legacy(33, 30)),
            (NpcKind::MarketClerk, legacy(64, 39)),
            (NpcKind::MarketClerk, legacy(70, 39)),
            (NpcKind::DarkWizard, legacy(85, 74)),
            // Blightlands, Cinder Isle Lair, & Warlord's Keep
            (NpcKind::LesserDemon, legacy(62, 10)),
            (NpcKind::LesserDemon, legacy(72, 12)),
            (NpcKind::Vyrnax, legacy(95, 10)),
            (NpcKind::WarlordGrukk, legacy(118, 16)),
            // Crypt Lords Crypts & Ember Pits
            (NpcKind::Morvane, legacy(104, 122)),
            (NpcKind::Ulrich, legacy(108, 122)),
            (NpcKind::Kessa, legacy(112, 122)),
            (NpcKind::Brannoc, legacy(104, 127)),
            (NpcKind::Sylas, legacy(108, 127)),
            (NpcKind::Ezrin, legacy(112, 127)),
            (NpcKind::Corwin, legacy(16, 128)),
            (NpcKind::NightStalker, legacy(26, 140)),
            (NpcKind::Ada, legacy(55, 98)),
            (NpcKind::Sheep, legacy(57, 100)),
            (NpcKind::Sheep, legacy(59, 99)),
            (NpcKind::Sheep, legacy(58, 102)),
            (NpcKind::Sheep, legacy(55, 101)),
            (NpcKind::Tomas, legacy(88, 60)),
            (NpcKind::Elsie, legacy(36, 110)),
            (NpcKind::Aldwin, legacy(30, 104)),
            (NpcKind::Mirela, legacy(92, 64)),
            (NpcKind::Grubfoot, legacy(56, 108)),
        ];
        // Everyone the world generator placed: townsfolk, shopkeepers, monsters, bosses.
        let spawns = spawns.into_iter().chain(world.npc_spawns.iter().copied());
        for (kind, pos) in spawns {
            npcs.push(Npc::new(next_npc_id, kind, pos));
            next_npc_id += 1;
        }

        let (inventory, equipment, bank) = starter_kit();

        let chat_log = vec![
            ChatMessage {
                sender: None,
                text: "Welcome to Driftmoor.".to_string(),
                is_trade: false,
                is_game: true,
            },
            ChatMessage {
                sender: None,
                text: "Press F1 for help and controls. Right-click anything to see your options."
                    .to_string(),
                is_trade: false,
                is_game: true,
            },
        ];

        Self {
            world,
            npcs,
            bots: SimBot::spawn_mmo_population(),
            projectiles: Vec::new(),
            clues: ClueState::default(),
            pvm: PvmState::default(),
            cw: BannerClashMatch::default(),
            keep: KeepState::default(),
            active_trade: None,
            player_pos: legacy(34, 107),
            player_prev_pos: legacy(34, 107),
            player_path: VecDeque::new(),
            player_hp: 10,
            prayer_points: 1.0,
            run_energy: 100.0,
            running: true,
            skills: SkillSet::default(),
            inventory,
            equipment,
            bank,
            shop: GeneralStore::default(),
            shops: std::iter::once(GeneralStore::default()).chain(world_shops.iter().map(|s| s.store.clone())).collect(),
            shop_keepers: std::iter::once(legacy(36, 104)).chain(world_shops.iter().map(|s| s.keeper)).collect(),
            shop_index: 0,
            travel_from: None,
            market: TradingPost::default(),
            active_prayers: HashSet::new(),
            combat_style: CombatStyle::Aggressive,
            quests: QuestLog::default(),
            attack_cooldown: 0,
            pending_interaction: None,
            player_hitsplats: Vec::new(),
            player_overhead: None,
            player_firework_ticks: 0,
            chat_log,
            ui: UiState::default(),
            cam_yaw: 0.78,
            cam_pitch: 0.72,
            cam_dist: 20.0,
            cam_dist_target: 20.0,
            cam_drag_from: None,
            sfx,
            music_muted: false,
            spec: special_combat::SpecialState::default(),
            random_events: random_events::RandomEventManager::default(),
            next_npc_id: 1_000_000,
            window_anchor: None,
            laid_trap: None,
            agility_ticks: 0,
            creative: false,
            creative_labels: false,
            profile: "Player".to_string(),
            session_started: false,
            help: help::HelpState::default(),
            action: anim::ActionState::default(),
            tick_count: 0,
            xp_drops: xp_drops::XpDrops::default(),
            known_levels: Skill::ALL
                .iter()
                .map(|&s| (s, SkillSet::default().get_level(s)))
                .collect(),
        }
    }

    /// Everything that is kept between sessions.
    fn save_data(&self) -> SaveData {
        SaveData {
            player_name: self.profile.clone(),
            pos: self.player_pos,
            current_hp: self.player_hp,
            prayer_points: self.prayer_points,
            run_energy: self.run_energy,
            skills: self.skills.clone(),
            inventory: {
                // A box trap that is still laid out goes back in the pack.
                let mut inv = self.inventory.clone();
                if self.laid_trap.is_some() {
                    inv.add_or_overflow(ItemId::BoxTrap, 1);
                }
                inv
            },
            equipment: self.equipment.clone(),
            bank: self.bank.clone(),
            market: self.market.clone(),
            combat_style: self.combat_style,
            quests: self.quests.clone(),
            clues: self.clues.clone(),
            pvm: self.pvm.clone(),
            keep: self.keep.clone(),
            shop: self.shop.clone(),
            version: crate::save::SAVE_VERSION,
            shops: self.all_shops(),
            shop_index: self.shop_index,
            guide_seen: self.help.guide_seen,
        }
    }

    /// Writes the current character's save file.
    fn save_profile(&mut self) -> Result<(), String> {
        save::save_profile(&self.profile, &self.save_data())
    }

    /// Autosave: quiet unless it fails; skipped mid-trade (items are in escrow).
    fn autosave(&mut self) {
        if self.active_trade.is_none() {
            if let Err(e) = self.save_profile() {
                self.log_game(format!("Autosave failed: {}", e));
            }
        }
    }

    /// Replaces the character with a saved one.
    fn apply_save(&mut self, data: SaveData) {
        // Saves from the original small map: move the player to the same
        // spot in the continent (or home if it no longer exists).
        let pos = if data.version < 2 {
            crate::legacy::site_of(data.pos.x, data.pos.y)
                .map(|s| TilePos::new(data.pos.x + s.dx, data.pos.y + s.dy))
                .unwrap_or(legacy(34, 107))
        } else {
            data.pos
        };
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_path.clear();
        self.player_hp = data.current_hp;
        self.prayer_points = data.prayer_points;
        self.run_energy = data.run_energy;
        self.skills = data.skills;
        self.xp_drops.reset(&self.skills);
        self.inventory = data.inventory;
        self.equipment = data.equipment;
        self.bank = data.bank;
        self.market = data.market;
        self.combat_style = data.combat_style;
        self.quests = data.quests;
        self.clues = data.clues;
        // Clear out the current Ember Pits run before taking the saved one;
        // a saved run is resumed by rebuilding its wave.
        self.end_ember_pits();
        self.pvm = data.pvm;
        if self.pvm.ember_pit_wave > 0 {
            self.spawn_ember_wave();
        }
        self.keep = data.keep;
        self.shop = data.shop;
        if data.shops.len() == self.shops.len() {
            self.shops = data.shops;
            self.shop_index = data.shop_index.min(self.shops.len() - 1);
        } else {
            self.shop_index = 0;
        }
        // Ground items aren't saved; piles made after the save must go.
        self.world.ground_items.clear();
        self.laid_trap = None;
        self.agility_ticks = 0;
        // The loaded inventory replaces any escrowed trade items.
        self.active_trade = None;
        self.known_levels.clear();
        self.pending_interaction = None;
        self.active_prayers.clear();
        self.cw = BannerClashMatch::default();
        self.close_windows();
        self.ui.context_menu = None;
        self.help.guide_seen = data.guide_seen;
        self.help.guide_page = if data.guide_seen { None } else { Some(0) };
    }

    /// Starts playing a character: a fresh world, then the saved game if there is one
    /// (a new character starts with the guide open).
    fn start_session(&mut self, name: String, data: Option<SaveData>) {
        if self.session_started {
            let sfx = std::mem::replace(&mut self.sfx, SoundBank::silent());
            let muted = self.music_muted;
            let map_tex = self.ui.world_map_tex.take();
            let (creative, labels) = (self.creative, self.creative_labels);
            *self = GameState::with_sound(sfx);
            self.music_muted = muted;
            self.creative = creative;
            self.creative_labels = labels;
            self.ui.world_map_tex = map_tex;
        }
        self.session_started = true;
        self.profile = name;
        match data {
            Some(d) => self.apply_save(d),
            None => {
                self.help.guide_seen = false;
                self.help.guide_page = Some(0);
            }
        }
        self.log_game(format!("Welcome, {}.", self.profile));
    }

    fn log_game(&mut self, msg: impl Into<String>) {
        self.chat_log.push(ChatMessage {
            sender: None,
            text: msg.into(),
            is_trade: false,
            is_game: true,
        });
    }

    fn grant_xp(&mut self, skill: Skill, xp: u32) {
        self.skills.add_xp(skill, xp);
        self.announce_level_ups();
    }

    /// Announces any level gained since the last check, whatever granted the XP
    /// (combat, skilling modules, quests, slayer, lamps).
    fn announce_level_ups(&mut self) {
        for skill in Skill::ALL {
            let lvl = self.skills.get_level(skill);
            let known = self.known_levels.get(&skill).copied().unwrap_or(lvl);
            if lvl > known {
                self.player_firework_ticks = 6;
                self.sfx.play_sfx(&self.sfx.level_up);
                if skill == Skill::Hitpoints {
                    self.player_hp = (self.player_hp + (lvl - known)).min(lvl);
                }
                if skill == Skill::Prayer {
                    self.prayer_points = lvl as f32;
                }
                self.log_game(format!(
                    "Congratulations, you just advanced a {} level. Your {} level is now {}.",
                    skill.name(),
                    skill.name(),
                    lvl
                ));
            }
            self.known_levels.insert(skill, lvl);
        }
    }

    fn is_using_ranged(&self) -> bool {
        matches!(
            self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
            Some(ItemId::Shortbow)
        )
    }

    /// True when the player can hit a target at `target` from where they stand:
    /// in weapon range, and for ranged attacks with no wall in the way.
    fn in_attack_reach(&self, target: TilePos) -> bool {
        let range = if self.is_using_ranged() { 7 } else { 1 };
        let dist = self.player_pos.chebyshev_distance(target);
        dist <= range && (dist <= 1 || self.world.has_line_of_sight(self.player_pos, target))
    }

    /// Looses one arrow at `target`. Returns the damage, or None when the quiver is empty.
    fn fire_arrow(&mut self, target: TilePos) -> Option<u32> {
        let has_arrows = self
            .equipment
            .worn
            .get_mut(&EquipSlot::Ammo)
            .map(|a| {
                if a.amount >= 1 {
                    a.amount -= 1;
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if self
            .equipment
            .worn
            .get(&EquipSlot::Ammo)
            .is_some_and(|a| a.amount == 0)
        {
            self.equipment.worn.remove(&EquipSlot::Ammo);
        }
        if !has_arrows {
            self.log_game("There is no ammo left in your quiver.");
            return None;
        }
        self.projectiles.push(Projectile::new(
            ProjectileKind::Arrow,
            self.player_pos,
            target,
        ));
        let rng_lvl = self.skills.get_level(Skill::Ranged);
        let max_hit = (rng_lvl / 6 + 2).max(2);
        Some(macroquad::rand::gen_range(0, max_hit + 1))
    }

    /// Starts the swing (or bow draw) for an attack on whoever stands at `target`.
    fn play_attack(&mut self, ranged: bool, target: TilePos) {
        let act = if ranged {
            Act::Ranged
        } else {
            Act::Melee(anim::swing_for(self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id)))
        };
        self.action.play(act, Some(target), self.attack_cooldown.max(2));
    }

    /// Combat XP for a player hit: Ranged, or the melee skill the combat style trains.
    fn grant_combat_xp(&mut self, dmg: u32, ranged: bool) {
        if dmg == 0 {
            return;
        }
        if ranged {
            self.grant_xp(Skill::Ranged, dmg * 4);
        } else {
            match self.combat_style {
                CombatStyle::Accurate => self.grant_xp(Skill::Attack, dmg * 4),
                CombatStyle::Aggressive => self.grant_xp(Skill::Strength, dmg * 4),
                CombatStyle::Defensive => self.grant_xp(Skill::Defence, dmg * 4),
                CombatStyle::Controlled => {
                    self.grant_xp(Skill::Attack, dmg + 1);
                    self.grant_xp(Skill::Strength, dmg + 1);
                    self.grant_xp(Skill::Defence, dmg + 1);
                }
            }
        }
        self.grant_xp(Skill::Hitpoints, ((dmg as f32) * 1.33).ceil() as u32);
    }

    fn close_windows(&mut self) {
        self.ui.bank_open = false;
        self.ui.shop_open = false;
        self.ui.market_open = false;
        self.ui.quest_journal = None;
        self.window_anchor = None;
    }

    fn handle_npc_death(&mut self, kind: NpcKind, drop_pos: TilePos) {
        if kind == NpcKind::NightStalker {
            let (slain, msg) = self
                .quests
                .night_stalker_slain(&mut self.inventory, &mut self.skills);
            self.log_game(msg);
            if !slain {
                if let Some(n) = self
                    .npcs
                    .iter_mut()
                    .find(|n| n.kind == NpcKind::NightStalker && !n.is_alive())
                {
                    n.current_hp = n.kind.stats().max_hp / 2;
                    n.respawn_timer = 0;
                }
                return;
            }
        }
        let drops = kind.roll_drops();
        for d in drops {
            self.world.spawn_ground_item(d, drop_pos);
        }
        if matches!(kind, NpcKind::Goblin | NpcKind::Raider) {
            let kc_msg = self.keep.add_keep_kc();
            self.log_game(kc_msg);
        }
        if let Some(slayer_msg) = self.pvm.on_npc_killed(kind, &mut self.skills) {
            self.log_game(slayer_msg);
        }
        if kind == NpcKind::Vyrnax && self.quests.wyrmbane == QuestStatus::InProgress {
            self.quests.wyrmbane = QuestStatus::Completed;
            self.grant_xp(Skill::Strength, 18650);
            self.grant_xp(Skill::Defence, 18650);
            self.log_game("Quest Complete: Wyrmbane! You earned 2 Quest Points and unlocked Starmetal Platebodies!");
        }
    }
    /// Drops anything that didn't fit in the inventory at the player's feet.
    fn spawn_ember_wave(&mut self) {
        self.pvm.ember_wave_npcs.clear();
        for (i, &kind) in pvm::ember_wave(self.pvm.ember_pit_wave).iter().enumerate() {
            let off = [(3, 0), (-3, 0), (0, 3), (0, -3)][i % 4];
            let mut pos = TilePos::new(
                pvm::EMBER_PIT_ARENA.x + off.0,
                pvm::EMBER_PIT_ARENA.y + off.1,
            );
            if !self.world.is_tile_walkable(pos) {
                pos = pvm::EMBER_PIT_ARENA;
            }
            let id = self.next_npc_id;
            self.next_npc_id += 1;
            let mut npc = Npc::new(id, kind, pos);
            npc.target_player = true;
            self.pvm.ember_wave_npcs.push(id);
            self.npcs.push(npc);
        }
    }

    fn end_ember_pits(&mut self) {
        let ids = std::mem::take(&mut self.pvm.ember_wave_npcs);
        self.npcs.retain(|n| !ids.contains(&n.id));
        self.pvm.ember_pit_wave = 0;
    }

    /// Advances the Ember Pits when a wave is cleared.
    fn tick_ember_pits(&mut self) {
        if self.pvm.ember_pit_wave == 0 {
            return;
        }
        // An active wave with no tracked monsters (e.g. just loaded from a save) is
        // rebuilt rather than counted as cleared.
        if self.pvm.ember_wave_npcs.is_empty() {
            self.spawn_ember_wave();
            return;
        }
        // Wave monsters never respawn: remove each one as soon as it dies.
        let ids = self.pvm.ember_wave_npcs.clone();
        self.npcs
            .retain(|n| !(ids.contains(&n.id) && !n.is_alive()));
        let alive = self.npcs.iter().any(|n| ids.contains(&n.id));
        if alive {
            return;
        }
        if self.pvm.ember_pit_wave >= 5 {
            self.pvm.ember_wave_npcs.clear();
            self.pvm.ember_pit_wave = 0;
            self.log_game("You have conquered the Ember Pits! Claim your Ember cape.");
        } else {
            self.pvm.ember_pit_wave += 1;
            self.spawn_ember_wave();
            let wave = self.pvm.ember_pit_wave;
            if wave == 5 {
                self.log_game("Final wave: Magmaw rises from the lava!");
            } else {
                self.log_game(format!("Wave {} of 5.", wave));
            }
        }
    }

    /// Make the shop whose keeper stands nearest `keeper` the one being browsed.
    fn select_shop(&mut self, keeper: TilePos) {
        let idx = self
            .shop_keepers
            .iter()
            .enumerate()
            .min_by_key(|(_, k)| k.chebyshev_distance(keeper))
            .map(|(i, _)| i)
            .unwrap_or(0);
        if idx != self.shop_index {
            let current = std::mem::replace(&mut self.shop, self.shops[idx].clone());
            self.shops[self.shop_index] = current;
            self.shop_index = idx;
        }
    }

    /// All shops with the live one written back (for saving).
    fn all_shops(&self) -> Vec<GeneralStore> {
        let mut shops = self.shops.clone();
        if let Some(s) = shops.get_mut(self.shop_index) {
            *s = self.shop.clone();
        }
        shops
    }

    /// Clicked a ladder, ship, spirit tree... Travel straight there if the network has
    /// one other stop, otherwise offer a menu of destinations.
    fn use_station(&mut self, object_id: usize) {
        let Some(si) = self.world.stations.iter().position(|s| s.object_id == object_id) else {
            return;
        };
        let network = self.world.stations[si].network;
        let dests: Vec<usize> = (0..self.world.stations.len())
            .filter(|&i| i != si && self.world.stations[i].network == network)
            .collect();
        self.travel_from = Some(si);
        match dests.len() {
            0 => self.log_game("It doesn't lead anywhere right now."),
            1 => self.execute_action(ContextAction::Travel(dests[0])),
            _ => {
                let cost = self.world.stations[si].cost;
                let options = dests
                    .iter()
                    .map(|&d| MenuOption {
                        label: "Travel to ".to_string(),
                        target_name: if cost > 0 {
                            format!("{} ({} gp)", self.world.stations[d].name, cost)
                        } else {
                            self.world.stations[d].name.to_string()
                        },
                        target_color: Color::from_rgba(120, 220, 255, 255),
                        action: ContextAction::Travel(d),
                    })
                    .collect();
                self.ui.context_menu = Some(RightClickMenu {
                    x: frame::VIEW_X + frame::VIEW_W / 2.0 - 125.0,
                    y: frame::VIEW_Y + 40.0,
                    options,
                });
                self.log_game(format!("{}: choose a destination.", network));
            }
        }
    }

    fn travel(&mut self, dest: usize) {
        let Some(from) = self.travel_from.take() else {
            return;
        };
        let (Some(src), Some(dst)) = (self.world.stations.get(from).cloned(), self.world.stations.get(dest).cloned()) else {
            return;
        };
        if src.network != dst.network || self.player_pos.chebyshev_distance(src.pos) > 3 {
            self.log_game("You need to be at the departure point to travel.");
            return;
        }
        if src.cost > 0 {
            if self.inventory.count(ItemId::Coins) < src.cost {
                self.log_game(format!("You need {} coins for that trip.", src.cost));
                return;
            }
            self.inventory.remove_amount(ItemId::Coins, src.cost);
        }
        let kind = self.world.objects.iter().find(|o| o.id == src.object_id).map(|o| o.kind);
        self.teleport_player(dst.arrive);
        let act = match kind {
            Some(ObjectKind::Transport(
                TransportKind::LadderDown
                | TransportKind::LadderUp
                | TransportKind::Trapdoor
                | TransportKind::StairsDown
                | TransportKind::StairsUp
                | TransportKind::CaveEntrance
                | TransportKind::CaveExit,
            )) => Act::Climb,
            Some(ObjectKind::Transport(
                TransportKind::SpiritTree
                | TransportKind::FairyRing
                | TransportKind::Obelisk
                | TransportKind::Portal
                | TransportKind::Lever,
            )) => Act::Teleport,
            _ => Act::Board,
        };
        self.action.play(act, None, 3);
        self.log_game(format!("You arrive at {}.", dst.name));
    }

    fn teleport_player(&mut self, pos: TilePos) {
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_path.clear();
        self.pending_interaction = None;
        self.close_windows();
    }

    fn drop_overflow(&mut self) {
        let spilled: Vec<ItemStack> = self.inventory.overflow.drain(..).collect();
        if !spilled.is_empty() {
            self.log_game("Your inventory is full, so some items fall to the ground.");
        }
        for st in spilled {
            self.world.spawn_ground_item(st, self.player_pos);
        }
    }

    fn game_tick(&mut self) {
        self.tick_count += 1;
        self.announce_level_ups();
        self.drop_overflow();
        self.player_prev_pos = self.player_pos;
        self.market.tick_market();
        if self.cw.active && !banner_clash::in_arena(self.player_pos) {
            // Leaving the arena (e.g. by teleporting) forfeits the match: no tickets.
            self.cw = BannerClashMatch::default();
            self.log_game("You left the arena and forfeit the Banner Clash match.");
        }
        let was_in_match = self.cw.active;
        if let Some(cw_msg) = self
            .cw
            .tick(self.player_pos, &mut self.bots, &mut self.inventory)
        {
            self.log_game(cw_msg);
        }
        if was_in_match && !self.cw.active {
            self.teleport_player(banner_clash::LOBBY_POS);
        }
        if let Some((_, t)) = &mut self.player_overhead {
            if *t > 1 {
                *t -= 1;
            } else {
                self.player_overhead = None;
            }
        }
        if self.player_firework_ticks > 0 {
            self.player_firework_ticks -= 1;
        }
        self.player_hitsplats.retain_mut(|h| {
            if h.ticks_remaining > 1 {
                h.ticks_remaining -= 1;
                true
            } else {
                false
            }
        });
        if self.attack_cooldown > 0 {
            self.attack_cooldown -= 1;
        }
        if !self.active_prayers.is_empty() {
            let drain: f32 = self.active_prayers.iter().map(|p| p.drain_per_tick()).sum();
            self.prayer_points = (self.prayer_points - drain).max(0.0);
            if self.prayer_points <= 0.0 {
                self.active_prayers.clear();
                self.log_game("You have run out of prayer points, you can recharge at an altar.");
            }
        }
        let steps = if self.running && self.run_energy >= 1.0 && !self.player_path.is_empty() {
            2
        } else {
            1
        };
        let mut tiles_moved = 0;
        for _ in 0..steps {
            if let Some(next_tile) = self.player_path.pop_front() {
                if self.creative || self.world.is_tile_walkable(next_tile) {
                    self.player_pos = next_tile;
                    tiles_moved += 1;
                } else {
                    self.player_path.clear();
                    break;
                }
            }
        }
        // Only a real 2-tile running step costs energy.
        if tiles_moved == 2 {
            self.run_energy = (self.run_energy - 0.65).max(0.0);
            if self.run_energy <= 0.0 {
                self.running = false;
            }
        } else {
            self.run_energy = (self.run_energy + 0.35).min(100.0);
        }
        if let Some(pending) = self.pending_interaction.clone() {
            match pending {
                PendingInteraction::Object(obj_id) => {
                    if let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() {
                        // The Keep Door can be opened from anywhere inside the throne room.
                        let leaving_keep = obj.kind == ObjectKind::KeepDoor
                            && keep::in_throne_room(self.player_pos);
                        if self.player_pos.chebyshev_distance(obj.pos) <= 1 || leaving_keep {
                            self.handle_object_interaction(obj_id);
                        } else if self.player_path.is_empty() {
                            self.player_path = self.world.find_path(self.player_pos, obj.pos, true);
                            if self.player_path.is_empty() {
                                self.pending_interaction = None;
                            }
                        }
                    } else {
                        self.pending_interaction = None;
                    }
                }
                PendingInteraction::AttackNpc(npc_id) => {
                    if let Some(idx) = self
                        .npcs
                        .iter()
                        .position(|n| n.id == npc_id && n.is_alive())
                    {
                        let npc_pos = self.npcs[idx].pos;
                        let ranged = self.is_using_ranged();
                        if self.in_attack_reach(npc_pos) {
                            self.player_path.clear();
                            if self.attack_cooldown == 0 {
                                self.attack_cooldown = self.equipment.attack_speed();
                                self.play_attack(ranged, npc_pos);
                                let stats = self.npcs[idx].kind.stats();
                                let bonus = self.equipment.total_bonuses();
                                let dmg = if ranged {
                                    match self.fire_arrow(npc_pos) {
                                        Some(d) => d,
                                        None => {
                                            self.pending_interaction = None;
                                            0
                                        }
                                    }
                                } else if let Some((spec_dmg, spec_msg)) =
                                    self.spec.try_fire_melee_spec(
                                        &self.skills,
                                        &self.equipment,
                                        self.combat_style,
                                        &self.active_prayers,
                                        stats.defence,
                                        stats.defence_bonus,
                                        &mut Vec::new(),
                                    )
                                {
                                    self.log_game(spec_msg);
                                    // Venomfang only poisons when the special actually lands.
                                    if spec_dmg > 0
                                        && matches!(
                                            self.equipment
                                                .worn
                                                .get(&EquipSlot::Weapon)
                                                .map(|w| w.id),
                                            Some(ItemId::VenomfangDagger)
                                        )
                                    {
                                        self.npcs[idx].poison = self.npcs[idx].poison.max(6);
                                    }
                                    spec_dmg
                                } else {
                                    calculate_melee_hit(
                                        &self.skills,
                                        &bonus,
                                        self.combat_style,
                                        &self.active_prayers,
                                        stats.defence,
                                        stats.defence_bonus,
                                        false,
                                    )
                                };
                                self.sfx.play_sfx(if dmg > 0 {
                                    &self.sfx.hit_dmg
                                } else {
                                    &self.sfx.hit_zero
                                });
                                self.npcs[idx].current_hp =
                                    self.npcs[idx].current_hp.saturating_sub(dmg);
                                self.npcs[idx].hitsplats.push(HitSplat {
                                    damage: dmg,
                                    ticks_remaining: 3,
                                    is_heal: false,
                                });
                                self.npcs[idx].target_player = true;
                                self.grant_combat_xp(dmg, ranged);
                                if self.npcs[idx].current_hp == 0 {
                                    let kind = self.npcs[idx].kind;
                                    let drop_pos = self.npcs[idx].pos;
                                    self.npcs[idx].die();
                                    self.handle_npc_death(kind, drop_pos);
                                    self.pending_interaction = None;
                                }
                            }
                        } else if self.player_path.is_empty() {
                            self.player_path = self.world.find_path(self.player_pos, npc_pos, true);
                        }
                    } else {
                        self.pending_interaction = None;
                    }
                }
                PendingInteraction::AttackBot(bot_id) => {
                    let bot_pos = self.bots.iter().find(|b| b.id == bot_id).map(|b| b.pos);
                    let pvp_ok = bot_pos.is_some_and(|bp| {
                        (self.world.is_blightlands(self.player_pos)
                            && self.world.is_blightlands(bp))
                            || (self.cw.active
                                && banner_clash::in_arena(self.player_pos)
                                && banner_clash::in_arena(bp))
                    });
                    if !pvp_ok {
                        self.log_game(
                            "You can only attack other players in the Blightlands or Banner Clash!",
                        );
                        self.pending_interaction = None;
                    } else if let Some(bidx) = self.bots.iter().position(|b| b.id == bot_id) {
                        let bpos = self.bots[bidx].pos;
                        let ranged = self.is_using_ranged();
                        if self.in_attack_reach(bpos) {
                            self.player_path.clear();
                            if self.attack_cooldown == 0 {
                                self.attack_cooldown = self.equipment.attack_speed();
                                self.play_attack(ranged, bpos);
                                let bonus = self.equipment.total_bonuses();
                                let def_lvl = self.bots[bidx].skills.get_level(Skill::Defence);
                                let dmg = if ranged {
                                    match self.fire_arrow(bpos) {
                                        Some(d) => d,
                                        None => {
                                            self.pending_interaction = None;
                                            0
                                        }
                                    }
                                } else {
                                    calculate_melee_hit(
                                        &self.skills,
                                        &bonus,
                                        self.combat_style,
                                        &self.active_prayers,
                                        def_lvl,
                                        25,
                                        false,
                                    )
                                };
                                self.sfx.play_sfx(if dmg > 0 {
                                    &self.sfx.hit_dmg
                                } else {
                                    &self.sfx.hit_zero
                                });
                                self.bots[bidx].current_hp =
                                    self.bots[bidx].current_hp.saturating_sub(dmg);
                                self.bots[bidx].hitsplats.push(HitSplat {
                                    damage: dmg,
                                    ticks_remaining: 3,
                                    is_heal: false,
                                });
                                self.grant_combat_xp(dmg, ranged);
                                if self.bots[bidx].current_hp == 0 {
                                    let drop_pos = self.bots[bidx].pos;
                                    let name = self.bots[bidx].name;
                                    let bot = &mut self.bots[bidx];
                                    bot.current_hp = bot.max_hp;
                                    bot.pos = bot.spawn_pos;
                                    bot.prev_pos = bot.spawn_pos;
                                    bot.path.clear();
                                    let old_target = bot.target_npc_id.take();
                                    bot.target_obj_id = None;
                                    // Release the NPC the bot was fighting.
                                    if let Some(n) =
                                        self.npcs.iter_mut().find(|n| Some(n.id) == old_target)
                                    {
                                        n.target_bot_id = None;
                                    }
                                    self.world.spawn_ground_item(
                                        ItemStack {
                                            id: ItemId::Bones,
                                            amount: 1,
                                        },
                                        drop_pos,
                                    );
                                    self.log_game(format!("You have defeated {}!", name));
                                    self.pending_interaction = None;
                                }
                            }
                        } else if self.player_path.is_empty() {
                            self.player_path = self.world.find_path(self.player_pos, bpos, true);
                        }
                    }
                }
                PendingInteraction::TradeBot(bot_id) => {
                    if let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) {
                        if self.player_pos.chebyshev_distance(bot.pos) <= 4 {
                            self.player_path.clear();
                            self.pending_interaction = None;
                            self.active_trade = Some(TradeSession::start_with_bot(bot));
                            let name = bot.name;
                            let bpos = bot.pos;
                            self.action.play(Act::Talk, Some(bpos), 3);
                            self.log_game(format!("Sending trade offer to {}...", name));
                        } else if self.player_path.is_empty() {
                            // The bot moved on; follow it.
                            let bpos = bot.pos;
                            self.player_path = self.world.find_path(self.player_pos, bpos, true);
                            if self.player_path.is_empty() {
                                self.pending_interaction = None;
                            }
                        }
                    } else {
                        self.pending_interaction = None;
                    }
                }
                PendingInteraction::TalkNpc(npc_id) => {
                    if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
                        if self.player_pos.chebyshev_distance(npc.pos) <= 2 {
                            self.pending_interaction = None;
                            let talk = if npc.kind == NpcKind::Banker { Act::Bank } else { Act::Talk };
                            self.action.play(talk, Some(npc.pos), 4);
                            match npc.kind {
                                NpcKind::Cook => {
                                    let reply = self
                                        .quests
                                        .interact_cook(&mut self.inventory, &mut self.skills);
                                    self.log_game(reply);
                                }
                                NpcKind::Guildmaster => {
                                    let reply = if self.quests.wyrmbane == QuestStatus::InProgress
                                        && matches!(
                                            self.equipment
                                                .worn
                                                .get(&EquipSlot::Shield)
                                                .map(|s| s.id),
                                            Some(ItemId::AntiDragonShield)
                                        ) {
                                        "Guildmaster: Slay Vyrnax in the north-east Volcanic Lair to earn the right to wear Starmetal Platebodies!".to_string()
                                    } else {
                                        self.quests.interact_guildmaster(&mut self.inventory)
                                    };
                                    self.log_game(reply);
                                }
                                NpcKind::Corwin => {
                                    let reply = self.quests.interact_corwin(&mut self.inventory);
                                    self.log_game(reply);
                                }
                                NpcKind::Ada => {
                                    let reply = self
                                        .quests
                                        .interact_ada(&mut self.inventory, &mut self.skills);
                                    self.log_game(reply);
                                }
                                NpcKind::Tomas => {
                                    let reply = self.quests.interact_tomas(&mut self.inventory);
                                    self.log_game(reply);
                                }
                                NpcKind::Elsie => {
                                    let reply = self.quests.interact_elsie(&mut self.inventory);
                                    self.log_game(reply);
                                }
                                NpcKind::Aldwin => {
                                    let reply = self.quests.interact_aldwin(&mut self.inventory);
                                    self.log_game(reply);
                                }
                                NpcKind::Mirela => {
                                    let reply = self.quests.interact_mirela(&mut self.inventory);
                                    self.log_game(reply);
                                }
                                NpcKind::Grubfoot => {
                                    let reply = self
                                        .quests
                                        .interact_grubfoot(&mut self.inventory, &mut self.skills);
                                    self.log_game(reply);
                                }
                                NpcKind::Orrin => {
                                    let reply = self.pvm.assign_slayer_task(&self.skills);
                                    self.log_game(reply);
                                }
                                NpcKind::Pell if self.cw.active => {
                                    self.log_game("Herald Pell: A match is already under way!");
                                }
                                NpcKind::Pell => {
                                    if self.inventory.count(ItemId::ClashTicket) >= 5 {
                                        if let Ok(msg) =
                                            KeepState::exchange_clash_tickets(&mut self.inventory)
                                        {
                                            self.log_game(msg);
                                        }
                                    } else {
                                        let (spawn, msg) = self.cw.start_match(CwTeam::Azure);
                                        self.player_pos = spawn;
                                        self.player_prev_pos = spawn;
                                        self.player_path.clear();
                                        self.log_game(msg);
                                    }
                                }
                                NpcKind::Banker => {
                                    self.ui.bank_open = true;
                                    self.window_anchor = Some(self.player_pos);
                                }
                                NpcKind::Shopkeeper => {
                                    self.select_shop(npc.spawn_pos);
                                    self.ui.shop_open = true;
                                    self.window_anchor = Some(self.player_pos);
                                }
                                NpcKind::MarketClerk => {
                                    self.ui.market_open = true;
                                    self.window_anchor = Some(self.player_pos);
                                }
                                _ => {
                                    self.log_game(format!(
                                        "{}: Good day, adventurer!",
                                        npc.kind.stats().name
                                    ));
                                }
                            }
                        } else if self.player_path.is_empty() {
                            // The NPC wandered off; follow it.
                            self.player_path = self.world.find_path(self.player_pos, npc.pos, true);
                        }
                    } else {
                        self.pending_interaction = None;
                    }
                }
                PendingInteraction::TakeGroundItem(gid) => {
                    if let Some(pos_idx) = self.world.ground_items.iter().position(|g| g.id == gid)
                    {
                        let gpos = self.world.ground_items[pos_idx].pos;
                        if gpos == self.player_pos {
                            let item = self.world.ground_items[pos_idx].stack;
                            if self.inventory.add(item.id, item.amount) {
                                self.world.ground_items.remove(pos_idx);
                                self.action.play(Act::Pickup, None, 2);
                            } else {
                                self.log_game(
                                    "You don't have enough inventory space to hold that item.",
                                );
                            }
                            self.pending_interaction = None;
                        } else if self.player_path.is_empty() {
                            self.player_path = self.world.find_path(self.player_pos, gpos, false);
                            if self.player_path.is_empty() {
                                self.pending_interaction = None;
                            }
                        }
                    } else {
                        self.pending_interaction = None;
                    }
                }
            }
        }
        let player_pos = self.player_pos;
        let player_bonus = self.equipment.total_bonuses();
        let has_antidragon = matches!(
            self.equipment.worn.get(&EquipSlot::Shield).map(|s| s.id),
            Some(ItemId::AntiDragonShield)
        );
        let mut total_dmg_to_player = 0;
        let mut poisoned_now = false;
        let mut poison_deaths: Vec<(NpcKind, TilePos)> = Vec::new();
        for npc in &mut self.npcs {
            npc.prev_pos = npc.pos;
            npc.hitsplats.retain_mut(|h| {
                if h.ticks_remaining > 1 {
                    h.ticks_remaining -= 1;
                    true
                } else {
                    false
                }
            });
            if npc.respawn_timer > 0 {
                npc.respawn_timer -= 1;
                if npc.respawn_timer == 0 {
                    npc.pos = npc.spawn_pos;
                    npc.prev_pos = npc.spawn_pos;
                    npc.current_hp = npc.kind.stats().max_hp;
                    npc.target_bot_id = None;
                    npc.target_player = false;
                    npc.poison = 0;
                    npc.poison_timer = 0;
                    npc.frozen_ticks = 0;
                    npc.path.clear();
                }
                continue;
            }
            if npc.poison > 0 {
                npc.poison_timer += 1;
                if npc.poison_timer >= 20 {
                    npc.poison_timer = 0;
                    let dmg = npc.poison.min(npc.current_hp);
                    npc.current_hp -= dmg;
                    npc.hitsplats.push(HitSplat {
                        damage: dmg,
                        ticks_remaining: 3,
                        is_heal: false,
                    });
                    npc.poison -= 1;
                    if npc.current_hp == 0 {
                        npc.die();
                        poison_deaths.push((npc.kind, npc.pos));
                        continue;
                    }
                }
            }
            if npc.attack_cooldown > 0 {
                npc.attack_cooldown -= 1;
            }
            let frozen = npc.frozen_ticks > 0;
            if frozen {
                npc.frozen_ticks -= 1;
            }
            let stats = npc.kind.stats();
            if stats.aggressive && npc.pos.chebyshev_distance(player_pos) <= 5 {
                npc.target_player = true;
            }
            if npc.target_player {
                if npc.pos.chebyshev_distance(player_pos) <= 1 {
                    if npc.attack_cooldown == 0 {
                        npc.attack_cooldown = stats.attack_speed;
                        let dmg = if npc.kind == NpcKind::Vyrnax
                            && macroquad::rand::gen_range(0, 3) == 0
                        {
                            self.projectiles.push(Projectile::new(
                                ProjectileKind::Dragonfire,
                                npc.pos,
                                player_pos,
                            ));
                            if has_antidragon {
                                macroquad::rand::gen_range(0, 4)
                            } else {
                                macroquad::rand::gen_range(12, 28)
                            }
                        } else {
                            calculate_npc_melee_hit(
                                stats,
                                &self.skills,
                                &player_bonus,
                                self.combat_style,
                                &self.active_prayers,
                            )
                        };
                        if dmg > 0
                            && matches!(npc.kind, NpcKind::GiantFrog | NpcKind::NightStalker)
                            && self.spec.player_poison_dmg == 0
                            && macroquad::rand::gen_range(0, 6) == 0
                        {
                            self.spec.player_poison_dmg = 3;
                            poisoned_now = true;
                        }
                        total_dmg_to_player += dmg;
                        self.player_hitsplats.push(HitSplat {
                            damage: dmg,
                            ticks_remaining: 3,
                            is_heal: false,
                        });
                    }
                } else if frozen {
                    // Frozen in place: can still fight back, but can't chase.
                } else if npc.pos.chebyshev_distance(npc.spawn_pos) < 12 {
                    npc.path = self.world.find_path(npc.pos, player_pos, true);
                    if let Some(step) = npc.path.pop_front() {
                        if self.world.is_tile_walkable(step) {
                            npc.pos = step;
                        }
                    } else {
                        // No route to the player (e.g. across a fence): give up.
                        npc.target_player = false;
                    }
                } else {
                    npc.target_player = false;
                }
            } else if !frozen && macroquad::rand::gen_range(0, 12) == 0 {
                let dx = macroquad::rand::gen_range(-1, 2);
                let dy = macroquad::rand::gen_range(-1, 2);
                let cand = TilePos::new(npc.pos.x + dx, npc.pos.y + dy);
                if cand.chebyshev_distance(npc.spawn_pos) <= 4 && self.world.is_tile_walkable(cand)
                {
                    npc.pos = cand;
                }
            }
        }
        if poisoned_now {
            self.log_game("You have been poisoned!");
        }
        for (kind, pos) in poison_deaths {
            self.handle_npc_death(kind, pos);
        }
        for bot in &mut self.bots {
            let bot_dmg = bot.tick(
                &mut self.world,
                &mut self.npcs,
                self.player_pos,
                &mut self.chat_log,
            );
            if bot_dmg > 0 {
                total_dmg_to_player += bot_dmg;
                self.player_hitsplats.push(HitSplat {
                    damage: bot_dmg,
                    ticks_remaining: 3,
                    is_heal: false,
                });
            }
        }
        if self.creative {
            total_dmg_to_player = 0;
            self.player_hp = self.skills.get_level(Skill::Hitpoints);
        }
        if total_dmg_to_player > 0 {
            self.sfx.play_sfx(&self.sfx.hit_dmg);
            self.player_hp = self.player_hp.saturating_sub(total_dmg_to_player);
            if self.player_hp == 0 {
                self.log_game("Oh dear, you are dead! You respawn in Millbrook Castle.");
                let died_at = self.player_pos;
                self.action.play(Act::Death, Some(died_at), 6);
                self.player_pos = legacy(25, 107);
                self.player_prev_pos = self.player_pos;
                self.player_path.clear();
                self.pending_interaction = None;
                self.player_hp = self.skills.get_level(Skill::Hitpoints);
                self.active_prayers.clear();
                self.spec.player_poison_dmg = 0;
                self.spec.poison_tick_counter = 0;
                if self.pvm.ember_pit_wave > 0 {
                    self.end_ember_pits();
                    self.log_game("You were driven out of the Ember Pits.");
                }
                if self.cw.active {
                    // Dying forfeits the match and drops any carried standard.
                    self.cw = BannerClashMatch::default();
                    self.log_game("You were knocked out of the Banner Clash match.");
                }
            }
        }
        if let Some(poison) = self.spec.tick() {
            if poison > 0 && self.player_hp > 0 && !self.creative {
                self.player_hp = self.player_hp.saturating_sub(poison).max(1);
                self.player_hitsplats.push(HitSplat {
                    damage: poison,
                    ticks_remaining: 3,
                    is_heal: false,
                });
            }
        }
        let in_safe = !self.world.is_blightlands(self.player_pos) && !self.cw.active;
        if let Some(re_msg) = self.random_events.tick(
            self.player_pos,
            in_safe,
            &mut self.inventory,
            &mut self.npcs,
        ) {
            self.log_game(re_msg);
            // Make sure a freshly spawned rooster stands somewhere it can move.
            if let Some(npc) = self.npcs.last_mut() {
                if npc.kind == NpcKind::RabidRooster {
                    npc.id = self.next_npc_id;
                    self.next_npc_id += 1;
                }
                if npc.kind == NpcKind::RabidRooster && !self.world.is_tile_walkable(npc.pos) {
                    npc.pos = self.player_pos;
                    npc.prev_pos = self.player_pos;
                    npc.spawn_pos = self.player_pos;
                }
            }
        }
        // Random-event roosters don't respawn once defeated.
        self.npcs
            .retain(|n| !(n.kind == NpcKind::RabidRooster && !n.is_alive()));
        self.tick_ember_pits();
        self.tick_box_trap();
        if self.agility_ticks > 0 {
            self.agility_ticks -= 1;
        }
        // Bank, shop and Trading Post windows close once the player walks away.
        if self
            .window_anchor
            .is_some_and(|a| a.chebyshev_distance(self.player_pos) > 2)
        {
            self.close_windows();
        }
        self.world.tick();
        self.action.tick();
    }

    /// Lays the box trap from inventory slot `idx`; it springs a few ticks later.
    fn lay_box_trap(&mut self, idx: usize) {
        if self.laid_trap.is_some() {
            self.log_game("You already have a box trap set.");
            return;
        }
        self.inventory.remove_one_at(idx);
        self.laid_trap = Some(10);
        self.action.play(Act::LayTrap, None, 3);
        self.log_game("You set up your box trap.");
    }

    fn tick_box_trap(&mut self) {
        let Some(t) = self.laid_trap else {
            return;
        };
        if t > 1 {
            self.laid_trap = Some(t - 1);
            return;
        }
        self.laid_trap = None;
        let (skill, xp, msg) = skilling_expanded::spring_box_trap(&mut self.inventory);
        self.log_game(msg);
        self.grant_xp(skill, xp);
    }
    fn handle_object_interaction(&mut self, obj_id: usize) {
        let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() else {
            self.pending_interaction = None;
            return;
        };
        if obj.depleted_ticks > 0 {
            self.pending_interaction = None;
            return;
        }
        match obj.kind {
            ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => {
                let has_axe = self.inventory.contains(ItemId::BronzeAxe)
                    || self.inventory.contains(ItemId::StarmetalAxe)
                    || matches!(
                        self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
                        Some(ItemId::BronzeAxe | ItemId::StarmetalAxe)
                    );
                if !has_axe {
                    self.log_game("You need an axe to chop down this tree.");
                    self.pending_interaction = None;
                    return;
                }
                if self.inventory.is_full() {
                    self.log_game("Your inventory is too full to hold any more logs.");
                    self.pending_interaction = None;
                    return;
                }
                let (req_lvl, log_item, xp, deplete_chance) = match obj.kind {
                    ObjectKind::Tree => (1, ItemId::Logs, 25, 35),
                    ObjectKind::OakTree => (15, ItemId::OakLogs, 38, 22),
                    ObjectKind::WillowTree => (30, ItemId::WillowLogs, 68, 18),
                    _ => unreachable!(),
                };
                if self.skills.get_level(Skill::Woodcutting) < req_lvl {
                    self.log_game(format!(
                        "You need a Woodcutting level of {} to chop this tree.",
                        req_lvl
                    ));
                    self.pending_interaction = None;
                    return;
                }
                self.sfx.play_sfx(&self.sfx.chop_mine);
                self.action.keep(Act::Chop, Some(obj.pos), 3);
                if macroquad::rand::gen_range(0, 100) < 45 {
                    self.inventory.add_or_overflow(log_item, 1);
                    self.log_game(format!(
                        "You get some {}.",
                        log_item.def().name.to_lowercase()
                    ));
                    self.grant_xp(Skill::Woodcutting, xp);
                    if macroquad::rand::gen_range(0, 100) < deplete_chance {
                        if let Some(wobj) = self.world.object_at_mut(obj_id) {
                            wobj.depleted_ticks = 14;
                        }
                        self.pending_interaction = None;
                    }
                }
            }
            ObjectKind::Transport(_) => {
                self.pending_interaction = None;
                self.use_station(obj.id);
            }
            ObjectKind::CopperRock | ObjectKind::TinRock | ObjectKind::IronRock | ObjectKind::CoalRock => {
                let has_pick = self.inventory.contains(ItemId::BronzePickaxe)
                    || self.inventory.contains(ItemId::StarmetalPickaxe)
                    || matches!(
                        self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id),
                        Some(ItemId::BronzePickaxe | ItemId::StarmetalPickaxe)
                    );
                if !has_pick {
                    self.log_game("You need a pickaxe to mine this rock.");
                    self.pending_interaction = None;
                    return;
                }
                if self.inventory.is_full() {
                    self.log_game("Your inventory is too full to hold any more ore.");
                    self.pending_interaction = None;
                    return;
                }
                let (req_lvl, ore_item, xp) = match obj.kind {
                    ObjectKind::CopperRock => (1, ItemId::CopperOre, 18),
                    ObjectKind::TinRock => (1, ItemId::TinOre, 18),
                    ObjectKind::IronRock => (15, ItemId::IronOre, 35),
                    ObjectKind::CoalRock => (30, ItemId::Coal, 50),
                    _ => unreachable!(),
                };
                if self.skills.get_level(Skill::Mining) < req_lvl {
                    self.log_game(format!(
                        "You need a Mining level of {} to mine this rock.",
                        req_lvl
                    ));
                    self.pending_interaction = None;
                    return;
                }
                self.sfx.play_sfx(&self.sfx.chop_mine);
                self.action.keep(Act::Mine, Some(obj.pos), 3);
                if macroquad::rand::gen_range(0, 100) < 42 {
                    self.inventory.add_or_overflow(ore_item, 1);
                    self.log_game(format!(
                        "You manage to mine some {}.",
                        ore_item.def().name.to_lowercase()
                    ));
                    self.grant_xp(Skill::Mining, xp);
                    if let Some(wobj) = self.world.object_at_mut(obj_id) {
                        wobj.depleted_ticks = 10;
                    }
                    self.pending_interaction = None;
                }
            }
            ObjectKind::FishingSpotNet => {
                if !self.inventory.contains(ItemId::SmallFishingNet) {
                    self.log_game("You need a small fishing net to catch these fish.");
                    self.pending_interaction = None;
                    return;
                }
                if self.inventory.is_full() {
                    self.log_game("Your inventory is too full to hold any more fish.");
                    self.pending_interaction = None;
                    return;
                }
                self.action.keep(Act::Fish, Some(obj.pos), 5);
                if macroquad::rand::gen_range(0, 100) < 45 {
                    self.inventory.add_or_overflow(ItemId::RawShrimps, 1);
                    self.log_game("You catch some raw shrimps.");
                    self.grant_xp(Skill::Fishing, 10);
                }
            }
            ObjectKind::CookingRange | ObjectKind::Fire => {
                self.pending_interaction = None;
                if self.inventory.contains(ItemId::RawShrimps) || self.inventory.contains(ItemId::RawBeef) {
                    self.action.play(Act::Cook, Some(obj.pos), 4);
                }
                if self.inventory.remove_amount(ItemId::RawShrimps, 1) {
                    if macroquad::rand::gen_range(0, 100) < 75 {
                        self.inventory.add_or_overflow(ItemId::Shrimps, 1);
                        self.log_game("You successfully cook some shrimps.");
                        self.grant_xp(Skill::Cooking, 30);
                    } else {
                        self.inventory.add_or_overflow(ItemId::BurntShrimps, 1);
                        self.log_game("You accidentally burn the shrimps.");
                    }
                } else if self.inventory.remove_amount(ItemId::RawBeef, 1) {
                    self.inventory.add_or_overflow(ItemId::CookedMeat, 1);
                    self.log_game("You successfully cook the meat.");
                    self.grant_xp(Skill::Cooking, 30);
                } else {
                    self.log_game("You don't have any raw food to cook.");
                }
            }
            ObjectKind::BankBooth => {
                self.pending_interaction = None;
                self.action.play(Act::Bank, Some(obj.pos), 3);
                self.ui.bank_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            ObjectKind::MarketBooth => {
                self.pending_interaction = None;
                self.action.play(Act::Bank, Some(obj.pos), 3);
                self.ui.market_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            ObjectKind::CryptChest => {
                self.pending_interaction = None;
                self.action.play(Act::Loot, Some(obj.pos), 3);
                let msg = self.pvm.loot_crypt_chest(&mut self.inventory);
                self.sfx.play_sfx(&self.sfx.level_up);
                self.log_game(msg);
            }
            ObjectKind::EmberPitEntrance => {
                self.pending_interaction = None;
                if self.pvm.ember_pit_wave > 0 {
                    self.log_game("You're already fighting in the Ember Pits.");
                } else {
                    self.teleport_player(pvm::EMBER_PIT_ARENA);
                    self.action.play(Act::Climb, None, 3);
                    self.pvm.ember_pit_wave = 1;
                    self.spawn_ember_wave();
                    self.log_game("Wave 1 of 5: Survive the Ember Pits! Magmaw waits at the end.");
                }
            }
            ObjectKind::KeepDoor => {
                self.pending_interaction = None;
                self.action.play(Act::Push, None, 2);
                if keep::in_throne_room(self.player_pos) {
                    self.teleport_player(keep::KEEP_EXIT);
                    self.log_game("You leave Warlord Grukk's Stronghold.");
                    return;
                }
                let grukk_alive = self
                    .npcs
                    .iter()
                    .any(|n| n.kind == NpcKind::WarlordGrukk && n.is_alive());
                if !grukk_alive {
                    self.log_game("The throne room is empty; Warlord Grukk will return soon.");
                    return;
                }
                match self.keep.try_enter_grukk_room() {
                    Ok((dest, msg)) => {
                        self.player_pos = dest;
                        self.player_prev_pos = dest;
                        self.player_path.clear();
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ObjectKind::Altar => {
                self.pending_interaction = None;
                let max_p = self.skills.get_level(Skill::Prayer) as f32;
                self.prayer_points = max_p;
                self.action.play(Act::PrayAltar, Some(obj.pos), 4);
                self.log_game("You recharge your Prayer points.");
            }
            ObjectKind::GateClosed => {
                self.pending_interaction = None;
                self.action.play(Act::Push, Some(obj.pos), 2);
                if let Some(wobj) = self.world.object_at_mut(obj_id) {
                    wobj.kind = ObjectKind::GateOpen;
                }
            }
            ObjectKind::GateOpen => {
                self.pending_interaction = None;
                self.action.play(Act::Push, Some(obj.pos), 2);
                if let Some(wobj) = self.world.object_at_mut(obj_id) {
                    wobj.kind = ObjectKind::GateClosed;
                }
            }
            ObjectKind::Furnace => {
                self.pending_interaction = None;
                if self.inventory.contains(ItemId::CopperOre)
                    && self.inventory.contains(ItemId::TinOre)
                {
                    self.inventory.remove_amount(ItemId::CopperOre, 1);
                    self.inventory.remove_amount(ItemId::TinOre, 1);
                    self.action.play(Act::Smelt, Some(obj.pos), 4);
                    self.inventory.add_or_overflow(ItemId::BronzeSword, 1);
                    self.log_game("You smelt the copper and tin into a Bronze sword.");
                    self.grant_xp(Skill::Smithing, 25);
                } else {
                    self.log_game("You need Copper ore and Tin ore to smelt bronze.");
                }
            }
            ObjectKind::AirRunebindingAltar
                if self.quests.the_sealed_letter != QuestStatus::Completed =>
            {
                self.pending_interaction = None;
                self.log_game(
                    "The altar's power eludes you. (Complete The Sealed Letter for Lord Aldwin.)",
                );
            }
            ObjectKind::AirRunebindingAltar => {
                self.pending_interaction = None;
                let ess = self.inventory.count(ItemId::RawEssence);
                if ess > 0 {
                    self.action.play(Act::Runebind, Some(obj.pos), 4);
                    self.inventory.remove_amount(ItemId::RawEssence, ess);
                    let mult = (self.skills.get_level(Skill::Runebinding) / 11) + 1;
                    self.inventory.add_or_overflow(ItemId::AirRune, ess * mult);
                    self.log_game(format!(
                        "You bind the temple's power into {} Air runes!",
                        ess * mult
                    ));
                    self.grant_xp(Skill::Runebinding, ess * 5);
                } else {
                    self.log_game("You need Raw essence in your inventory to craft Air runes.");
                }
            }
            ObjectKind::SilkStall => {
                self.pending_interaction = None;
                self.action.play(Act::Thieve, Some(obj.pos), 3);
                self.inventory.add_or_overflow(ItemId::Coins, 60);
                self.log_game("You steal fine silk from the Ashford merchant's stall (+60 coins)!");
                self.grant_xp(Skill::Thieving, 24);
                if let Some(wobj) = self.world.object_at_mut(obj_id) {
                    wobj.depleted_ticks = 6;
                }
            }
            ObjectKind::AgilityLogBalance => {
                self.pending_interaction = None;
                if self.agility_ticks > 0 {
                    return;
                }
                // Cross to the tile on the far side of the log.
                let dest = TilePos::new(
                    2 * obj.pos.x - self.player_pos.x,
                    2 * obj.pos.y - self.player_pos.y,
                );
                if !self.world.is_tile_walkable(dest) {
                    self.log_game("You can't cross the log from here.");
                    return;
                }
                let start = self.player_pos;
                self.teleport_player(dest);
                self.action.play(Act::Agility, Some(dest), 5);
                self.action.from = Some(start);
                self.agility_ticks = 4;
                self.run_energy = (self.run_energy + 15.0).min(100.0);
                self.log_game("You deftly walk across the slippery log balance.");
                self.grant_xp(Skill::Agility, 32);
            }
            ObjectKind::FarmingHerbPatch => {
                self.pending_interaction = None;
                if self.inventory.remove_amount(ItemId::SagewortSeed, 1) {
                    self.action.play(Act::Farm, Some(obj.pos), 4);
                    self.inventory.add_or_overflow(ItemId::GrimySagewort, 3);
                    self.log_game(
                        "You plant a Sagewort seed and harvest 3 fresh Grimy sagewort leaves!",
                    );
                    self.grant_xp(Skill::Farming, 45);
                } else {
                    self.log_game("You need a Sagewort seed to plant in this herb patch.");
                }
            }
            ObjectKind::Anvil => {
                self.pending_interaction = None;
                self.action.play(Act::Smith, Some(obj.pos), 4);
                self.log_game("You inspect the anvil. Smelt ores at the furnace!");
            }
        }
    }
    fn execute_action(&mut self, action: ContextAction) {
        match action {
            ContextAction::WalkHere(tile) => {
                self.pending_interaction = None;
                self.player_path = if self.creative {
                    creative::straight_path(self.player_pos, tile)
                } else {
                    self.world.find_path(self.player_pos, tile, false)
                };
            }
            ContextAction::InteractObject(obj_id) => {
                if let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() {
                    self.pending_interaction = Some(PendingInteraction::Object(obj_id));
                    // A new click always replaces any earlier walk.
                    self.player_path = if self.player_pos.chebyshev_distance(obj.pos) > 1 {
                        self.world.find_path(self.player_pos, obj.pos, true)
                    } else {
                        VecDeque::new()
                    };
                }
            }
            ContextAction::AttackNpc(npc_id) => {
                if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
                    self.pending_interaction = Some(PendingInteraction::AttackNpc(npc_id));
                    if !self.in_attack_reach(npc.pos) {
                        self.player_path = self.world.find_path(self.player_pos, npc.pos, true);
                    } else {
                        self.player_path.clear();
                    }
                }
            }
            ContextAction::AttackBot(bot_id) => {
                if let Some(bot) = self.bots.iter().find(|b| b.id == bot_id).cloned() {
                    self.pending_interaction = Some(PendingInteraction::AttackBot(bot_id));
                    if !self.in_attack_reach(bot.pos) {
                        self.player_path = self.world.find_path(self.player_pos, bot.pos, true);
                    } else {
                        self.player_path.clear();
                    }
                }
            }
            ContextAction::TalkNpc(npc_id) => {
                if let Some(npc) = self.npcs.iter().find(|n| n.id == npc_id).cloned() {
                    self.pending_interaction = Some(PendingInteraction::TalkNpc(npc_id));
                    if self.player_pos.chebyshev_distance(npc.pos) > 2 {
                        self.player_path = self.world.find_path(self.player_pos, npc.pos, true);
                    } else {
                        self.player_path.clear();
                    }
                }
            }
            ContextAction::TradeWithBot(bot_id) => {
                if let Some(old) = self.active_trade.take() {
                    old.cancel(&mut self.inventory);
                }
                if let Some(bot) = self.bots.iter().find(|b| b.id == bot_id) {
                    if self.player_pos.chebyshev_distance(bot.pos) <= 4 {
                        self.pending_interaction = None;
                        self.player_path.clear();
                        self.action.play(Act::Talk, Some(bot.pos), 3);
                        self.active_trade = Some(TradeSession::start_with_bot(bot));
                        self.log_game(format!("Sending trade offer to {}...", bot.name));
                    } else {
                        // Walk over; the trade opens once in range.
                        self.pending_interaction = Some(PendingInteraction::TradeBot(bot_id));
                        self.player_path = self.world.find_path(self.player_pos, bot.pos, true);
                    }
                }
            }
            ContextAction::TradeOfferInvSlot(idx) => {
                if let Some(trade) = &mut self.active_trade {
                    trade.add_player_item(idx, &mut self.inventory);
                }
            }
            ContextAction::TradeAccept => {
                if let Some(mut trade) = self.active_trade.take() {
                    trade.player_accepted = true;
                    trade.update_bot_acceptance();
                    if trade.bot_accepted {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        let msg = trade.complete(&mut self.inventory);
                        self.log_game(msg);
                    } else {
                        self.log_game(format!(
                            "{} wants a slightly better offer first!",
                            trade.bot_name
                        ));
                        self.active_trade = Some(trade);
                    }
                }
            }
            ContextAction::TradeDecline => {
                if let Some(trade) = self.active_trade.take() {
                    trade.cancel(&mut self.inventory);
                    self.log_game("Declined trade.");
                }
            }
            ContextAction::ToggleLeaderboard => {
                self.ui.leaderboard_open = !self.ui.leaderboard_open;
                self.ui.active_tab = if self.ui.leaderboard_open {
                    types::SidebarTab::Leaderboard
                } else {
                    types::SidebarTab::Inventory
                };
            }
            ContextAction::TakeGroundItem(gid) => {
                if let Some(g) = self
                    .world
                    .ground_items
                    .iter()
                    .find(|g| g.id == gid)
                    .cloned()
                {
                    self.pending_interaction = Some(PendingInteraction::TakeGroundItem(gid));
                    self.player_path = if self.player_pos != g.pos {
                        self.world.find_path(self.player_pos, g.pos, false)
                    } else {
                        VecDeque::new()
                    };
                }
            }
            ContextAction::UseInventorySlot(idx) => {
                let Some(stack) = self.inventory.slots.get(idx).and_then(|s| *s) else {
                    return;
                };
                let def = stack.id.def();
                if stack.id == ItemId::GenieLamp {
                    self.inventory.remove_one_at(idx);
                    self.action.play(Act::Rub, None, 3);
                    let (skill, xp, msg) =
                        random_events::RandomEventManager::rub_genie_lamp(&mut self.skills);
                    self.log_game(msg);
                    self.grant_xp(skill, xp);
                    return;
                }
                if stack.id == ItemId::BoxTrap {
                    self.lay_box_trap(idx);
                    return;
                }
                if let Some((skill, xp, msg)) = skilling_expanded::try_inventory_skill_use(
                    stack.id,
                    idx,
                    &mut self.inventory,
                    &mut self.skills,
                ) {
                    self.log_game(msg);
                    if xp > 0 {
                        let act = match skill {
                            Skill::Fletching => Act::Fletch,
                            Skill::Crafting => Act::Craft,
                            Skill::Herblore => Act::Herblore,
                            Skill::Construction => Act::Construct,
                            _ => Act::Drink,
                        };
                        self.action.play(act, None, 4);
                        self.grant_xp(skill, xp);
                    }
                    return;
                }
                if stack.id == ItemId::Antipoison {
                    self.inventory.remove_one_at(idx);
                    self.action.play(Act::Drink, None, 3);
                    self.spec.player_poison_dmg = 0;
                    self.log_game("You drink the antipoison. The poison is cured.");
                    return;
                }
                if stack.id == ItemId::ClueScroll {
                    let hint = self.clues.current_hint().to_string();
                    self.action.play(Act::Read, None, 4);
                    self.log_game(format!("Clue Scroll: {}", hint));
                    return;
                }
                if stack.id == ItemId::Spade {
                    self.action.play(Act::Dig, None, 4);
                    let msg = self.clues.try_dig(self.player_pos, &mut self.inventory);
                    self.log_game(msg);
                    return;
                }
                if stack.id == ItemId::RewardCasket {
                    self.inventory.remove_one_at(idx);
                    self.action.play(Act::Loot, None, 3);
                    self.sfx.play_sfx(&self.sfx.level_up);
                    let msg = ClueState::open_casket(&mut self.inventory);
                    self.log_game(msg);
                    return;
                }
                if def.heal_amount > 0 {
                    self.inventory.remove_one_at(idx);
                    let act = if stack.id == ItemId::Beer { Act::Drink } else { Act::Eat };
                    self.action.play(act, None, 3);
                    let max_hp = self.skills.get_level(Skill::Hitpoints);
                    self.player_hp = (self.player_hp + def.heal_amount).min(max_hp);
                    self.log_game(format!(
                        "You eat the {}. It heals some health.",
                        def.name.to_lowercase()
                    ));
                    return;
                }
                if def.prayer_xp > 0 {
                    self.inventory.remove_one_at(idx);
                    self.action.play(Act::Bury, None, 3);
                    self.log_game("You bury the bones.");
                    self.grant_xp(Skill::Prayer, def.prayer_xp);
                    return;
                }
                if matches!(
                    stack.id,
                    ItemId::Logs | ItemId::OakLogs | ItemId::WillowLogs
                ) {
                    if self.inventory.contains(ItemId::Tinderbox) {
                        let xp = match stack.id {
                            ItemId::Logs => 40,
                            ItemId::OakLogs => 60,
                            ItemId::WillowLogs => 90,
                            _ => 40,
                        };
                        if !self.world.light_fire(self.player_pos) {
                            self.log_game("You can't light a fire here.");
                            return;
                        }
                        self.inventory.remove_one_at(idx);
                        self.action.play(Act::Firemake, Some(self.player_pos), 5);
                        self.log_game("The fire catches and the logs begin to burn.");
                        self.grant_xp(Skill::Firemaking, xp);
                    } else {
                        self.log_game("You need a tinderbox to light a fire.");
                    }
                    return;
                }
                if matches!(
                    stack.id,
                    ItemId::StarmetalPlatebody | ItemId::StarmetalPlatebodyG
                ) && self.quests.wyrmbane != QuestStatus::Completed
                {
                    self.log_game("You must complete the Wyrmbane quest before equipping a Starmetal Platebody.");
                    return;
                }
                if let Some(slot) = def.equip_slot {
                    if let Some((req_skill, req_lvl)) = def.req_skill {
                        if self.skills.get_level(req_skill) < req_lvl {
                            self.log_game(format!(
                                "You need a {} level of {} to equip this item.",
                                req_skill.name(),
                                req_lvl
                            ));
                            return;
                        }
                    }
                    self.action.play(Act::Equip, None, 2);
                    let worn = self.equipment.worn.get_mut(&slot);
                    match worn {
                        // Stackable ammo joins the matching worn stack.
                        Some(w) if def.stackable && w.id == stack.id => {
                            w.amount += stack.amount;
                            self.inventory.slots[idx] = None;
                        }
                        _ => {
                            self.inventory.slots[idx] = self.equipment.worn.insert(slot, stack);
                        }
                    }
                }
            }
            ContextAction::DropInventorySlot(idx) => {
                if let Some(stack) = self.inventory.slots[idx].take() {
                    self.world.spawn_ground_item(stack, self.player_pos);
                    self.action.play(Act::Drop, None, 2);
                }
            }
            ContextAction::UnequipSlot(slot) => {
                if let Some(item) = self.equipment.worn.get(&slot).copied() {
                    self.action.play(Act::Equip, None, 2);
                    let fits = !self.inventory.is_full()
                        || (item.id.def().stackable && self.inventory.contains(item.id));
                    if fits {
                        self.equipment.worn.remove(&slot);
                        self.inventory.add_or_overflow(item.id, item.amount);
                    } else {
                        self.log_game("You don't have enough inventory space.");
                    }
                }
            }
            ContextAction::DepositInventorySlot(idx) => {
                self.action.keep(Act::Bank, None, 3);
                if let Some(stack) = self.inventory.slots[idx].take() {
                    if let Some(existing) = self.bank.iter_mut().find(|b| b.id == stack.id) {
                        existing.amount += stack.amount;
                    } else {
                        self.bank.push(stack);
                    }
                }
            }
            ContextAction::WithdrawBankIndex(bidx) => {
                self.action.keep(Act::Bank, None, 3);
                if bidx < self.bank.len() {
                    let id = self.bank[bidx].id;
                    if id.def().stackable {
                        // Stackable items (coins, runes, arrows) come out as a whole stack.
                        let amount = self.bank[bidx].amount;
                        if self.inventory.add(id, amount) {
                            self.bank.remove(bidx);
                        } else {
                            self.log_game("You don't have enough inventory space.");
                        }
                    } else if self.inventory.add(id, 1) {
                        if self.bank[bidx].amount > 1 {
                            self.bank[bidx].amount -= 1;
                        } else {
                            self.bank.remove(bidx);
                        }
                    }
                }
            }
            ContextAction::DepositAll => {
                self.action.keep(Act::Bank, None, 3);
                for idx in 0..types::INVENTORY_SIZE {
                    if let Some(stack) = self.inventory.slots[idx].take() {
                        if let Some(existing) = self.bank.iter_mut().find(|b| b.id == stack.id) {
                            existing.amount += stack.amount;
                        } else {
                            self.bank.push(stack);
                        }
                    }
                }
            }
            ContextAction::CloseBank => self.ui.bank_open = false,
            ContextAction::ShopBuyIndex(sidx) => {
                self.action.keep(Act::Bank, None, 3);
                match self.shop.buy_from_shop(sidx, &mut self.inventory) {
                    Ok(msg) => {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ContextAction::ShopSellSlot(idx) => {
                self.action.keep(Act::Bank, None, 3);
                match self.shop.sell_to_shop(idx, &mut self.inventory) {
                    Ok(msg) => {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ContextAction::CloseShop => self.ui.shop_open = false,
            ContextAction::MarketPlaceBuy(item, qty) => {
                self.action.keep(Act::Bank, None, 3);
                match self.market.create_buy_offer(item, qty, &mut self.inventory) {
                    Ok(msg) => {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ContextAction::MarketPlaceSell(item) => {
                self.action.keep(Act::Bank, None, 3);
                match self.market.create_sell_offer(item, &mut self.inventory) {
                    Ok(msg) => {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ContextAction::MarketCollectSlot(idx) => {
                self.action.keep(Act::Bank, None, 3);
                match self.market.collect_offer(idx, &mut self.inventory) {
                    Ok(msg) => {
                        self.sfx.play_sfx(&self.sfx.coin_jingle);
                        self.log_game(msg);
                    }
                    Err(err) => self.log_game(err),
                }
            }
            ContextAction::CloseGe => self.ui.market_open = false,
            ContextAction::TogglePrayer(p) => {
                if self.active_prayers.contains(&p) {
                    self.active_prayers.remove(&p);
                } else if self.prayer_points > 0.0 {
                    self.active_prayers.insert(p);
                    self.action.play(Act::Pray, None, 3);
                } else {
                    self.log_game("You need to recharge your Prayer at an altar.");
                }
            }
            ContextAction::SetCombatStyle(style) => self.combat_style = style,
            ContextAction::CastTeleport(i) => {
                let Some(spell) = crate::spells::TELEPORTS.get(i) else { return };
                if self.skills.get_level(Skill::Magic) < spell.level {
                    self.log_game(format!("You need a Magic level of {} to cast {}.", spell.level, spell.name));
                    return;
                }
                if let Some((id, n)) = spell.runes.iter().find(|(id, n)| self.inventory.count(*id) < *n) {
                    self.log_game(format!("You need {} {}s to cast {}.", n, id.def().name.to_lowercase(), spell.name));
                    return;
                }
                if self.world.is_blightlands(self.player_pos) && self.world.blight_level(self.player_pos) > 20 {
                    self.log_game("A magical force stops you from teleporting this deep in the Blightlands.");
                    return;
                }
                for (id, n) in spell.runes {
                    self.inventory.remove_amount(*id, *n);
                }
                let target = spell.target();
                let dest = (0..12)
                    .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| TilePos::new(target.x + dx, target.y + dy))))
                    .find(|p| self.world.is_tile_walkable(*p))
                    .unwrap_or(legacy(32, 107));
                self.teleport_player(dest);
                self.action.play(Act::Teleport, None, 4);
                self.grant_xp(Skill::Magic, spell.xp);
                self.log_game(format!("You cast {}.", spell.name));
            }
            ContextAction::CastHomeTeleport => {
                self.teleport_player(legacy(32, 107));
                self.action.play(Act::Teleport, None, 4);
                self.log_game("You cast Home Teleport.");
            }
            ContextAction::CastGustBolt
            | ContextAction::CastFlameBolt
            | ContextAction::CastFrostStorm
            | ContextAction::CastCrimsonDrain
                if self.attack_cooldown > 0 =>
            {
                self.log_game("You can't cast that yet.");
            }
            ContextAction::CastGustBolt => {
                if self.inventory.contains(ItemId::AirRune)
                    && self.inventory.contains(ItemId::MindRune)
                {
                    if let Some(idx) = self
                        .npcs
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| {
                            n.is_alive()
                                && n.kind.stats().attackable
                                && n.pos.chebyshev_distance(self.player_pos) <= 8
                                && self.world.has_line_of_sight(self.player_pos, n.pos)
                        })
                        .min_by_key(|(_, n)| n.pos.manhattan_distance(self.player_pos))
                        .map(|(i, _)| i)
                    {
                        self.inventory.remove_amount(ItemId::AirRune, 1);
                        self.inventory.remove_amount(ItemId::MindRune, 1);
                        self.attack_cooldown = SPELL_ATTACK_SPEED;
                        let npc_pos = self.npcs[idx].pos;
                        self.action.play(Act::Cast(anim::Element::Air), Some(npc_pos), 3);
                        self.projectiles.push(Projectile::new(
                            ProjectileKind::GustBolt,
                            self.player_pos,
                            npc_pos,
                        ));
                        let dmg = macroquad::rand::gen_range(0, 3);
                        self.sfx.play_sfx(if dmg > 0 {
                            &self.sfx.hit_dmg
                        } else {
                            &self.sfx.hit_zero
                        });
                        self.npcs[idx].current_hp = self.npcs[idx].current_hp.saturating_sub(dmg);
                        self.npcs[idx].hitsplats.push(HitSplat {
                            damage: dmg,
                            ticks_remaining: 3,
                            is_heal: false,
                        });
                        self.npcs[idx].target_player = true;
                        if self.npcs[idx].current_hp == 0 {
                            let kind = self.npcs[idx].kind;
                            self.npcs[idx].die();
                            self.handle_npc_death(kind, npc_pos);
                        }
                        self.grant_xp(Skill::Magic, 6 + dmg * 2);
                    } else {
                        self.log_game("There are no attackable targets within spell range.");
                    }
                } else {
                    self.log_game("You do not have enough Air and Mind runes to cast Gust Bolt.");
                }
            }
            ContextAction::CastFlameBolt => {
                if self.inventory.count(ItemId::FireRune) >= 3
                    && self.inventory.count(ItemId::AirRune) >= 2
                    && self.inventory.contains(ItemId::MindRune)
                {
                    if let Some(idx) = self
                        .npcs
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| {
                            n.is_alive()
                                && n.kind.stats().attackable
                                && n.pos.chebyshev_distance(self.player_pos) <= 8
                                && self.world.has_line_of_sight(self.player_pos, n.pos)
                        })
                        .min_by_key(|(_, n)| n.pos.manhattan_distance(self.player_pos))
                        .map(|(i, _)| i)
                    {
                        self.inventory.remove_amount(ItemId::FireRune, 3);
                        self.inventory.remove_amount(ItemId::AirRune, 2);
                        self.inventory.remove_amount(ItemId::MindRune, 1);
                        self.attack_cooldown = SPELL_ATTACK_SPEED;
                        let npc_pos = self.npcs[idx].pos;
                        self.action.play(Act::Cast(anim::Element::Fire), Some(npc_pos), 3);
                        self.projectiles.push(Projectile::new(
                            ProjectileKind::FlameBolt,
                            self.player_pos,
                            npc_pos,
                        ));
                        let dmg = macroquad::rand::gen_range(0, 9);
                        self.sfx.play_sfx(if dmg > 0 {
                            &self.sfx.hit_dmg
                        } else {
                            &self.sfx.hit_zero
                        });
                        self.npcs[idx].current_hp = self.npcs[idx].current_hp.saturating_sub(dmg);
                        self.npcs[idx].hitsplats.push(HitSplat {
                            damage: dmg,
                            ticks_remaining: 3,
                            is_heal: false,
                        });
                        self.npcs[idx].target_player = true;
                        if self.npcs[idx].current_hp == 0 {
                            let kind = self.npcs[idx].kind;
                            self.npcs[idx].die();
                            self.handle_npc_death(kind, npc_pos);
                        }
                        self.grant_xp(Skill::Magic, 12 + dmg * 2);
                    } else {
                        self.log_game("There are no attackable targets within spell range.");
                    }
                } else {
                    self.log_game(
                        "You need 3 Fire runes, 2 Air runes, and 1 Mind rune for Flame Bolt.",
                    );
                }
            }
            ContextAction::ToggleSpecialAttack => {
                let weapon = self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
                match special_combat::SpecialState::weapon_spec_cost(weapon) {
                    None => self.log_game("Your weapon has no special attack."),
                    Some((cost, _)) if self.spec.spec_energy < cost => {
                        self.log_game("You do not have enough special attack energy.")
                    }
                    Some(_) => self.spec.spec_armed = !self.spec.spec_armed,
                }
            }
            ContextAction::CastFrostStorm | ContextAction::CastCrimsonDrain => {
                let ice = matches!(action, ContextAction::CastFrostStorm);
                match special_combat::cast_ancient_spell(
                    ice,
                    self.player_pos,
                    &self.world,
                    &mut self.inventory,
                    &mut self.npcs,
                    &mut self.projectiles,
                ) {
                    Ok((dmg, heal, msg)) => {
                        self.attack_cooldown = SPELL_ATTACK_SPEED;
                        let element = if ice { anim::Element::Ice } else { anim::Element::Blood };
                        self.action.play(Act::Cast(element), None, 3);
                        self.sfx.play_sfx(if dmg > 0 {
                            &self.sfx.hit_dmg
                        } else {
                            &self.sfx.hit_zero
                        });
                        let max_hp = self.skills.get_level(Skill::Hitpoints);
                        self.player_hp = (self.player_hp + heal).min(max_hp);
                        self.log_game(msg);
                        self.grant_xp(Skill::Magic, 30 + dmg * 2);
                        let dead: Vec<(NpcKind, TilePos)> = self
                            .npcs
                            .iter_mut()
                            .filter(|n| n.current_hp == 0 && n.respawn_timer == 0)
                            .map(|n| {
                                n.die();
                                (n.kind, n.pos)
                            })
                            .collect();
                        for (kind, pos) in dead {
                            self.handle_npc_death(kind, pos);
                        }
                    }
                    Err(e) => self.log_game(e),
                }
            }
            ContextAction::ToggleMuteMusic => {
                self.music_muted = !self.music_muted;
                if self.music_muted {
                    self.sfx.stop_music();
                } else {
                    self.sfx.start_music();
                }
            }
            ContextAction::Logout => {
                // Items offered in a trade go back to the pack before saving.
                if let Some(t) = self.active_trade.take() {
                    t.cancel(&mut self.inventory);
                }
                self.execute_action(ContextAction::SaveGame);
            }
            ContextAction::Travel(dest) => self.travel(dest),
            ContextAction::Examine(text) => self.log_game(text),
            ContextAction::SaveGame => {
                if self.active_trade.is_some() {
                    self.log_game("Finish or decline your trade before saving.");
                    return;
                }
                match self.save_profile() {
                    Ok(()) => self.log_game("Game saved."),
                    Err(e) => self.log_game(format!("Save failed: {}", e)),
                }
            }
            ContextAction::LoadGame => match save::load_profile(&self.profile) {
                Ok(data) => {
                    self.apply_save(data);
                    self.log_game("Game loaded.");
                }
                Err(e) => self.log_game(format!("Load failed: {}", e)),
            },
        }
    }
}
/// Projects a world position to screen pixels; None when behind the camera.
fn world_to_screen(cam: &Camera3D, p: Vec3) -> Option<Vec2> {
    let clip = cam.matrix() * vec4(p.x, p.y, p.z, 1.0);
    if clip.w <= 0.01 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    let v = frame::view_rect();
    Some(vec2(v.x + (ndc.x + 1.0) * 0.5 * v.w, v.y + (1.0 - ndc.y) * 0.5 * v.h))
}
/// True when the mouse is over an upright shape of `height` standing at `base`.
fn screen_pick(cam: &Camera3D, base: Vec3, height: f32, mouse: Vec2) -> bool {
    let (Some(foot), Some(head)) = (
        world_to_screen(cam, base),
        world_to_screen(cam, base + vec3(0.0, height, 0.0)),
    ) else {
        return false;
    };
    let h = (foot.y - head.y).max(8.0);
    let half_w = (h * 0.28).max(6.0);
    mouse.x >= foot.x - half_w
        && mouse.x <= foot.x + half_w
        && mouse.y >= head.y - 4.0
        && mouse.y <= foot.y + 4.0
}
fn tile_to_world_vec3(pos: TilePos) -> Vec3 {
    vec3(pos.x as f32 + 0.5, 0.0, pos.y as f32 + 0.5)
}
fn interp_tile_vec3(prev: TilePos, curr: TilePos, alpha: f32) -> Vec3 {
    let a = tile_to_world_vec3(prev);
    let b = tile_to_world_vec3(curr);
    a.lerp(b, alpha)
}
fn screen_ray_to_ground(cam: &Camera3D, mx: f32, my: f32) -> Option<TilePos> {
    // Mouse position relative to the framed game view.
    let v = frame::view_rect();
    let (sw, sh) = (v.w, v.h);
    let ndc_x = (2.0 * (mx - v.x)) / sw - 1.0;
    let ndc_y = 1.0 - (2.0 * (my - v.y)) / sh;
    let forward = (cam.target - cam.position).normalize();
    let right = forward.cross(cam.up).normalize();
    let up = right.cross(forward).normalize();
    let aspect = sw / sh;
    let tan_half_fov = (cam.fovy * 0.5).tan();
    let ray_dir = (forward + right * (ndc_x * aspect * tan_half_fov) + up * (ndc_y * tan_half_fov))
        .normalize();
    if ray_dir.y.abs() < 1e-5 {
        return None;
    }
    let t = -cam.position.y / ray_dir.y;
    if t <= 0.0 {
        return None;
    }
    let hit = cam.position + ray_dir * t;
    let tx = hit.x.floor() as i32;
    let ty = hit.z.floor() as i32;
    if tx >= 0 && ty >= 0 && tx < MAP_WIDTH && ty < MAP_HEIGHT {
        Some(TilePos::new(tx, ty))
    } else {
        None
    }
}
/// The level-up firework ring above a character's head.
fn draw_firework(pos: Vec3) {
    for i in 0..8 {
        let ang = i as f32 * 0.785;
        let p = pos + vec3(ang.cos() * 0.55, 1.95 + (ang * 2.0).sin() * 0.25, ang.sin() * 0.55);
        draw_sphere(p, 0.10, None, if i % 2 == 0 { YELLOW } else { RED });
    }
}
/// The weapon a humanoid NPC carries (None = fights with its fists).
fn npc_weapon(kind: NpcKind) -> Option<(anim::WeaponShape, Color)> {
    use anim::WeaponShape as W;
    let iron = Color::from_rgba(150, 150, 158, 255);
    match kind {
        NpcKind::Guard => Some((W::Sword, iron)),
        NpcKind::Raider => Some((W::Scimitar, iron)),
        NpcKind::WarlordGrukk => Some((W::Greatsword, Color::from_rgba(120, 30, 30, 255))),
        NpcKind::Morvane => Some((W::Greataxe, Color::from_rgba(90, 70, 110, 255))),
        NpcKind::Ulrich => Some((W::Flail, Color::from_rgba(110, 110, 120, 255))),
        NpcKind::Kessa => Some((W::Spear, iron)),
        NpcKind::Creature(cr) => match cr.def().shape {
            creatures::Shape::Skeleton => Some((W::Sword, Color::from_rgba(200, 195, 180, 255))),
            creatures::Shape::Giant => Some((W::Club, Color::from_rgba(110, 80, 50, 255))),
            _ => None,
        },
        _ => None,
    }
}
/// Non-humanoid models (animals, frogs, the dragon), drawn in the frame `model`
/// (feet at the origin, +x forward). Returns false for humanoids.
fn draw_creature_3d(kind: NpcKind, model: Mat4, body: Color, head: Color, scale: f32) -> bool {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.push_model_matrix(model);
    let leg = |x: f32, z: f32, h: f32, w: f32, c: Color| {
        draw_cube(vec3(x, h * 0.5, z), vec3(w, h, w), None, c);
    };
    let handled = match kind {
        NpcKind::Cow => {
            let patch = Color::from_rgba(40, 35, 30, 255);
            draw_cube(vec3(0.0, 0.72, 0.0), vec3(1.15, 0.55, 0.6), None, body);
            draw_cube(vec3(0.15, 0.73, 0.0), vec3(0.35, 0.56, 0.61), None, patch);
            draw_cube(vec3(0.72, 0.85, 0.0), vec3(0.36, 0.36, 0.36), None, body);
            draw_cube(
                vec3(0.92, 0.78, 0.0),
                vec3(0.08, 0.18, 0.26),
                None,
                Color::from_rgba(230, 170, 170, 255),
            );
            draw_cube(
                vec3(0.7, 1.08, 0.14),
                vec3(0.06, 0.12, 0.06),
                None,
                LIGHTGRAY,
            );
            draw_cube(
                vec3(0.7, 1.08, -0.14),
                vec3(0.06, 0.12, 0.06),
                None,
                LIGHTGRAY,
            );
            for (x, z) in [(0.42, 0.2), (0.42, -0.2), (-0.42, 0.2), (-0.42, -0.2)] {
                leg(x, z, 0.46, 0.14, body);
            }
            true
        }
        NpcKind::Chicken | NpcKind::RabidRooster => {
            let s = if kind == NpcKind::RabidRooster {
                1.8
            } else {
                1.0
            };
            draw_cube(
                vec3(0.0, 0.32, 0.0) * s,
                vec3(0.38, 0.28, 0.26) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.2, 0.52, 0.0) * s,
                vec3(0.16, 0.18, 0.16) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.21, 0.64, 0.0) * s,
                vec3(0.1, 0.07, 0.05) * s,
                None,
                head,
            );
            draw_cube(
                vec3(0.3, 0.5, 0.0) * s,
                vec3(0.07, 0.04, 0.05) * s,
                None,
                ORANGE,
            );
            draw_cube(
                vec3(-0.22, 0.42, 0.0) * s,
                vec3(0.1, 0.18, 0.18) * s,
                None,
                body,
            );
            leg(0.04 * s, 0.07 * s, 0.18 * s, 0.03 * s, ORANGE);
            leg(0.04 * s, -0.07 * s, 0.18 * s, 0.03 * s, ORANGE);
            true
        }
        NpcKind::GiantFrog => {
            draw_cube(vec3(0.0, 0.3, 0.0), vec3(0.8, 0.45, 0.7), None, body);
            draw_cube(vec3(0.38, 0.5, 0.0), vec3(0.3, 0.3, 0.55), None, body);
            draw_sphere(vec3(0.45, 0.68, 0.18), 0.09, None, YELLOW);
            draw_sphere(vec3(0.45, 0.68, -0.18), 0.09, None, YELLOW);
            for z in [0.38, -0.38] {
                draw_cube(vec3(-0.25, 0.15, z), vec3(0.45, 0.22, 0.18), None, body);
                draw_cube(vec3(0.25, 0.1, z * 0.8), vec3(0.14, 0.2, 0.12), None, body);
            }
            true
        }
        NpcKind::Sheep => {
            let wool = Color::from_rgba(238, 236, 228, 255);
            let face = Color::from_rgba(60, 55, 50, 255);
            draw_cube(vec3(0.0, 0.62, 0.0), vec3(0.95, 0.55, 0.62), None, wool);
            draw_cube(vec3(0.0, 0.92, 0.0), vec3(0.8, 0.12, 0.5), None, wool);
            draw_cube(vec3(0.58, 0.82, 0.0), vec3(0.3, 0.3, 0.28), None, face);
            draw_cube(vec3(0.5, 0.95, 0.0), vec3(0.18, 0.16, 0.36), None, wool);
            for (x, z) in [(0.3, 0.18), (0.3, -0.18), (-0.3, 0.18), (-0.3, -0.18)] {
                leg(x, z, 0.38, 0.11, face);
            }
            true
        }
        NpcKind::CinderHound => {
            let ember = Color::from_rgba(255, 120, 30, 255);
            draw_cube(vec3(0.0, 0.6, 0.0), vec3(0.95, 0.38, 0.38), None, body);
            draw_cube(vec3(0.55, 0.78, 0.0), vec3(0.34, 0.3, 0.3), None, body);
            draw_cube(vec3(0.76, 0.72, 0.0), vec3(0.16, 0.14, 0.18), None, head);
            draw_cube(vec3(-0.58, 0.72, 0.0), vec3(0.3, 0.08, 0.08), None, ember);
            for z in [0.09, -0.09] {
                draw_cube(vec3(0.6, 0.98, z), vec3(0.06, 0.14, 0.05), None, body);
                draw_cube(
                    vec3(0.71, 0.82, z * 0.9),
                    vec3(0.03, 0.04, 0.03),
                    None,
                    ember,
                );
            }
            for (x, z) in [(0.32, 0.13), (0.32, -0.13), (-0.32, 0.13), (-0.32, -0.13)] {
                leg(x, z, 0.42, 0.11, body);
            }
            true
        }
        NpcKind::MagmaGolem | NpcKind::Magmaw => {
            let s = if kind == NpcKind::Magmaw { 1.6 } else { 1.0 };
            let lava = Color::from_rgba(255, 130, 30, 255);
            draw_cube(vec3(0.0, 1.1, 0.0) * s, vec3(0.8, 0.9, 1.0) * s, None, body);
            draw_cube(
                vec3(0.05, 1.2, 0.0) * s,
                vec3(0.82, 0.12, 0.6) * s,
                None,
                lava,
            );
            draw_cube(
                vec3(0.15, 1.75, 0.0) * s,
                vec3(0.45, 0.4, 0.45) * s,
                None,
                body,
            );
            draw_cube(
                vec3(0.38, 1.78, 0.1) * s,
                vec3(0.04, 0.06, 0.06) * s,
                None,
                lava,
            );
            draw_cube(
                vec3(0.38, 1.78, -0.1) * s,
                vec3(0.04, 0.06, 0.06) * s,
                None,
                lava,
            );
            for z in [0.62, -0.62] {
                draw_cube(vec3(0.1, 1.0, z) * s, vec3(0.32, 0.9, 0.3) * s, None, body);
                draw_cube(vec3(0.1, 0.5, z) * s, vec3(0.36, 0.2, 0.34) * s, None, lava);
            }
            for z in [0.25, -0.25] {
                draw_cube(
                    vec3(0.0, 0.33, z) * s,
                    vec3(0.34, 0.66, 0.32) * s,
                    None,
                    body,
                );
            }
            true
        }
        NpcKind::Vyrnax => {
            let s = scale;
            draw_cube(vec3(0.0, 1.0, 0.0) * s, vec3(1.9, 0.9, 1.0) * s, None, body);
            draw_cube(
                vec3(1.15, 1.45, 0.0) * s,
                vec3(0.6, 0.35, 0.35) * s,
                None,
                body,
            );
            draw_cube(
                vec3(1.55, 1.6, 0.0) * s,
                vec3(0.6, 0.45, 0.5) * s,
                None,
                head,
            );
            draw_cube(
                vec3(-1.4, 0.8, 0.0) * s,
                vec3(1.2, 0.3, 0.3) * s,
                None,
                body,
            );
            for z in [1.0, -1.0] {
                draw_cube(
                    vec3(0.0, 1.6, 0.9 * z) * s,
                    vec3(1.4, 0.08, 1.2) * s,
                    None,
                    head,
                );
            }
            for (x, z) in [(0.6, 0.35), (0.6, -0.35), (-0.6, 0.35), (-0.6, -0.35)] {
                leg(x * s, z * s, 0.6 * s, 0.25 * s, body);
            }
            true
        }
        NpcKind::Creature(cr) => crate::creature_models::draw_shape(cr.def().shape, body, head, scale),
        _ => false,
    };
    gl.pop_model_matrix();
    handled
}
/// Ladders, ships, spirit trees and the rest of the travel objects.
fn draw_transport(kind: TransportKind, p: Vec3) {
    let wood = Color::from_rgba(120, 82, 45, 255);
    let stone = Color::from_rgba(120, 118, 115, 255);
    match kind {
        TransportKind::LadderDown | TransportKind::LadderUp => {
            for z in [0.25, -0.25] {
                draw_cube(p + vec3(0.0, 1.0, z), vec3(0.08, 2.0, 0.08), None, wood);
            }
            for k in 0..6 {
                draw_cube(p + vec3(0.0, 0.2 + k as f32 * 0.32, 0.0), vec3(0.06, 0.05, 0.5), None, wood);
            }
        }
        TransportKind::Trapdoor => {
            draw_cube(p + vec3(0.0, 0.04, 0.0), vec3(0.9, 0.08, 0.9), None, wood);
            draw_cube(p + vec3(0.0, 0.09, 0.0), vec3(0.15, 0.04, 0.15), None, GOLD);
        }
        TransportKind::StairsDown | TransportKind::StairsUp => {
            for k in 0..4 {
                let h = 0.25 * (k + 1) as f32;
                draw_cube(p + vec3(-0.35 + k as f32 * 0.23, h / 2.0, 0.0), vec3(0.23, h, 0.9), None, stone);
            }
        }
        TransportKind::CaveEntrance | TransportKind::CaveExit => {
            draw_cube(p + vec3(0.0, 0.9, 0.0), vec3(1.0, 1.8, 1.0), None, Color::from_rgba(90, 84, 76, 255));
            draw_cube(p + vec3(0.0, 0.6, 0.0), vec3(1.02, 1.2, 0.6), None, Color::from_rgba(10, 8, 8, 255));
        }
        TransportKind::Gangplank => {
            draw_cube(p + vec3(0.0, 0.12, 0.0), vec3(0.6, 0.08, 1.0), None, wood);
            draw_cylinder(p + vec3(0.0, 0.0, 0.0), 0.06, 0.06, 2.6, None, wood);
            draw_cube(p + vec3(0.0, 1.9, 0.25), vec3(0.04, 1.2, 0.7), None, Color::from_rgba(235, 230, 215, 255));
        }
        TransportKind::SpiritTree => {
            draw_cylinder(p, 0.35, 0.3, 2.0, None, Color::from_rgba(95, 75, 55, 255));
            draw_sphere(p + vec3(0.0, 2.4, 0.0), 1.0, None, Color::from_rgba(60, 120, 70, 255));
            draw_cube(p + vec3(0.32, 1.3, 0.0), vec3(0.05, 0.12, 0.3), None, Color::from_rgba(30, 20, 15, 255));
            draw_cube(p + vec3(0.32, 1.55, 0.12), vec3(0.05, 0.08, 0.08), None, Color::from_rgba(150, 255, 150, 255));
            draw_cube(p + vec3(0.32, 1.55, -0.12), vec3(0.05, 0.08, 0.08), None, Color::from_rgba(150, 255, 150, 255));
        }
        TransportKind::FairyRing => {
            for k in 0..10 {
                let a = k as f32 * std::f32::consts::TAU / 10.0;
                draw_sphere(p + vec3(a.cos() * 0.45, 0.1, a.sin() * 0.45), 0.1, None, Color::from_rgba(230, 210, 240, 255));
            }
            draw_cylinder(p, 0.4, 0.4, 0.02, None, Color::from_rgba(170, 120, 220, 120));
        }
        TransportKind::Glider => {
            draw_cube(p + vec3(0.0, 0.9, 0.0), vec3(0.4, 0.2, 0.25), None, wood);
            draw_cube(p + vec3(0.0, 1.05, 0.0), vec3(0.6, 0.04, 2.2), None, Color::from_rgba(230, 220, 190, 255));
            draw_cube(p + vec3(0.0, 0.45, 0.0), vec3(0.1, 0.9, 0.1), None, wood);
        }
        TransportKind::Canoe => {
            draw_cube(p + vec3(0.0, 0.15, 0.0), vec3(1.6, 0.25, 0.4), None, wood);
            draw_cube(p + vec3(0.0, 0.25, 0.0), vec3(1.4, 0.06, 0.28), None, Color::from_rgba(60, 40, 22, 255));
        }
        TransportKind::Carpet => {
            draw_cube(p + vec3(0.0, 0.05, 0.0), vec3(1.0, 0.04, 0.7), None, Color::from_rgba(170, 40, 50, 255));
            draw_cube(p + vec3(0.0, 0.07, 0.0), vec3(0.7, 0.04, 0.4), None, GOLD);
        }
        TransportKind::Minecart => {
            draw_cube(p + vec3(0.0, 0.45, 0.0), vec3(0.9, 0.5, 0.6), None, Color::from_rgba(90, 90, 95, 255));
            for (x, z) in [(0.3, 0.3), (0.3, -0.3), (-0.3, 0.3), (-0.3, -0.3)] {
                draw_cylinder(p + vec3(x, 0.0, z), 0.12, 0.12, 0.2, None, DARKGRAY);
            }
        }
        TransportKind::Balloon => {
            draw_cube(p + vec3(0.0, 0.3, 0.0), vec3(0.7, 0.6, 0.7), None, wood);
            draw_sphere(p + vec3(0.0, 2.4, 0.0), 1.1, None, Color::from_rgba(200, 60, 60, 255));
            for (x, z) in [(0.3, 0.3), (-0.3, -0.3)] {
                draw_cube(p + vec3(x, 1.2, z), vec3(0.03, 1.4, 0.03), None, wood);
            }
        }
        TransportKind::Obelisk => {
            draw_cube(p + vec3(0.0, 1.3, 0.0), vec3(0.45, 2.6, 0.45), None, Color::from_rgba(70, 60, 80, 255));
            draw_cube(p + vec3(0.0, 2.7, 0.0), vec3(0.25, 0.25, 0.25), None, Color::from_rgba(150, 90, 220, 255));
        }
        TransportKind::Lever => {
            draw_cube(p + vec3(0.0, 0.2, 0.0), vec3(0.4, 0.4, 0.3), None, stone);
            draw_cube(p + vec3(0.1, 0.6, 0.0), vec3(0.06, 0.6, 0.06), None, DARKGRAY);
        }
        TransportKind::Portal => {
            draw_cube(p + vec3(0.0, 1.1, 0.0), vec3(0.2, 2.2, 1.2), None, stone);
            draw_cube(p + vec3(0.0, 1.0, 0.0), vec3(0.22, 1.7, 0.85), None, Color::from_rgba(120, 80, 220, 200));
        }
    }
}

fn draw_hitsplats_and_name(
    cam: &Camera3D,
    world_pos: Vec3,
    label: Option<(&str, Color)>,
    overhead: Option<&str>,
    hitsplats: &[HitSplat],
    hp_ratio: Option<f32>,
) {
    let Some(screen_head) = world_to_screen(cam, world_pos + vec3(0.0, 1.85, 0.0)) else {
        return;
    };
    let sx = screen_head.x;
    let sy = screen_head.y;
    if !in_game_view(sx, sy) {
        return;
    }
    if let Some(ratio) = hp_ratio {
        let bw = 38.0;
        draw_rectangle(sx - bw * 0.5, sy - 10.0, bw, 5.0, RED);
        draw_rectangle(
            sx - bw * 0.5,
            sy - 10.0,
            bw * ratio.clamp(0.0, 1.0),
            5.0,
            GREEN,
        );
    }
    if let Some((name, col)) = label {
        let tw = measure_text(name, None, 14, 1.0).width;
        draw_text(name, sx - tw * 0.5, sy - 14.0, 14.0, col);
    }
    if let Some(chat) = overhead {
        let tw = measure_text(chat, None, 16, 1.0).width;
        draw_text(chat, sx - tw * 0.5, sy - 30.0, 16.0, YELLOW);
    }
    for (i, splat) in hitsplats.iter().enumerate() {
        let hy = sy + 18.0 + i as f32 * 22.0;
        let col = if splat.damage == 0 {
            Color::from_rgba(30, 80, 195, 255)
        } else {
            Color::from_rgba(195, 25, 25, 255)
        };
        draw_circle(sx, hy, 11.0, col);
        draw_text(
            &format!("{}", splat.damage),
            sx - 4.0,
            hy + 4.0,
            15.0,
            WHITE,
        );
    }
}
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
    macroquad::rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);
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
    let mut models = item_models::ItemModels::new();
    let mut icons_built = false;
    state.creative = creative::enabled_by_env();
    state.creative_labels = state.creative;
    let mut tour = tour::Tour::from_env();
    let mut demo = demo::Demo::from_env();
    let mut tick_accumulator = 0.0f32;
    // Closing the window saves first.
    prevent_quit();
    let mut login = Some(login::LoginScreen::new());
    let mut next_autosave = 0.0f64;
    let mut player_anim = anim::Animator::new(0.0, 0);
    let mut npc_anims: std::collections::HashMap<usize, anim::Animator> = Default::default();
    let mut bot_anims: std::collections::HashMap<usize, anim::Animator> = Default::default();
    loop {
        if !icons_built {
            models.build_icons(&item_models::all_items());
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
                player_anim = anim::Animator::new(0.0, 0);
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
            state.execute_action(ContextAction::Logout);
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
                tour::Tour::draw_gallery(&models);
                t.after_frame();
                next_frame().await;
                continue;
            }
            if t.showing_world_map() {
                tour::Tour::draw_world_map(&state.world);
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
            state.execute_action(ContextAction::SaveGame);
        }
        if is_key_pressed(KeyCode::F9) {
            state.execute_action(ContextAction::LoadGame);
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
            state.execute_action(ContextAction::ToggleMuteMusic);
        }
        if !state.ui.typing_chat && is_key_pressed(KeyCode::H) {
            state.execute_action(ContextAction::ToggleLeaderboard);
        }
        if is_key_pressed(KeyCode::Enter) {
            if state.ui.typing_chat {
                let text = state.ui.chat_input.trim().to_string();
                if state.creative && creative::chat_command(&mut state, &text) {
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
                state.cam_pitch = camera::clamp_pitch(state.cam_pitch + 1.2 * dt);
            }
            if is_key_down(KeyCode::Down) {
                state.cam_pitch = camera::clamp_pitch(state.cam_pitch - 1.2 * dt);
            }
            // Keyboard zoom: +/- or Page Up/Down, held for a steady glide.
            let zoom_in = is_key_down(KeyCode::Equal) || is_key_down(KeyCode::KpAdd) || is_key_down(KeyCode::PageUp);
            let zoom_out = is_key_down(KeyCode::Minus) || is_key_down(KeyCode::KpSubtract) || is_key_down(KeyCode::PageDown);
            if zoom_in != zoom_out {
                let notches = if zoom_in { 8.0 * dt } else { -8.0 * dt };
                state.cam_dist_target = camera::zoom_target(state.cam_dist_target, notches);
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
                state.cam_dist_target = camera::zoom_target(state.cam_dist_target, wheel.signum());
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
                (state.cam_yaw, state.cam_pitch) = camera::drag_rotate(state.cam_yaw, state.cam_pitch, d.x, d.y);
                state.cam_drag_from = Some(mouse);
            }
            state.cam_dist = camera::ease_dist(state.cam_dist, state.cam_dist_target, dt);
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
            creative::handle_keys(&mut state, &cam);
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
            (CwTeam::Azure, banner_clash::AZURE_BASE_POS, banner_clash::AZURE_COLOR),
            (CwTeam::Crimson, banner_clash::CRIMSON_BASE_POS, banner_clash::CRIMSON_COLOR),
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
                .or_insert_with(|| anim::Animator::new(0.6 + (npc.id % 7) as f32, npc.id));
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
            let motion = anim::CreatureMotion::compute(na, now, attack.map(|a| a / 0.9), death, npc.id);
            if !draw_creature_3d(
                npc.kind,
                motion.matrix(np, na.yaw),
                motion.tint(stats.body_color),
                motion.tint(stats.head_color),
                scale,
            ) {
                let weapon = npc_weapon(npc.kind);
                let look = anim::Look {
                    shirt: stats.body_color,
                    legs: DARKGRAY,
                    skin: stats.head_color,
                    hair: Color::from_rgba(60, 45, 30, 255),
                    weapon,
                    shield: None,
                    scale,
                };
                let swing = weapon.map_or(anim::Swing::Punch, |(shape, _)| match shape {
                    anim::WeaponShape::Spear | anim::WeaponShape::Dagger => anim::Swing::Stab,
                    anim::WeaponShape::Flail | anim::WeaponShape::Greataxe | anim::WeaponShape::Club => {
                        anim::Swing::Crush
                    }
                    _ => anim::Swing::Slash,
                });
                let talk = if talking_to { Act::Talk } else { Act::None };
                let pose = anim::npc_pose(na, talk, attack.map(|a| (swing, a)), death, weapon.is_some(), dt);
                anim::draw_humanoid(np, na.yaw, &look, &pose);
            }
        }
        for bot in &state.bots {
            let bp = interp_tile_vec3(bot.prev_pos, bot.pos, tick_alpha);
            let ba = bot_anims
                .entry(bot.id)
                .or_insert_with(|| anim::Animator::new(1.0, bot.id));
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
                (anim::Swing::Slash, s.min(0.9))
            });
            let look = anim::Look {
                shirt: bot.shirt_color,
                legs: bot.legs_color,
                skin: Color::from_rgba(225, 185, 150, 255),
                hair: Color::from_rgba(70 + (bot.id % 5) as u8 * 30, 50, 30, 255),
                weapon: Some((anim::WeaponShape::Sword, bot.weapon_color)),
                shield: bot.has_shield.then_some(bot.weapon_color),
                scale: 1.0,
            };
            let pose = anim::npc_pose(ba, act, attack, None, true, dt);
            let rig = anim::draw_humanoid(bp, ba.yaw, &look, &pose);
            if act != Act::None {
                anim::draw_fx(act, ba.t, &rig, face);
            }
            if bot.level_up_firework_ticks > 0 {
                draw_firework(bp);
            }
        }
        let weapon_id = state.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
        let look = anim::Look {
            shirt: Color::from_rgba(45, 95, 50, 255),
            legs: Color::from_rgba(75, 55, 40, 255),
            skin: Color::from_rgba(230, 190, 155, 255),
            hair: Color::from_rgba(95, 62, 32, 255),
            weapon: weapon_id.map(|id| (anim::weapon_shape(id), id.def().color)),
            shield: state.equipment.worn.get(&EquipSlot::Shield).map(|s| s.id.def().color),
            scale: 1.0,
        };
        let pose_act = if player_act == Act::Death && !showing_death {
            Act::None
        } else {
            player_act
        };
        let pose = anim::pose(pose_act, player_anim.t, &player_anim, look.weapon.is_some());
        let pose = player_anim.settle(pose_act, pose, dt);
        let mut draw_at = player_world;
        if pose_act == Act::Firemake && state.action.target == Some(state.player_pos) {
            // Kneel just behind the new fire rather than in it.
            draw_at -= player_anim.forward() * 0.6;
        }
        let rig = anim::draw_humanoid(draw_at, player_anim.yaw, &look, &pose);
        anim::draw_fx(pose_act, player_anim.t, &rig, state.action.target.map(tile_to_world_vec3));
        if state.player_firework_ticks > 0 {
            draw_firework(player_world);
        }
        for proj in &state.projectiles {
            proj.draw_3d();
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
                        action: ContextAction::TakeGroundItem(g.id),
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
                        action: ContextAction::Examine(help::npc_examine(npc.kind)),
                    });
                    if stats.attackable {
                        options.push(MenuOption {
                            label: "Attack ".to_string(),
                            target_name: format!("{} (level-{})", stats.name, stats.combat_level),
                            target_color: YELLOW,
                            action: ContextAction::AttackNpc(npc.id),
                        });
                    } else {
                        options.push(MenuOption {
                            label: "Talk-to ".to_string(),
                            target_name: stats.name.to_string(),
                            target_color: YELLOW,
                            action: ContextAction::TalkNpc(npc.id),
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
                            action: ContextAction::AttackBot(bot.id),
                        });
                    }
                    options.push(MenuOption {
                        label: "Trade with ".to_string(),
                        target_name: format!("{} (level-{})", bot.name, bot.skills.combat_level()),
                        target_color: WHITE,
                        action: ContextAction::TradeWithBot(bot.id),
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
                            action: ContextAction::InteractObject(obj.id),
                        });
                    }
                    examines.push(MenuOption {
                        label: "Examine ".to_string(),
                        target_name: obj.kind.name().to_string(),
                        target_color: SKYBLUE,
                        action: ContextAction::Examine(help::object_examine(obj.kind)),
                    });
                }
                options.push(MenuOption {
                    label: "Walk here".to_string(),
                    target_name: String::new(),
                    target_color: WHITE,
                    action: ContextAction::WalkHere(hovered_tile),
                });
                options.extend(examines);
                state.ui.hover_text = format!("{}{}", options[0].label, options[0].target_name);
                if is_mouse_button_pressed(MouseButton::Left) && state.ui.context_menu.is_none() {
                    let primary = options[0].action.clone();
                    state.execute_action(primary);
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
            creative::draw_overlay(&state, &cam);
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
            let logout = matches!(ui_action, ContextAction::Logout);
            state.execute_action(ui_action);
            if logout {
                login = Some(login::LoginScreen::new());
            }
        }
        state.help.update_region(region);
        // The tracker and area banner stay out of the way of the map and the quest journal.
        let view_covered = bare || state.ui.world_map.is_some() || state.ui.quest_journal.is_some();
        state.help.draw(&state.quests, &state.inventory, view_covered);
        if !view_covered {
            state.cw.draw_hud();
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
        next_frame().await;
    }
}
