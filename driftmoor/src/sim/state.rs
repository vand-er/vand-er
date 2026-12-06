//! The game state: everything one running game holds, and the helpers its systems share.

use crate::assets::anim::Act;
use crate::audio::SoundBank;
use crate::banner_clash::BannerClashMatch;
use crate::bots::SimBot;
use crate::clues::ClueState;
use crate::combat::{Npc, NpcKind};
use crate::economy::{GeneralStore, TradingPost};
use crate::event::{Event, Sfx, Shot};
use crate::items::{Equipment, Inventory};
use crate::keep::KeepState;
use crate::projectiles::Projectile;
use crate::pvm::PvmState;
use crate::quests::QuestLog;
use crate::rules::hunter;
use crate::trade::TradeSession;
use crate::types::{
    ActivePrayers, ChatMessage, CombatStyle, EquipSlot, HitSplat, ItemId, ItemStack, Skill,
    SkillSet, TilePos,
};
use crate::ui::UiState;
use crate::world::{ObjectKind, TrapState, World};
use crate::{assets, random_events, special_combat, ui::help, ui::xp_drops, ui::xp_globes};
use driftmoor_core::settings::Settings;
use macroquad::prelude::*;
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PendingInteraction {
    Object(usize),
    AttackNpc(usize),
    AttackBot(usize),
    TradeBot(usize),
    /// Walk after a bot, onto the tile it just left, every tick.
    FollowBot(usize),
    TalkNpc(usize),
    /// Talk to the slayer master, then open his rewards window.
    SlayerRewards(usize),
    TakeGroundItem(usize),
    /// Cast a combat spell at an NPC once in range.
    CastNpc(driftmoor_core::spells::CombatSpell, usize),
}

/// How many chat lines the log keeps (the chat box scrolls back through them).
pub(crate) const CHAT_LOG_MAX: usize = 500;

pub(crate) struct GameState {
    pub(crate) world: World,
    pub(crate) npcs: Vec<Npc>,
    pub(crate) bots: Vec<SimBot>,
    pub(crate) projectiles: Vec<Projectile>,
    /// Distance attacks in flight (see `sim/hits.rs`).
    pub(crate) pending_hits: Vec<crate::sim::hits::PendingHit>,
    /// Loot waiting for a death animation to finish: (tick it lands, where, what).
    pub(crate) pending_drops: Vec<(u64, TilePos, Vec<ItemStack>)>,
    pub(crate) clues: ClueState,
    pub(crate) pvm: PvmState,
    pub(crate) cw: BannerClashMatch,
    pub(crate) keep: KeepState,
    pub(crate) active_trade: Option<TradeSession>,
    pub(crate) player_pos: TilePos,
    pub(crate) player_prev_pos: TilePos,
    /// The tile run through on the way from `player_prev_pos` this tick (a 2-tile step), so
    /// the run is drawn around corners instead of across them.
    pub(crate) player_mid_pos: Option<TilePos>,
    pub(crate) player_path: VecDeque<TilePos>,
    /// The world map's route guide: the tiles still to walk, last one the goal.
    pub(crate) route: Vec<TilePos>,
    pub(crate) player_hp: u32,
    pub(crate) prayer_points: f32,
    /// Run energy in units: 10,000 is 100% (`rules::energy`).
    pub(crate) run_energy: u32,
    pub(crate) running: bool,
    /// Ctrl was held on the last walking click: this trip runs if run is off, or walks if
    /// it is on. Cleared when the trip ends.
    pub(crate) run_invert: bool,
    pub(crate) skills: SkillSet,
    pub(crate) inventory: Inventory,
    pub(crate) equipment: Equipment,
    pub(crate) bank: Vec<ItemStack>,
    /// The shop currently being browsed (a copy of `shops[shop_index]`, kept live).
    pub(crate) shop: GeneralStore,
    /// Every shop in the world; index 0 is Millbrook's general store.
    pub(crate) shops: Vec<GeneralStore>,
    pub(crate) shop_keepers: Vec<TilePos>,
    pub(crate) shop_index: usize,
    /// The transport stop the player last used (for the destination menu).
    pub(crate) travel_from: Option<usize>,
    /// The last stop taken on each network, for Last-destination.
    pub(crate) last_trip: std::collections::BTreeMap<&'static str, usize>,
    /// Set by Last-destination: the next station used goes straight to the last stop.
    pub(crate) travel_last: bool,
    /// Set by Climb-up (true) or Climb-down (false): the way the next staircase goes.
    pub(crate) climb_dir: Option<bool>,
    pub(crate) market: TradingPost,
    pub(crate) active_prayers: ActivePrayers,
    pub(crate) combat_style: CombatStyle,
    pub(crate) quests: QuestLog,
    pub(crate) attack_cooldown: u8,
    /// Ticks until the player can eat again (see `consume`).
    pub(crate) eat_delay: u8,
    /// Ticks until the player can bury another bone.
    pub(crate) bury_delay: u8,
    /// Ticks left until the next gathering roll, or `None` before the first one. A new click
    /// clears it, so the first roll comes one full interval after the player starts.
    pub(crate) gather_clock: Option<u8>,
    /// Who attacked the player this tick (an `AttackNpc` or `AttackBot` target), for Auto
    /// Retaliate. Cleared every tick.
    pub(crate) attacked_by: Option<PendingInteraction>,
    /// Who the player last fought, and on which tick (single-way combat, `rules::multi`).
    pub(crate) fighting: Option<(PendingInteraction, u64)>,
    /// A teleport cast and not yet landed.
    pub(crate) teleporting: Option<crate::sim::teleport::Teleport>,
    /// The moving target the current path was built toward, and where that path ends.
    pub(crate) path_goal: Option<(TilePos, TilePos)>,
    /// Logs being lit, and ticks to the next attempt.
    pub(crate) firemaking: Option<(ItemId, u8)>,
    /// Smelting or smithing in progress: the job, where, and ticks to the next item.
    pub(crate) forging: Option<(crate::rules::smithing::Job, TilePos, u8)>,
    /// The furnace or anvil option picked from the right-click menu, used on arrival.
    pub(crate) forge_choice: Option<crate::rules::smithing::Job>,
    /// The piece picked from a building plot's menu (else the best one is built).
    pub(crate) build_choice: Option<usize>,
    /// Ticks before another potion can be drunk.
    pub(crate) drink_delay: u8,
    /// Ticks toward the next level of boosts wearing off.
    pub(crate) restore_ticks: u32,
    /// The prayer drain counter (`rules::prayer_drain`).
    pub(crate) prayer_drain: u32,
    /// The last tick something attacked the player (logging out waits 16 ticks after it).
    pub(crate) last_attacked: Option<u64>,
    /// Until this tick, a second Load confirms it.
    pub(crate) load_confirm_until: u64,
    /// Ticks before Home Teleport can be cast again; saved.
    pub(crate) home_teleport_cooldown: u32,
    /// Ticks before Minigame Teleport can be cast again; saved.
    pub(crate) minigame_teleport_cooldown: u32,
    pub(crate) bank_tabs: driftmoor_core::bank_tabs::BankTabs,
    /// Fairy rings visited, by name (the dial window's travel log).
    pub(crate) fairy_log: Vec<String>,
    /// Items sewn on the current spool of thread (`rules::crafting`); saved.
    pub(crate) thread_used: u8,
    /// Music tracks unlocked so far; saved.
    pub(crate) music: driftmoor_core::music::MusicLog,
    /// The track of the area the player stood in last tick (None until the first tick).
    pub(crate) music_area: Option<driftmoor_core::music::TrackId>,
    /// A track picked from the music list, played instead of the area's (Manual mode).
    pub(crate) music_pick: Option<driftmoor_core::music::TrackId>,
    /// The character's look under their armour (saved).
    pub(crate) appearance: driftmoor_core::appearance::Appearance,
    /// Herb patches with something growing (saved).
    pub(crate) herb_patches: Vec<crate::rules::farming::HerbPatch>,
    /// Quest points as of the last tick, to notice a quest being completed.
    pub(crate) quest_points_seen: u32,
    /// Each quest's status at the end of the last tick, to notice a quest starting.
    pub(crate) quest_status_seen:
        std::collections::HashMap<crate::quests::QuestId, crate::quests::QuestStatus>,
    /// Ticks toward the next natural Hitpoint (see `regenerate_hitpoints`).
    pub(crate) hp_regen_ticks: u8,
    /// Ticks the overhead health bar stays up after the last hitsplat.
    pub(crate) hp_bar_ticks: u8,
    /// Ticks left of the death playing out on the spot; the player respawns when it ends.
    pub(crate) dying_ticks: u8,
    /// Time spent in the current area; monsters stop picking fights after 10 minutes.
    pub(crate) tolerance: driftmoor_core::rules::aggression::Tolerance,
    /// Items lost on the last deaths outside the Blightlands, waiting where the player fell.
    pub(crate) grave: Option<driftmoor_core::rules::death::Grave>,
    /// The world object that shows the grave.
    pub(crate) grave_obj: Option<usize>,
    /// Items from graves nobody came back to; any banker hands them over, for a fee.
    pub(crate) death_storage: Vec<ItemStack>,
    pub(crate) pending_interaction: Option<PendingInteraction>,
    /// The item being used on the object the player is walking to.
    pub(crate) pending_use: Option<ItemStack>,
    /// Make-X: what is being made over and over (see `making`).
    pub(crate) making: Option<crate::sim::making::Making>,
    pub(crate) player_hitsplats: Vec<HitSplat>,
    pub(crate) player_overhead: Option<(String, u8)>,
    pub(crate) player_firework_ticks: u8,
    pub(crate) chat_log: Vec<ChatMessage>,
    pub(crate) ui: UiState,
    pub(crate) cam_yaw: f32,
    pub(crate) cam_pitch: f32,
    pub(crate) cam_dist: f32,
    /// The distance the camera is easing toward (the wheel and +/- change this).
    pub(crate) cam_dist_target: f32,
    /// Where the mouse was last frame while the middle button drags the camera.
    pub(crate) cam_drag_from: Option<Vec2>,
    pub(crate) sfx: SoundBank,
    /// What happened since the frame loop last looked (sounds, music). See `event.rs`.
    pub(crate) events: Vec<Event>,
    /// What the alerts saw last tick.
    pub(crate) alert_state: crate::sim::alerts::AlertState,
    /// The player's options, saved with the character.
    pub(crate) settings: Settings,
    pub(crate) spec: special_combat::SpecialState,
    pub(crate) random_events: random_events::RandomEventManager,
    pub(crate) known_levels: std::collections::HashMap<Skill, u32>,
    /// Quest points at the last check (None after a load), to notice a finished quest.
    pub(crate) known_qp: Option<u32>,
    /// NPC ids are never reused, so stale references can't retarget a new NPC.
    pub(crate) next_npc_id: usize,
    /// The random-event visitor beside the player: (npc id, tick they leave).
    pub(crate) visitor: Option<(usize, u64)>,
    /// Where the bank/shop/Trading Post window was opened; walking away closes it.
    pub(crate) window_anchor: Option<TilePos>,
    /// The laid box trap's object id, and ticks until prey passes it (0 once it has).
    pub(crate) laid_trap: Option<(usize, u8)>,
    /// Ticks until the player has finished crossing an agility obstacle.
    pub(crate) agility_ticks: u8,
    /// Creative mode (`DRIFTMOOR_CREATIVE=1`): no-clip, no damage, teleporting.
    pub(crate) creative: bool,
    /// Creative mode: coordinates and names drawn over the world.
    pub(crate) creative_labels: bool,
    /// The character (save profile) being played.
    pub(crate) profile: String,
    /// False until a character has been picked, so the first login can reuse the world.
    pub(crate) session_started: bool,
    /// Getting-started guide, controls panel and area banner.
    pub(crate) help: help::HelpState,
    /// What the player is visibly doing (drives the animation).
    pub(crate) action: assets::anim::ActionState,
    /// Game ticks since start (lets the renderer tell fresh hitsplats from old ones).
    pub(crate) tick_count: u64,
    /// "+25 Woodcutting XP" drops floating over the game view.
    pub(crate) xp_drops: xp_drops::XpDrops,
    pub(crate) xp_globes: xp_globes::XpGlobes,
    /// XP gained per skill this session, with rates (the XP tracker tab).
    pub(crate) xp_tracker: driftmoor_core::trackers::XpTracker,
}

/// What a brand-new character carries: an OSRS-style starter kit and an empty bank.
pub(crate) fn starter_kit() -> (Inventory, Equipment, Vec<ItemStack>) {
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
        equipment.worn.insert(
            slot,
            ItemStack {
                id,
                amount: 1,
                noted: false,
            },
        );
    }
    (inventory, equipment, Vec::new())
}

impl GameState {
    pub(crate) async fn new() -> Self {
        let mut sfx = SoundBank::load().await;
        sfx.music.play(driftmoor_core::music::MOOR);
        Self::with_sound(sfx)
    }

    /// A game with no window or audio, driven entirely through `apply_command` and
    /// `game_tick` (used by the feature tests).
    #[cfg(test)]
    pub(crate) fn new_headless() -> Self {
        Self::with_sound(SoundBank::silent())
    }

    pub(crate) fn with_sound(sfx: SoundBank) -> Self {
        let world = World::new();
        let world_shops = world.shops.clone();
        let mut npcs = Vec::new();
        let mut next_npc_id = 1;

        let spawns = [
            // Millbrook & Fenwick
            (NpcKind::Cook, world.anchor("Millbrook cook")),
            (NpcKind::Guildmaster, world.anchor("Millbrook guildmaster")),
            (NpcKind::Pell, world.anchor("Millbrook Pell")),
            (NpcKind::Shopkeeper, world.anchor("Millbrook shopkeeper")),
            (NpcKind::Tailor, world.anchor("Millbrook tailor")),
            (NpcKind::Man, world.anchor("Millbrook man 1")),
            (NpcKind::Woman, world.anchor("Millbrook woman")),
            (NpcKind::Man, world.anchor("Millbrook man 2")),
            (
                NpcKind::Goblin,
                world.anchor("Millbrook goblin field goblin 1"),
            ),
            (
                NpcKind::Goblin,
                world.anchor("Millbrook goblin field goblin 2"),
            ),
            (
                NpcKind::Goblin,
                world.anchor("Millbrook goblin field goblin 3"),
            ),
            (
                NpcKind::Goblin,
                world.anchor("Millbrook goblin field goblin 4"),
            ),
            (NpcKind::Cow, world.anchor("Millbrook cow field cow 1")),
            (NpcKind::Cow, world.anchor("Millbrook cow field cow 2")),
            (NpcKind::Cow, world.anchor("Millbrook cow field cow 3")),
            (NpcKind::Cow, world.anchor("Millbrook cow field cow 4")),
            (NpcKind::Cow, world.anchor("Millbrook cow field cow 5")),
            (
                NpcKind::Chicken,
                world.anchor("Millbrook farm strip chicken 1"),
            ),
            (
                NpcKind::Chicken,
                world.anchor("Millbrook farm strip chicken 2"),
            ),
            (NpcKind::GiantFrog, world.anchor("Millbrook marsh frog 1")),
            (NpcKind::GiantFrog, world.anchor("Millbrook marsh frog 2")),
            // Raiders' Camp, Edgemere, Ashford Square & Trading Post
            (NpcKind::Orrin, world.anchor("Edgemere Orrin")),
            (NpcKind::Raider, world.anchor("Raiders' camp raider 1")),
            (NpcKind::Raider, world.anchor("Raiders' camp raider 2")),
            (NpcKind::Raider, world.anchor("Raiders' camp raider 3")),
            (NpcKind::Guard, world.anchor("Ashford square guard 1")),
            (NpcKind::Guard, world.anchor("Ashford square guard 2")),
            (NpcKind::Guard, world.anchor("Ashford square guard 3")),
            (NpcKind::MarketClerk, world.anchor("Trading Post clerk 1")),
            (NpcKind::MarketClerk, world.anchor("Trading Post clerk 2")),
            (NpcKind::DarkWizard, world.anchor("Ashford dark wizard")),
            // Blightlands, Cinder Isle Lair, & Warlord's Keep
            (
                NpcKind::LesserDemon,
                world.anchor("Blightlands lesser demon 1"),
            ),
            (
                NpcKind::LesserDemon,
                world.anchor("Blightlands lesser demon 2"),
            ),
            (NpcKind::Vyrnax, world.anchor("Vyrnax lair Vyrnax")),
            (NpcKind::WarlordGrukk, world.anchor("Keep Warlord Grukk")),
            // Crypt Lords Crypts & Ember Pits
            (NpcKind::Morvane, world.anchor("Crypts Morvane")),
            (NpcKind::Ulrich, world.anchor("Crypts Ulrich")),
            (NpcKind::Kessa, world.anchor("Crypts Kessa")),
            (NpcKind::Brannoc, world.anchor("Crypts Brannoc")),
            (NpcKind::Sylas, world.anchor("Crypts Sylas")),
            (NpcKind::Ezrin, world.anchor("Crypts Ezrin")),
            (NpcKind::Corwin, world.anchor("Fenwick Corwin")),
            (
                NpcKind::NightStalker,
                world.anchor("Millbrook marsh Night Stalker"),
            ),
            (NpcKind::Ada, world.anchor("Millbrook sheep farm Ada")),
            (NpcKind::Sheep, world.anchor("Millbrook sheep farm sheep 1")),
            (NpcKind::Sheep, world.anchor("Millbrook sheep farm sheep 2")),
            (NpcKind::Sheep, world.anchor("Millbrook sheep farm sheep 3")),
            (NpcKind::Sheep, world.anchor("Millbrook sheep farm sheep 4")),
            (NpcKind::Tomas, world.anchor("Ashford Tomas")),
            (NpcKind::Elsie, world.anchor("Millbrook Elsie")),
            (NpcKind::Aldwin, world.anchor("Millbrook Aldwin")),
            (NpcKind::Mirela, world.anchor("Ashford Mirela")),
            (NpcKind::Hollis, driftmoor_core::essence_mine::mage()),
            (
                NpcKind::Grubfoot,
                world.anchor("Millbrook goblin field Grubfoot"),
            ),
        ];
        // Everyone the world generator placed: townsfolk, shopkeepers, monsters, bosses.
        let spawns = spawns.into_iter().chain(world.npc_spawns.iter().copied());
        for (kind, pos) in spawns {
            npcs.push(Npc::new(next_npc_id, kind, pos));
            next_npc_id += 1;
        }

        let (inventory, equipment, bank) = starter_kit();
        let start = world.anchor("Millbrook start");
        let shopkeeper = world.anchor("Millbrook shopkeeper");

        let chat_log = vec![
            ChatMessage {
                sender: None,
                text: "Welcome to Driftmoor.".to_string(),
                is_trade: false,
                is_game: true,
                ..Default::default()
            },
            ChatMessage {
                sender: None,
                text: "Press F1 for help and controls. Right-click anything to see your options."
                    .to_string(),
                is_trade: false,
                is_game: true,
                ..Default::default()
            },
        ];

        Self {
            world,
            npcs,
            bots: SimBot::spawn_mmo_population(),
            projectiles: Vec::new(),
            pending_hits: Vec::new(),
            pending_drops: Vec::new(),
            clues: ClueState::default(),
            pvm: PvmState::default(),
            cw: BannerClashMatch::default(),
            keep: KeepState::default(),
            active_trade: None,
            player_pos: start,
            player_prev_pos: start,
            player_mid_pos: None,
            route: Vec::new(),
            player_path: VecDeque::new(),
            player_hp: 10,
            prayer_points: 1.0,
            run_energy: crate::rules::energy::MAX,
            running: true,
            run_invert: false,
            skills: SkillSet::default(),
            inventory,
            equipment,
            bank,
            shop: GeneralStore::default(),
            shops: std::iter::once(GeneralStore::default())
                .chain(world_shops.iter().map(|s| s.store.clone()))
                .collect(),
            shop_keepers: std::iter::once(shopkeeper)
                .chain(world_shops.iter().map(|s| s.keeper))
                .collect(),
            shop_index: 0,
            travel_from: None,
            last_trip: Default::default(),
            travel_last: false,
            climb_dir: None,
            market: TradingPost::default(),
            active_prayers: ActivePrayers::new(),
            combat_style: CombatStyle::Aggressive,
            quests: QuestLog::default(),
            attack_cooldown: 0,
            eat_delay: 0,
            bury_delay: 0,
            gather_clock: None,
            attacked_by: None,
            fighting: None,
            teleporting: None,
            path_goal: None,
            firemaking: None,
            forging: None,
            forge_choice: None,
            build_choice: None,
            drink_delay: 0,
            restore_ticks: 0,
            prayer_drain: 0,
            last_attacked: None,
            load_confirm_until: 0,
            home_teleport_cooldown: 0,
            minigame_teleport_cooldown: 0,
            bank_tabs: Default::default(),
            fairy_log: Vec::new(),
            thread_used: 0,
            music: Default::default(),
            music_area: None,
            music_pick: None,
            appearance: Default::default(),
            herb_patches: Vec::new(),
            quest_points_seen: 0,
            quest_status_seen: Default::default(),
            hp_regen_ticks: 0,
            hp_bar_ticks: 0,
            dying_ticks: 0,
            tolerance: Default::default(),
            grave: None,
            grave_obj: None,
            death_storage: Vec::new(),
            pending_interaction: None,
            pending_use: None,
            making: None,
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
            events: Vec::new(),
            alert_state: Default::default(),
            settings: Settings::default(),
            spec: special_combat::SpecialState::default(),
            random_events: random_events::RandomEventManager::default(),
            visitor: None,
            next_npc_id: 1_000_000,
            window_anchor: None,
            laid_trap: None,
            agility_ticks: 0,
            creative: false,
            creative_labels: false,
            profile: "Player".to_string(),
            session_started: false,
            help: help::HelpState::default(),
            action: assets::anim::ActionState::default(),
            tick_count: 0,
            xp_drops: xp_drops::XpDrops::default(),
            xp_globes: xp_globes::XpGlobes::default(),
            xp_tracker: Default::default(),
            known_qp: None,
            known_levels: Skill::ALL
                .iter()
                .map(|&s| (s, SkillSet::default().get_level(s)))
                .collect(),
        }
    }

    pub(crate) fn emit(&mut self, e: Event) {
        // Skills levelled together play the jingle once, not stacked on top of itself.
        if matches!(e, Event::Sound(Sfx::LevelUp) | Event::Screenshot(_))
            && self.events.contains(&e)
        {
            return;
        }
        self.events.push(e);
    }

    /// Presentation side: plays the sounds the simulation asked for since the last frame.
    pub(crate) fn play_events(&mut self) {
        use driftmoor_core::settings::Settings;
        let sfx_gain = Settings::gain(self.settings.sfx_volume);
        self.sfx.music.update(
            macroquad::time::get_frame_time(),
            Settings::gain(self.settings.music_volume),
        );
        for e in std::mem::take(&mut self.events) {
            match e {
                Event::Sound(s) => self.sfx.play(s, sfx_gain),
                Event::Music(on) => self.sfx.music.set_enabled(on),
                Event::Track(t) => self.sfx.music.play(t),
                Event::Alert => self.ui.alert_flash = Some(macroquad::time::get_time()),
                Event::Screenshot(shot) => {
                    if self.settings.auto_shots.wants(shot) {
                        self.ui.screenshot_due = Some(shot.tag());
                    }
                }
            }
        }
    }

    /// Keeps the newest `CHAT_LOG_MAX` chat lines; older ones fall off the top.
    pub(crate) fn trim_chat_log(&mut self) {
        let over = self.chat_log.len().saturating_sub(CHAT_LOG_MAX);
        self.chat_log.drain(..over);
        // Lines said this tick get its timestamp (bots and the player add them unstamped).
        for m in self.chat_log.iter_mut().rev() {
            if m.tick.is_some() {
                break;
            }
            m.tick = Some(self.tick_count);
        }
    }

    /// A repetitive skilling line ("You get some logs."): the Filtered game mode hides it.
    pub(crate) fn log_spam(&mut self, msg: impl Into<String>) {
        self.chat_log.push(ChatMessage {
            text: msg.into(),
            is_game: true,
            spam: true,
            ..Default::default()
        });
    }

    pub(crate) fn log_game(&mut self, msg: impl Into<String>) {
        self.chat_log.push(ChatMessage {
            sender: None,
            text: msg.into(),
            is_trade: false,
            is_game: true,
            ..Default::default()
        });
    }

    pub(crate) fn grant_xp(&mut self, skill: Skill, xp: u32) {
        self.skills.add_xp(skill, xp);
        self.announce_level_ups();
    }

    /// Grants XP given in tenths (a bronze bar is 6.2, an oak log 37.5); the skill keeps
    /// the tenths, so they add up and are saved.
    pub(crate) fn grant_xp_tenths(&mut self, skill: Skill, tenths: u32) {
        self.skills.add_xp_tenths(skill, tenths);
        self.announce_level_ups();
    }

    /// Announces any level gained since the last check, whatever granted the XP
    /// (combat, skilling modules, quests, slayer, lamps).
    pub(crate) fn announce_level_ups(&mut self) {
        for skill in Skill::ALL {
            let lvl = self.skills.get_level(skill);
            let known = self.known_levels.get(&skill).copied().unwrap_or(lvl);
            if lvl > known {
                self.player_firework_ticks = 6;
                self.emit(Event::Sound(Sfx::LevelUp));
                if skill == Skill::Hitpoints {
                    self.player_hp = (self.player_hp + (lvl - known)).min(lvl);
                }
                if skill == Skill::Prayer {
                    self.prayer_points = lvl as f32;
                }
                self.log_game(format!(
                    "Level up! Your {} level is now {}.",
                    skill.name(),
                    lvl
                ));
                let unlocked = driftmoor_core::rules::unlocks::unlocked_between(skill, known, lvl);
                if !unlocked.is_empty() {
                    self.log_game(format!("New: {}.", unlocked.join("; ")));
                }
                self.ui.level_up_popup = Some((skill, lvl));
                self.emit(Event::Screenshot(Shot::LevelUp));
            }
            self.known_levels.insert(skill, lvl);
        }
        // A finished quest raises the quest points.
        let qp = self.quests.total_qp();
        if self.known_qp.is_some_and(|known| qp > known) {
            self.emit(Event::Screenshot(Shot::Quest));
        }
        self.known_qp = Some(qp);
    }

    pub(crate) fn close_windows(&mut self) {
        self.ui.bank_open = false;
        self.ui.shop_open = false;
        self.ui.market_open = false;
        self.ui.market_buy.close();
        self.ui.quest_journal = None;
        self.ui.skill_guide = None;
        self.ui.lamp_open = false;
        self.ui.fairy_dial = None;
        self.ui.slayer_rewards = None;
        self.ui.makeover = None;
        self.window_anchor = None;
    }

    /// Make the shop whose keeper stands nearest `keeper` the one being browsed.
    pub(crate) fn select_shop(&mut self, keeper: TilePos) {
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

    /// Every shop, the browsed one included, restocks once a minute.
    pub(crate) fn tick_shops(&mut self) {
        if !self
            .tick_count
            .is_multiple_of(driftmoor_core::economy::RESTOCK_TICKS)
        {
            return;
        }
        self.shop.restock();
        for (i, shop) in self.shops.iter_mut().enumerate() {
            if i != self.shop_index {
                shop.restock();
            }
        }
    }

    /// All shops with the live one written back (for saving).
    pub(crate) fn all_shops(&self) -> Vec<GeneralStore> {
        let mut shops = self.shops.clone();
        if let Some(s) = shops.get_mut(self.shop_index) {
            *s = self.shop.clone();
        }
        shops
    }

    pub(crate) fn drop_overflow(&mut self) {
        let spilled: Vec<ItemStack> = self.inventory.overflow.drain(..).collect();
        if !spilled.is_empty() {
            self.log_game("Your inventory is full, so some items fall to the ground.");
        }
        for st in spilled {
            self.world.spawn_ground_item(st, self.player_pos);
        }
    }

    /// Lays the box trap from inventory slot `idx` on the player's tile, where it waits for
    /// prey (`tick_box_trap`).
    pub(crate) fn lay_box_trap(&mut self, idx: usize) {
        if self.laid_trap.is_some() {
            self.log_game("You already have a box trap set.");
            return;
        }
        let here = self.player_pos;
        if self.world.objects.iter().any(|o| o.pos == here) {
            self.log_game("You can't lay a trap here.");
            return;
        }
        self.inventory.remove_one_at(idx);
        let id = self
            .world
            .place_object(ObjectKind::BoxTrap(TrapState::Set), here);
        self.laid_trap = Some((id, hunter::prey_ticks()));
        self.action.play(Act::LayTrap, None, 3);
        self.log_game("You set up your box trap.");
    }

    /// Prey wanders past a set trap after a while and is caught, or escapes, on a roll
    /// that rises with Hunter level.
    pub(crate) fn tick_box_trap(&mut self) {
        let Some((id, t)) = self.laid_trap else {
            return;
        };
        if t == 0 {
            return;
        }
        if t > 1 {
            self.laid_trap = Some((id, t - 1));
            return;
        }
        self.laid_trap = Some((id, 0));
        let caught = hunter::SPARKHOPPER.roll(self.skills.get_level(Skill::Hunter));
        let state = if caught {
            TrapState::Caught
        } else {
            TrapState::Sprung
        };
        self.world.set_object_kind(id, ObjectKind::BoxTrap(state));
    }

    /// Checking a shaking trap takes the catch; any other trap is picked back up.
    pub(crate) fn take_box_trap(&mut self, obj: &crate::world::WorldObject) {
        if self.laid_trap.map(|(id, _)| id) != Some(obj.id) {
            return;
        }
        self.laid_trap = None;
        self.world.remove_object(obj.id);
        self.inventory.add_or_overflow(ItemId::BoxTrap, 1);
        self.action.play(Act::LayTrap, Some(obj.pos), 3);
        if obj.kind == ObjectKind::BoxTrap(TrapState::Caught) {
            self.inventory.add_or_overflow(ItemId::Sparkhopper, 1);
            self.log_game("You've caught a sparkhopper.");
            self.grant_xp(Skill::Hunter, hunter::SPARKHOPPER_XP);
        } else if obj.kind == ObjectKind::BoxTrap(TrapState::Sprung) {
            self.log_game("The trap is empty: whatever it was got away. You pick it up.");
        } else {
            self.log_game("You dismantle the trap.");
        }
    }
}
