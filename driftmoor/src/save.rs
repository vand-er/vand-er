use crate::clues::ClueState;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::keep::KeepState;
use crate::pvm::PvmState;
use crate::quests::QuestLog;
use crate::types::{CombatStyle, ItemStack, SkillSet, TilePos};
use serde::{Deserialize, Serialize};
use std::fs;

/// Per-user save location, so the game works from a read-only folder (e.g. a macOS app).
/// Windows: %APPDATA%\\Driftmoor   macOS: ~/Library/Application Support/Driftmoor
/// Linux: $XDG_DATA_HOME/driftmoor or ~/.local/share/driftmoor
pub const SAVE_VERSION: u32 = 2;

pub fn save_path() -> std::path::PathBuf {
    use std::env::var_os;
    use std::path::PathBuf;
    let dir = if cfg!(windows) {
        var_os("APPDATA").map(|d| PathBuf::from(d).join("Driftmoor"))
    } else if cfg!(target_os = "macos") {
        var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/Driftmoor"))
    } else {
        var_os("XDG_DATA_HOME")
            .map(|d| PathBuf::from(d).join("driftmoor"))
            .or_else(|| var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/driftmoor")))
    };
    dir.unwrap_or_else(|| PathBuf::from("."))
        .join("driftmoor_save.json")
}

#[derive(Serialize, Deserialize)]
pub struct SaveData {
    /// 0: the original small map; 2: the full continent.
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
}

pub fn save_game(data: &SaveData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    let path = save_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn load_game() -> Result<SaveData, String> {
    let raw = fs::read_to_string(save_path()).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}
