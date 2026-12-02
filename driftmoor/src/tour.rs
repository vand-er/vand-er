//! Visual tour: `DRIFTMOOR_TOUR=<folder> driftmoor` steps through every screen of the
//! interface, saves a PNG of each into the folder, writes an index, and exits.
//! Use it to check the UI on any machine without clicking through by hand.

use crate::GameState;
use crate::combat::NpcKind;
use crate::item_models::{self, ItemModels};
use crate::types::{ItemId, ItemStack, SidebarTab, TilePos};
use crate::ui::{ChatFilter, ContextAction, MenuOption, RightClickMenu};
use macroquad::prelude::*;

/// Frames to let a screen settle (camera interpolation, icons) before capturing it.
const SETTLE_FRAMES: u32 = 8;

pub struct Tour {
    dir: std::path::PathBuf,
    step: usize,
    frame: u32,
    done: Vec<String>,
}

const STEPS: &[&str] = &[
    "inventory",
    "combat",
    "skills",
    "quests",
    "equipment",
    "prayer",
    "magic",
    "leaderboard",
    "music",
    "settings",
    "friends",
    "logout",
    "chat-trade-filter",
    "bank",
    "shop",
    "trading-post",
    "trade-window",
    "context-menu",
    "ground-items",
    "item-icons",
    "world-map",
    "edgemere",
    "ashford",
    "farms",
    "swamp-tower",
    "lake",
    "desert",
    "blightlands",
    "ember-pits",
    "dragon-lair",
];

impl Tour {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var_os("DRIFTMOOR_TOUR")?;
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).ok()?;
        Some(Self {
            dir,
            step: 0,
            frame: 0,
            done: Vec::new(),
        })
    }

    /// Whether the current step replaces the game screen with the icon gallery.
    pub fn showing_gallery(&self) -> bool {
        STEPS.get(self.step) == Some(&"item-icons")
    }

    pub fn showing_world_map(&self) -> bool {
        STEPS.get(self.step) == Some(&"world-map")
    }

    /// Draws the whole map, a few pixels per tile, for the "world-map" step.
    pub fn draw_world_map(world: &crate::world::World) {
        use crate::world::Terrain;
        clear_background(BLACK);
        let s = 4.0;
        for y in 0..crate::types::MAP_HEIGHT {
            for x in 0..crate::types::MAP_WIDTH {
                let c = match world.get_terrain(TilePos::new(x, y)) {
                    Terrain::Grass => Color::from_rgba(55, 110, 42, 255),
                    Terrain::DirtPath => Color::from_rgba(128, 105, 72, 255),
                    Terrain::StoneFloor => Color::from_rgba(125, 125, 130, 255),
                    Terrain::Water => Color::from_rgba(38, 88, 165, 255),
                    Terrain::Sand => Color::from_rgba(195, 180, 118, 255),
                    Terrain::Bridge => Color::from_rgba(110, 72, 38, 255),
                    Terrain::CastleWall => Color::from_rgba(225, 225, 225, 255),
                    Terrain::BlightAsh => Color::from_rgba(72, 68, 66, 255),
                    Terrain::BlightDitch => Color::from_rgba(210, 95, 30, 255),
                    Terrain::DarkGrass => Color::from_rgba(38, 86, 32, 255),
                    Terrain::Swamp => Color::from_rgba(66, 80, 48, 255),
                    Terrain::Wheat => Color::from_rgba(205, 172, 80, 255),
                    Terrain::WoodFloor => Color::from_rgba(118, 80, 46, 255),
                    Terrain::Rock => Color::from_rgba(96, 90, 82, 255),
                    Terrain::HouseWall => Color::from_rgba(235, 228, 210, 255),
                    Terrain::Fence => Color::from_rgba(120, 80, 42, 255),
                };
                draw_rectangle(x as f32 * s, y as f32 * s, s, s, c);
            }
        }
        for o in &world.objects {
            draw_rectangle(
                o.pos.x as f32 * s + 1.0,
                o.pos.y as f32 * s + 1.0,
                2.0,
                2.0,
                Color::from_rgba(20, 60, 20, 255),
            );
        }
        for (p, name) in &world.region_names {
            draw_text(name, p.x as f32 * s - 20.0, p.y as f32 * s, 14.0, WHITE);
        }
    }

    /// Called at the start of each frame; sets the game up for the current step.
    pub fn before_frame(&mut self, g: &mut GameState) {
        if self.frame != 0 {
            return;
        }
        // Reset to a clean slate for each step.
        g.ui.bank_open = false;
        g.ui.shop_open = false;
        g.ui.market_open = false;
        g.ui.leaderboard_open = false;
        g.ui.context_menu = None;
        g.ui.chat_filter = ChatFilter::All;
        g.ui.active_tab = SidebarTab::Inventory;
        if let Some(t) = g.active_trade.take() {
            t.cancel(&mut g.inventory);
        }
        let home = TilePos::new(34, 107);
        match STEPS[self.step] {
            "inventory" => g.teleport_player(home),
            "combat" => g.ui.active_tab = SidebarTab::Combat,
            "skills" => g.ui.active_tab = SidebarTab::Skills,
            "quests" => g.ui.active_tab = SidebarTab::Quests,
            "equipment" => g.ui.active_tab = SidebarTab::Equipment,
            "prayer" => g.ui.active_tab = SidebarTab::Prayer,
            "magic" => g.ui.active_tab = SidebarTab::Magic,
            "leaderboard" => {
                g.ui.active_tab = SidebarTab::Leaderboard;
                g.ui.leaderboard_open = true;
            }
            "music" => g.ui.active_tab = SidebarTab::Music,
            "settings" => g.ui.active_tab = SidebarTab::Settings,
            "friends" => g.ui.active_tab = SidebarTab::Friends,
            "logout" => g.ui.active_tab = SidebarTab::Logout,
            "chat-trade-filter" => g.ui.chat_filter = ChatFilter::Trade,
            "bank" => g.ui.bank_open = true,
            "shop" => g.ui.shop_open = true,
            "trading-post" => {
                g.inventory.add_or_overflow(ItemId::Coins, 100_000);
                g.execute_action(ContextAction::MarketPlaceBuy(ItemId::Shrimps, 10));
                g.inventory.add_or_overflow(ItemId::Logs, 1);
                g.execute_action(ContextAction::MarketPlaceSell(ItemId::Logs));
                g.ui.market_open = true;
            }
            "trade-window" => {
                let bot = g.bots[0].id;
                g.bots[0].pos = TilePos::new(home.x + 1, home.y);
                g.bots[0].prev_pos = g.bots[0].pos;
                g.execute_action(ContextAction::TradeWithBot(bot));
                if let Some(slot) = g
                    .inventory
                    .slots
                    .iter()
                    .position(|s| s.map(|s| s.id) == Some(ItemId::Coins))
                {
                    g.execute_action(ContextAction::TradeOfferInvSlot(slot));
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
                            target_name: "Goblin (level-2)".into(),
                            target_color: YELLOW,
                            action: ContextAction::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Take ".into(),
                            target_name: "Bones".into(),
                            target_color: ORANGE,
                            action: ContextAction::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Trade with ".into(),
                            target_name: "MillbrookGuide (level-34)".into(),
                            target_color: WHITE,
                            action: ContextAction::CastHomeTeleport,
                        },
                        MenuOption {
                            label: "Walk here".into(),
                            target_name: String::new(),
                            target_color: WHITE,
                            action: ContextAction::CastHomeTeleport,
                        },
                    ],
                });
            }
            "ground-items" => {
                let at = TilePos::new(60, 100);
                g.teleport_player(at);
                for (n, id) in item_models::all_items().into_iter().enumerate() {
                    let p = TilePos::new(at.x - 5 + (n % 10) as i32, at.y - 6 + (n / 10) as i32);
                    g.world.spawn_ground_item(ItemStack { id, amount: 1 }, p);
                }
            }
            "item-icons" => {}
            "world-map" => {}
            "edgemere" => g.teleport_player(TilePos::new(33, 38)),
            "ashford" => g.teleport_player(TilePos::new(88, 66)),
            "farms" => g.teleport_player(TilePos::new(72, 106)),
            "swamp-tower" => g.teleport_player(TilePos::new(17, 148)),
            "lake" => g.teleport_player(TilePos::new(64, 126)),
            "desert" => g.teleport_player(TilePos::new(101, 125)),
            "blightlands" => g.teleport_player(TilePos::new(60, 14)),
            "ember-pits" => {
                g.teleport_player(crate::pvm::EMBER_PIT_ARENA);
                g.pvm.ember_pit_wave = 4;
                g.spawn_ember_wave();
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
        for (n, id) in item_models::all_items().into_iter().enumerate() {
            let (x, y) = ((n % 12) as f32 * 84.0 + 10.0, (n / 12) as f32 * 76.0 + 10.0);
            draw_rectangle(x, y, 56.0, 56.0, Color::from_rgba(50, 42, 36, 255));
            models.draw_icon(id, x, y, 56.0);
            let name: String = id.def().name.chars().take(12).collect();
            draw_text(&name, x, y + 68.0, 13.0, WHITE);
        }
    }

    /// Called after everything is drawn; captures the screen when the step has settled.
    pub fn after_frame(&mut self) {
        self.frame += 1;
        if self.frame < SETTLE_FRAMES {
            return;
        }
        let name = STEPS[self.step];
        let file = self.dir.join(format!("{:02}-{}.png", self.step + 1, name));
        get_screen_data().export_png(&file.to_string_lossy());
        self.done
            .push(file.file_name().unwrap().to_string_lossy().to_string());
        self.step += 1;
        self.frame = 0;
        if self.step >= STEPS.len() {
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
