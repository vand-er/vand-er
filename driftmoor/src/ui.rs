use crate::bots::SimBot;
use crate::combat::Npc;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::quests::{QuestId, QuestLog, QuestStatus};
use crate::types::{
    ChatMessage, CombatStyle, EquipSlot, INVENTORY_SIZE, ItemId, ItemStack, Prayer, SidebarTab,
    Skill, SkillSet, TilePos,
};
use crate::world::{Terrain, World};
use macroquad::prelude::*;
use std::collections::HashSet;

pub const SIDEBAR_W: f32 = 250.0;
pub const CHATBOX_H: f32 = 165.0;

pub const COL_STONE_DARK: Color = Color::from_rgba(48, 42, 34, 255);
pub const COL_STONE_MID: Color = Color::from_rgba(68, 60, 48, 255);
pub const COL_STONE_LIGHT: Color = Color::from_rgba(92, 82, 66, 255);
pub const COL_GOLD_TEXT: Color = Color::from_rgba(255, 152, 31, 255);
pub const COL_YELLOW_TEXT: Color = Color::from_rgba(255, 255, 0, 255);
pub const COL_PARCHMENT: Color = Color::from_rgba(214, 198, 165, 245);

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

pub struct UiState {
    pub active_tab: SidebarTab,
    pub bank_open: bool,
    pub shop_open: bool,
    pub market_open: bool,
    pub chat_input: String,
    pub typing_chat: bool,
    pub context_menu: Option<RightClickMenu>,
    pub hover_text: String,
    pub leaderboard_open: bool,
    pub bank_scroll: usize,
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
        }
    }
}

pub fn draw_beveled_box(x: f32, y: f32, w: f32, h: f32, fill: Color) {
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, COL_STONE_LIGHT);
    draw_line(
        x,
        y + h,
        x + w,
        y + h,
        2.0,
        Color::from_rgba(25, 22, 18, 255),
    );
    draw_line(
        x + w,
        y,
        x + w,
        y + h,
        2.0,
        Color::from_rgba(25, 22, 18, 255),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_hud_and_handle_ui(
    ui: &mut UiState,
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
) -> Option<ContextAction> {
    let sw = screen_width();
    let sh = screen_height();
    let mut triggered_action: Option<ContextAction> = None;

    let (mx, my) = mouse_position();
    let left_clicked = is_mouse_button_pressed(MouseButton::Left);

    // 1. Top-Left Hover Action Text, Region Badge & Quick Hotkeys
    draw_text(&ui.hover_text, 10.0, 22.0, 20.0, WHITE);
    draw_text(
        &format!(
            "{}  |  F5: Save  F9: Load  M: Music ({})",
            region_name,
            if music_muted { "OFF" } else { "ON" }
        ),
        10.0,
        42.0,
        16.0,
        COL_GOLD_TEXT,
    );

    if world.is_blightlands(player_pos) {
        let wildy_lvl = world.blight_level(player_pos);
        draw_text(
            &format!("BLIGHTLANDS LEVEL {} - PvP ENABLED!", wildy_lvl),
            10.0,
            64.0,
            20.0,
            RED,
        );
    }

    // 2. Live Circular Minimap (Top Right next to Sidebar)
    let map_radius = 68.0;
    let map_cx = sw - SIDEBAR_W - map_radius - 14.0;
    let map_cy = map_radius + 14.0;

    draw_circle(map_cx, map_cy, map_radius + 4.0, COL_STONE_DARK);
    draw_circle_lines(map_cx, map_cy, map_radius + 4.0, 3.0, COL_STONE_LIGHT);

    let tile_px = 3.2f32;
    let scan_r = (map_radius / tile_px) as i32;
    for dy in -scan_r..=scan_r {
        for dx in -scan_r..=scan_r {
            let px = dx as f32 * tile_px;
            let py = dy as f32 * tile_px;
            if px * px + py * py > (map_radius - 2.0) * (map_radius - 2.0) {
                continue;
            }
            let tpos = TilePos::new(player_pos.x + dx, player_pos.y + dy);
            let tcol = match world.get_terrain(tpos) {
                Terrain::Grass => Color::from_rgba(55, 110, 42, 255),
                Terrain::DirtPath => Color::from_rgba(128, 105, 72, 255),
                Terrain::StoneFloor => Color::from_rgba(125, 125, 130, 255),
                Terrain::Water => Color::from_rgba(38, 88, 165, 255),
                Terrain::Sand => Color::from_rgba(195, 180, 118, 255),
                Terrain::Bridge => Color::from_rgba(110, 72, 38, 255),
                Terrain::CastleWall => Color::from_rgba(225, 225, 225, 255),
                Terrain::BlightAsh => Color::from_rgba(72, 68, 66, 255),
                Terrain::BlightDitch => Color::from_rgba(210, 95, 30, 255),
            };
            draw_rectangle(map_cx + px, map_cy + py, tile_px, tile_px, tcol);
        }
    }

    // Minimap Ground Item Dots (Red)
    for g in &world.ground_items {
        let dx = (g.pos.x - player_pos.x) as f32 * tile_px;
        let dy = (g.pos.y - player_pos.y) as f32 * tile_px;
        if dx * dx + dy * dy <= (map_radius - 4.0).powi(2) {
            draw_circle(map_cx + dx, map_cy + dy, 2.0, RED);
        }
    }

    // Minimap NPC Dots (Yellow)
    for npc in npcs.iter().filter(|n| n.is_alive()) {
        let dx = (npc.pos.x - player_pos.x) as f32 * tile_px;
        let dy = (npc.pos.y - player_pos.y) as f32 * tile_px;
        if dx * dx + dy * dy <= (map_radius - 4.0).powi(2) {
            draw_circle(map_cx + dx, map_cy + dy, 2.2, YELLOW);
        }
    }

    // Minimap Simulated MMO Player Dots (White)
    for bot in bots {
        let dx = (bot.pos.x - player_pos.x) as f32 * tile_px;
        let dy = (bot.pos.y - player_pos.y) as f32 * tile_px;
        if dx * dx + dy * dy <= (map_radius - 4.0).powi(2) {
            draw_circle(map_cx + dx, map_cy + dy, 2.4, WHITE);
        }
    }

    // Player Center Marker
    draw_circle(map_cx, map_cy, 2.8, GREEN);

    // Clickable Minimap Walking
    let dist_to_map = ((mx - map_cx).powi(2) + (my - map_cy).powi(2)).sqrt();
    if left_clicked && dist_to_map <= map_radius && ui.context_menu.is_none() {
        let tx = player_pos.x + ((mx - map_cx) / tile_px).round() as i32;
        let ty = player_pos.y + ((my - map_cy) / tile_px).round() as i32;
        triggered_action = Some(ContextAction::WalkHere(TilePos::new(tx, ty)));
    }

    // 3. Status Orbs (Left of Minimap)
    let orb_x = map_cx - map_radius - 28.0;
    // HP Orb
    draw_circle(orb_x, 36.0, 21.0, COL_STONE_DARK);
    draw_circle_lines(orb_x, 36.0, 21.0, 2.0, COL_STONE_LIGHT);
    let max_hp = skills.get_level(Skill::Hitpoints);
    let hp_col = if current_hp * 2 < max_hp { RED } else { GREEN };
    draw_text(&format!("{}", current_hp), orb_x - 10.0, 41.0, 17.0, hp_col);
    draw_text("HP", orb_x - 8.0, 53.0, 11.0, WHITE);

    // Prayer Orb
    draw_circle(orb_x, 86.0, 21.0, COL_STONE_DARK);
    draw_circle_lines(orb_x, 86.0, 21.0, 2.0, COL_STONE_LIGHT);
    draw_text(
        &format!("{}", prayer_points.ceil() as u32),
        orb_x - 9.0,
        91.0,
        17.0,
        SKYBLUE,
    );
    draw_text("PRAY", orb_x - 13.0, 103.0, 11.0, WHITE);

    // Run Orb
    let run_rect = Rect::new(orb_x - 21.0, 115.0, 42.0, 42.0);
    draw_circle(
        orb_x,
        136.0,
        21.0,
        if *running {
            Color::from_rgba(145, 110, 35, 255)
        } else {
            COL_STONE_DARK
        },
    );
    draw_circle_lines(orb_x, 136.0, 21.0, 2.0, COL_STONE_LIGHT);
    draw_text(
        &format!("{}%", run_energy as u32),
        orb_x - 14.0,
        141.0,
        15.0,
        YELLOW,
    );
    draw_text("RUN", orb_x - 11.0, 153.0, 11.0, WHITE);
    if left_clicked && run_rect.contains(vec2(mx, my)) {
        *running = !*running;
    }

    // 4. Right Sidebar Stone Frame
    let sb_x = sw - SIDEBAR_W;
    draw_beveled_box(sb_x, 0.0, SIDEBAR_W, sh, COL_STONE_MID);

    let tabs = [
        (SidebarTab::Combat, "CMB"),
        (SidebarTab::Skills, "LVL"),
        (SidebarTab::Quests, "QST"),
        (SidebarTab::Inventory, "INV"),
        (SidebarTab::Equipment, "EQP"),
        (SidebarTab::Prayer, "PRY"),
        (SidebarTab::Magic, "MAG"),
    ];
    let tab_w = SIDEBAR_W / tabs.len() as f32;
    for (i, (tab, label)) in tabs.iter().enumerate() {
        let tx = sb_x + i as f32 * tab_w;
        let active = ui.active_tab == *tab;
        draw_beveled_box(
            tx,
            4.0,
            tab_w,
            30.0,
            if active {
                Color::from_rgba(125, 50, 38, 255)
            } else {
                COL_STONE_DARK
            },
        );
        draw_text(label, tx + 5.0, 24.0, 15.0, COL_GOLD_TEXT);
        if left_clicked && Rect::new(tx, 4.0, tab_w, 30.0).contains(vec2(mx, my)) {
            ui.active_tab = *tab;
        }
    }

    let content_y = 42.0;
    match ui.active_tab {
        SidebarTab::Inventory => {
            let cols = 4;

            let cell_w = 54.0;
            let cell_h = 46.0;
            let start_x = sb_x + 14.0;
            for idx in 0..INVENTORY_SIZE {
                let c = (idx % cols) as f32;
                let r = (idx / cols) as f32;
                let cx = start_x + c * (cell_w + 3.0);
                let cy = content_y + r * (cell_h + 3.0);
                draw_beveled_box(cx, cy, cell_w, cell_h, COL_STONE_DARK);
                if let Some(stack) = inventory.slots[idx] {
                    let def = stack.id.def();
                    draw_rectangle(cx + 12.0, cy + 10.0, 30.0, 24.0, def.color);
                    draw_rectangle_lines(cx + 12.0, cy + 10.0, 30.0, 24.0, 1.0, BLACK);
                    let short_name: String = def.name.chars().take(7).collect();
                    draw_text(&short_name, cx + 4.0, cy + 42.0, 12.0, WHITE);
                    if stack.amount > 1 {
                        draw_text(
                            &format!("{}", stack.amount),
                            cx + 4.0,
                            cy + 14.0,
                            14.0,
                            YELLOW,
                        );
                    }
                    let cell_rect = Rect::new(cx, cy, cell_w, cell_h);
                    if cell_rect.contains(vec2(mx, my)) {
                        ui.hover_text = if ui.shop_open {
                            format!("Sell 1x {} ({} gp)", def.name, (def.value / 2).max(1))
                        } else if ui.market_open {
                            format!("Offer {} on Trading Post", def.name)
                        } else if ui.bank_open {
                            format!("Deposit {}", def.name)
                        } else {
                            format!("Use/Equip {} (Right-click to Drop)", def.name)
                        };
                        if left_clicked {
                            if active_trade.is_some() {
                                triggered_action = Some(ContextAction::TradeOfferInvSlot(idx));
                            } else if ui.shop_open {
                                triggered_action = Some(ContextAction::ShopSellSlot(idx));
                            } else if ui.market_open {
                                triggered_action = Some(ContextAction::MarketPlaceSell(stack.id));
                            } else if ui.bank_open {
                                triggered_action = Some(ContextAction::DepositInventorySlot(idx));
                            } else {
                                triggered_action = Some(ContextAction::UseInventorySlot(idx));
                            }
                        } else if is_mouse_button_pressed(MouseButton::Right) {
                            triggered_action = Some(ContextAction::DropInventorySlot(idx));
                        }
                    }
                }
            }
        }
        SidebarTab::Skills => {
            draw_text(
                &format!("Total level: {}", skills.total_level()),
                sb_x + 16.0,
                content_y + 16.0,
                18.0,
                COL_YELLOW_TEXT,
            );
            let cols = 3;
            let cell_w = 76.0;
            let cell_h = 34.0;
            for (i, &skill) in Skill::ALL.iter().enumerate() {
                let c = (i % cols) as f32;
                let r = (i / cols) as f32;
                let cx = sb_x + 8.0 + c * (cell_w + 3.0);
                let cy = content_y + 26.0 + r * (cell_h + 3.0);
                draw_beveled_box(cx, cy, cell_w, cell_h, COL_STONE_DARK);
                let lvl = skills.get_level(skill);
                let short: String = skill.name().chars().take(4).collect();
                draw_text(&short, cx + 5.0, cy + 14.0, 13.0, COL_GOLD_TEXT);
                draw_text(
                    &format!("{}/{}", lvl, lvl),
                    cx + 22.0,
                    cy + 29.0,
                    14.0,
                    COL_YELLOW_TEXT,
                );
                if Rect::new(cx, cy, cell_w, cell_h).contains(vec2(mx, my)) {
                    let xp = skills.get_xp(skill);
                    let next_xp = if lvl < 99 {
                        SkillSet::xp_for_level(lvl + 1)
                    } else {
                        xp
                    };
                    ui.hover_text = format!(
                        "{}: Level {} | XP: {} | Next: {}",
                        skill.name(),
                        lvl,
                        xp,
                        next_xp
                    );
                }
            }
        }
        SidebarTab::Equipment => {
            draw_text(
                "Worn Equipment",
                sb_x + 16.0,
                content_y + 18.0,
                19.0,
                COL_GOLD_TEXT,
            );
            let slots = [
                (EquipSlot::Head, "Head", 98.0, 35.0),
                (EquipSlot::Cape, "Cape", 42.0, 82.0),
                (EquipSlot::Neck, "Neck", 98.0, 82.0),
                (EquipSlot::Ammo, "Ammo", 154.0, 82.0),
                (EquipSlot::Weapon, "Weapon", 32.0, 132.0),
                (EquipSlot::Body, "Body", 98.0, 132.0),
                (EquipSlot::Shield, "Shield", 164.0, 132.0),
                (EquipSlot::Legs, "Legs", 98.0, 182.0),
                (EquipSlot::Hands, "Hands", 32.0, 232.0),
                (EquipSlot::Feet, "Feet", 98.0, 232.0),
                (EquipSlot::Ring, "Ring", 164.0, 232.0),
            ];
            for (slot, label, ox, oy) in slots {
                let bx = sb_x + ox;
                let by = content_y + oy;
                draw_beveled_box(bx, by, 54.0, 42.0, COL_STONE_DARK);
                if let Some(item) = equipment.worn.get(&slot) {
                    draw_rectangle(bx + 10.0, by + 6.0, 34.0, 20.0, item.id.def().color);
                    let short: String = item.id.def().name.chars().take(7).collect();
                    draw_text(&short, bx + 4.0, by + 37.0, 11.0, WHITE);
                    if left_clicked && Rect::new(bx, by, 54.0, 42.0).contains(vec2(mx, my)) {
                        triggered_action = Some(ContextAction::UnequipSlot(slot));
                    }
                } else {
                    draw_text(label, bx + 6.0, by + 24.0, 13.0, GRAY);
                }
            }
            let b = equipment.total_bonuses();
            let stats_y = content_y + 295.0;
            draw_text(
                "Attack / Strength / Defence:",
                sb_x + 12.0,
                stats_y,
                15.0,
                COL_GOLD_TEXT,
            );
            draw_text(
                &format!(
                    "Slash: +{} Stab: +{} Str: +{}",
                    b.attack_slash, b.attack_stab, b.melee_strength
                ),
                sb_x + 12.0,
                stats_y + 20.0,
                14.0,
                WHITE,
            );
            draw_text(
                &format!(
                    "Def Slash: +{} Stab: +{} Crush: +{}",
                    b.defence_slash, b.defence_stab, b.defence_crush
                ),
                sb_x + 12.0,
                stats_y + 38.0,
                14.0,
                WHITE,
            );
        }
        SidebarTab::Combat => {
            draw_text(
                &format!("Combat Lvl: {}", skills.combat_level()),
                sb_x + 16.0,
                content_y + 20.0,
                20.0,
                COL_GOLD_TEXT,
            );
            let styles = [
                (CombatStyle::Accurate, "Accurate (+3 Attack XP)"),
                (CombatStyle::Aggressive, "Aggressive (+3 Strength XP)"),
                (CombatStyle::Defensive, "Defensive (+3 Defence XP)"),
                (CombatStyle::Controlled, "Controlled (Shared XP)"),
            ];
            for (i, (style, desc)) in styles.iter().enumerate() {
                let by = content_y + 38.0 + i as f32 * 52.0;
                let active = combat_style == *style;
                draw_beveled_box(
                    sb_x + 14.0,
                    by,
                    SIDEBAR_W - 28.0,
                    44.0,
                    if active {
                        Color::from_rgba(130, 45, 35, 255)
                    } else {
                        COL_STONE_DARK
                    },
                );
                draw_text(desc, sb_x + 22.0, by + 27.0, 15.0, WHITE);
                if left_clicked
                    && Rect::new(sb_x + 14.0, by, SIDEBAR_W - 28.0, 44.0).contains(vec2(mx, my))
                {
                    triggered_action = Some(ContextAction::SetCombatStyle(*style));
                }
            }
            let spec_rect = Rect::new(sb_x + 14.0, content_y + 255.0, SIDEBAR_W - 28.0, 40.0);
            draw_beveled_box(
                spec_rect.x,
                spec_rect.y,
                spec_rect.w,
                spec_rect.h,
                if spec_armed {
                    Color::from_rgba(185, 145, 30, 255)
                } else {
                    Color::from_rgba(35, 115, 130, 255)
                },
            );
            draw_text(
                &format!(
                    "Special Attack: {}% {}",
                    spec_energy,
                    if spec_armed { "[ARMED]" } else { "" }
                ),
                spec_rect.x + 12.0,
                spec_rect.y + 25.0,
                15.0,
                if spec_armed { YELLOW } else { WHITE },
            );
            if left_clicked && spec_rect.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::ToggleSpecialAttack);
            }
        }
        SidebarTab::Prayer => {
            draw_text(
                &format!(
                    "Prayer: {}/{}",
                    prayer_points.ceil() as u32,
                    skills.get_level(Skill::Prayer)
                ),
                sb_x + 16.0,
                content_y + 20.0,
                19.0,
                COL_GOLD_TEXT,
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
            for (i, p) in prayers.iter().enumerate() {
                let by = content_y + 32.0 + i as f32 * 38.0;
                let active = active_prayers.contains(p);
                let unlocked = skills.get_level(Skill::Prayer) >= p.required_level();
                draw_beveled_box(
                    sb_x + 12.0,
                    by,
                    SIDEBAR_W - 24.0,
                    34.0,
                    if active {
                        Color::from_rgba(165, 135, 45, 255)
                    } else {
                        COL_STONE_DARK
                    },
                );
                draw_text(
                    &format!("Lvl {} - {}", p.required_level(), p.name()),
                    sb_x + 18.0,
                    by + 22.0,
                    14.0,
                    if unlocked { WHITE } else { GRAY },
                );
                if left_clicked
                    && unlocked
                    && Rect::new(sb_x + 12.0, by, SIDEBAR_W - 24.0, 34.0).contains(vec2(mx, my))
                {
                    triggered_action = Some(ContextAction::TogglePrayer(*p));
                }
            }
        }
        SidebarTab::Magic => {
            draw_text(
                "Standard Spellbook",
                sb_x + 16.0,
                content_y + 20.0,
                19.0,
                COL_GOLD_TEXT,
            );
            let r1 = Rect::new(sb_x + 14.0, content_y + 36.0, SIDEBAR_W - 28.0, 46.0);
            draw_beveled_box(r1.x, r1.y, r1.w, r1.h, COL_STONE_DARK);
            draw_text(
                "Home Teleport (Free)",
                r1.x + 8.0,
                r1.y + 27.0,
                14.0,
                SKYBLUE,
            );
            if left_clicked && r1.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::CastHomeTeleport);
            }
            let r2 = Rect::new(sb_x + 14.0, content_y + 92.0, SIDEBAR_W - 28.0, 46.0);
            draw_beveled_box(r2.x, r2.y, r2.w, r2.h, COL_STONE_DARK);
            draw_text(
                "Gust Bolt (1 Air + 1 Mind)",
                r2.x + 8.0,
                r2.y + 27.0,
                14.0,
                WHITE,
            );
            if left_clicked && r2.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::CastGustBolt);
            }
            let r3 = Rect::new(sb_x + 14.0, content_y + 148.0, SIDEBAR_W - 28.0, 46.0);
            draw_beveled_box(r3.x, r3.y, r3.w, r3.h, COL_STONE_DARK);
            draw_text(
                "Flame Bolt (3 Fire + 2 Air + 1 Mind)",
                r3.x + 8.0,
                r3.y + 27.0,
                13.0,
                ORANGE,
            );
            if left_clicked && r3.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::CastFlameBolt);
            }
            let r4 = Rect::new(sb_x + 14.0, content_y + 204.0, SIDEBAR_W - 28.0, 44.0);
            draw_beveled_box(r4.x, r4.y, r4.w, r4.h, COL_STONE_DARK);
            draw_text(
                "Frost Storm (4 Death, 2 Blood, 6 Water)",
                r4.x + 6.0,
                r4.y + 26.0,
                12.0,
                SKYBLUE,
            );
            if left_clicked && r4.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::CastFrostStorm);
            }

            let r5 = Rect::new(sb_x + 14.0, content_y + 256.0, SIDEBAR_W - 28.0, 44.0);
            draw_beveled_box(r5.x, r5.y, r5.w, r5.h, COL_STONE_DARK);
            draw_text(
                "Crimson Drain (2 Death, 4 Blood)",
                r5.x + 6.0,
                r5.y + 26.0,
                13.0,
                RED,
            );
            if left_clicked && r5.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::CastCrimsonDrain);
            }
        }
        SidebarTab::Quests => {
            draw_text(
                &format!("Quest Points: {}", quests.total_qp()),
                sb_x + 16.0,
                content_y + 20.0,
                19.0,
                COL_GOLD_TEXT,
            );
            for (i, q) in QuestId::ALL.iter().enumerate() {
                let qy = content_y + 46.0 + i as f32 * 30.0;
                let col = match quests.status(*q) {
                    QuestStatus::NotStarted => RED,
                    QuestStatus::InProgress => YELLOW,
                    QuestStatus::Completed => GREEN,
                };
                draw_text(q.name(), sb_x + 16.0, qy, 17.0, col);
            }
        }
    }
    // 5. Bottom-Left Chatbox (Classic Parchment Box)
    let chat_w = sw - SIDEBAR_W;
    let chat_y = sh - CHATBOX_H;
    draw_beveled_box(0.0, chat_y, chat_w, CHATBOX_H, COL_PARCHMENT);
    let visible_lines = 6;
    let start_idx = chat_log.len().saturating_sub(visible_lines);
    for (i, msg) in chat_log[start_idx..].iter().enumerate() {
        let ly = chat_y + 22.0 + i as f32 * 19.0;
        if let Some(sender) = &msg.sender {
            draw_text(&format!("{}: ", sender), 10.0, ly, 17.0, BLACK);
            let name_w = measure_text(&format!("{}: ", sender), None, 17, 1.0).width;
            let text_col = if msg.is_trade {
                Color::from_rgba(128, 0, 128, 255)
            } else {
                Color::from_rgba(0, 0, 165, 255)
            };
            draw_text(&msg.text, 10.0 + name_w, ly, 17.0, text_col);
        } else {
            draw_text(&msg.text, 10.0, ly, 17.0, BLACK);
        }
    }
    draw_line(6.0, sh - 28.0, chat_w - 6.0, sh - 28.0, 1.0, DARKGRAY);
    let prompt = if ui.typing_chat {
        format!("Player: {}*", ui.chat_input)
    } else {
        "Press ENTER to chat (try 'selling cowhides' or 'wc lvl?')".to_string()
    };
    draw_text(&prompt, 10.0, sh - 10.0, 16.0, BLACK);
    // 6. Bank Modal Window
    if ui.bank_open {
        let bw = 460.0;
        let bh = 320.0;
        let bx = (chat_w - bw) * 0.5;
        let by = (chat_y - bh) * 0.5;
        draw_beveled_box(bx, by, bw, bh, COL_STONE_MID);
        draw_text(
            "The Bank of Driftmoor",
            bx + 16.0,
            by + 26.0,
            22.0,
            COL_GOLD_TEXT,
        );
        let close_rect = Rect::new(bx + bw - 34.0, by + 8.0, 26.0, 24.0);
        draw_beveled_box(close_rect.x, close_rect.y, close_rect.w, close_rect.h, RED);
        draw_text("X", close_rect.x + 8.0, close_rect.y + 18.0, 18.0, WHITE);
        if left_clicked && close_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::CloseBank);
        }
        let dep_rect = Rect::new(bx + 16.0, by + bh - 38.0, 140.0, 28.0);
        draw_beveled_box(
            dep_rect.x,
            dep_rect.y,
            dep_rect.w,
            dep_rect.h,
            COL_STONE_DARK,
        );
        draw_text(
            "Deposit Inventory",
            dep_rect.x + 10.0,
            dep_rect.y + 19.0,
            15.0,
            COL_GOLD_TEXT,
        );
        if left_clicked && dep_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::DepositAll);
        }
        // Rows that fit between the title and the Deposit button; scroll for the rest.
        let visible_rows = (((bh - 42.0 - 44.0) / 48.0).floor() as usize).max(1);
        let total_rows = bank.len().div_ceil(8);
        let max_scroll = total_rows.saturating_sub(visible_rows);
        if Rect::new(bx, by, bw, bh).contains(vec2(mx, my)) {
            let wheel = mouse_wheel().1;
            if wheel < 0.0 {
                ui.bank_scroll = (ui.bank_scroll + 1).min(max_scroll);
            } else if wheel > 0.0 {
                ui.bank_scroll = ui.bank_scroll.saturating_sub(1);
            }
        }
        ui.bank_scroll = ui.bank_scroll.min(max_scroll);
        if max_scroll > 0 {
            draw_text(
                &format!(
                    "Scroll for more ({}/{})",
                    ui.bank_scroll + 1,
                    max_scroll + 1
                ),
                bx + 170.0,
                by + bh - 18.0,
                14.0,
                LIGHTGRAY,
            );
        }
        let first = ui.bank_scroll * 8;
        for (i, stack) in bank.iter().enumerate().skip(first).take(visible_rows * 8) {
            let c = ((i - first) % 8) as f32;
            let r = ((i - first) / 8) as f32;
            let ix = bx + 16.0 + c * 54.0;
            let iy = by + 42.0 + r * 48.0;
            draw_beveled_box(ix, iy, 50.0, 44.0, COL_STONE_DARK);
            let def = stack.id.def();
            draw_rectangle(ix + 10.0, iy + 8.0, 30.0, 22.0, def.color);
            draw_text(
                &format!("{}", stack.amount),
                ix + 4.0,
                iy + 14.0,
                13.0,
                YELLOW,
            );
            let short: String = def.name.chars().take(6).collect();
            draw_text(&short, ix + 4.0, iy + 40.0, 11.0, WHITE);
            if left_clicked && Rect::new(ix, iy, 50.0, 44.0).contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::WithdrawBankIndex(i));
            }
        }
    }
    // 7. General Store Modal Window
    if ui.shop_open {
        let bw = 470.0;
        let bh = 52.0 + shop.stock.len().div_ceil(8) as f32 * 62.0;
        let bx = (chat_w - bw) * 0.5;
        let by = (chat_y - bh) * 0.5;
        draw_beveled_box(bx, by, bw, bh, COL_STONE_MID);
        draw_text(
            "Millbrook General Store (Click Inventory to Sell)",
            bx + 14.0,
            by + 25.0,
            18.0,
            COL_GOLD_TEXT,
        );
        let close_rect = Rect::new(bx + bw - 34.0, by + 8.0, 26.0, 24.0);
        draw_beveled_box(close_rect.x, close_rect.y, close_rect.w, close_rect.h, RED);
        draw_text("X", close_rect.x + 8.0, close_rect.y + 18.0, 18.0, WHITE);
        if left_clicked && close_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::CloseShop);
        }
        for (i, stack) in shop.stock.iter().enumerate() {
            let c = (i % 8) as f32;
            let r = (i / 8) as f32;
            let ix = bx + 14.0 + c * 55.0;
            let iy = by + 42.0 + r * 62.0;
            draw_beveled_box(ix, iy, 51.0, 56.0, COL_STONE_DARK);
            let def = stack.id.def();
            draw_rectangle(ix + 10.0, iy + 8.0, 30.0, 20.0, def.color);
            draw_text(
                &format!("x{}", stack.amount),
                ix + 4.0,
                iy + 14.0,
                12.0,
                YELLOW,
            );
            let short: String = def.name.chars().take(6).collect();
            draw_text(&short, ix + 4.0, iy + 39.0, 11.0, WHITE);
            draw_text(
                &format!("{}gp", def.value.max(1)),
                ix + 4.0,
                iy + 52.0,
                11.0,
                GREEN,
            );
            if Rect::new(ix, iy, 51.0, 56.0).contains(vec2(mx, my)) {
                ui.hover_text = format!("Buy {} ({} gp)", def.name, def.value.max(1));
                if left_clicked {
                    triggered_action = Some(ContextAction::ShopBuyIndex(i));
                }
            }
        }
    }
    // 8. Ashford Trading Post Modal Window
    if ui.market_open {
        let bw = 520.0;
        let bh = 350.0;
        let bx = (chat_w - bw) * 0.5;
        let by = (chat_y - bh) * 0.5;
        draw_beveled_box(bx, by, bw, bh, COL_STONE_MID);
        draw_text(
            "Trading Post (Click Inventory Item to Place Sell Offer)",
            bx + 14.0,
            by + 25.0,
            18.0,
            COL_GOLD_TEXT,
        );
        let close_rect = Rect::new(bx + bw - 34.0, by + 8.0, 26.0, 24.0);
        draw_beveled_box(close_rect.x, close_rect.y, close_rect.w, close_rect.h, RED);
        draw_text("X", close_rect.x + 8.0, close_rect.y + 18.0, 18.0, WHITE);
        if left_clicked && close_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::CloseGe);
        }
        // Quick Buy Offers Row
        draw_text("Quick Buy Orders:", bx + 14.0, by + 50.0, 15.0, WHITE);
        let quick_buys = [
            (ItemId::Shrimps, 10, "Buy 10 Shrimps (150gp)"),
            (
                ItemId::StarmetalScimitar,
                1,
                "Buy Starmetal Scimitar (25.5k)",
            ),
            (
                ItemId::StarmetalPlatebody,
                1,
                "Buy Starmetal Platebody (64k)",
            ),
            (ItemId::AirRune, 50, "Buy 50 Air Runes (250gp)"),
        ];
        for (i, (item, qty, label)) in quick_buys.iter().enumerate() {
            let rx = bx + 14.0 + (i % 2) as f32 * 248.0;
            let ry = by + 58.0 + (i / 2) as f32 * 34.0;
            let rect = Rect::new(rx, ry, 240.0, 28.0);
            draw_beveled_box(rect.x, rect.y, rect.w, rect.h, COL_STONE_DARK);
            draw_text(label, rect.x + 8.0, rect.y + 19.0, 14.0, SKYBLUE);
            if left_clicked && rect.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::MarketPlaceBuy(*item, *qty));
            }
        }
        // Active 6 Trading Post Slots
        draw_text(
            "Active Offers (Click to Collect):",
            bx + 14.0,
            by + 146.0,
            15.0,
            COL_GOLD_TEXT,
        );
        for (i, offer) in market.offers.iter().enumerate() {
            let oy = by + 156.0 + i as f32 * 30.0;
            let orect = Rect::new(bx + 14.0, oy, bw - 28.0, 26.0);
            draw_beveled_box(orect.x, orect.y, orect.w, orect.h, COL_STONE_DARK);
            let kind = if offer.is_buy { "BUY" } else { "SELL" };
            let status = format!(
                "[{}] {} x{}/{} @ {}gp | Ready to collect: {}",
                kind,
                offer.item.def().name,
                offer.quantity_filled,
                offer.quantity_total,
                offer.price_each,
                offer.coins_or_items_ready
            );
            draw_text(
                &status,
                orect.x + 8.0,
                orect.y + 18.0,
                14.0,
                if offer.coins_or_items_ready > 0 {
                    GREEN
                } else {
                    WHITE
                },
            );
            if left_clicked && orect.contains(vec2(mx, my)) {
                triggered_action = Some(ContextAction::MarketCollectSlot(i));
            }
        }
    }
    // 10. Player-to-Player Trade Screen Modal
    if let Some(trade) = active_trade {
        let bw = 500.0;
        let bh = 330.0;
        let bx = (chat_w - bw) * 0.5;
        let by = (chat_y - bh) * 0.5;
        draw_beveled_box(bx, by, bw, bh, COL_STONE_MID);
        draw_text(
            &format!("Trading With: {}", trade.bot_name),
            bx + 16.0,
            by + 26.0,
            20.0,
            COL_GOLD_TEXT,
        );

        // Left Pane: Your Offer
        draw_beveled_box(bx + 14.0, by + 40.0, 226.0, 210.0, COL_STONE_DARK);
        draw_text("Your Offer (Click Inv):", bx + 22.0, by + 58.0, 14.0, WHITE);
        for (i, item) in trade.player_offer.iter().enumerate() {
            draw_text(
                &format!("{} x{}", item.id.def().name, item.amount),
                bx + 22.0,
                by + 80.0 + i as f32 * 20.0,
                14.0,
                YELLOW,
            );
        }

        // Right Pane: Bot's Offer
        draw_beveled_box(bx + 256.0, by + 40.0, 230.0, 210.0, COL_STONE_DARK);
        draw_text(
            &format!("{}'s Offer:", trade.bot_name),
            bx + 264.0,
            by + 58.0,
            14.0,
            WHITE,
        );
        for (i, item) in trade.bot_offer.iter().enumerate() {
            draw_text(
                &format!("{} x{}", item.id.def().name, item.amount),
                bx + 264.0,
                by + 80.0 + i as f32 * 20.0,
                14.0,
                SKYBLUE,
            );
        }

        let status_text = if trade.bot_accepted {
            format!("{} has accepted the trade.", trade.bot_name)
        } else {
            format!("{} is waiting for a fair offer...", trade.bot_name)
        };
        draw_text(
            &status_text,
            bx + 16.0,
            by + 270.0,
            15.0,
            if trade.bot_accepted { GREEN } else { YELLOW },
        );

        let acc_rect = Rect::new(bx + 90.0, by + 284.0, 130.0, 32.0);
        draw_beveled_box(acc_rect.x, acc_rect.y, acc_rect.w, acc_rect.h, DARKGREEN);
        draw_text("Accept", acc_rect.x + 38.0, acc_rect.y + 21.0, 17.0, WHITE);
        if left_clicked && acc_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::TradeAccept);
        }

        let dec_rect = Rect::new(bx + 270.0, by + 284.0, 130.0, 32.0);
        draw_beveled_box(dec_rect.x, dec_rect.y, dec_rect.w, dec_rect.h, MAROON);
        draw_text("Decline", dec_rect.x + 34.0, dec_rect.y + 21.0, 17.0, WHITE);
        if left_clicked && dec_rect.contains(vec2(mx, my)) {
            triggered_action = Some(ContextAction::TradeDecline);
        }
    }

    // 11. Leaderboard Leaderboard Modal (Toggle with H)
    if ui.leaderboard_open {
        let bw = 440.0;
        let bh = 360.0;
        let bx = (chat_w - bw) * 0.5;
        let by = (chat_y - bh) * 0.5;
        draw_beveled_box(bx, by, bw, bh, COL_PARCHMENT);
        draw_text(
            "Driftmoor Leaderboard (Press H)",
            bx + 16.0,
            by + 26.0,
            19.0,
            BLACK,
        );

        let rows = crate::trade::build_leaderboard(skills, bots);
        for row in rows.iter().take(14) {
            let ry = by + 50.0 + (row.rank - 1) as f32 * 21.0;
            let col = if row.is_player { MAROON } else { BLACK };
            draw_text(
                &format!(
                    "#{:<2}  {:<18} Total: {:<4}  Cmb: {}",
                    row.rank, row.name, row.total_level, row.combat_level
                ),
                bx + 18.0,
                ry,
                15.0,
                col,
            );
        }
    }
    // 9. Right-Click Context Menu
    if let Some(menu) = &ui.context_menu {
        let mw = 230.0;
        let row_h = 22.0;
        let mh = 22.0 + menu.options.len() as f32 * row_h;
        draw_beveled_box(menu.x, menu.y, mw, mh, COL_STONE_DARK);
        draw_text(
            "Choose Option",
            menu.x + 6.0,
            menu.y + 16.0,
            15.0,
            COL_GOLD_TEXT,
        );
        for (i, opt) in menu.options.iter().enumerate() {
            let ry = menu.y + 20.0 + i as f32 * row_h;
            let row_rect = Rect::new(menu.x, ry, mw, row_h);
            if row_rect.contains(vec2(mx, my)) {
                draw_rectangle(
                    menu.x + 2.0,
                    ry,
                    mw - 4.0,
                    row_h,
                    Color::from_rgba(110, 95, 70, 255),
                );
                if left_clicked {
                    triggered_action = Some(opt.action.clone());
                }
            }
            draw_text(&opt.label, menu.x + 6.0, ry + 16.0, 15.0, WHITE);
            let lw = measure_text(&opt.label, None, 15, 1.0).width;
            draw_text(
                &opt.target_name,
                menu.x + 10.0 + lw,
                ry + 16.0,
                15.0,
                opt.target_color,
            );
        }
        if left_clicked {
            ui.context_menu = None;
        }
    }
    triggered_action
}
