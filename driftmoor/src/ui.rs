//! The fixed-frame interface: game view, minimap and orbs, the tabbed side panel, the
//! filterable chat box, and modal windows (bank, shop, Trading Post, trade).
//! Everything is laid out in the fixed coordinates from `frame.rs`.

use crate::bots::SimBot;
use crate::combat::Npc;
use crate::economy::{GeneralStore, TradingPost};
use crate::frame::{self, TabIcon, *};
use crate::item_models::ItemModels;
use crate::items::{Equipment, Inventory};
use crate::quests::{QuestId, QuestLog, QuestStatus};
use crate::types::{
    ChatMessage, CombatStyle, EquipSlot, INVENTORY_SIZE, ItemId, ItemStack, Prayer, SidebarTab,
    Skill, SkillSet, TilePos,
};
use crate::world::World;
use macroquad::prelude::*;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub enum ContextAction {
    TradeWithBot(usize),
    TradeOfferInvSlot(usize),
    TradeAccept,
    TradeDecline,
    ToggleLeaderboard,
    WalkHere(TilePos),
    InteractObject(usize),
    AttackNpc(usize),
    AttackBot(usize),
    TalkNpc(usize),
    TakeGroundItem(usize),
    UseInventorySlot(usize),
    DropInventorySlot(usize),
    UnequipSlot(EquipSlot),
    DepositInventorySlot(usize),
    WithdrawBankIndex(usize),
    DepositAll,
    CloseBank,
    ShopBuyIndex(usize),
    ShopSellSlot(usize),
    CloseShop,
    MarketPlaceBuy(ItemId, u32),
    MarketPlaceSell(ItemId),
    MarketCollectSlot(usize),
    CloseGe,
    TogglePrayer(Prayer),
    SetCombatStyle(CombatStyle),
    CastHomeTeleport,
    CastFlameBolt,
    CastFrostStorm,
    CastCrimsonDrain,
    ToggleSpecialAttack,
    CastGustBolt,
    ToggleMuteMusic,
    SaveGame,
    LoadGame,
    /// Save and close the game.
    Logout,
    /// Take a transport network to the given stop (index into `World::stations`).
    Travel(usize),
    /// Cast a city teleport (index into `spells::TELEPORTS`).
    CastTeleport(usize),
    /// Print an examine text in the chat.
    Examine(String),
}

#[derive(Debug, Clone)]
pub struct MenuOption {
    pub label: String,
    pub target_name: String,
    pub target_color: Color,
    pub action: ContextAction,
}

pub struct RightClickMenu {
    pub x: f32,
    pub y: f32,
    pub options: Vec<MenuOption>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatFilter {
    All,
    Game,
    Public,
    Trade,
}

pub struct UiState {
    pub active_tab: SidebarTab,
    pub bank_open: bool,
    pub shop_open: bool,
    pub market_open: bool,
    pub chat_input: String,
    pub typing_chat: bool,
    pub context_menu: Option<RightClickMenu>,
    pub hover_text: String,
    /// True while the leaderboard tab is showing (H toggles it).
    pub leaderboard_open: bool,
    pub bank_scroll: usize,
    pub chat_filter: ChatFilter,
    /// Inventory slot under the mouse, for the item tooltip.
    pub hovered_item: Option<String>,
    /// Set when the compass is clicked; the camera turns back to its default heading.
    pub reset_camera: bool,
    /// The full world map, when open.
    pub world_map: Option<WorldMapView>,
    /// The world map picture, built the first time the map is opened.
    pub world_map_tex: Option<Texture2D>,
    /// The quest whose journal page is open (click a quest in the Quests tab).
    pub quest_journal: Option<QuestId>,
}

/// Pan and zoom of the open world map.
pub struct WorldMapView {
    /// Map tiles per screen pixel is 1 / zoom.
    pub zoom: f32,
    /// The tile at the centre of the view.
    pub center: Vec2,
    pub drag_from: Option<Vec2>,
}

/// Height of the world map's title bar; the map itself is drawn below it.
const MAP_BAR_H: f32 = 26.0;

impl WorldMapView {
    /// The map area of the game view (below the title bar).
    pub fn area() -> Rect {
        Rect::new(VIEW_X, VIEW_Y + MAP_BAR_H, VIEW_W, VIEW_H - MAP_BAR_H)
    }

    /// The zoom at which the whole continent fits the map area.
    pub fn fit_zoom() -> f32 {
        let a = Self::area();
        (a.w / crate::types::MAP_WIDTH as f32).min(a.h / crate::types::SURFACE_H as f32)
    }

    /// The whole continent at once.
    pub fn whole() -> Self {
        Self { zoom: Self::fit_zoom(), center: Self::world_center(), drag_from: None }
    }

    /// Toggles between the whole continent and a closer look around `home`.
    pub fn toggle_whole(&mut self, home: Vec2) {
        if self.zoom <= Self::fit_zoom() + 1e-3 {
            self.zoom = 1.0;
            self.center = home;
        } else {
            *self = Self::whole();
        }
    }

    fn world_center() -> Vec2 {
        vec2(crate::types::MAP_WIDTH as f32 / 2.0, crate::types::SURFACE_H as f32 / 2.0)
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            active_tab: SidebarTab::Inventory,
            bank_open: false,
            shop_open: false,
            market_open: false,
            chat_input: String::new(),
            typing_chat: false,
            context_menu: None,
            hover_text: "Walk here".to_string(),
            leaderboard_open: false,
            bank_scroll: 0,
            chat_filter: ChatFilter::All,
            hovered_item: None,
            reset_camera: false,
            world_map: None,
            world_map_tex: None,
            quest_journal: None,
        }
    }
}

/// Is a point inside the 3D game view?
pub fn in_game_view(x: f32, y: f32) -> bool {
    Rect::new(VIEW_X, VIEW_Y, VIEW_W, VIEW_H).contains(vec2(x, y))
}

/// Short stack labels: 25000 -> "25K", 3200000 -> "3M".
fn amount_label(n: u32) -> (String, Color) {
    if n >= 10_000_000 {
        (
            format!("{}M", n / 1_000_000),
            Color::new(0.4, 1.0, 0.55, 1.0),
        )
    } else if n >= 100_000 {
        (format!("{}K", n / 1000), WHITE)
    } else {
        (n.to_string(), Color::new(1.0, 0.95, 0.25, 1.0))
    }
}

/// An item slot: icon plus stack count.
fn item_cell(models: &ItemModels, stack: ItemStack, x: f32, y: f32, size: f32) {
    models.draw_icon(stack.id, x, y, size);
    if stack.amount > 1 || stack.id.def().stackable {
        let (txt, col) = amount_label(stack.amount);
        draw_text(&txt, x + 2.0, y + 12.0, 15.0, BLACK);
        draw_text(&txt, x + 1.0, y + 11.0, 15.0, col);
    }
}

fn text(t: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(t, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.7));
    draw_text(t, x, y, size, col);
}

fn centered(t: &str, cx: f32, y: f32, size: f32, col: Color) {
    let w = measure_text(t, None, size as u16, 1.0).width;
    text(t, cx - w / 2.0, y, size, col);
}

/// A modal window centred in the game view, with a close button. Returns (x, y, close_clicked).
fn modal(title: &str, w: f32, h: f32, mouse: Vec2, clicked: bool) -> (f32, f32, bool) {
    let x = VIEW_X + (VIEW_W - w) / 2.0;
    let y = VIEW_Y + (VIEW_H - h) / 2.0;
    wood(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    brass_border(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    slate(x, y + 28.0, w, h - 28.0);
    text(title, x + 8.0, y + 20.0, 20.0, HIGHLIGHT);
    let close = Rect::new(x + w - 26.0, y + 2.0, 24.0, 22.0);
    frame::button(
        close.x,
        close.y,
        close.w,
        close.h,
        false,
        close.contains(mouse),
    );
    centered("x", close.x + close.w / 2.0, close.y + 16.0, 20.0, INK);
    (x, y + 28.0, clicked && close.contains(mouse))
}

const TOP_TABS: [(SidebarTab, TabIcon, &str); 7] = [
    (SidebarTab::Combat, TabIcon::Combat, "Combat Options"),
    (SidebarTab::Skills, TabIcon::Skills, "Skills"),
    (SidebarTab::Quests, TabIcon::Quests, "Quest List"),
    (SidebarTab::Inventory, TabIcon::Inventory, "Inventory"),
    (SidebarTab::Equipment, TabIcon::Equipment, "Worn Equipment"),
    (SidebarTab::Prayer, TabIcon::Prayer, "Prayer"),
    (SidebarTab::Magic, TabIcon::Magic, "Magic"),
];
/// Seven slots under the side panel; the two empty ones are left as plain wood.
const BOTTOM_TABS: [Option<(SidebarTab, TabIcon, &str)>; 7] = [
    Some((
        SidebarTab::Leaderboard,
        TabIcon::Leaderboard,
        "Leaderboard (H)",
    )),
    Some((SidebarTab::Friends, TabIcon::Friends, "Friends")),
    None,
    Some((SidebarTab::Logout, TabIcon::Logout, "Logout")),
    Some((SidebarTab::Settings, TabIcon::Settings, "Settings")),
    None,
    Some((SidebarTab::Music, TabIcon::Music, "Music")),
];

#[allow(clippy::too_many_arguments)]
pub fn draw_hud_and_handle_ui(
    ui: &mut UiState,
    models: &ItemModels,
    world: &World,
    player_pos: TilePos,
    npcs: &[Npc],
    bots: &[SimBot],
    skills: &SkillSet,
    current_hp: u32,
    prayer_points: f32,
    run_energy: f32,
    running: &mut bool,
    inventory: &Inventory,
    equipment: &Equipment,
    bank: &[ItemStack],
    shop: &GeneralStore,
    market: &TradingPost,
    active_trade: Option<&crate::trade::TradeSession>,
    active_prayers: &HashSet<Prayer>,
    combat_style: CombatStyle,
    quests: &QuestLog,
    chat_log: &[ChatMessage],
    region_name: &str,
    music_muted: bool,
    spec_energy: u8,
    spec_armed: bool,
    cam_yaw: f32,
) -> Option<ContextAction> {
    let mut action: Option<ContextAction> = None;
    let (mx, my) = mouse_position();
    let mouse = vec2(mx, my);
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let right_clicked = is_mouse_button_pressed(MouseButton::Right);
    let menu_open = ui.context_menu.is_some();
    // Clicks belong to the context menu while it is open.
    let left_clicked = clicked && !menu_open;
    ui.hovered_item = None;

    if ui.leaderboard_open && ui.active_tab != SidebarTab::Leaderboard {
        ui.active_tab = SidebarTab::Leaderboard;
    }

    draw_frame_around_view();

    // ---------------------------------------------------------------- overlays in the game view
    text(&ui.hover_text, VIEW_X + 6.0, VIEW_Y + 20.0, 20.0, INK);
    text(region_name, VIEW_X + 6.0, VIEW_Y + 40.0, 16.0, HIGHLIGHT);
    if world.is_blightlands(player_pos) {
        let lvl = world.blight_level(player_pos);
        let label = format!("Blightlands level {}", lvl);
        let x = VIEW_X + VIEW_W - 170.0;
        draw_rectangle(
            x,
            VIEW_Y + VIEW_H - 46.0,
            160.0,
            36.0,
            Color::new(0.1, 0.02, 0.02, 0.75),
        );
        // A skull drawn from shapes.
        draw_circle(x + 18.0, VIEW_Y + VIEW_H - 30.0, 9.0, INK);
        draw_rectangle(x + 12.0, VIEW_Y + VIEW_H - 25.0, 12.0, 7.0, INK);
        draw_circle(x + 14.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        draw_circle(x + 21.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        text(
            &label,
            x + 34.0,
            VIEW_Y + VIEW_H - 23.0,
            16.0,
            Color::new(1.0, 0.4, 0.3, 1.0),
        );
    }

    // ---------------------------------------------------------------- minimap
    let map_r = MAP_R;
    let map_cx = MAP_CX;
    let map_cy = MAP_CY;
    draw_circle(map_cx, map_cy, map_r + 6.0, BRASS_DARK);
    draw_circle(map_cx, map_cy, map_r + 3.0, BRASS);
    draw_circle(map_cx, map_cy, map_r, SLATE_DARK);
    let tile_px = 3.2f32;
    let scan = (map_r / tile_px) as i32;
    for dy in -scan..=scan {
        for dx in -scan..=scan {
            let (px, py) = (dx as f32 * tile_px, dy as f32 * tile_px);
            if px * px + py * py > (map_r - 2.0) * (map_r - 2.0) {
                continue;
            }
            let col = {
                let (r, g, b) = world.get_terrain(TilePos::new(player_pos.x + dx, player_pos.y + dy)).map_rgb();
                Color::from_rgba(r, g, b, 255)
            };
            draw_rectangle(
                map_cx + px - tile_px / 2.0,
                map_cy + py - tile_px / 2.0,
                tile_px,
                tile_px,
                col,
            );
        }
    }
    let dot = |x: i32, y: i32, r: f32, c: Color| {
        let (dx, dy) = (
            (x - player_pos.x) as f32 * tile_px,
            (y - player_pos.y) as f32 * tile_px,
        );
        if dx * dx + dy * dy <= (map_r - 4.0).powi(2) {
            draw_circle(map_cx + dx, map_cy + dy, r, c);
        }
    };
    for g in &world.ground_items {
        dot(g.pos.x, g.pos.y, 1.8, RED);
    }
    for n in npcs.iter().filter(|n| n.is_alive()) {
        dot(n.pos.x, n.pos.y, 2.0, YELLOW);
    }
    for b in bots {
        dot(b.pos.x, b.pos.y, 2.2, WHITE);
    }
    draw_rectangle(map_cx - 2.0, map_cy - 2.0, 4.0, 4.0, WHITE);
    frame::compass(COMPASS.0, COMPASS.1, cam_yaw);
    // World map orb (bottom right of the minimap).
    let globe = vec2(MAP_CX + 70.0, MAP_CY + 74.0);
    draw_circle(globe.x, globe.y, 15.0, BRASS_DARK);
    draw_circle(globe.x, globe.y, 13.0, Color::new(0.2, 0.45, 0.75, 1.0));
    draw_circle(globe.x - 3.0, globe.y - 2.0, 6.0, Color::new(0.3, 0.6, 0.3, 1.0));
    draw_circle(globe.x + 5.0, globe.y + 4.0, 3.5, Color::new(0.3, 0.6, 0.3, 1.0));
    if (mouse - globe).length() < 15.0 {
        ui.hover_text = "World map".to_string();
        if left_clicked {
            ui.world_map = match ui.world_map {
                Some(_) => None,
                None => Some(WorldMapView { zoom: 1.0, center: vec2(player_pos.x as f32, player_pos.y as f32), drag_from: None }),
            };
        }
    }
    if (mouse - vec2(COMPASS.0, COMPASS.1)).length() < 20.0 {
        ui.hover_text = "Face north".to_string();
        if left_clicked {
            ui.reset_camera = true;
        }
    }
    let on_map = (mouse - vec2(map_cx, map_cy)).length() <= map_r;
    if left_clicked && on_map {
        let tx = player_pos.x + ((mx - map_cx) / tile_px).round() as i32;
        let ty = player_pos.y + ((my - map_cy) / tile_px).round() as i32;
        action = Some(ContextAction::WalkHere(TilePos::new(tx, ty)));
    }

    // ---------------------------------------------------------------- orbs
    let max_hp = skills.get_level(Skill::Hitpoints).max(1);
    let max_pray = skills.get_level(Skill::Prayer).max(1);
    let run_col = if *running {
        Color::new(0.85, 0.7, 0.2, 1.0)
    } else {
        Color::new(0.45, 0.4, 0.3, 1.0)
    };
    let orbs = [
        (
            vec2(744.0, 78.0),
            current_hp as f32 / max_hp as f32,
            Color::new(0.75, 0.12, 0.12, 1.0),
            OrbGlyph::Heart,
            current_hp,
            false,
            "Hitpoints",
        ),
        (
            vec2(744.0, 120.0),
            prayer_points / max_pray as f32,
            Color::new(0.2, 0.55, 0.9, 1.0),
            OrbGlyph::Star,
            prayer_points.ceil() as u32,
            !active_prayers.is_empty(),
            "Prayer",
        ),
        (
            vec2(758.0, 162.0),
            run_energy / 100.0,
            run_col,
            OrbGlyph::Boot,
            run_energy as u32,
            *running,
            "Toggle run",
        ),
        (
            vec2(784.0, 200.0),
            spec_energy as f32 / 100.0,
            Color::new(0.2, 0.65, 0.55, 1.0),
            OrbGlyph::Blade,
            spec_energy as u32,
            spec_armed,
            "Use special attack",
        ),
    ];
    for (i, (c, fill, col, glyph, value, lit, name)) in orbs.into_iter().enumerate() {
        frame::orb(c.x, c.y, fill, col, glyph, &value.to_string(), lit);
        if (mouse - c).length() < 18.0 {
            ui.hover_text = name.to_string();
            if left_clicked && i == 2 {
                *running = !*running;
            } else if left_clicked && i == 3 {
                action = Some(ContextAction::ToggleSpecialAttack);
            }
        }
    }

    // ---------------------------------------------------------------- tabs
    let draw_tab_row = |ui: &mut UiState,
                        tabs: &[Option<(SidebarTab, TabIcon, &str)>],
                        y: f32,
                        action: &mut Option<ContextAction>| {
        let w = SIDE_W / tabs.len() as f32;
        for (i, slot) in tabs.iter().enumerate() {
            let r = Rect::new(SIDE_X + i as f32 * w, y, w, TAB_H);
            let Some((tab, icon, name)) = slot else {
                frame::button(r.x, r.y, r.w - 1.0, r.h, false, false);
                continue;
            };
            let hover = r.contains(mouse);
            frame::button(r.x, r.y, r.w - 1.0, r.h, ui.active_tab == *tab, hover);
            draw_tab_icon(*icon, r.x + r.w / 2.0, r.y + r.h / 2.0);
            if hover {
                ui.hover_text = name.to_string();
                if left_clicked {
                    if *tab == SidebarTab::Leaderboard {
                        *action = Some(ContextAction::ToggleLeaderboard);
                    }
                    ui.active_tab = *tab;
                }
            }
        }
    };
    let top: Vec<_> = TOP_TABS.iter().map(|t| Some(*t)).collect();
    draw_tab_row(ui, &top, TOP_TABS_Y, &mut action);
    draw_tab_row(ui, &BOTTOM_TABS, BOTTOM_TABS_Y, &mut action);

    // ---------------------------------------------------------------- side panel
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    match ui.active_tab {
        SidebarTab::Inventory => {
            let (cw, ch) = (pw / 4.0, 48.0);
            for idx in 0..INVENTORY_SIZE {
                let x = px + (idx % 4) as f32 * cw;
                let y = py - 2.0 + (idx / 4) as f32 * ch;
                let r = Rect::new(x, y, cw, ch);
                if let Some(stack) = inventory.slots[idx] {
                    if r.contains(mouse) {
                        draw_rectangle(x, y, cw, ch, Color::new(1.0, 1.0, 1.0, 0.08));
                    }
                    item_cell(models, stack, x + (cw - 48.0) / 2.0, y, 48.0);
                    if r.contains(mouse) {
                        let def = stack.id.def();
                        ui.hovered_item = Some(def.name.to_string());
                        ui.hover_text = if active_trade.is_some() {
                            format!("Offer {}", def.name)
                        } else if ui.shop_open {
                            format!("Sell {} ({} gp)", def.name, (def.value / 2).max(1))
                        } else if ui.market_open {
                            format!("Sell {} on the Trading Post", def.name)
                        } else if ui.bank_open {
                            format!("Deposit {}", def.name)
                        } else if def.equip_slot.is_some() {
                            format!("Wear {} / right-click for more options", def.name)
                        } else if def.heal_amount > 0 {
                            format!("Eat {} / right-click for more options", def.name)
                        } else {
                            format!("Use {} / right-click for more options", def.name)
                        };
                        if left_clicked {
                            action = Some(if active_trade.is_some() {
                                ContextAction::TradeOfferInvSlot(idx)
                            } else if ui.shop_open {
                                ContextAction::ShopSellSlot(idx)
                            } else if ui.market_open {
                                ContextAction::MarketPlaceSell(stack.id)
                            } else if ui.bank_open {
                                ContextAction::DepositInventorySlot(idx)
                            } else {
                                ContextAction::UseInventorySlot(idx)
                            });
                        } else if right_clicked && !menu_open {
                            // Every option, as in the game view (drop is never a misclick).
                            let first = ui.hover_text.split(" / ").next().unwrap_or_default();
                            let verb = first.strip_suffix(def.name).unwrap_or(first).to_string();
                            let primary = if active_trade.is_some() {
                                ContextAction::TradeOfferInvSlot(idx)
                            } else if ui.shop_open {
                                ContextAction::ShopSellSlot(idx)
                            } else if ui.market_open {
                                ContextAction::MarketPlaceSell(stack.id)
                            } else if ui.bank_open {
                                ContextAction::DepositInventorySlot(idx)
                            } else {
                                ContextAction::UseInventorySlot(idx)
                            };
                            let item = |label: &str, action: ContextAction| MenuOption {
                                label: label.to_string(),
                                target_name: def.name.to_string(),
                                target_color: Color::new(1.0, 0.56, 0.25, 1.0),
                                action,
                            };
                            let options = vec![
                                item(&verb, primary),
                                item("Drop ", ContextAction::DropInventorySlot(idx)),
                                item("Examine ", ContextAction::Examine(crate::help::item_examine(stack.id))),
                            ];
                            ui.context_menu = Some(RightClickMenu {
                                x: mx.min(FRAME_W - 252.0),
                                y: my.min(FRAME_H - 24.0 - 22.0 * options.len() as f32),
                                options,
                            });
                        }
                    }
                }
            }
        }
        SidebarTab::Skills => {
            let (cw, ch) = (pw / 3.0, 38.0);
            for (i, &skill) in Skill::ALL.iter().enumerate() {
                let x = px + (i % 3) as f32 * cw;
                let y = py + (i / 3) as f32 * (ch + 2.0);
                let r = Rect::new(x, y, cw - 2.0, ch);
                draw_rectangle(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if r.contains(mouse) {
                        SLATE_LIGHT
                    } else {
                        SLATE_DARK
                    },
                );
                let lvl = skills.get_level(skill);
                let cur = if skill == Skill::Hitpoints {
                    current_hp
                } else if skill == Skill::Prayer {
                    prayer_points.ceil() as u32
                } else {
                    lvl
                };
                let short: String = skill.name().chars().take(9).collect();
                text(&short, x + 4.0, y + 14.0, 13.0, HIGHLIGHT);
                text(&format!("{}/{}", cur, lvl), x + 4.0, y + 32.0, 17.0, INK);
                if r.contains(mouse) {
                    let xp = skills.get_xp(skill);
                    ui.hover_text = if lvl < 99 {
                        format!(
                            "{}: {} XP, {} to level {}",
                            skill.name(),
                            xp,
                            SkillSet::xp_for_level(lvl + 1) - xp,
                            lvl + 1
                        )
                    } else {
                        format!("{}: {} XP (max level)", skill.name(), xp)
                    };
                }
            }
            text(
                &format!("Total level: {}", skills.total_level()),
                px,
                PANEL_Y + PANEL_H - 10.0,
                18.0,
                HIGHLIGHT,
            );
        }
        SidebarTab::Quests => {
            text(
                &format!("Quest Points: {}", quests.total_qp()),
                px,
                py + 16.0,
                19.0,
                HIGHLIGHT,
            );
            for (i, q) in QuestId::ALL.iter().enumerate() {
                let y = py + 46.0 + i as f32 * 30.0;
                let (col, state) = match quests.status(*q) {
                    QuestStatus::NotStarted => (Color::new(1.0, 0.35, 0.3, 1.0), "not started"),
                    QuestStatus::InProgress => (Color::new(1.0, 0.9, 0.3, 1.0), "in progress"),
                    QuestStatus::Completed => (Color::new(0.4, 1.0, 0.45, 1.0), "complete"),
                };
                let row = Rect::new(px, y - 16.0, pw, 26.0);
                if ui.quest_journal == Some(*q) {
                    draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
                }
                text(q.name(), px + 4.0, y, 17.0, col);
                if row.contains(mouse) {
                    ui.hover_text = format!("Read journal: {} ({})", q.name(), state);
                    if left_clicked {
                        ui.quest_journal = if ui.quest_journal == Some(*q) { None } else { Some(*q) };
                    }
                }
            }
        }
        SidebarTab::Equipment => {
            let s = 44.0;
            let col0 = px + pw / 2.0 - s / 2.0;
            let slots = [
                (EquipSlot::Head, col0, 0.0),
                (EquipSlot::Cape, col0 - 56.0, 50.0),
                (EquipSlot::Neck, col0, 50.0),
                (EquipSlot::Ammo, col0 + 56.0, 50.0),
                (EquipSlot::Weapon, col0 - 70.0, 100.0),
                (EquipSlot::Body, col0, 100.0),
                (EquipSlot::Shield, col0 + 70.0, 100.0),
                (EquipSlot::Legs, col0, 150.0),
                (EquipSlot::Hands, col0 - 70.0, 200.0),
                (EquipSlot::Feet, col0, 200.0),
                (EquipSlot::Ring, col0 + 70.0, 200.0),
            ];
            for (slot, x, oy) in slots {
                let y = py + 6.0 + oy;
                let r = Rect::new(x, y, s, s);
                draw_rectangle(x, y, s, s, SLATE_DARK);
                draw_rectangle_lines(x, y, s, s, 1.5, BRASS_DARK);
                if let Some(item) = equipment.worn.get(&slot) {
                    item_cell(models, *item, x + 3.0, y + 3.0, s - 6.0);
                    if r.contains(mouse) {
                        ui.hover_text = format!("Remove {}", item.id.def().name);
                        ui.hovered_item = Some(item.id.def().name.to_string());
                        if left_clicked {
                            action = Some(ContextAction::UnequipSlot(slot));
                        }
                    }
                } else {
                    centered(
                        &format!("{:?}", slot),
                        x + s / 2.0,
                        y + s / 2.0 + 4.0,
                        12.0,
                        Color::new(0.6, 0.62, 0.6, 1.0),
                    );
                }
            }
            let b = equipment.total_bonuses();
            let y = py + 266.0;
            text("Attack bonus", px, y, 15.0, HIGHLIGHT);
            text(
                &format!(
                    "Stab +{}  Slash +{}  Crush +{}",
                    b.attack_stab, b.attack_slash, b.attack_crush
                ),
                px,
                y + 18.0,
                14.0,
                INK,
            );
            text("Defence bonus", px, y + 36.0, 15.0, HIGHLIGHT);
            text(
                &format!(
                    "Stab +{}  Slash +{}  Crush +{}",
                    b.defence_stab, b.defence_slash, b.defence_crush
                ),
                px,
                y + 54.0,
                14.0,
                INK,
            );
            text(
                &format!("Melee strength +{}", b.melee_strength),
                px,
                y + 74.0,
                14.0,
                INK,
            );
        }
        SidebarTab::Combat => {
            text(
                &format!("Combat level {}", skills.combat_level()),
                px,
                py + 16.0,
                19.0,
                HIGHLIGHT,
            );
            let weapon = equipment
                .worn
                .get(&EquipSlot::Weapon)
                .map(|w| w.id.def().name)
                .unwrap_or("Unarmed");
            text(weapon, px, py + 36.0, 15.0, INK);
            let styles = [
                (CombatStyle::Accurate, "Accurate", "Trains Attack"),
                (CombatStyle::Aggressive, "Aggressive", "Trains Strength"),
                (CombatStyle::Defensive, "Defensive", "Trains Defence"),
                (CombatStyle::Controlled, "Controlled", "Trains all three"),
            ];
            for (i, (style, name, desc)) in styles.iter().enumerate() {
                let x = px + (i % 2) as f32 * (pw / 2.0);
                let y = py + 50.0 + (i / 2) as f32 * 62.0;
                let r = frame::button(
                    x,
                    y,
                    pw / 2.0 - 4.0,
                    56.0,
                    combat_style == *style,
                    Rect::new(x, y, pw / 2.0 - 4.0, 56.0).contains(mouse),
                );
                centered(name, r.x + r.w / 2.0, r.y + 24.0, 17.0, INK);
                centered(desc, r.x + r.w / 2.0, r.y + 44.0, 13.0, HIGHLIGHT);
                if left_clicked && r.contains(mouse) {
                    action = Some(ContextAction::SetCombatStyle(*style));
                }
            }
            // Special attack bar
            let y = py + 190.0;
            let r = Rect::new(px, y, pw, 30.0);
            draw_rectangle(r.x, r.y, r.w, r.h, SLATE_DARK);
            draw_rectangle(
                r.x + 2.0,
                r.y + 2.0,
                (r.w - 4.0) * spec_energy as f32 / 100.0,
                r.h - 4.0,
                if spec_armed {
                    HIGHLIGHT
                } else {
                    Color::new(0.2, 0.6, 0.5, 1.0)
                },
            );
            draw_rectangle_lines(
                r.x,
                r.y,
                r.w,
                r.h,
                2.0,
                if spec_armed { HIGHLIGHT } else { BRASS_DARK },
            );
            centered(
                &format!("Special attack: {}%", spec_energy),
                r.x + r.w / 2.0,
                r.y + 20.0,
                16.0,
                if spec_armed { BLACK } else { INK },
            );
            if r.contains(mouse) {
                ui.hover_text = "Use special attack".to_string();
                if left_clicked {
                    action = Some(ContextAction::ToggleSpecialAttack);
                }
            }
        }
        SidebarTab::Prayer => {
            text(
                &format!(
                    "Prayer {}/{}",
                    prayer_points.ceil() as u32,
                    skills.get_level(Skill::Prayer)
                ),
                px,
                py + 16.0,
                19.0,
                HIGHLIGHT,
            );
            let prayers = [
                Prayer::HardyHide,
                Prayer::SurgeOfMight,
                Prayer::KeenMind,
                Prayer::StoneHide,
                Prayer::TitansMight,
                Prayer::QuickenedMind,
                Prayer::WardMagic,
                Prayer::WardMissiles,
                Prayer::WardMelee,
            ];
            let (cw, ch) = (pw / 3.0, 96.0);
            for (i, p) in prayers.iter().enumerate() {
                let x = px + (i % 3) as f32 * cw;
                let y = py + 30.0 + (i / 3) as f32 * (ch + 4.0);
                let unlocked = skills.get_level(Skill::Prayer) >= p.required_level();
                let hover = Rect::new(x, y, cw - 4.0, ch).contains(mouse);
                let r = frame::button(x, y, cw - 4.0, ch, active_prayers.contains(p), hover);
                draw_tab_icon(TabIcon::Prayer, x + cw / 2.0 - 2.0, y + 26.0);
                let tint = if unlocked {
                    INK
                } else {
                    Color::new(0.55, 0.5, 0.45, 1.0)
                };
                for (k, word) in p.name().split_whitespace().enumerate() {
                    centered(
                        word,
                        x + cw / 2.0 - 2.0,
                        y + 54.0 + k as f32 * 12.0,
                        12.0,
                        tint,
                    );
                }
                centered(
                    &format!("Lv {}", p.required_level()),
                    x + cw / 2.0 - 2.0,
                    y + ch - 4.0,
                    12.0,
                    HIGHLIGHT,
                );
                if hover {
                    ui.hover_text = format!("{} (level {})", p.name(), p.required_level());
                }
                if left_clicked && unlocked && r.contains(mouse) {
                    action = Some(ContextAction::TogglePrayer(*p));
                }
            }
        }
        SidebarTab::Magic => {
            text("Spellbook", px, py + 16.0, 19.0, HIGHLIGHT);
            let spells: [(&str, &str, Color, ContextAction); 5] = [
                (
                    "Home Teleport",
                    "Free",
                    Color::new(0.55, 0.8, 1.0, 1.0),
                    ContextAction::CastHomeTeleport,
                ),
                (
                    "Gust Bolt",
                    "1 Air, 1 Mind",
                    INK,
                    ContextAction::CastGustBolt,
                ),
                (
                    "Flame Bolt",
                    "3 Fire, 2 Air, 1 Mind",
                    Color::new(1.0, 0.6, 0.25, 1.0),
                    ContextAction::CastFlameBolt,
                ),
                (
                    "Frost Storm",
                    "4 Death, 2 Blood, 6 Water",
                    Color::new(0.6, 0.9, 1.0, 1.0),
                    ContextAction::CastFrostStorm,
                ),
                (
                    "Crimson Drain",
                    "2 Death, 4 Blood",
                    Color::new(1.0, 0.35, 0.35, 1.0),
                    ContextAction::CastCrimsonDrain,
                ),
            ];
            // Combat spells and teleports in a grid of buttons; hover for the rune cost.
            let teleports = crate::spells::TELEPORTS.iter().enumerate().map(|(i, t)| {
                (t.name, t.rune_text(), Color::new(0.75, 0.6, 1.0, 1.0), ContextAction::CastTeleport(i))
            });
            let all: Vec<(&str, String, Color, ContextAction)> = spells
                .into_iter()
                .map(|(n, c, col, a)| (n, c.to_string(), col, a))
                .chain(teleports)
                .collect();
            let (cw, ch) = (pw / 3.0, 74.0);
            for (i, (name, cost, col, act)) in all.into_iter().enumerate() {
                let x = px + (i % 3) as f32 * cw;
                let y = py + 26.0 + (i / 3) as f32 * (ch + 4.0);
                let hover = Rect::new(x, y, cw - 4.0, ch).contains(mouse);
                let r = frame::button(x, y, cw - 4.0, ch, false, hover);
                let words: Vec<&str> = name.split_whitespace().collect();
                for (k, w) in words.iter().enumerate() {
                    centered(w, x + cw / 2.0 - 2.0, y + 24.0 + k as f32 * 16.0, 15.0, col);
                }
                if r.contains(mouse) {
                    ui.hover_text = format!("Cast {} ({})", name, cost);
                    if left_clicked {
                        action = Some(act);
                    }
                }
            }
        }
        SidebarTab::Leaderboard => {
            text("Leaderboard", px, py + 16.0, 19.0, HIGHLIGHT);
            text(
                "#   Name               Total  Cmb",
                px,
                py + 38.0,
                13.0,
                BRASS,
            );
            let rows = crate::trade::build_leaderboard(skills, bots);
            let me = rows
                .iter()
                .find(|r| r.is_player)
                .map(|r| r.rank)
                .unwrap_or(0);
            for (i, row) in rows.iter().take(14).enumerate() {
                let y = py + 58.0 + i as f32 * 19.0;
                let col = if row.is_player { HIGHLIGHT } else { INK };
                text(
                    &format!(
                        "{:<3} {:<18} {:>5}  {:>3}",
                        row.rank, row.name, row.total_level, row.combat_level
                    ),
                    px,
                    y,
                    13.0,
                    col,
                );
            }
            if me > 14 {
                text(
                    &format!("You are ranked #{}", me),
                    px,
                    PANEL_Y + PANEL_H - 10.0,
                    15.0,
                    HIGHLIGHT,
                );
            }
        }
        SidebarTab::Music => {
            text("Music", px, py + 16.0, 19.0, HIGHLIGHT);
            text("Now playing:", px, py + 50.0, 15.0, BRASS);
            text("Morning on the Moor", px, py + 70.0, 18.0, INK);
            let r = frame::button(
                px,
                py + 100.0,
                pw,
                40.0,
                !music_muted,
                Rect::new(px, py + 100.0, pw, 40.0).contains(mouse),
            );
            centered(
                if music_muted {
                    "Music: off (M)"
                } else {
                    "Music: on (M)"
                },
                r.x + r.w / 2.0,
                r.y + 26.0,
                18.0,
                INK,
            );
            if left_clicked && r.contains(mouse) {
                action = Some(ContextAction::ToggleMuteMusic);
            }
        }
        SidebarTab::Settings => {
            text("Settings", px, py + 16.0, 19.0, HIGHLIGHT);
            let buttons: [(&str, ContextAction); 2] = [
                ("Save game (F5)", ContextAction::SaveGame),
                ("Load game (F9)", ContextAction::LoadGame),
            ];
            for (i, (label, act)) in buttons.into_iter().enumerate() {
                let y = py + 34.0 + i as f32 * 48.0;
                let r = frame::button(
                    px,
                    y,
                    pw,
                    40.0,
                    false,
                    Rect::new(px, y, pw, 40.0).contains(mouse),
                );
                centered(label, r.x + r.w / 2.0, r.y + 26.0, 18.0, INK);
                if left_clicked && r.contains(mouse) {
                    action = Some(act);
                }
            }
            let y = py + 140.0;
            let r = frame::button(
                px,
                y,
                pw,
                40.0,
                *running,
                Rect::new(px, y, pw, 40.0).contains(mouse),
            );
            centered(
                if *running {
                    "Running: on"
                } else {
                    "Running: off"
                },
                r.x + r.w / 2.0,
                r.y + 26.0,
                18.0,
                INK,
            );
            if left_clicked && r.contains(mouse) {
                *running = !*running;
            }
            let help = [
                "Left click: default action",
                "Right click: all options",
                "Arrow keys / wheel: camera",
                "Enter: chat   H: leaderboard",
                "M: music   F5/F9: save/load",
            ];
            for (i, l) in help.iter().enumerate() {
                text(l, px, y + 70.0 + i as f32 * 20.0, 14.0, INK);
            }
        }
        SidebarTab::Friends => {
            text(
                &format!("Friends ({} online)", bots.len()),
                px,
                py + 16.0,
                19.0,
                HIGHLIGHT,
            );
            for (i, b) in bots.iter().take(15).enumerate() {
                let y = py + 40.0 + i as f32 * 20.0;
                text(b.name, px + 4.0, y, 15.0, INK);
                let where_: String = world.current_region(b.pos).chars().take(16).collect();
                let w = measure_text(&where_, None, 13, 1.0).width;
                text(
                    &where_,
                    px + pw - w - 4.0,
                    y,
                    13.0,
                    Color::new(0.4, 1.0, 0.45, 1.0),
                );
            }
        }
        SidebarTab::Logout => {
            centered(
                "When you have finished playing",
                px + pw / 2.0,
                py + 40.0,
                16.0,
                INK,
            );
            centered(
                "Driftmoor, always use the button",
                px + pw / 2.0,
                py + 60.0,
                16.0,
                INK,
            );
            centered(
                "below to save and log out.",
                px + pw / 2.0,
                py + 80.0,
                16.0,
                INK,
            );
            let r = Rect::new(px + 20.0, py + 120.0, pw - 40.0, 44.0);
            frame::button(r.x, r.y, r.w, r.h, false, r.contains(mouse));
            centered(
                "Click here to logout",
                r.x + r.w / 2.0,
                r.y + 28.0,
                18.0,
                HIGHLIGHT,
            );
            if r.contains(mouse) {
                ui.hover_text = "Save and logout".to_string();
                if left_clicked {
                    action = Some(ContextAction::Logout);
                }
            }
        }
    }

    // ---------------------------------------------------------------- chat box
    // Filter buttons in a row of eight slots under the chat; unused slots stay plain wood.
    let filters: [Option<(ChatFilter, &str)>; 8] = [
        Some((ChatFilter::All, "All")),
        Some((ChatFilter::Game, "Game")),
        Some((ChatFilter::Public, "Public")),
        None,
        None,
        None,
        Some((ChatFilter::Trade, "Trade")),
        None,
    ];
    let slot_w = (VIEW_X * 2.0 + VIEW_W) / filters.len() as f32;
    for (i, f) in filters.iter().enumerate() {
        let r = Rect::new(2.0 + i as f32 * slot_w, FILTER_Y, slot_w - 4.0, FILTER_H);
        let Some((f, name)) = f else {
            continue;
        };
        frame::button(r.x, r.y, r.w, r.h, ui.chat_filter == *f, r.contains(mouse));
        centered(name, r.x + r.w / 2.0, r.y + 19.0, 15.0, INK);
        if left_clicked && r.contains(mouse) {
            ui.chat_filter = *f;
        }
    }
    let fy = CHAT_Y + CHAT_H - 22.0;
    let visible: Vec<&ChatMessage> = chat_log
        .iter()
        .filter(|m| match ui.chat_filter {
            ChatFilter::All => true,
            ChatFilter::Game => m.sender.is_none(),
            ChatFilter::Public => m.sender.is_some() && !m.is_trade,
            ChatFilter::Trade => m.is_trade,
        })
        .collect();
    let lines = 7;
    for (i, msg) in visible[visible.len().saturating_sub(lines)..]
        .iter()
        .enumerate()
    {
        let y = CHAT_Y + 18.0 + i as f32 * 19.0;
        if let Some(sender) = &msg.sender {
            let head = format!("{}: ", sender);
            text(&head, CHAT_X + 8.0, y, 16.0, INK);
            let w = measure_text(&head, None, 16, 1.0).width;
            let col = if msg.is_trade {
                Color::new(0.95, 0.55, 0.95, 1.0)
            } else {
                Color::new(0.55, 0.8, 1.0, 1.0)
            };
            text(&msg.text, CHAT_X + 8.0 + w, y, 16.0, col);
        } else {
            text(
                &msg.text,
                CHAT_X + 8.0,
                y,
                16.0,
                Color::new(0.85, 0.88, 0.8, 1.0),
            );
        }
    }
    draw_line(
        CHAT_X + 4.0,
        fy - 6.0,
        CHAT_X + CHAT_W - 4.0,
        fy - 6.0,
        1.0,
        BRASS_DARK,
    );
    let prompt = if ui.typing_chat {
        format!("You: {}*", ui.chat_input)
    } else {
        "You: (press Enter to chat)".to_string()
    };
    text(
        &prompt,
        CHAT_X + 8.0,
        fy + 16.0,
        16.0,
        if ui.typing_chat {
            Color::new(0.55, 0.8, 1.0, 1.0)
        } else {
            Color::new(0.65, 0.68, 0.62, 1.0)
        },
    );

    // ---------------------------------------------------------------- world map
    if ui.world_map.is_some() {
        draw_world_map(ui, world, player_pos, mouse, left_clicked);
    }

    // ---------------------------------------------------------------- modals
    if let Some(q) = ui.quest_journal {
        if draw_quest_journal(q, quests, inventory, mouse, left_clicked) {
            ui.quest_journal = None;
        }
    }
    if ui.bank_open {
        let (bw, bh) = (500.0, 380.0);
        let (bx, by, close) = modal("The Bank of Driftmoor", bw, bh, mouse, left_clicked);
        if close {
            action = Some(ContextAction::CloseBank);
        }
        let cell = 54.0;
        let cols = 9;
        let visible_rows = ((bh - 28.0 - 50.0) / cell).floor() as usize;
        let total_rows = bank.len().div_ceil(cols);
        let max_scroll = total_rows.saturating_sub(visible_rows);
        if Rect::new(bx, by, bw, bh).contains(mouse) {
            let wheel = mouse_wheel().1;
            if wheel < 0.0 {
                ui.bank_scroll = (ui.bank_scroll + 1).min(max_scroll);
            } else if wheel > 0.0 {
                ui.bank_scroll = ui.bank_scroll.saturating_sub(1);
            }
        }
        ui.bank_scroll = ui.bank_scroll.min(max_scroll);
        let first = ui.bank_scroll * cols;
        for (i, stack) in bank
            .iter()
            .enumerate()
            .skip(first)
            .take(visible_rows * cols)
        {
            let x = bx + 8.0 + ((i - first) % cols) as f32 * cell;
            let y = by + 6.0 + ((i - first) / cols) as f32 * cell;
            let r = Rect::new(x, y, cell - 2.0, cell - 2.0);
            if r.contains(mouse) {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.08));
                ui.hover_text = format!("Withdraw {}", stack.id.def().name);
                ui.hovered_item = Some(stack.id.def().name.to_string());
                if left_clicked {
                    action = Some(ContextAction::WithdrawBankIndex(i));
                }
            }
            item_cell(models, *stack, x + 3.0, y + 3.0, cell - 8.0);
        }
        let dep = frame::button(
            bx + 8.0,
            by + bh - 28.0 - 40.0,
            180.0,
            32.0,
            false,
            Rect::new(bx + 8.0, by + bh - 68.0, 180.0, 32.0).contains(mouse),
        );
        centered(
            "Deposit inventory",
            dep.x + dep.w / 2.0,
            dep.y + 21.0,
            16.0,
            INK,
        );
        if left_clicked && dep.contains(mouse) {
            action = Some(ContextAction::DepositAll);
        }
        if max_scroll > 0 {
            text(
                &format!(
                    "Scroll for more ({}/{})",
                    ui.bank_scroll + 1,
                    max_scroll + 1
                ),
                bx + 210.0,
                by + bh - 46.0,
                15.0,
                INK,
            );
        }
    }
    if ui.shop_open {
        let cols = 9;
        let cell = 54.0;
        let rows = shop.stock.len().div_ceil(cols);
        let (bw, bh) = (500.0, 28.0 + 14.0 + rows as f32 * (cell + 12.0));
        let (bx, by, close) = modal(&shop.name, bw, bh, mouse, left_clicked);
        if close {
            action = Some(ContextAction::CloseShop);
        }
        for (i, stack) in shop.stock.iter().enumerate() {
            let x = bx + 8.0 + (i % cols) as f32 * cell;
            let y = by + 6.0 + (i / cols) as f32 * (cell + 12.0);
            let def = stack.id.def();
            let r = Rect::new(x, y, cell - 2.0, cell + 10.0);
            if r.contains(mouse) {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.08));
                ui.hover_text = format!(
                    "Buy {} for {} gp ({} in stock)",
                    def.name,
                    def.value.max(1),
                    stack.amount
                );
                ui.hovered_item = Some(def.name.to_string());
                if left_clicked {
                    action = Some(ContextAction::ShopBuyIndex(i));
                }
            }
            item_cell(models, *stack, x + 3.0, y + 3.0, cell - 8.0);
            centered(
                &format!("{}gp", def.value.max(1)),
                x + cell / 2.0,
                y + cell + 6.0,
                12.0,
                Color::new(0.5, 1.0, 0.5, 1.0),
            );
        }
    }
    if ui.market_open {
        let (bw, bh) = (560.0, 380.0);
        let (bx, by, close) = modal("Trading Post", bw, bh, mouse, left_clicked);
        if close {
            action = Some(ContextAction::CloseGe);
        }
        text(
            "Click an item in your inventory to sell it. Quick buys:",
            bx + 10.0,
            by + 20.0,
            15.0,
            INK,
        );
        let quick: [(ItemId, u32, &str); 4] = [
            (ItemId::Shrimps, 10, "10 Shrimps"),
            (ItemId::StarmetalScimitar, 1, "Starmetal scimitar"),
            (ItemId::StarmetalPlatebody, 1, "Starmetal platebody"),
            (ItemId::AirRune, 50, "50 Air runes"),
        ];
        for (i, (item, qty, label)) in quick.iter().enumerate() {
            let x = bx + 10.0 + (i % 2) as f32 * 272.0;
            let y = by + 30.0 + (i / 2) as f32 * 48.0;
            let r = frame::button(
                x,
                y,
                264.0,
                42.0,
                false,
                Rect::new(x, y, 264.0, 42.0).contains(mouse),
            );
            models.draw_icon(*item, x + 4.0, y + 3.0, 36.0);
            text(label, x + 46.0, y + 18.0, 16.0, INK);
            text(
                &format!("{} gp each", item.def().value.max(1)),
                x + 46.0,
                y + 35.0,
                13.0,
                HIGHLIGHT,
            );
            if left_clicked && r.contains(mouse) {
                action = Some(ContextAction::MarketPlaceBuy(*item, *qty));
            }
        }
        text(
            "Your offers (click to collect) - 6 slots",
            bx + 10.0,
            by + 144.0,
            15.0,
            HIGHLIGHT,
        );
        for i in 0..6 {
            let x = bx + 10.0 + (i % 3) as f32 * 180.0;
            let y = by + 154.0 + (i / 3) as f32 * 92.0;
            let r = Rect::new(x, y, 172.0, 86.0);
            draw_rectangle(r.x, r.y, r.w, r.h, SLATE_DARK);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, BRASS_DARK);
            if let Some(offer) = market.offers.get(i) {
                models.draw_icon(offer.item, x + 4.0, y + 6.0, 40.0);
                text(
                    if offer.is_buy { "Buy" } else { "Sell" },
                    x + 50.0,
                    y + 18.0,
                    15.0,
                    if offer.is_buy {
                        Color::new(0.5, 0.8, 1.0, 1.0)
                    } else {
                        Color::new(1.0, 0.7, 0.4, 1.0)
                    },
                );
                let name: String = offer.item.def().name.chars().take(14).collect();
                text(&name, x + 50.0, y + 34.0, 14.0, INK);
                let pct = offer.quantity_filled as f32 / offer.quantity_total.max(1) as f32;
                draw_rectangle(x + 4.0, y + 62.0, 164.0, 10.0, BLACK);
                draw_rectangle(
                    x + 4.0,
                    y + 62.0,
                    164.0 * pct,
                    10.0,
                    if pct >= 1.0 {
                        Color::new(0.2, 0.8, 0.3, 1.0)
                    } else {
                        Color::new(0.9, 0.6, 0.1, 1.0)
                    },
                );
                text(
                    &format!(
                        "{}/{} @ {}gp",
                        offer.quantity_filled, offer.quantity_total, offer.price_each
                    ),
                    x + 4.0,
                    y + 56.0,
                    13.0,
                    INK,
                );
                if offer.coins_or_items_ready > 0 {
                    text(
                        "Ready to collect",
                        x + 4.0,
                        y + 84.0,
                        12.0,
                        Color::new(0.4, 1.0, 0.45, 1.0),
                    );
                }
                if r.contains(mouse) {
                    ui.hover_text = format!("Collect from {} offer", offer.item.def().name);
                    if left_clicked {
                        action = Some(ContextAction::MarketCollectSlot(i));
                    }
                }
            } else {
                centered(
                    "Empty",
                    x + 86.0,
                    y + 48.0,
                    15.0,
                    Color::new(0.5, 0.52, 0.5, 1.0),
                );
            }
        }
    }
    if let Some(trade) = active_trade {
        let (bw, bh) = (560.0, 360.0);
        let (bx, by, close) = modal(
            &format!("Trading with {}", trade.bot_name),
            bw,
            bh,
            mouse,
            left_clicked,
        );
        if close {
            action = Some(ContextAction::TradeDecline);
        }
        for (side, (title, items, x)) in [
            ("Your offer", &trade.player_offer, bx + 10.0),
            (
                &*format!("{}'s offer", trade.bot_name),
                &trade.bot_offer,
                bx + 286.0,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            draw_rectangle(x, by + 8.0, 264.0, 230.0, SLATE_DARK);
            draw_rectangle_lines(x, by + 8.0, 264.0, 230.0, 1.5, BRASS_DARK);
            text(title, x + 6.0, by + 26.0, 16.0, HIGHLIGHT);
            for (i, st) in items.iter().enumerate() {
                let cx = x + 6.0 + (i % 5) as f32 * 51.0;
                let cy = by + 34.0 + (i / 5) as f32 * 51.0;
                item_cell(models, *st, cx, cy, 46.0);
                if Rect::new(cx, cy, 46.0, 46.0).contains(mouse) {
                    ui.hover_text = format!("{} x{}", st.id.def().name, st.amount);
                }
            }
            if side == 0 && items.is_empty() {
                text(
                    "Click items in your inventory to offer them.",
                    x + 6.0,
                    by + 60.0,
                    13.0,
                    INK,
                );
            }
        }
        let status = if trade.bot_accepted {
            format!("{} has accepted.", trade.bot_name)
        } else {
            format!("{} wants a fair price.", trade.bot_name)
        };
        text(
            &status,
            bx + 10.0,
            by + 262.0,
            16.0,
            if trade.bot_accepted {
                Color::new(0.4, 1.0, 0.45, 1.0)
            } else {
                HIGHLIGHT
            },
        );
        let acc = frame::button(
            bx + 120.0,
            by + 280.0,
            140.0,
            36.0,
            false,
            Rect::new(bx + 120.0, by + 280.0, 140.0, 36.0).contains(mouse),
        );
        centered(
            "Accept",
            acc.x + acc.w / 2.0,
            acc.y + 24.0,
            18.0,
            Color::new(0.5, 1.0, 0.5, 1.0),
        );
        if left_clicked && acc.contains(mouse) {
            action = Some(ContextAction::TradeAccept);
        }
        let dec = frame::button(
            bx + 300.0,
            by + 280.0,
            140.0,
            36.0,
            false,
            Rect::new(bx + 300.0, by + 280.0, 140.0, 36.0).contains(mouse),
        );
        centered(
            "Decline",
            dec.x + dec.w / 2.0,
            dec.y + 24.0,
            18.0,
            Color::new(1.0, 0.5, 0.45, 1.0),
        );
        if left_clicked && dec.contains(mouse) {
            action = Some(ContextAction::TradeDecline);
        }
    }

    // ---------------------------------------------------------------- item tooltip
    if let Some(name) = &ui.hovered_item {
        let w = measure_text(name, None, 15, 1.0).width + 12.0;
        let (x, y) = ((mx + 14.0).min(FRAME_W - w - 2.0), my - 26.0);
        draw_rectangle(x, y, w, 20.0, Color::new(0.08, 0.07, 0.05, 0.92));
        draw_rectangle_lines(x, y, w, 20.0, 1.0, BRASS);
        draw_text(name, x + 6.0, y + 15.0, 15.0, HIGHLIGHT);
    }

    // ---------------------------------------------------------------- right-click menu
    if let Some(menu) = &ui.context_menu {
        let mw = 250.0;
        let row_h = 22.0;
        let mh = 24.0 + menu.options.len() as f32 * row_h;
        draw_rectangle(menu.x, menu.y, mw, mh, Color::new(0.1, 0.08, 0.06, 0.95));
        draw_rectangle_lines(menu.x, menu.y, mw, mh, 2.0, BRASS);
        text(
            "Choose option",
            menu.x + 6.0,
            menu.y + 16.0,
            15.0,
            HIGHLIGHT,
        );
        for (i, opt) in menu.options.iter().enumerate() {
            let ry = menu.y + 22.0 + i as f32 * row_h;
            let r = Rect::new(menu.x, ry, mw, row_h);
            if r.contains(mouse) {
                draw_rectangle(menu.x + 2.0, ry, mw - 4.0, row_h, WALNUT_LIGHT);
                if clicked {
                    action = Some(opt.action.clone());
                }
            }
            text(&opt.label, menu.x + 6.0, ry + 16.0, 15.0, INK);
            let lw = measure_text(&opt.label, None, 15, 1.0).width;
            text(
                &opt.target_name,
                menu.x + 10.0 + lw,
                ry + 16.0,
                15.0,
                opt.target_color,
            );
        }
        // Moving well away from the menu closes it, like clicking elsewhere.
        let far = mx < menu.x - 30.0
            || mx > menu.x + mw + 30.0
            || my < menu.y - 30.0
            || my > menu.y + mh + 30.0;
        if clicked || far {
            ui.context_menu = None;
        }
    }

    ui.leaderboard_open = ui.active_tab == SidebarTab::Leaderboard;
    action
}

/// The frame is drawn around the game view (never over it).
/// The journal page of one quest, on parchment in the game view: every step in order,
/// done ones ticked and struck through, the current one highlighted with a hint, and
/// the ones still to come dimmed. Returns true when it should close.
fn draw_quest_journal(q: QuestId, quests: &QuestLog, inv: &Inventory, mouse: Vec2, clicked: bool) -> bool {
    let steps = q.steps();
    let current = quests.current_step(q, inv);
    let status = quests.status(q);
    let w = 470.0;
    let body_w = w - 64.0;
    let size = 16.0;
    let line_h = 19.0;
    let wrapped: Vec<Vec<String>> = steps.iter().map(|s| crate::help::wrap(s, size, body_w)).collect();
    let hint: Vec<String> = match status {
        QuestStatus::NotStarted => crate::help::wrap(&format!("Start: {}.", q.start_hint()), 14.0, body_w),
        QuestStatus::InProgress => crate::help::next_step(quests, q, inv)
            .map(|h| crate::help::wrap(&h, 14.0, body_w))
            .unwrap_or_default(),
        QuestStatus::Completed => Vec::new(),
    };
    let steps_h: f32 = wrapped.iter().map(|l| l.len() as f32 * line_h + 8.0).sum();
    let hint_h = hint.len() as f32 * 16.0;
    let footer_h = if status == QuestStatus::Completed { 46.0 } else { 12.0 };
    let h = (78.0 + steps_h + hint_h + footer_h).max(200.0);
    let x = VIEW_X + (VIEW_W - w) / 2.0;
    let y = VIEW_Y + (VIEW_H - h) / 2.0;
    wood(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    brass_border(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    draw_rectangle(x + 2.0, y + 2.0, w - 4.0, h - 4.0, Color::new(0.87, 0.80, 0.62, 1.0));
    let ink = Color::new(0.18, 0.11, 0.05, 1.0);
    let red = Color::new(0.50, 0.10, 0.04, 1.0);
    let done_col = Color::new(0.35, 0.30, 0.22, 0.75);
    let future_col = Color::new(0.18, 0.11, 0.05, 0.38);
    let sharp = |t: &str, tx: f32, ty: f32, sz: f32, c: Color| draw_text(t, tx.round(), ty.round(), sz, c);
    let title_w = measure_text(q.name(), None, 24, 1.0).width;
    sharp(q.name(), x + (w - title_w) / 2.0, y + 28.0, 24.0, red);
    let sub = format!("Quest Points: {}   -   {}", q.quest_points(), q.start_hint());
    let sub_w = measure_text(&sub, None, 14, 1.0).width;
    sharp(&sub, x + (w - sub_w) / 2.0, y + 46.0, 14.0, ink);
    draw_line(x + 20.0, y + 54.0, x + w - 20.0, y + 54.0, 1.0, Color::new(0.45, 0.32, 0.16, 0.8));

    let close = Rect::new(x + w - 28.0, y + 6.0, 22.0, 20.0);
    frame::button(close.x, close.y, close.w, close.h, false, close.contains(mouse));
    centered("x", close.x + close.w / 2.0, close.y + 15.0, 18.0, INK);

    let tx = x + 40.0;
    let mut ty = y + 76.0;
    for (i, lines) in wrapped.iter().enumerate() {
        let done = i < current;
        let is_current = i == current;
        let col = if done { done_col } else if is_current { red } else { future_col };
        if done {
            // A tick in the margin.
            let (cx, cy) = (x + 22.0, ty - 5.0);
            draw_line(cx - 5.0, cy, cx - 1.0, cy + 4.0, 2.0, Color::new(0.15, 0.45, 0.12, 1.0));
            draw_line(cx - 1.0, cy + 4.0, cx + 7.0, cy - 6.0, 2.0, Color::new(0.15, 0.45, 0.12, 1.0));
        } else if is_current {
            draw_triangle(vec2(x + 17.0, ty - 11.0), vec2(x + 17.0, ty - 1.0), vec2(x + 26.0, ty - 6.0), red);
        }
        for line in lines {
            sharp(line, tx, ty, size, col);
            if is_current {
                // Faux bold for the step you are on.
                sharp(line, tx + 0.6, ty, size, col);
            }
            if done {
                let lw = measure_text(line, None, size as u16, 1.0).width;
                draw_line(tx, ty - 5.0, tx + lw, ty - 5.0, 1.2, done_col);
            }
            ty += line_h;
        }
        if is_current {
            for l in &hint {
                sharp(l, tx + 8.0, ty - 2.0, 14.0, Color::new(0.12, 0.22, 0.42, 1.0));
                ty += 16.0;
            }
        }
        ty += 8.0;
    }
    if status == QuestStatus::Completed {
        let msg = "QUEST COMPLETE!";
        let mw = measure_text(msg, None, 22, 1.0).width;
        sharp(msg, x + (w - mw) / 2.0, ty + 14.0, 22.0, red);
    }
    clicked && close.contains(mouse)
}

fn draw_frame_around_view() {
    wood(0.0, 0.0, FRAME_W, VIEW_Y - 3.0);
    wood(0.0, 0.0, VIEW_X - 3.0, FRAME_H);
    wood(
        VIEW_X + VIEW_W + 3.0,
        0.0,
        FRAME_W - VIEW_X - VIEW_W - 3.0,
        FRAME_H,
    );
    wood(
        0.0,
        VIEW_Y + VIEW_H + 3.0,
        FRAME_W,
        FRAME_H - VIEW_Y - VIEW_H - 3.0,
    );
    brass_border(VIEW_X - 4.0, VIEW_Y - 4.0, VIEW_W + 8.0, VIEW_H + 8.0);
    // Chat box: parchment-dark slate inside a brass rim, filter row beneath.
    slate(CHAT_X, CHAT_Y, CHAT_W, CHAT_H);
    brass_border(CHAT_X - 3.0, CHAT_Y - 3.0, CHAT_W + 6.0, CHAT_H + 6.0);
    // Side panel between the two tab rows.
    slate(SIDE_X + 4.0, PANEL_Y, SIDE_W - 8.0, PANEL_H);
    brass_border(
        SIDE_X - 3.0,
        TOP_TABS_Y - 3.0,
        SIDE_W + 6.0,
        TAB_H * 2.0 + PANEL_H + 6.0,
    );
}

/// Build the world map picture: one pixel per surface tile, objects as darker dots.
pub fn build_world_map(world: &World) -> Texture2D {
    let (w, h) = (crate::types::MAP_WIDTH as u16, crate::types::SURFACE_H as u16);
    let mut img = Image::gen_image_color(w, h, BLACK);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (r, g, b) = world.get_terrain(TilePos::new(x, y)).map_rgb();
            img.set_pixel(x as u32, y as u32, Color::from_rgba(r, g, b, 255));
        }
    }
    for o in &world.objects {
        if o.pos.y >= 0 && o.pos.y < h as i32 && o.pos.x >= 0 && o.pos.x < w as i32 {
            let c = match o.kind {
                crate::world::ObjectKind::Transport(_) => Color::from_rgba(120, 220, 255, 255),
                crate::world::ObjectKind::BankBooth => Color::from_rgba(255, 215, 60, 255),
                _ => Color::from_rgba(25, 60, 25, 255),
            };
            img.set_pixel(o.pos.x as u32, o.pos.y as u32, c);
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

/// The full-screen (game view) world map: drag to pan, scroll to zoom, and the
/// "whole map" button (or F) fits the entire continent in view.
fn draw_world_map(ui: &mut UiState, world: &World, player_pos: TilePos, mouse: Vec2, clicked: bool) {
    if ui.world_map_tex.is_none() {
        ui.world_map_tex = Some(build_world_map(world));
    }
    let tex = ui.world_map_tex.clone().unwrap();
    let view = WorldMapView::area();
    let home = vec2(player_pos.x as f32, player_pos.y.min(crate::types::SURFACE_H - 1) as f32);
    let map = ui.world_map.as_mut().unwrap();
    let min_zoom = WorldMapView::fit_zoom();
    if view.contains(mouse) {
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            map.zoom = (map.zoom * 1.5).min(8.0);
        } else if wheel < 0.0 {
            map.zoom = (map.zoom / 1.5).max(min_zoom);
        }
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(from) = map.drag_from {
                map.center -= (mouse - from) / map.zoom;
            }
            map.drag_from = Some(mouse);
        } else {
            map.drag_from = None;
        }
    }
    map.zoom = map.zoom.max(min_zoom);
    let (mw, mh) = (crate::types::MAP_WIDTH as f32, crate::types::SURFACE_H as f32);
    let half = vec2(view.w, view.h) / (2.0 * map.zoom);
    // Keep the map in view; when it is smaller than the view, centre it.
    map.center.x = if half.x * 2.0 >= mw { mw / 2.0 } else { map.center.x.clamp(half.x, mw - half.x) };
    map.center.y = if half.y * 2.0 >= mh { mh / 2.0 } else { map.center.y.clamp(half.y, mh - half.y) };
    let (zoom, center) = (map.zoom, map.center);
    let to_screen = |p: Vec2| vec2(view.x + view.w / 2.0 + (p.x - center.x) * zoom, view.y + view.h / 2.0 + (p.y - center.y) * zoom);
    draw_rectangle(VIEW_X, VIEW_Y, VIEW_W, VIEW_H, Color::new(0.08, 0.16, 0.3, 1.0));
    // Only the part of the map that is on screen (all of it when zoomed right out).
    let tl = to_screen(vec2(0.0, 0.0)).max(view.point());
    let br = to_screen(vec2(mw, mh)).min(view.point() + view.size());
    let src_tl = center + (tl - view.center()) / zoom;
    let src_br = center + (br - view.center()) / zoom;
    draw_texture_ex(
        &tex,
        tl.x,
        tl.y,
        WHITE,
        DrawTextureParams { dest_size: Some(br - tl), source: Some(Rect::new(src_tl.x, src_tl.y, src_br.x - src_tl.x, src_br.y - src_tl.y)), ..Default::default() },
    );
    use crate::worldgen::LabelKind;
    for l in &world.labels {
        let show = match l.kind {
            LabelKind::City => true,
            LabelKind::Town => zoom >= 0.9,
            LabelKind::Area | LabelKind::Dungeon => zoom >= 1.4,
            LabelKind::Boss => zoom >= 2.2,
        };
        if !show || l.pos.y >= crate::types::SURFACE_H {
            continue;
        }
        let p = to_screen(vec2(l.pos.x as f32 + 0.5, l.pos.y as f32 + 0.5));
        if !view.contains(p) {
            continue;
        }
        // Zoomed right out, city names shrink so they don't cover each other.
        let small = zoom < 0.6;
        let (size, col) = match l.kind {
            LabelKind::City => (if small { 14.0 } else { 18.0 }, Color::new(1.0, 0.95, 0.7, 1.0)),
            LabelKind::Town => (15.0, WHITE),
            LabelKind::Area => (13.0, Color::new(0.85, 0.95, 0.85, 1.0)),
            LabelKind::Dungeon => (13.0, Color::new(1.0, 0.75, 0.5, 1.0)),
            LabelKind::Boss => (12.0, Color::new(1.0, 0.45, 0.4, 1.0)),
        };
        centered(l.name, p.x, p.y, size, col);
    }
    // You are here (or, underground, at the way in).
    let me = to_screen(home + vec2(0.5, 0.5));
    if view.contains(me) {
        draw_circle(me.x, me.y, 5.0, BLACK);
        draw_circle(me.x, me.y, 3.5, WHITE);
    }
    draw_rectangle(VIEW_X, VIEW_Y, VIEW_W, MAP_BAR_H, Color::new(0.08, 0.06, 0.04, 1.0));
    text("World map - drag to move, scroll to zoom", VIEW_X + 8.0, VIEW_Y + 18.0, 16.0, HIGHLIGHT);
    let close = Rect::new(VIEW_X + VIEW_W - 30.0, VIEW_Y + 2.0, 26.0, 22.0);
    frame::button(close.x, close.y, close.w, close.h, false, close.contains(mouse));
    centered("x", close.x + close.w / 2.0, close.y + 16.0, 20.0, INK);
    let whole = Rect::new(close.x - 128.0, close.y, 124.0, 22.0);
    let showing_all = zoom <= min_zoom + 1e-3;
    frame::button(whole.x, whole.y, whole.w, whole.h, showing_all, whole.contains(mouse));
    centered(if showing_all { "zoom back (F)" } else { "whole map (F)" }, whole.x + whole.w / 2.0, whole.y + 16.0, 16.0, INK);
    if clicked && whole.contains(mouse) {
        map.toggle_whole(home);
    }
    if clicked && close.contains(mouse) {
        ui.world_map = None;
    }
}
