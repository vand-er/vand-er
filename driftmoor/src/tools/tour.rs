//! Visual tour: `DRIFTMOOR_TOUR=<folder> driftmoor` steps through every screen of the
//! interface, saves a PNG of each into the folder, writes an index, and exits.
//! Use it to check the UI on any machine without clicking through by hand.
//!
//! With `DRIFTMOOR_SHOTS="x,y,name;x,y,name[,dist[,yaw]]"` it instead stands at each
//! listed tile, saves `NN-name.png`, and exits (see `CREATIVE.md`).

use crate::GameState;
use crate::app::login::LoginScreen;
use crate::assets::item_models::{self, ItemModels};
use crate::combat::NpcKind;
use crate::render::text as font;
use crate::sim::command::Command;
use crate::types::{ItemId, ItemStack, SidebarTab, Skill, TilePos};
use crate::ui::{ChatFilter, MenuOption, RightClickMenu};
use macroquad::prelude::*;

/// Frames to let a screen settle (camera interpolation, icons) before capturing it.
const SETTLE_FRAMES: u32 = 8;

pub struct Tour {
    dir: std::path::PathBuf,
    /// The steps to take: the built-in `STEPS`, or `shot:x,y,name,dist,yaw` entries.
    steps: Vec<String>,
    step: usize,
    frame: u32,
    done: Vec<String>,
    /// `DRIFTMOOR_TOUR_LAYOUT=resizable`: every step in the Resizable client layout (with
    /// `DRIFTMOOR_WINDOW=WxH` for a bigger window).
    resizable: bool,
    /// `DRIFTMOOR_TOUR_FREEZE=1`: no game ticks run on their own and animation clocks stop, so
    /// two runs of the same code give the same pictures (for before/after comparisons).
    pub freeze: bool,
}

/// Animation steps take longer so the character has turned to face its target.
const ANIM_SETTLE_FRAMES: u32 = 24;

/// Poses captured by the animation part of the tour: `action@seconds`
/// (see anim_tour.rs).
const ANIM_STEPS: &[&str] = crate::tools::anim_tour::STEPS;

const STEPS: &[&str] = &[
    "login",
    "login-new-name",
    "login-look",
    "login-delete",
    "guide",
    "guide-skilling",
    "controls",
    "quest-tracker",
    "quest-journal",
    "inventory",
    "ward-poison-maxhit",
    "walk-flag",
    "combat",
    "skills",
    "quests",
    "equipment",
    "prayer",
    "magic",
    "leaderboard",
    "music",
    "settings",
    "settings-display",
    "settings-media",
    "settings-keys",
    "xp-globes",
    "friends",
    "logout",
    "loot-tracker",
    "xp-tracker",
    "chat-trade-filter",
    "bank",
    "bank-search",
    "skill-guide",
    "shop",
    "makeover",
    "tailor",
    "trading-post",
    "trading-post-search",
    "trading-post-buy",
    "trade-window",
    "context-menu",
    "ground-items",
    "item-icons",
    "world-map",
    "world-map-zoomed",
    "place:Millbrook",
    "place:Fenwick",
    "place:Ashford",
    "place:Trading Post",
    "place:Edgemere",
    "place:Whitehold",
    "place:Saltmouth",
    "place:Druidmere",
    "place:Hearthcoast",
    "place:Seer's Rest",
    "place:Ardenmoor",
    "place:Yarrowfort",
    "place:Grand Treehold",
    "place:Skjoldvik",
    "place:Godspire Keep",
    "place:Ashwatch Refuge",
    "place:Sandport",
    "place:Dunerest",
    "place:Hollowmere",
    "place:Ghostharbour",
    "place:Palmreach",
    "place:Brimharbour",
    "place:Leafhaven",
    "place:Crystalspire",
    "place:Deephammer",
    // Close-ups of a well and a fountain (x, y, camera distance, yaw, name).
    "shot:810,631,5,NaN,well",
    "shot:842,457,6,NaN,fountain",
    // Trees from the default camera: mixed woods, willows, snow pines, the haunted east,
    // and a close-up of someone beside a tree.
    "shot:617,603,20,0.78,trees-woods",
    "shot:742,626,20,0.78,trees-willows",
    "shot:412,162,20,0.78,trees-snow",
    "shot:1155,443,20,0.78,trees-haunted",
    "shot:792,619,7,0.78,trees-close",
    // Rolling hills on open land (terrain height).
    "shot:700,460,22,0.78,hills",
    "shot:700,465,7,2.4,hills-close",
    // Mountains as raised ground: a road through a pass, crags, a desert hill.
    "shot:552,398,22,0.78,mountain-pass",
    "shot:576,264,24,0.78,mountain-crags",
    "shot:968,752,20,0.78,mountain-desert",
    // Water below its banks: a diagonal river, a bridge, a close look at a shore.
    "shot:630,650,18,0.78,water-diagonal",
    "shot:640,670,16,0.78,water-bridge",
    "shot:630,650,7,2.4,water-close",
    // A raised bridge over Millbrook's river, and a pier's broad end on posts.
    "shot:866,581,10,0.78,bridge",
    "shot:866,581,8,2.4,bridge-low",
    "shot:503,469,8,2.4,pier",
    // Frostpeak's snowy summit, wide and close.
    "shot:678,404,26,0.78,frostpeak",
    "shot:678,402,11,0.78,frostpeak-close",
    // Biome borders: the frozen north, the troll highlands, the Blightlands, the desert.
    "shot:470,240,24,0.78,border-snow",
    "shot:575,300,24,0.78,border-troll",
    "shot:800,378,24,0.78,border-blight",
    "shot:930,530,24,0.78,border-desert",
    "shot:982,300,24,0.78,border-blight-east",
    // The Blightlands ditch (#194): its dug trench, a road's causeway over it, and the
    // bones, stones, dead tufts and dead trees on the ash beyond.
    "shot:790,378,7,0.78,ditch-close",
    "shot:886,378,10,2.4,ditch-crossing",
    "shot:800,340,20,0.78,blight-litter",
    // Ardenmoor's market square, wide and close.
    "shot:378,547,9,1.57,market",
    "shot:389,558,14,-1.57,market-south",
    "shot:396,557,6,-1.2,market-fish",
    // Signposts at road junctions: a four-way outside Ashford and a fork by Coalcart Mine.
    "shot:807,451,3,-0.6,signpost",
    "shot:365,405,5,NaN,signpost-fork",
    // Ships moored at Hearthcoast's pier and at Corsair Isle, a glider platform in the
    // fields, and a river landing with no ship in.
    "shot:505,463,20,1.2,ship",
    "shot:1219,832,16,0.5,ship-corsair",
    "shot:928,453,10,2.4,glider",
    "shot:990,435,5,NaN,landing",
    // Boss arenas (#100): the lair's crags, the walled Crypts, the Ember Pits crater.
    "shot:683,112,22,0.78,arena-lair",
    "shot:1124,566,14,2.0,arena-crypts",
    "shot:558,680,20,0.78,arena-pits",
    // The essence cavern's pale outcrops round its portal, and Magus Hollis by the air altar.
    "shot:165,1203,13,0.8,essence-cavern",
    "shot:851,621,10,NaN,magus-hollis",
    "blightlands",
    "ember-pits",
    "dragon-lair",
];

impl Tour {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var_os("DRIFTMOOR_TOUR")?;
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).ok()?;
        // DRIFTMOOR_SHOTS=x,y,name;... captures just those places; otherwise the
        // built-in steps, narrowed by DRIFTMOOR_TOUR_ONLY=<prefix> (e.g. "anim:").
        let steps: Vec<String> = match std::env::var("DRIFTMOOR_SHOTS") {
            Ok(shots) => {
                let steps = Self::parse_shots(&shots);
                if steps.is_empty() {
                    eprintln!("DRIFTMOOR_SHOTS has no valid \"x,y,name\" entries");
                    std::process::exit(2);
                }
                steps
            }
            Err(_) => {
                let only = std::env::var("DRIFTMOOR_TOUR_ONLY").unwrap_or_default();
                STEPS
                    .iter()
                    .map(|s| s.to_string())
                    .chain(ANIM_STEPS.iter().map(|s| format!("anim:{s}")))
                    .filter(|s| s.starts_with(&only))
                    .collect()
            }
        };
        if steps.is_empty() {
            return None;
        }
        // The tour's characters live in the tour folder, never with the player's saves.
        let data = dir.join("data");
        let _ = std::fs::remove_dir_all(&data);
        // SAFETY: called once at startup, before the game starts any threads of its own.
        unsafe { std::env::set_var("DRIFTMOOR_DATA_DIR", &data) };
        Some(Self {
            dir,
            steps,
            step: 0,
            frame: 0,
            done: Vec::new(),
            resizable: std::env::var("DRIFTMOOR_TOUR_LAYOUT").is_ok_and(|v| v == "resizable"),
            freeze: std::env::var("DRIFTMOOR_TOUR_FREEZE").is_ok_and(|v| v == "1"),
        })
    }

    /// `x,y,name[,dist[,yaw]]` entries separated by `;` -> `shot:...` steps.
    fn parse_shots(spec: &str) -> Vec<String> {
        spec.split(';')
            .filter_map(|e| {
                let f: Vec<&str> = e.split(',').map(str::trim).collect();
                let (x, y) = (
                    f.first()?.parse::<i32>().ok()?,
                    f.get(1)?.parse::<i32>().ok()?,
                );
                let name = f
                    .get(2)
                    .filter(|n| !n.is_empty())
                    .map(|n| n.to_string())
                    .unwrap_or(format!("{x}-{y}"));
                let dist: f32 = f.get(3).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                let yaw: f32 = f.get(4).and_then(|v| v.parse().ok()).unwrap_or(f32::NAN);
                Some(format!("shot:{x},{y},{dist},{yaw},{name}"))
            })
            .collect()
    }

    fn current(&self) -> &str {
        self.steps.get(self.step).map(String::as_str).unwrap_or("")
    }

    /// Whether the current step replaces the game screen with the icon gallery.
    pub fn showing_gallery(&self) -> bool {
        self.current() == "item-icons"
    }

    pub fn showing_world_map(&self) -> bool {
        self.current() == "world-map"
    }

    /// File-name-safe step name.
    fn file_name(step: &str) -> String {
        let step = match step.strip_prefix("shot:") {
            Some(rest) => rest.splitn(5, ',').nth(4).unwrap_or(rest),
            None => step,
        };
        step.replace("place:", "")
            .replace([' ', '\'', '/', ',', ':', '@'], "-")
            .to_lowercase()
    }

    /// Draws the whole surface, scaled to the window, with the place names.
    pub fn draw_world_map(world: &crate::world::World) {
        clear_background(Color::from_rgba(20, 40, 80, 255));
        let tex = crate::ui::build_world_map(world);
        let s = (screen_width() / crate::types::MAP_WIDTH as f32)
            .min(screen_height() / crate::types::SURFACE_H as f32);
        draw_texture_ex(
            &tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(
                    crate::types::MAP_WIDTH as f32 * s,
                    crate::types::SURFACE_H as f32 * s,
                )),
                ..Default::default()
            },
        );
        for l in &world.labels {
            if l.pos.y < crate::types::SURFACE_H
                && matches!(
                    l.kind,
                    crate::worldgen::LabelKind::City | crate::worldgen::LabelKind::Town
                )
            {
                font::centred_hard_shadow(
                    l.name,
                    l.pos.x as f32 * s,
                    l.pos.y as f32 * s,
                    12.0,
                    WHITE,
                );
            }
        }
    }

    /// Called each frame while the login screen is up. Returns true when the current
    /// step is a login-screen step (to be captured); false means "start playing".
    pub fn before_login_frame(&mut self, screen: &mut LoginScreen, g: &GameState) -> bool {
        let step = self.current().to_string();
        if !step.starts_with("login") {
            return false;
        }
        if self.frame != 0 {
            return true;
        }
        match step.as_str() {
            "login" => {
                // A few characters to choose from.
                for (name, xp) in [
                    ("Rowan", 2_000u32),
                    ("Mira of Fen", 40_000),
                    ("Old Tobias", 900_000),
                ] {
                    let mut d = g.save_data();
                    d.player_name = name.to_string();
                    for skill in crate::types::Skill::ALL {
                        d.skills.add_xp(skill, xp / (1 + skill as u32 % 4));
                    }
                    let _ = crate::save::save_profile(name, &d);
                }
                screen.show_list();
            }
            "login-new-name" => {
                screen.show_new_name("Rowan", Some("A character called Rowan already exists."))
            }
            "login-look" => {
                let look = driftmoor_core::appearance::Appearance {
                    build: driftmoor_core::appearance::Build::Slight,
                    hair_style: 5,
                    hair: 4,
                    top: 5,
                    bottoms: 3,
                    shoes: 2,
                    ..Default::default()
                };
                screen.show_creator("Rowan", look, 0.9);
            }
            "login-delete" => screen.show_delete_confirm(),
            _ => {}
        }
        true
    }

    /// Called at the start of each frame; sets the game up for the current step.
    pub fn before_frame(&mut self, g: &mut GameState) {
        if self.frame != 0 {
            if let Some(anim_step) = self.current().strip_prefix("anim:") {
                crate::tools::anim_tour::every_frame(g, anim_step, self.frame);
            }
            return;
        }
        g.help.guide_page = None;
        g.help.controls_open = false;
        // Reset to a clean slate for each step.
        g.ui.bank_open = false;
        g.ui.shop_open = false;
        g.ui.market_open = false;
        g.ui.leaderboard_open = false;
        g.ui.makeover = None;
        g.ui.context_menu = None;
        g.settings.chat_filter = ChatFilter::All;
        g.ui.active_tab = SidebarTab::Inventory;
        if self.resizable {
            g.settings.display.layout = driftmoor_core::settings::ClientLayout::Resizable;
        }
        if let Some(t) = g.active_trade.take() {
            t.cancel(&mut g.inventory);
        }
        let home = g.world.anchor("Millbrook start");
        crate::assets::anim::freeze_time(self.freeze.then_some(0.0));
        let step = self.current().to_string();
        if let Some(anim_step) = step.strip_prefix("anim:") {
            crate::tools::anim_tour::setup(g, anim_step);
            return;
        }
        match step.as_str() {
            "guide" => {
                g.teleport_player(home);
                g.help.guide_page = Some(0);
            }
            "guide-skilling" => g.help.guide_page = Some(3),
            "controls" => g.help.controls_open = true,
            "quest-tracker" => {
                g.ui.active_tab = SidebarTab::Quests;
                g.quests.harvest_feast = crate::quests::QuestStatus::InProgress;
                g.quests.wool_for_the_weaver = crate::quests::QuestStatus::InProgress;
                g.inventory.add_or_overflow(ItemId::Egg, 1);
                g.inventory.add_or_overflow(ItemId::Wool, 4);
            }
            "quest-journal" => {
                // Harvest Feast is in progress with the egg in hand: step 2 of 3.
                g.ui.active_tab = SidebarTab::Quests;
                g.ui.quest_journal = Some(crate::quests::QuestId::HarvestFeast);
            }
            "inventory" => {
                g.ui.quest_journal = None;
                g.teleport_player(home);
            }
            "walk-flag" => {
                // A walk under way: the flag on the minimap and the outline on the ground.
                let p = g.player_pos;
                g.player_path = [
                    TilePos::new(p.x + 3, p.y - 2),
                    TilePos::new(p.x + 5, p.y - 4),
                ]
                .into_iter()
                .collect();
            }
            "combat" => {
                g.player_path.clear();
                g.active_prayers.clear();
                g.spec.poison.cure();
                g.player_hitsplats.clear();
                g.ui.active_tab = SidebarTab::Combat;
            }
            "ward-poison-maxhit" => {
                // The overhead Ward badge, the green poisoned Hitpoints orb and a
                // gold-trimmed max-hit splat, all at once.
                g.active_prayers.insert(crate::types::Prayer::WardMelee);
                g.spec.poison.inflict(3);
                g.player_hitsplats.push(crate::types::HitSplat {
                    ticks_remaining: 200,
                    ..crate::types::HitSplat::new(14, crate::types::SplatKind::MaxHit)
                });
                for (damage, kind) in [
                    (0, crate::types::SplatKind::Damage),
                    (3, crate::types::SplatKind::Poison),
                    (12, crate::types::SplatKind::Damage),
                ] {
                    g.player_hitsplats.push(crate::types::HitSplat {
                        ticks_remaining: 200,
                        ..crate::types::HitSplat::new(damage, kind)
                    });
                }
                // The opponent box on the nearest monster, and a Slayer task under it.
                let me = g.player_pos;
                if let Some(n) = g
                    .npcs
                    .iter()
                    .filter(|n| n.kind.stats().attackable)
                    .min_by_key(|n| n.pos.chebyshev_distance(me))
                {
                    g.fighting = Some((crate::PendingInteraction::AttackNpc(n.id), g.tick_count));
                }
                g.pvm.assign_slayer_task(&g.skills);
                g.skills.boost(crate::types::Skill::Attack, 4);
            }
            "skills" => {
                g.fighting = None;
                g.pvm.slayer_task = None;
                g.skills.boosts.clear();
                g.ui.active_tab = SidebarTab::Skills;
            }
            "quests" => g.ui.active_tab = SidebarTab::Quests,
            "equipment" => g.ui.active_tab = SidebarTab::Equipment,
            "prayer" => g.ui.active_tab = SidebarTab::Prayer,
            "magic" => g.ui.active_tab = SidebarTab::Magic,
            "leaderboard" => {
                g.ui.active_tab = SidebarTab::Leaderboard;
                g.ui.leaderboard_open = true;
            }
            "music" => {
                // A few places visited: some tracks green, the rest still red.
                for t in [3, 5, 10] {
                    g.music.unlock(t);
                }
                g.music_area = Some(driftmoor_core::music::track_at(&g.world, g.player_pos));
                if let Some(t) = g.music_area {
                    g.music.unlock(t);
                }
                g.ui.active_tab = SidebarTab::Music;
            }
            "settings" => {
                g.ui.active_tab = SidebarTab::Settings;
                g.ui.settings_page = 0;
            }
            "settings-display" => {
                g.ui.active_tab = SidebarTab::Settings;
                g.ui.settings_page = 1;
            }
            "settings-media" => {
                g.ui.active_tab = SidebarTab::Settings;
                g.ui.settings_page = 2;
            }
            "settings-keys" => {
                g.ui.active_tab = SidebarTab::Settings;
                g.ui.settings_page = 3;
            }
            "xp-globes" => {
                g.settings.display.xp_globes = true;
                // Known XP first, so the gains below light globes.
                g.xp_globes.reset(&g.skills);
                for skill in [Skill::Mining, Skill::Smithing, Skill::Attack] {
                    g.skills.add_xp(skill, 300);
                }
            }
            "friends" => g.ui.active_tab = SidebarTab::Friends,
            "logout" => g.ui.active_tab = SidebarTab::Logout,
            "loot-tracker" => {
                let at = g.player_pos;
                for kind in [
                    NpcKind::Goblin,
                    NpcKind::Goblin,
                    NpcKind::Cow,
                    NpcKind::Vyrnax,
                ] {
                    g.handle_npc_death(kind, at);
                }
                g.ui.active_tab = SidebarTab::Loot;
            }
            "xp-tracker" => {
                for (skill, xp) in [
                    (crate::types::Skill::Fishing, 40),
                    (crate::types::Skill::Attack, 64),
                ] {
                    for _ in 0..3 {
                        g.skills.add_xp(skill, xp);
                        g.game_tick();
                    }
                }
                g.ui.active_tab = SidebarTab::XpTracker;
            }
            "chat-trade-filter" => g.settings.chat_filter = ChatFilter::Trade,
            "bank" => {
                // A full bank (so it scrolls) with an emptied line kept as a placeholder.
                g.ui.bank_open = true;
                g.settings.bank_placeholders = true;
                for (k, id) in [
                    ItemId::Wool,
                    ItemId::Stake,
                    ItemId::Antipoison,
                    ItemId::Baguette,
                    ItemId::Kebab,
                    ItemId::Beer,
                    ItemId::DeathRune,
                    ItemId::BloodRune,
                    ItemId::Knife,
                    ItemId::Needle,
                    ItemId::LeatherBody,
                    ItemId::GrimySagewort,
                    ItemId::CleanSagewort,
                    ItemId::VialOfWater,
                    ItemId::AttackPotion,
                    ItemId::RawEssence,
                    ItemId::BoxTrap,
                    ItemId::Hammer,
                    ItemId::Plank,
                    ItemId::SagewortSeed,
                    ItemId::Coins,
                    ItemId::BronzeSword,
                    ItemId::IronScimitar,
                    ItemId::SteelScimitar,
                    ItemId::CobaltScimitar,
                    ItemId::OrichalcumScimitar,
                    ItemId::StarmetalScimitar,
                    ItemId::WoodenShield,
                    ItemId::IronKiteshield,
                    ItemId::StarmetalKiteshield,
                    ItemId::AntiDragonShield,
                    ItemId::BronzePlatebody,
                    ItemId::Logs,
                    ItemId::OakLogs,
                    ItemId::Shrimps,
                ]
                .into_iter()
                .enumerate()
                {
                    g.bank.push(ItemStack {
                        id,
                        amount: 1 + k as u32 * 7,
                        noted: false,
                    });
                }
                g.bank[3].amount = 0;
                // Weapons in tab 1, shields in tab 2.
                for id in [
                    ItemId::BronzeSword,
                    ItemId::IronScimitar,
                    ItemId::SteelScimitar,
                ] {
                    g.bank_tabs.set(id, 1);
                }
                for id in [ItemId::WoodenShield, ItemId::IronKiteshield] {
                    g.bank_tabs.set(id, 2);
                }
            }
            "bank-search" => {
                g.ui.bank_open = true;
                for id in [
                    ItemId::Logs,
                    ItemId::Coins,
                    ItemId::OakLogs,
                    ItemId::Shrimps,
                ] {
                    g.bank.push(ItemStack {
                        id,
                        amount: 20,
                        noted: false,
                    });
                }
                g.ui.bank_search = Some("log".to_string());
            }
            "skill-guide" => {
                g.ui.active_tab = SidebarTab::Skills;
                g.ui.skill_guide = Some(Skill::Magic);
                g.ui.level_up_popup = Some((Skill::Woodcutting, 15));
            }
            "shop" => g.ui.shop_open = true,
            "makeover" => {
                g.appearance = driftmoor_core::appearance::Appearance {
                    hair_style: 2,
                    beard: 3,
                    hair: 1,
                    top: 2,
                    ..Default::default()
                };
                g.open_makeover();
                if let Some(c) = g.ui.makeover.as_mut() {
                    c.hold(0.6);
                }
            }
            "tailor" => {
                // The tailor in Millbrook, and a player in a look of their own beside her.
                g.appearance = driftmoor_core::appearance::Appearance {
                    build: driftmoor_core::appearance::Build::Slight,
                    skin: 4,
                    hair_style: 3,
                    hair: 0,
                    top: 3,
                    bottoms: 2,
                    shoes: 2,
                    ..Default::default()
                };
                if let Some(n) = g
                    .npcs
                    .iter()
                    .find(|n| n.kind == crate::combat::NpcKind::Tailor)
                {
                    let p = crate::types::TilePos::new(n.pos.x + 1, n.pos.y);
                    g.teleport_player(p);
                }
                g.cam_yaw = 0.5;
                g.cam_dist = 5.5;
                g.cam_dist_target = 5.5;
                g.cam_pitch = 0.45;
            }
            "trading-post" => {
                g.inventory.add_or_overflow(ItemId::Coins, 100_000);
                let price = crate::economy::TradingPost::market_guide_price(ItemId::Shrimps);
                g.apply_command(Command::MarketPlaceBuy(ItemId::Shrimps, 10, price));
                g.inventory.add_or_overflow(ItemId::Logs, 1);
                g.apply_command(Command::MarketPlaceSell(ItemId::Logs));
                g.ui.market_open = true;
            }
            "trading-post-search" => {
                g.ui.market_open = true;
                g.ui.market_buy.open = true;
                g.ui.market_buy.search = Some("sc".to_string());
            }
            "trading-post-buy" => {
                g.inventory.add_or_overflow(ItemId::Coins, 100_000);
                g.ui.market_open = true;
                g.ui.market_buy.open = true;
                g.ui.market_buy.choose(ItemId::StarmetalScimitar);
                if let Some(d) = g.ui.market_buy.draft.as_mut() {
                    d.quantity = 3;
                    d.step_price(true);
                }
            }
            "trade-window" => {
                let bot = g.bots[0].id;
                g.bots[0].pos = TilePos::new(home.x + 1, home.y);
                g.bots[0].prev_pos = g.bots[0].pos;
                g.apply_command(Command::TradeWithBot(bot));
                if let Some(slot) = g
                    .inventory
                    .slots
                    .iter()
                    .position(|s| s.map(|s| s.id) == Some(ItemId::Coins))
                {
                    g.apply_command(Command::TradeOfferInvSlot(slot, u32::MAX));
                }
            }
            "context-menu" => {
                // Open where the mouse is, as a real right-click would.
                let (mx, my) = mouse_position();
                g.ui.context_menu = Some(RightClickMenu {
                    x: (mx - 100.0).max(20.0),
                    y: (my - 50.0).max(20.0),
                    options: vec![
                        MenuOption {
                            label: "Attack ".into(),
                            target_name: "Goblin".into(),
                            target_color: YELLOW,
                            target_level: Some((2, 3)),
                            action: Command::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Take ".into(),
                            target_name: "Bones".into(),
                            target_color: ORANGE,
                            target_level: None,
                            action: Command::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Trade with ".into(),
                            target_name: "MillbrookGuide".into(),
                            target_color: WHITE,
                            target_level: Some((34, 3)),
                            action: Command::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Walk here".into(),
                            target_name: String::new(),
                            target_color: WHITE,
                            target_level: None,
                            action: Command::CastHomeTeleport,
                        },
                    ],
                });
            }
            "ground-items" => {
                let at = g.world.anchor("Millbrook farm strip");
                g.teleport_player(at);
                for (n, id) in item_models::all_items().into_iter().enumerate() {
                    let p = TilePos::new(at.x - 5 + (n % 10) as i32, at.y - 6 + (n / 10) as i32);
                    g.world.spawn_ground_item(
                        ItemStack {
                            id,
                            amount: 1,
                            noted: false,
                        },
                        p,
                    );
                }
            }
            "item-icons" => {}
            "world-map" => {
                g.ui.world_map = None;
            }
            "world-map-zoomed" => {
                g.teleport_player(home);
                g.ui.world_map = Some(crate::ui::WorldMapView {
                    zoom: 1.6,
                    center: vec2(home.x as f32, home.y as f32 - 60.0),
                    ..crate::ui::WorldMapView::whole()
                });
            }
            step if step.starts_with("place:") => {
                g.ui.world_map = None;
                let name = &step[6..];
                if let Some(l) = g.world.labels.iter().find(|l| l.name == name) {
                    let target = l.pos;
                    let dest = (0..15)
                        .flat_map(|r| {
                            (-r..=r).flat_map(move |dy| {
                                (-r..=r).map(move |dx| TilePos::new(target.x + dx, target.y + dy))
                            })
                        })
                        .find(|p| g.world.is_tile_walkable(*p));
                    if let Some(d) = dest {
                        g.teleport_player(d);
                    }
                }
            }
            "blightlands" => {
                g.ui.world_map = None;
                g.teleport_player(g.world.anchor("Blightlands demons"));
            }
            "ember-pits" => {
                g.teleport_player(crate::pvm::ember_pit_arena());
                g.pvm.ember_pit_wave = 4;
                g.spawn_ember_wave();
            }
            step if step.starts_with("shot:") => {
                g.ui.world_map = None;
                let f: Vec<&str> = step[5..].splitn(5, ',').collect();
                let num = |i: usize| {
                    f.get(i)
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(f32::NAN)
                };
                g.teleport_player(TilePos::new(num(0) as i32, num(1) as i32));
                if num(2) > 0.0 {
                    g.cam_dist = num(2).clamp(6.0, 50.0);
                    g.cam_dist_target = g.cam_dist;
                }
                if num(3).is_finite() {
                    g.cam_yaw = num(3);
                }
            }
            "dragon-lair" => {
                if let Some(n) = g.npcs.iter().find(|n| n.kind == NpcKind::Vyrnax) {
                    let p = TilePos::new(n.pos.x + 3, n.pos.y + 3);
                    g.teleport_player(p);
                }
            }
            _ => {}
        }
    }

    /// Draws the full-screen icon gallery for the "item-icons" step.
    pub fn draw_gallery(models: &ItemModels) {
        clear_background(Color::from_rgba(70, 60, 50, 255));
        // 13 a row, so every item fits on the 1020x671 window.
        for (n, id) in item_models::all_items().into_iter().enumerate() {
            let (x, y) = ((n % 13) as f32 * 78.0 + 4.0, (n / 13) as f32 * 60.0 + 3.0);
            draw_rectangle(x, y, 48.0, 48.0, Color::from_rgba(50, 42, 36, 255));
            models.draw_icon(id, x, y, 48.0);
            // Cut to leave a gap before the next column.
            font::text(
                &font::fit(id.def().name, 11.0, 74.0),
                x,
                y + 57.0,
                11.0,
                WHITE,
            );
        }
    }

    /// Called after everything is drawn; captures the screen when the step has settled.
    pub fn after_frame(&mut self) {
        self.frame += 1;
        let settle = if self.current().starts_with("anim:") {
            ANIM_SETTLE_FRAMES
        } else {
            SETTLE_FRAMES
        };
        if self.frame < settle {
            return;
        }
        let name = self.current();
        let file = self.dir.join(format!(
            "{:02}-{}.png",
            self.step + 1,
            Self::file_name(name)
        ));
        get_screen_data().export_png(&file.to_string_lossy());
        self.done
            .push(file.file_name().unwrap().to_string_lossy().to_string());
        self.step += 1;
        self.frame = 0;
        if self.step >= self.steps.len() {
            let index = format!(
                "# Driftmoor visual tour\n\n{} screens captured.\n\n{}\n",
                self.done.len(),
                self.done
                    .iter()
                    .map(|f| format!("![{f}]({f})"))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            );
            let _ = std::fs::write(self.dir.join("index.md"), index);
            println!(
                "Tour complete: {} screenshots in {}",
                self.done.len(),
                self.dir.display()
            );
            std::process::exit(0);
        }
    }
}
