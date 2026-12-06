//! The save format: what is kept about a character, and how saves from older versions
//! of the game are brought up to date. Where saves are stored is the game's business.

use crate::clues::ClueState;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::keep::KeepState;
use crate::legacy::site_of;
use crate::pvm::PvmState;
use crate::quests::QuestLog;
use crate::settings::Settings;
use crate::types::{CombatStyle, ItemStack, SkillSet, TilePos};
use serde::{Deserialize, Serialize};

/// The version this game writes. Each older one has a step in `STEPS`.
pub const SAVE_VERSION: u32 = 18;

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
pub struct SaveData {
    /// Which version of the game wrote it; see `STEPS`.
    #[serde(default)]
    pub version: u32,
    /// Every shop's stock (empty in older saves).
    #[serde(default)]
    pub shops: Vec<GeneralStore>,
    #[serde(default)]
    pub shop_index: usize,
    pub player_name: String,
    pub pos: TilePos,
    pub current_hp: u32,
    pub prayer_points: f32,
    pub run_energy: f32,
    pub skills: SkillSet,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub bank: Vec<ItemStack>,
    pub market: TradingPost,
    pub combat_style: CombatStyle,
    pub quests: QuestLog,
    pub clues: ClueState,
    pub pvm: PvmState,
    pub keep: KeepState,
    #[serde(default)]
    pub shop: GeneralStore,
    /// False until the player has closed the getting-started guide (older saves come
    /// from experienced players, so true).
    #[serde(default = "default_true")]
    pub guide_seen: bool,
    /// Added in version 3; older saves get the defaults.
    #[serde(default)]
    pub settings: Settings,
    /// Added in version 4: lost items waiting where the player died, and items from graves
    /// that ran out.
    #[serde(default)]
    pub grave: Option<crate::rules::death::Grave>,
    #[serde(default)]
    pub death_storage: Vec<ItemStack>,
    /// Added in version 5: ticks before Home Teleport can be cast again.
    #[serde(default)]
    pub home_teleport_cooldown: u32,
    /// Added in version 6: herb patches with something growing in them.
    #[serde(default)]
    pub herb_patches: Vec<crate::rules::farming::HerbPatch>,
    /// Added in version 7: ticks before Minigame Teleport can be cast again.
    #[serde(default)]
    pub minigame_teleport_cooldown: u32,
    /// Added in version 8: which bank tab each item is sorted into.
    #[serde(default)]
    pub bank_tabs: crate::bank_tabs::BankTabs,
    /// Added in version 9: the fairy rings visited, for the travel log.
    #[serde(default)]
    pub fairy_log: Vec<String>,
    /// Added in version 11: the character's look (older saves get the look every
    /// character had before).
    #[serde(default)]
    pub appearance: crate::appearance::Appearance,
    /// Added in version 14: items sewn on the current spool of thread (`rules::crafting`).
    #[serde(default)]
    pub thread_used: u8,
    /// Added in version 15: the music tracks unlocked (`crate::music`).
    #[serde(default)]
    pub music: crate::music::MusicLog,
}

/// One step up: a save older than `to` is changed by `apply` and becomes version `to`.
struct Step {
    to: u32,
    apply: fn(&mut SaveData),
}

/// In order. Fields that only gained a default need no work, but still get a step so
/// the version history stays in one list.
const STEPS: &[Step] = &[
    // Versions 0 and 1: the original small map.
    Step {
        to: 2,
        apply: onto_the_continent,
    },
    // Version 3 added `settings`.
    Step {
        to: 3,
        apply: |_| {},
    },
    // Version 4 added `grave` and `death_storage`.
    Step {
        to: 4,
        apply: |_| {},
    },
    // Version 5 added `home_teleport_cooldown`.
    Step {
        to: 5,
        apply: |_| {},
    },
    // Version 6 added `herb_patches`.
    Step {
        to: 6,
        apply: |_| {},
    },
    // Version 7 added `minigame_teleport_cooldown`.
    Step {
        to: 7,
        apply: |_| {},
    },
    // Version 8 added `bank_tabs`.
    Step {
        to: 8,
        apply: |_| {},
    },
    // Version 9 added `fairy_log`.
    Step {
        to: 9,
        apply: |_| {},
    },
    // Version 10 added bank notes (`noted` on item stacks; older stacks are items).
    Step {
        to: 10,
        apply: |_| {},
    },
    // Version 11 added `appearance`.
    Step {
        to: 11,
        apply: |_| {},
    },
    // Version 12 made `settings.bot_names` a three-way choice (an older true or false
    // still reads, as all or off) and added the chat modes and friends list.
    Step {
        to: 12,
        apply: |_| {},
    },
    // Version 13 keeps XP in tenths, as OSRS does (older saves hold whole XP).
    Step {
        to: 13,
        apply: |d| d.skills.whole_xp_to_tenths(),
    },
    // Version 14 added `thread_used`.
    Step {
        to: 14,
        apply: |_| {},
    },
    // Version 15 added `music`.
    Step {
        to: 15,
        apply: |_| {},
    },
    // Version 16 rebuilt the Tower of Torment's floors over the tower (`floors`), where
    // the old floor halls were: anyone saved up there starts at the foot of its stairs.
    Step {
        to: 16,
        apply: off_the_old_tower_floors,
    },
    // Version 17 keeps Slayer reward points (`PvmState::slayer_points`), which replaced the
    // bonus XP for finishing a task; older saves start with none. A task's old
    // `xp_per_kill` is dropped on load: a kill is now worth the monster's Hitpoints.
    Step {
        to: 17,
        apply: |_| {},
    },
    // Version 18 keeps what Slayer points bought (`PvmState::rewards`: blocked monsters
    // and unlocks); older saves have bought nothing.
    Step {
        to: 18,
        apply: |_| {},
    },
];

/// Moves the player to the same spot in the continent, or home if it is not there any more.
fn onto_the_continent(d: &mut SaveData) {
    let (x, y) = (d.pos.x, d.pos.y);
    d.pos = site_of(x, y)
        .map(|s| TilePos::new(x + s.dx, y + s.dy))
        .unwrap_or_else(|| crate::anchors::anchor("Millbrook start"));
}

/// The three old Tower of Torment floor halls in Morytania's underground block, from
/// before upper floors stood over their buildings.
const OLD_TOWER_FLOORS: (TilePos, TilePos) = (TilePos::new(290, 1240), TilePos::new(460, 1275));

/// Moves a player saved on an old tower floor (or their grave) to the tower's ground floor,
/// by its staircase.
fn off_the_old_tower_floors(d: &mut SaveData) {
    let (a, b) = OLD_TOWER_FLOORS;
    let old = |p: TilePos| (a.x..=b.x).contains(&p.x) && (a.y..=b.y).contains(&p.y);
    let foot = TilePos::new(1016, 354);
    if old(d.pos) {
        d.pos = foot;
    }
    if let Some(g) = d.grave.as_mut().filter(|g| old(g.pos)) {
        g.pos = foot;
    }
}

/// Brings a save from any older version up to `SAVE_VERSION`.
pub fn migrate(mut d: SaveData) -> Result<SaveData, String> {
    if d.version > SAVE_VERSION {
        return Err(format!(
            "this save is from a newer version of Driftmoor (save version {}, this game reads up to {})",
            d.version, SAVE_VERSION
        ));
    }
    for step in STEPS {
        if d.version < step.to {
            (step.apply)(&mut d);
            d.version = step.to;
        }
    }
    Ok(d)
}

/// Reads a save written by this or any older version.
pub fn from_json(raw: &str) -> Result<SaveData, String> {
    migrate(serde_json::from_str(raw).map_err(|e| e.to_string())?)
}

pub fn to_json(d: &SaveData) -> Result<String, String> {
    serde_json::to_string_pretty(d).map_err(|e| e.to_string())
}
