//! The fixed-frame interface: game view, minimap and orbs, the tabbed side panel, the
//! filterable chat box, and modal windows (bank, shop, Trading Post, trade).
//! Everything is placed by the frame's `Layout` (`layout.rs`): the fixed frame, or the
//! resizable view with the interface in its corners.

mod bank;
mod chat;
pub mod clash_hud;
pub mod fairy_ring;
pub mod frame;
pub mod help;
mod journal;
mod lamp;
pub mod layout;
mod make_menu;
pub mod makeover;
pub(crate) mod map_icons;
pub mod market;
mod menu;
mod minimap;
mod orbs;
mod overlays;
mod quantity;
pub mod reward;
mod shop;
mod skill_guide;
mod slayer_rewards;
mod tabs;
mod trade;
pub mod world_map;
pub mod xp_drops;
pub mod xp_globes;

pub use market::MarketBuy;
pub use world_map::{WorldMapView, build_world_map};

use crate::assets::item_models::ItemModels;
use crate::bots::SimBot;
use crate::combat::Npc;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::quests::{QuestId, QuestLog, QuestStatus};
use crate::render::text::{
    centred_hard_shadow, centred_shadow, fit, hard_shadow_text, measure, shadow_text,
};
use crate::sim::command::Command;
use crate::types::{
    ActivePrayers, ChatMessage, CombatStyle, EquipSlot, INVENTORY_SIZE, ItemId, ItemStack, Prayer,
    SidebarTab, Skill, SkillSet, TilePos,
};
use crate::world::World;
use driftmoor_core::settings::{GameFilter, Settings};
use driftmoor_core::text::commas;
use frame::{TabIcon, *};
use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct MenuOption {
    pub label: String,
    pub target_name: String,
    pub target_color: Color,
    /// The target's combat level and the player's: drawn after the name as
    /// "(level-N)", coloured by the difference.
    pub target_level: Option<(u32, u32)>,
    pub action: Command,
}

impl MenuOption {
    /// The target with its level, as plain text (for the hover line).
    pub fn target_text(&self) -> String {
        match self.target_level {
            Some((lvl, _)) => format!("{} (level-{lvl})", self.target_name),
            None => self.target_name.clone(),
        }
    }

    /// The width of "Verb Target (level-N)" at this text size.
    pub fn measure(&self, size: f32) -> f32 {
        let w = |t: &str| measure(t, size);
        let level = self
            .target_level
            .map_or(0.0, |(l, _)| 4.0 + w(&format!("(level-{l})")));
        w(&self.label) + 4.0 + w(&self.target_name) + level
    }
}

/// A menu's width: its widest option or its title, plus margins.
pub fn menu_width(options: &[MenuOption]) -> f32 {
    let title = measure("Choose option", 15.0);
    options
        .iter()
        .map(|o| o.measure(15.0))
        .fold(title, f32::max)
        + 16.0
}

/// The colour of a combat level in menus, by how far it is from the player's: yellow
/// when equal, through greens to bright green at 10 or more below, and through oranges
/// to red at 10 or more above. https://oldschool.runescape.wiki/w/Combat_level
pub fn level_color(theirs: u32, mine: u32) -> Color {
    let hex: u32 = match theirs as i32 - mine as i32 {
        10.. => 0xff0000,
        7..=9 => 0xff3000,
        4..=6 => 0xff7000,
        1..=3 => 0xffb000,
        0 => 0xffff00,
        -3..=-1 => 0xc0ff00,
        -6..=-4 => 0x80ff00,
        -9..=-7 => 0x40ff00,
        _ => 0x00ff00,
    };
    Color::from_rgba(
        (hex >> 16) as u8,
        (hex >> 8 & 0xff) as u8,
        (hex & 0xff) as u8,
        255,
    )
}

pub struct RightClickMenu {
    pub x: f32,
    pub y: f32,
    pub options: Vec<MenuOption>,
}

pub use driftmoor_core::settings::ChatFilter;

pub struct UiState {
    pub active_tab: SidebarTab,
    /// A combat spell picked in the spellbook, cast at whatever is clicked next.
    pub armed_spell: Option<driftmoor_core::spells::CombatSpell>,
    pub bank_open: bool,
    pub shop_open: bool,
    pub market_open: bool,
    pub chat_input: String,
    /// The marked tile whose label the chat line is typing, if any.
    pub labelling_tile: Option<TilePos>,
    /// A screenshot to take at the end of the next frame, with the words for its name.
    pub screenshot_due: Option<&'static str>,
    /// The Keys page is waiting for a key for this action id.
    pub rebinding: Option<&'static str>,
    pub typing_chat: bool,
    pub context_menu: Option<RightClickMenu>,
    pub hover_text: String,
    /// True while the leaderboard tab is showing (H toggles it).
    pub leaderboard_open: bool,
    pub bank_scroll: usize,
    /// The bank tab shown (0 is All).
    pub bank_tab: u8,
    /// The loadout shown in the bank, if any.
    pub bank_loadout: Option<usize>,
    /// Typing a bank search: only items whose name holds this text show.
    pub bank_search: Option<String>,
    /// The Trading Post's buy screen: the item search and the offer being set up.
    pub market_buy: MarketBuy,
    /// The friends list: rows scrolled past, and sorted by location instead of name.
    pub friends_scroll: usize,
    pub friends_by_location: bool,
    /// Where the open right-click menu was opened on the game world (None for menus on
    /// the interface), so the chosen option marks that spot.
    pub world_menu_at: Option<Vec2>,
    /// The last click on the world: (time, where, red for an action, yellow for a walk).
    pub click_mark: Option<(f64, Vec2, bool)>,
    /// The world's default option under the mouse and how many more there are, drawn in
    /// colours while `hover_text` still holds its plain text.
    pub hover_option: Option<(MenuOption, usize)>,
    /// The bot under the mouse in the game view: it gets a name label.
    pub hovered_bot: Option<usize>,
    /// The tile under the mouse in the game view, for the Hovered tile outline.
    pub hovered_tile: Option<TilePos>,
    /// How many wrapped chat lines back from the newest the chat box shows.
    pub chat_scroll: usize,
    /// How many items a left-click in the bank moves (`u32::MAX` for all, `BANK_LAST_X`
    /// for the last typed X).
    pub bank_quantity: u32,
    /// The bank's amount prompt, while open: what the amount is for, and what is typed.
    pub bank_x: Option<(crate::sim::command::BankX, String)>,
    /// How many items a left-click in a shop buys.
    pub shop_quantity: u32,
    /// Inventory slot under the mouse, for the item tooltip.
    pub hovered_item: Option<String>,
    /// Set when the compass is clicked; the camera turns back to its default heading.
    pub reset_camera: bool,
    /// The full world map, when open.
    pub world_map: Option<WorldMapView>,
    /// The world map picture, built the first time the map is opened.
    pub world_map_tex: Option<Texture2D>,
    /// The world's map icons, worked out the first time a map is drawn.
    pub map_icons: Option<Vec<driftmoor_core::map_icons::MapIcon>>,
    /// The quest whose journal page is open (click a quest in the Quests tab).
    pub quest_journal: Option<QuestId>,
    /// The prayer book is choosing quick-prayers instead of switching prayers.
    pub quick_prayer_setup: bool,
    /// The Worn Equipment tab is showing the full equipment stats instead of the slots.
    pub equipment_stats: bool,
    /// The lamp's skill picker is showing.
    pub lamp_open: bool,
    /// The tailor's makeover window, while open.
    pub makeover: Option<makeover::Creator>,
    /// A chest's loot, shown until closed.
    pub reward: Option<reward::Reward>,
    /// The fairy ring dial window: the station it was opened at and the dials' setting.
    pub fairy_dial: Option<(usize, [u8; 3])>,
    /// The slayer master's rewards window, open on this tab (`slayer_rewards::TABS`).
    pub slayer_rewards: Option<u8>,
    /// The skill whose guide (what each level unlocks) is open.
    pub skill_guide: Option<Skill>,
    /// The inventory slot (and its item) picked with "Use", waiting for a target.
    pub selected_use: Option<(usize, crate::types::ItemId)>,
    /// The Make-X menu's products, while it is open over the chatbox.
    pub make_menu: Option<Vec<crate::sim::making::MakeChoice>>,
    /// The chat box shows the level-up dialog for this skill and level until a click.
    pub level_up_popup: Option<(Skill, u32)>,
    /// The inventory slot pressed and where: a release there is a click, a drag swaps.
    pub inv_press: Option<(usize, Vec2)>,
    /// When the last alert went off: the game view's edge flashes for a moment.
    pub alert_flash: Option<f64>,
    /// The Settings tab's page: 0 Game, 1 Display.
    pub settings_page: u8,
    /// Hitpoints the hovered inventory food would heal, for the status bar preview.
    pub hovered_heal: Option<u32>,
}

/// The item tooltip: its name, then what it fetches on the Trading Post and its shop
/// value (RuneLite's Item Prices shows the same two numbers on hover).
pub(crate) fn price_tip(id: ItemId, amount: u32) -> String {
    let def = id.def();
    if id == ItemId::Coins {
        return format!("{}: {}", def.name, commas(amount as u64));
    }
    let each = TradingPost::market_guide_price(id) as u64;
    let post = if amount > 1 {
        format!(
            "Trading Post: {} gp ({} each)",
            commas(each * amount as u64),
            commas(each)
        )
    } else {
        format!("Trading Post: {} gp", commas(each))
    };
    format!(
        "{}\n{}\nShop value: {} gp",
        def.name,
        post,
        commas(def.value as u64)
    )
}

/// `bank_quantity` when the X button is chosen: left-clicks move the last typed X.
pub const BANK_LAST_X: u32 = 0;

impl UiState {
    /// How many items a left-click in the bank moves, with the X button standing for the
    /// last typed amount.
    pub fn bank_amount(&self, settings: &Settings) -> u32 {
        match self.bank_quantity {
            BANK_LAST_X => settings.bank_last_x.max(1),
            n => n,
        }
    }

    /// True while a window or menu sits over the game view (bank, shop, Trading Post, a
    /// trade, the lamp, the world map, a quest page or a right-click menu). The quest
    /// tracker, area banner and XP drops stay hidden then, so they never cover a close button.
    /// Keys are going into a text box (chat, the bank search or the Trading Post's search
    /// and number boxes), not to hotkeys.
    pub fn typing(&self) -> bool {
        self.typing_chat
            || self.bank_search.is_some()
            || self.bank_x.is_some()
            || self.market_buy.typing()
            || (self.world_map.as_ref()).is_some_and(|m| m.search.is_some())
    }

    pub fn covers_view(&self, trading: bool) -> bool {
        trading
            || self.bank_open
            || self.shop_open
            || self.market_open
            || self.lamp_open
            || self.makeover.is_some()
            || self.reward.is_some()
            || self.fairy_dial.is_some()
            || self.slayer_rewards.is_some()
            || self.context_menu.is_some()
            || self.world_map.is_some()
            || self.quest_journal.is_some()
            || self.skill_guide.is_some()
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            active_tab: SidebarTab::Inventory,
            armed_spell: None,
            bank_open: false,
            shop_open: false,
            market_open: false,
            chat_input: String::new(),
            labelling_tile: None,
            screenshot_due: None,
            rebinding: None,
            typing_chat: false,
            context_menu: None,
            hover_text: "Walk here".to_string(),
            leaderboard_open: false,
            bank_scroll: 0,
            bank_tab: 0,
            bank_loadout: None,
            bank_search: None,
            market_buy: MarketBuy::default(),
            friends_scroll: 0,
            friends_by_location: false,
            world_menu_at: None,
            click_mark: None,
            hover_option: None,
            hovered_bot: None,
            hovered_tile: None,
            chat_scroll: 0,
            bank_quantity: 1,
            bank_x: None,
            shop_quantity: 1,
            hovered_item: None,
            reset_camera: false,
            world_map: None,
            world_map_tex: None,
            map_icons: None,
            quest_journal: None,
            quick_prayer_setup: false,
            equipment_stats: false,
            lamp_open: false,
            makeover: None,
            reward: None,
            fairy_dial: None,
            slayer_rewards: None,
            skill_guide: None,
            selected_use: None,
            make_menu: None,
            level_up_popup: None,
            inv_press: None,
            alert_flash: None,
            settings_page: 0,
            hovered_heal: None,
        }
    }
}

/// Seconds a click cross shows.
pub const CROSS_LIFE: f32 = 0.45;

/// The cross drawn where the world was clicked, shrinking as it ages: yellow for a walk,
/// red for an action (attack, talk, take...). https://oldschool.runescape.wiki/w/Cursor
pub fn click_cross(p: Vec2, age: f32, red: bool) {
    let s = 6.0 - age / CROSS_LIFE * 2.7;
    let col = if red {
        Color::new(0.95, 0.15, 0.1, 1.0)
    } else {
        Color::new(1.0, 0.9, 0.1, 1.0)
    };
    let p = p.round();
    for (dx, dy) in [(1.0, 1.0), (1.0, -1.0)] {
        // A dark outline under the coloured stroke keeps it readable on any ground.
        draw_line(
            p.x - s * dx,
            p.y - s * dy,
            p.x + s * dx,
            p.y + s * dy,
            4.0,
            BLACK,
        );
    }
    for (dx, dy) in [(1.0, 1.0), (1.0, -1.0)] {
        draw_line(
            p.x - s * dx,
            p.y - s * dy,
            p.x + s * dx,
            p.y + s * dy,
            2.0,
            col,
        );
    }
}

/// Marks a click on the world for `cmd`.
pub fn mark_click(ui: &mut UiState, at: Vec2, cmd: &Command) {
    let red = !matches!(cmd, Command::WalkHere(_));
    ui.click_mark = Some((get_time(), at, red));
}

/// Is a point on the 3D game view, and not on the interface drawn over it?
pub fn in_game_view(x: f32, y: f32) -> bool {
    frame::layout().in_view(vec2(x, y))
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
    if stack.noted {
        // A bank note: a paper slip with the item drawn small on it.
        let (px, py, pw, ph) = (x + size * 0.14, y + size * 0.2, size * 0.72, size * 0.68);
        draw_rectangle(px, py, pw, ph, Color::new(0.92, 0.88, 0.74, 1.0));
        draw_rectangle_lines(px, py, pw, ph, 1.5, Color::new(0.48, 0.4, 0.28, 1.0));
        models.draw_stack_icon(stack, x + size * 0.22, y + size * 0.26, size * 0.56);
    } else {
        models.draw_stack_icon(stack, x, y, size);
    }
    if stack.amount > 1 || stack.stacks() {
        let (txt, col) = amount_label(stack.amount);
        hard_shadow_text(&txt, x + 1.0, y + 11.0, 15.0, col);
    }
}

/// Shadowed interface text, at a native font size on whole pixels (see render::text).
fn text(t: &str, x: f32, y: f32, size: f32, col: Color) {
    shadow_text(t, x, y, size, col);
}

/// Shadowed interface text centred on `cx`.
fn centered(t: &str, cx: f32, y: f32, size: f32, col: Color) {
    centred_shadow(t, cx, y, size, col);
}

/// A frame button with a label in the middle; true when it was left-clicked.
fn text_button(label: &str, r: Rect, col: Color, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centered(label, r.x + r.w / 2.0, r.y + 24.0, 18.0, col);
    input.left_clicked && hover
}

/// A modal window centred in the game view's free area, with a close button. Returns
/// (x, y, close_clicked).
fn modal(title: &str, w: f32, h: f32, mouse: Vec2, clicked: bool) -> (f32, f32, bool) {
    let free = frame::layout().free;
    let x = free.x + (free.w - w) / 2.0;
    let y = free.y + (free.h - h) / 2.0;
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

/// Everything the interface shows, borrowed from the game for one frame.
#[derive(Clone, Copy)]
pub struct HudView<'a> {
    /// The character's name.
    pub player_name: &'a str,
    pub models: &'a ItemModels,
    pub world: &'a World,
    pub player_pos: TilePos,
    pub npcs: &'a [Npc],
    pub bots: &'a [SimBot],
    pub skills: &'a SkillSet,
    pub current_hp: u32,
    pub prayer_points: f32,
    pub run_energy: f32,
    pub inventory: &'a Inventory,
    pub equipment: &'a Equipment,
    pub bank: &'a [ItemStack],
    pub bank_tabs: &'a driftmoor_core::bank_tabs::BankTabs,
    /// Fairy rings visited, for the dial window's travel log.
    pub fairy_log: &'a [String],
    /// Music tracks unlocked, the one playing, and whether it was picked from the list.
    pub music: &'a driftmoor_core::music::MusicLog,
    pub music_track: Option<driftmoor_core::music::TrackId>,
    pub music_manual: bool,
    pub shop: &'a GeneralStore,
    pub market: &'a TradingPost,
    pub active_trade: Option<&'a crate::trade::TradeSession>,
    pub active_prayers: &'a ActivePrayers,
    pub combat_style: CombatStyle,
    pub quests: &'a QuestLog,
    pub chat_log: &'a [ChatMessage],
    pub region_name: &'a str,
    pub settings: &'a Settings,
    pub spec_energy: u8,
    pub spec_armed: bool,
    /// The worn weapon's special attack name, or None to grey out the bar and orb.
    pub special: Option<&'static str>,
    /// Poisoned: the Hitpoints orb turns green and a click drinks a cure.
    pub poisoned: bool,
    /// Progress toward the next natural Hitpoint, 0..1, or None at full health.
    pub hp_regen: Option<f32>,
    /// Progress toward the next special attack restore, 0..1, or None when full.
    pub spec_regen: Option<f32>,
    pub cam_yaw: f32,
    /// Who the player is fighting, for the opponent box.
    pub opponent: Option<&'a crate::sim::opponent::Opponent>,
    /// The Slayer task, e.g. "Slayer: 14 Goblins left".
    pub slayer: Option<&'a str>,
    /// What the worn weapon's special attack does, for its tooltip.
    pub special_tip: Option<&'a str>,
    /// Timer infoboxes: poison and potion boosts.
    pub timers: &'a [crate::sim::opponent::Timer],
    /// Slayer task, points and what they bought, for the rewards window.
    pub pvm: &'a driftmoor_core::pvm::PvmState,
    /// Drops by monster, for the loot tracker tab.
    pub loot: &'a driftmoor_core::trackers::LootLog,
    /// XP gained this session, for the XP tracker tab.
    pub xp_tracker: &'a driftmoor_core::trackers::XpTracker,
    /// The game tick, for XP rates.
    pub tick: u64,
    /// Where the player is walking to, for the minimap flag.
    pub destination: Option<TilePos>,
    /// Where the carried clue scroll says to dig, marked on the minimap and world map.
    pub clue_target: Option<TilePos>,
    /// Where the tracked quest step's target stands (Quest guidance).
    pub quest_target: Option<TilePos>,
    /// The route guide's tiles still to walk.
    pub route: &'a [TilePos],
}

/// The mouse this frame.
#[derive(Clone, Copy)]
struct Input {
    mouse: Vec2,
    mx: f32,
    my: f32,
    clicked: bool,
    right_clicked: bool,
    menu_open: bool,
    /// A left click that is not meant for the open right-click menu.
    left_clicked: bool,
}

impl Input {
    fn read(ui: &UiState) -> Self {
        let (mx, my) = mouse_position();
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let menu_open = ui.context_menu.is_some();
        Input {
            mouse: vec2(mx, my),
            mx,
            my,
            clicked,
            right_clicked: is_mouse_button_pressed(MouseButton::Right),
            menu_open,
            // Clicks belong to the context menu while it is open.
            left_clicked: clicked && !menu_open,
        }
    }
}

/// Draws the whole interface around the game view and returns what the player clicked.
pub fn draw_hud_and_handle_ui(
    ui: &mut UiState,
    v: &HudView,
    running: &mut bool,
) -> Option<Command> {
    let mut action: Option<Command> = None;
    let input = Input::read(ui);
    let (mouse, left_clicked) = (input.mouse, input.left_clicked);
    ui.hovered_item = None;
    ui.hovered_heal = None;

    if ui.leaderboard_open && ui.active_tab != SidebarTab::Leaderboard {
        ui.active_tab = SidebarTab::Leaderboard;
    }

    draw_frame_around_view();

    overlays::draw_overlays(ui, v);
    if let Some(t0) = ui.alert_flash {
        let age = (get_time() - t0) as f32;
        if age < ALERT_FLASH_SECS {
            alert_border(age);
        } else {
            ui.alert_flash = None;
        }
    }
    if let Some((t0, at, red)) = ui.click_mark {
        let age = (get_time() - t0) as f32;
        if age < CROSS_LIFE {
            click_cross(at, age, red);
        } else {
            ui.click_mark = None;
        }
    }
    minimap::draw_minimap(ui, v, &input, &mut action);
    orbs::draw_orbs(ui, v, &input, &mut action, running);
    tabs::draw_tabs(ui, &input, &mut action);
    tabs::draw_panel(ui, v, &input, &mut action, running);
    chat::draw_chat(ui, v, &input, &mut action);
    make_menu::draw(ui, v, &input, &mut action);
    if v.settings.display.status_bars {
        status_bars(v, ui.hovered_heal);
    }
    if ui.world_map.is_some() {
        world_map::draw_world_map(
            ui,
            v.world,
            v.player_pos,
            v.clue_target,
            v.quest_target,
            map_icons::quest_icons(v),
            v.route,
            &input,
        );
    }
    if let Some(q) = ui.quest_journal
        && journal::draw_quest_journal(
            q,
            v.quests,
            v.inventory,
            v.skills.combat_level(),
            mouse,
            left_clicked,
        )
    {
        ui.quest_journal = None;
    }
    if let Some(skill) = ui.skill_guide
        && skill_guide::draw(skill, v.skills, mouse, left_clicked)
    {
        ui.skill_guide = None;
    }
    if let Some((skill, lvl)) = ui.level_up_popup {
        chat::draw_level_up(skill, lvl);
        if left_clicked {
            ui.level_up_popup = None;
        }
    }
    if ui.lamp_open {
        lamp::draw_lamp(&input, &mut action);
    }
    if let Some(c) = ui.makeover.as_mut()
        && let Some(cmd) = makeover::draw_window(c, mouse, left_clicked)
    {
        action = Some(cmd);
    }
    if ui.fairy_dial.is_some() {
        fairy_ring::draw(ui, v.fairy_log, &input, &mut action);
    }
    if let Some(r) = ui.reward.as_mut()
        && reward::draw(r, v.models, &input)
    {
        ui.reward = None;
    }
    if ui.bank_open {
        bank::draw_bank(ui, v, &input, &mut action);
    }
    if ui.shop_open {
        shop::draw_shop(ui, v, &input, &mut action);
    }
    if ui.slayer_rewards.is_some() {
        slayer_rewards::draw(ui, v, &input, &mut action);
    }
    if ui.market_open {
        market::draw_market(ui, v, &input, &mut action);
    }
    if let Some(trade) = v.active_trade {
        trade::draw_trade(ui, v, &input, &mut action, trade);
    }
    menu::draw_tooltip(ui, &input);
    menu::draw_context_menu(ui, &input, &mut action);

    ui.leaderboard_open = ui.active_tab == SidebarTab::Leaderboard;
    action
}

/// Hitpoints (left) and Prayer (right) bars down the side panel's margins; hovering food
/// shows what it would heal as a lighter segment.
/// https://github.com/runelite/runelite/wiki/Status-Bars
fn status_bars(v: &HudView, heal: Option<u32>) {
    let l = frame::layout();
    let (top, h, w) = (l.panel_y() + 8.0, PANEL_H - 16.0, 10.0);
    let max_hp = v.skills.get_level(Skill::Hitpoints).max(1) as f32;
    let max_pp = v.skills.get_level(Skill::Prayer).max(1) as f32;
    let hp = v.current_hp as f32 / max_hp;
    let healed = heal.map(|n| ((v.current_hp + n) as f32 / max_hp).min(1.0));
    let pp = v.prayer_points / max_pp;
    let bar = |x: f32, frac: f32, extra: Option<f32>, col: Color| {
        draw_rectangle(x - 1.0, top - 1.0, w + 2.0, h + 2.0, BLACK);
        draw_rectangle(x, top, w, h, Color::new(0.12, 0.1, 0.09, 1.0));
        if let Some(e) = extra {
            let light = Color::new(col.r * 0.6 + 0.4, col.g * 0.6 + 0.4, col.b * 0.6 + 0.4, 1.0);
            draw_rectangle(x, top + h * (1.0 - e), w, h * e, light);
        }
        let f = frac.clamp(0.0, 1.0);
        draw_rectangle(x, top + h * (1.0 - f), w, h * f, col);
    };
    bar(
        l.side_x() + 14.0,
        hp,
        healed,
        Color::new(0.75, 0.12, 0.1, 1.0),
    );
    bar(
        l.side_x() + SIDE_W - 24.0,
        pp,
        None,
        Color::new(0.25, 0.75, 0.85, 1.0),
    );
}

/// Seconds the game view's edge flashes after an alert.
const ALERT_FLASH_SECS: f32 = 1.8;

/// A red border pulsing three times around the game view.
fn alert_border(age: f32) {
    let pulse = (age / ALERT_FLASH_SECS * 3.0 * std::f32::consts::TAU).cos() * 0.5 + 0.5;
    let fade = 1.0 - age / ALERT_FLASH_SECS;
    let col = Color::new(0.9, 0.15, 0.1, 0.75 * pulse * fade);
    let v = frame::view_rect();
    draw_rectangle_lines(v.x + 2.0, v.y + 2.0, v.w - 4.0, v.h - 4.0, 6.0, col);
}

/// The interface's backing: in Fixed the wooden frame around the game view (never over
/// it), with plain margins around the frame in a bigger window; in Resizable a wooden
/// plate under each cluster. Then the chat box and the side panel's slate.
fn draw_frame_around_view() {
    let l = frame::layout();
    if let Some(f) = l.framed {
        let v = l.view;
        let s = l.screen;
        let margin = Color::from_rgba(20, 16, 12, 255);
        draw_rectangle(0.0, 0.0, s.w, f.y, margin);
        draw_rectangle(0.0, f.bottom(), s.w, s.h - f.bottom(), margin);
        draw_rectangle(0.0, f.y, f.x, f.h, margin);
        draw_rectangle(f.right(), f.y, s.w - f.right(), f.h, margin);
        wood(f.x, f.y, f.w, v.y - 3.0 - f.y);
        wood(f.x, f.y, v.x - 3.0 - f.x, f.h);
        wood(v.right() + 3.0, f.y, f.right() - v.right() - 3.0, f.h);
        wood(f.x, v.bottom() + 3.0, f.w, f.bottom() - v.bottom() - 3.0);
        brass_border(v.x - 4.0, v.y - 4.0, v.w + 8.0, v.h + 8.0);
    } else {
        for r in l.hud_rects() {
            wood(r.x, r.y, r.w, r.h);
        }
    }
    // Chat box: parchment-dark slate inside a brass rim, filter row beneath.
    let chat = l.chat();
    slate(chat.x, chat.y, chat.w, chat.h);
    brass_border(chat.x - 3.0, chat.y - 3.0, chat.w + 6.0, chat.h + 6.0);
    // Side panel between the two tab rows.
    slate(l.side_x() + 4.0, l.panel_y(), SIDE_W - 8.0, PANEL_H);
    brass_border(
        l.side_x() - 3.0,
        l.top_tabs_y() - 3.0,
        SIDE_W + 6.0,
        TAB_H * 2.0 + PANEL_H + 6.0,
    );
    if l.framed.is_none() {
        let map = l.hud_rects()[0];
        brass_border(map.x, map.y, map.w, map.h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_windows_cover_the_view() {
        let mut ui = UiState::default();
        assert!(!ui.covers_view(false));
        assert!(ui.covers_view(true), "a trade window");
        for open in [
            |u: &mut UiState| u.bank_open = true,
            |u: &mut UiState| u.shop_open = true,
            |u: &mut UiState| u.slayer_rewards = Some(0),
            |u: &mut UiState| u.market_open = true,
            |u: &mut UiState| u.quest_journal = Some(QuestId::ALL[0]),
            |u: &mut UiState| u.skill_guide = Some(Skill::Magic),
            |u: &mut UiState| {
                u.context_menu = Some(RightClickMenu {
                    x: 0.0,
                    y: 0.0,
                    options: Vec::new(),
                })
            },
        ] {
            ui = UiState::default();
            open(&mut ui);
            assert!(ui.covers_view(false));
        }
    }

    #[test]
    fn level_colours_follow_the_difference() {
        let c = |t, m| {
            let c = level_color(t, m);
            ((c.r * 255.0).round() as u32) << 16
                | ((c.g * 255.0).round() as u32) << 8
                | (c.b * 255.0).round() as u32
        };
        assert_eq!(c(20, 20), 0xffff00);
        assert_eq!(c(21, 20), 0xffb000);
        assert_eq!(c(26, 20), 0xff7000);
        assert_eq!(c(29, 20), 0xff3000);
        assert_eq!(c(45, 20), 0xff0000);
        assert_eq!(c(17, 20), 0xc0ff00);
        assert_eq!(c(14, 20), 0x80ff00);
        assert_eq!(c(11, 20), 0x40ff00);
        assert_eq!(c(2, 20), 0x00ff00);
    }
}
