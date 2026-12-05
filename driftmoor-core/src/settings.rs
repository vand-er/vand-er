//! Every player option in one place. It is saved with the character, so each character
//! keeps its own. New options go here with a default, so older saves still load.

use crate::types::ItemId;
use crate::world::GroundItem;
use serde::{Deserialize, Serialize};

/// How many game messages the chat shows: all of them, all but the repetitive skilling
/// lines, or none. https://oldschool.runescape.wiki/w/Update:The_Game_Filter_is_Here!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GameFilter {
    On,
    #[default]
    Filtered,
    Off,
}

impl GameFilter {
    pub fn next(self) -> Self {
        match self {
            GameFilter::On => GameFilter::Filtered,
            GameFilter::Filtered => GameFilter::Off,
            GameFilter::Off => GameFilter::On,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GameFilter::On => "on",
            GameFilter::Filtered => "filtered",
            GameFilter::Off => "off",
        }
    }

    /// Whether a game message shows: `spam` marks a repetitive skilling line.
    pub fn shows(self, spam: bool) -> bool {
        match self {
            GameFilter::On => true,
            GameFilter::Filtered => !spam,
            GameFilter::Off => false,
        }
    }
}

/// Which messages the chat box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChatFilter {
    #[default]
    All,
    /// Game messages only.
    Game,
    /// What players and bots say, without trade offers.
    Public,
    Trade,
}

/// Where "Attack" goes in the menu for a monster or a player.
/// https://oldschool.runescape.wiki/w/Update:Coal_%26_gem_bags_and_Attack_options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AttackOption {
    /// The left-click on anything up to your own combat level; above it, "Walk here" is.
    #[default]
    DependsOnLevel,
    AlwaysRightClick,
    LeftClickWhereAvailable,
    Hidden,
}

/// Where one "Attack" option lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackPlacement {
    /// With the other default options, ahead of "Walk here".
    LeftClick,
    /// After "Walk here", so only a right-click reaches it.
    RightClick,
    Hidden,
}

impl AttackOption {
    pub fn placement(self, target_level: u32, player_level: u32) -> AttackPlacement {
        match self {
            AttackOption::DependsOnLevel if target_level > player_level => {
                AttackPlacement::RightClick
            }
            AttackOption::DependsOnLevel | AttackOption::LeftClickWhereAvailable => {
                AttackPlacement::LeftClick
            }
            AttackOption::AlwaysRightClick => AttackPlacement::RightClick,
            AttackOption::Hidden => AttackPlacement::Hidden,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AttackOption::DependsOnLevel => "Depends on level",
            AttackOption::AlwaysRightClick => "Right-click",
            AttackOption::LeftClickWhereAvailable => "Left-click",
            AttackOption::Hidden => "Hidden",
        }
    }

    /// The next choice, for a button that cycles through them.
    pub fn next(self) -> Self {
        match self {
            AttackOption::DependsOnLevel => AttackOption::AlwaysRightClick,
            AttackOption::AlwaysRightClick => AttackOption::LeftClickWhereAvailable,
            AttackOption::LeftClickWhereAvailable => AttackOption::Hidden,
            AttackOption::Hidden => AttackOption::DependsOnLevel,
        }
    }
}

/// Minimap zoom in tenths of a pixel per tile: (closest out, default, closest in). The
/// wheel over the minimap moves it a step at a time.
/// https://oldschool.runescape.wiki/w/Update:New_Client_Features:_Milestone_2
pub const MINIMAP_ZOOM: (u8, u8, u8) = (25, 46, 70);

/// How far the world is drawn, in tiles: (nearest, default, furthest).
pub const VIEW_DISTANCE: (u8, u8, u8) = (20, 26, 60);

/// How the camera handles: the middle-mouse drag direction, how far each wheel notch
/// zooms, and whether it can zoom out past the usual limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraOptions {
    /// Dragging moves the world with the mouse instead of the camera.
    pub invert_drag: bool,
    /// 1 (slow) to `ZOOM_SPEEDS.len()` (fast); 3 is the usual step.
    pub zoom_speed: u8,
    /// Lets the camera pull back half as far again.
    pub far_zoom: bool,
}

/// The share of the distance each wheel notch zooms, by zoom speed (1 is index 0).
pub const ZOOM_SPEEDS: [f32; 5] = [0.06, 0.09, 0.12, 0.16, 0.2];

impl Default for CameraOptions {
    fn default() -> Self {
        Self {
            invert_drag: false,
            zoom_speed: 3,
            far_zoom: false,
        }
    }
}

impl CameraOptions {
    /// The share of the distance one wheel notch zooms.
    pub fn zoom_step(&self) -> f32 {
        ZOOM_SPEEDS[(self.zoom_speed.max(1) as usize - 1).min(ZOOM_SPEEDS.len() - 1)]
    }

    /// Zoom speed after `steps` presses of + or -.
    pub fn step_zoom_speed(&mut self, steps: i8) {
        let n = ZOOM_SPEEDS.len() as i32;
        self.zoom_speed = (self.zoom_speed as i32 + steps as i32).clamp(1, n) as u8;
    }
}

/// The volume settings run from 0 (silent) to this (full).
pub const VOLUME_STEPS: u8 = 10;

impl Settings {
    /// The option chosen as the left-click for `target`, if any.
    pub fn left_click_for(&self, target: &str) -> Option<&str> {
        (self.left_click.iter())
            .find(|(t, _)| t == target)
            .map(|(_, o)| o.as_str())
    }

    /// Makes `option` the left-click on `target`; `None` puts the default back.
    pub fn set_left_click(&mut self, target: &str, option: Option<&str>) {
        self.left_click.retain(|(t, _)| t != target);
        if let Some(o) = option {
            self.left_click
                .push((target.to_string(), o.trim().to_string()));
        }
    }

    /// True when this pile is not drawn: its item is on the hide list, or it is worth
    /// less than "Hide loot under" and not highlighted.
    pub fn hides_pile(&self, g: &GroundItem) -> bool {
        self.loot_hidden.contains(&g.stack.id)
            || (!self.loot_highlight.contains(&g.stack.id)
                && g.hidden_under(self.display.hide_loot_under))
    }

    /// Puts the item on the highlight list (`hide` false) or the hide list, or takes it
    /// off if it was there. An item is on at most one list.
    pub fn toggle_loot_list(&mut self, id: ItemId, hide: bool) {
        let (on, other) = if hide {
            (&mut self.loot_hidden, &mut self.loot_highlight)
        } else {
            (&mut self.loot_highlight, &mut self.loot_hidden)
        };
        if let Some(i) = on.iter().position(|&x| x == id) {
            on.remove(i);
        } else {
            on.push(id);
            other.retain(|&x| x != id);
        }
    }

    /// Turns the music (`music` true) or the sound effects up or down by `steps`.
    pub fn step_volume(&mut self, music: bool, steps: i8) {
        let v = if music {
            &mut self.music_volume
        } else {
            &mut self.sfx_volume
        };
        *v = (*v as i32 + steps as i32).clamp(0, VOLUME_STEPS as i32) as u8;
    }

    /// A volume setting as a 0..=1 gain.
    pub fn gain(volume: u8) -> f32 {
        volume.min(VOLUME_STEPS) as f32 / VOLUME_STEPS as f32
    }

    /// The view distance after `steps` presses of + (positive) or - (negative), 2 tiles each.
    pub fn step_view_distance(&mut self, steps: i8) {
        let (lo, _, hi) = VIEW_DISTANCE;
        let d = self.view_distance as i32 + steps as i32 * 2;
        self.view_distance = d.clamp(lo as i32, hi as i32) as u8;
    }

    /// The minimap zoom after `steps` wheel notches (positive zooms in).
    pub fn zoom_minimap(&mut self, steps: i8) {
        let (lo, _, hi) = MINIMAP_ZOOM;
        let z = self.minimap_zoom as i32 + steps as i32 * 4;
        self.minimap_zoom = z.clamp(lo as i32, hi as i32) as u8;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music_muted: bool,
    pub chat_filter: ChatFilter,
    /// Fight back when attacked while idle. On by default, as in OSRS.
    pub auto_retaliate: bool,
    /// Where "Attack" goes on monsters.
    pub npc_attack: AttackOption,
    /// Where "Attack" goes on other players.
    pub player_attack: AttackOption,
    /// Shift + left-click drops an inventory item.
    pub shift_drop: bool,
    /// Keys type straight into the chat line (Enter sends); the letter hotkeys then work
    /// only through their F-keys.
    pub direct_chat: bool,
    /// Emptying a bank line leaves a greyed placeholder that keeps its slot.
    pub bank_placeholders: bool,
    /// The bank's Note/Item switch: withdraw unstackable items as one stack of bank notes.
    /// https://oldschool.runescape.wiki/w/Bank#Features
    pub bank_withdraw_noted: bool,
    /// The bank's last typed X amount (0 until one is typed): the Withdraw-n and Deposit-n
    /// options and the X quantity button use it.
    /// https://oldschool.runescape.wiki/w/Bank#Withdrawals
    pub bank_last_x: u32,
    /// Saved gear and pack loadouts (the bank's Loadouts button).
    pub loadouts: Vec<crate::loadouts::Loadout>,
    /// Chosen left-click options: (target name, option), set from the Shift + right-click menu.
    pub left_click: Vec<(String, String)>,
    /// Marked tiles and objects and highlighted monsters.
    pub markers: crate::markers::Markers,
    /// Take a screenshot on its own at these moments.
    pub auto_shots: AutoShots,
    /// Rebindable keys and the WASD camera (Settings > Keys).
    pub keybinds: crate::keybinds::KeyBinds,
    /// Max hits get a gold-trimmed hitsplat.
    pub max_hit_trim: bool,
    /// Game messages: on, filtered (no repetitive skilling lines) or off.
    pub game_filter: GameFilter,
    /// Chat lines start with the play time they were said at.
    pub chat_timestamps: bool,
    /// A box with the opponent's name, level and Hitpoints while fighting.
    pub opponent_info: bool,
    /// The prayers the Prayer orb turns on together.
    pub quick_prayers: std::collections::BTreeSet<crate::types::Prayer>,
    /// XP drops float up the game view.
    pub xp_drops: bool,
    /// Minimap pixels per tile, in tenths: 46 shows about 19 tiles each way.
    pub minimap_zoom: u8,
    /// Name and level labels over every bot (off: only the one you are fighting).
    pub bot_names: bool,
    /// Bots' overhead chat.
    pub bot_chatter: bool,
    /// How many tiles around the player the world is drawn before it fades out.
    pub view_distance: u8,
    /// Music volume, 0 to `VOLUME_STEPS`.
    pub music_volume: u8,
    /// Sound-effect volume, 0 to `VOLUME_STEPS`.
    pub sfx_volume: u8,
    /// Drag direction, zoom speed and zoom range.
    pub camera: CameraOptions,
    /// Items whose piles are always labelled in the highlight colour (never hidden).
    pub loot_highlight: Vec<ItemId>,
    /// Items whose piles are never drawn; their Take goes below "Walk here".
    pub loot_hidden: Vec<ItemId>,
    /// The Make-X amount last picked (0 is All).
    pub make_amount: u32,
    /// Which alerts chime and flash the game view.
    pub alerts: Alerts,
    /// Display options on the Settings tab's second page.
    pub display: Display,
}

/// Automatic screenshots: all off until switched on (Settings > Media).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoShots {
    pub level_ups: bool,
    pub quests: bool,
    pub boss_kills: bool,
}

impl AutoShots {
    pub fn wants(&self, shot: crate::event::Shot) -> bool {
        use crate::event::Shot;
        match shot {
            Shot::LevelUp => self.level_ups,
            Shot::Quest => self.quests,
            Shot::BossKill => self.boss_kills,
        }
    }

    /// Flips the `i`th switch: level-ups, quests, boss kills.
    pub fn toggle(&mut self, i: u8) {
        let s = match i {
            0 => &mut self.level_ups,
            1 => &mut self.quests,
            _ => &mut self.boss_kills,
        };
        *s = !*s;
    }
}

/// Optional overlays, each switched on the Settings tab's Display page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    /// A shrinking pie over a depleted tree or rock until it grows back.
    pub respawn_timers: bool,
    /// Hitpoints and Prayer bars down the sides of the side panel.
    pub status_bars: bool,
    /// A progress ring along the top of the view for each recently trained skill.
    pub xp_globes: bool,
    /// A pie over each dropped pile that empties until it vanishes.
    pub ground_timers: bool,
    /// Each pile's name, amount and value over it, coloured by value.
    pub loot_labels: bool,
    /// Point the tracked quest step at its target: an outline and arrow in the world, a
    /// minimap arrow and a world-map marker.
    pub quest_guidance: bool,
    /// Piles worth less than this many coins are not drawn and their Take goes below
    /// "Walk here" (0 hides nothing). Stepped through `LOOT_THRESHOLDS`.
    pub hide_loot_under: u32,
    /// The game client layout: the fixed frame, or a game view that fills the window.
    pub layout: ClientLayout,
}

/// The game client layout. Fixed keeps the classic frame at its design size (centred in a
/// bigger window); Resizable fills the window with the game view and pins the interface to
/// its corners, without scaling it. https://oldschool.runescape.wiki/w/Update:Resizable_Mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ClientLayout {
    #[default]
    Fixed,
    Resizable,
}

impl ClientLayout {
    pub fn label(self) -> &'static str {
        match self {
            ClientLayout::Fixed => "Fixed",
            ClientLayout::Resizable => "Resizable",
        }
    }
}

/// The choices for "Hide loot under", in coins.
pub const LOOT_THRESHOLDS: [u32; 7] = [0, 10, 50, 100, 500, 1_000, 5_000];

impl Default for Display {
    fn default() -> Self {
        Self {
            respawn_timers: true,
            status_bars: false,
            xp_globes: false,
            ground_timers: false,
            loot_labels: true,
            quest_guidance: true,
            hide_loot_under: 0,
            layout: ClientLayout::Fixed,
        }
    }
}

/// One switch on the Display page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayToggle {
    RespawnTimers,
    StatusBars,
    XpGlobes,
    GroundTimers,
    LootLabels,
    QuestGuidance,
}

impl DisplayToggle {
    pub const ALL: [DisplayToggle; 6] = [
        DisplayToggle::RespawnTimers,
        DisplayToggle::StatusBars,
        DisplayToggle::XpGlobes,
        DisplayToggle::GroundTimers,
        DisplayToggle::LootLabels,
        DisplayToggle::QuestGuidance,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DisplayToggle::RespawnTimers => "Respawn timers",
            DisplayToggle::StatusBars => "Status bars",
            DisplayToggle::XpGlobes => "XP globes",
            DisplayToggle::GroundTimers => "Loot timers",
            DisplayToggle::LootLabels => "Loot labels",
            DisplayToggle::QuestGuidance => "Quest guidance",
        }
    }
}

impl Display {
    pub fn get(&self, t: DisplayToggle) -> bool {
        match t {
            DisplayToggle::RespawnTimers => self.respawn_timers,
            DisplayToggle::StatusBars => self.status_bars,
            DisplayToggle::XpGlobes => self.xp_globes,
            DisplayToggle::GroundTimers => self.ground_timers,
            DisplayToggle::LootLabels => self.loot_labels,
            DisplayToggle::QuestGuidance => self.quest_guidance,
        }
    }

    /// Steps "Hide loot under" through `LOOT_THRESHOLDS` (clamped at both ends).
    pub fn step_loot_threshold(&mut self, steps: i8) {
        let at = LOOT_THRESHOLDS
            .iter()
            .position(|&t| t >= self.hide_loot_under)
            .unwrap_or(LOOT_THRESHOLDS.len() - 1) as i32;
        let k = (at + steps as i32).clamp(0, LOOT_THRESHOLDS.len() as i32 - 1);
        self.hide_loot_under = LOOT_THRESHOLDS[k as usize];
    }

    pub fn toggle(&mut self, t: DisplayToggle) {
        match t {
            DisplayToggle::RespawnTimers => self.respawn_timers = !self.respawn_timers,
            DisplayToggle::StatusBars => self.status_bars = !self.status_bars,
            DisplayToggle::XpGlobes => self.xp_globes = !self.xp_globes,
            DisplayToggle::GroundTimers => self.ground_timers = !self.ground_timers,
            DisplayToggle::LootLabels => self.loot_labels = !self.loot_labels,
            DisplayToggle::QuestGuidance => self.quest_guidance = !self.quest_guidance,
        }
    }
}

/// The alerts the player wants: going idle, a full inventory and low Hitpoints.
/// Only the full inventory is on to begin with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub idle: bool,
    pub inventory_full: bool,
    pub low_hp: bool,
}

impl Default for Alerts {
    fn default() -> Self {
        Self {
            idle: false,
            inventory_full: true,
            low_hp: false,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_muted: false,
            chat_filter: ChatFilter::default(),
            auto_retaliate: true,
            npc_attack: AttackOption::default(),
            player_attack: AttackOption::default(),
            shift_drop: true,
            direct_chat: false,
            bank_placeholders: false,
            bank_withdraw_noted: false,
            bank_last_x: 0,
            loadouts: Vec::new(),
            left_click: Vec::new(),
            markers: Default::default(),
            auto_shots: AutoShots::default(),
            keybinds: Default::default(),
            max_hit_trim: true,
            game_filter: GameFilter::default(),
            chat_timestamps: false,
            opponent_info: true,
            quick_prayers: Default::default(),
            xp_drops: true,
            minimap_zoom: MINIMAP_ZOOM.1,
            bot_names: false,
            bot_chatter: true,
            view_distance: VIEW_DISTANCE.1,
            music_volume: VOLUME_STEPS,
            sfx_volume: VOLUME_STEPS,
            camera: CameraOptions::default(),
            loot_highlight: Vec::new(),
            loot_hidden: Vec::new(),
            make_amount: 0,
            alerts: Alerts::default(),
            display: Display::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimap_zoom_steps_and_stops() {
        let mut s = Settings::default();
        // About 19 tiles from the centre to the rim (88 px) by default.
        assert_eq!((88.0 / (s.minimap_zoom as f32 / 10.0)).round(), 19.0);
        s.zoom_minimap(1);
        assert_eq!(s.minimap_zoom, 50);
        for _ in 0..20 {
            s.zoom_minimap(-1);
        }
        assert_eq!(s.minimap_zoom, MINIMAP_ZOOM.0);
        for _ in 0..20 {
            s.zoom_minimap(1);
        }
        assert_eq!(s.minimap_zoom, MINIMAP_ZOOM.2);
    }

    #[test]
    fn view_distance_steps_between_its_limits() {
        let mut s = Settings::default();
        assert_eq!(s.view_distance, 26);
        s.step_view_distance(1);
        assert_eq!(s.view_distance, 28);
        s.step_view_distance(-100);
        assert_eq!(s.view_distance, VIEW_DISTANCE.0);
        s.step_view_distance(100);
        assert_eq!(s.view_distance, VIEW_DISTANCE.2);
    }

    #[test]
    fn attack_is_right_click_only_on_stronger_targets_by_default() {
        let o = AttackOption::default();
        assert_eq!(o.placement(20, 20), AttackPlacement::LeftClick);
        assert_eq!(o.placement(21, 20), AttackPlacement::RightClick);
        assert_eq!(
            AttackOption::LeftClickWhereAvailable.placement(200, 3),
            AttackPlacement::LeftClick
        );
        assert_eq!(
            AttackOption::AlwaysRightClick.placement(1, 99),
            AttackPlacement::RightClick
        );
        assert_eq!(
            AttackOption::Hidden.placement(1, 99),
            AttackPlacement::Hidden
        );
    }

    #[test]
    fn loot_threshold_steps_through_the_list() {
        let mut d = Display::default();
        assert_eq!(d.hide_loot_under, 0);
        d.step_loot_threshold(-1);
        assert_eq!(d.hide_loot_under, 0);
        d.step_loot_threshold(2);
        assert_eq!(d.hide_loot_under, 50);
        d.step_loot_threshold(100);
        assert_eq!(d.hide_loot_under, 5_000);
    }
}
