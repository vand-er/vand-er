use crate::clues::ClueState;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::keep::KeepState;
use crate::pvm::PvmState;
use crate::quests::QuestLog;
use crate::types::{CombatStyle, ItemStack, SkillSet, TilePos};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Saves live in a per-user folder, never next to the executable (which may be read-only,
/// e.g. inside a macOS app bundle):
/// Windows: %APPDATA%\\Driftmoor   macOS: ~/Library/Application Support/Driftmoor
/// Linux: $XDG_DATA_HOME/driftmoor or ~/.local/share/driftmoor
/// Each character is one file, `<dir>/profiles/<name>.json`. `DRIFTMOOR_DATA_DIR`
/// overrides the folder (the tests use it so they never touch the real one).
pub const SAVE_VERSION: u32 = 2;

/// Longest allowed character name.
pub const MAX_NAME_LEN: usize = 12;

pub fn data_dir() -> PathBuf {
    use std::env::var_os;
    if let Some(d) = var_os("DRIFTMOOR_DATA_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    if cfg!(test) {
        // A test that forgot to pick a folder still never writes to the player's saves.
        return std::env::temp_dir().join(format!("driftmoor-test-{}", std::process::id()));
    }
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
}

pub fn profiles_dir() -> PathBuf {
    data_dir().join("profiles")
}

/// The single save file used before profiles existed.
fn legacy_save_path() -> PathBuf {
    data_dir().join("driftmoor_save.json")
}

pub fn profile_path(name: &str) -> PathBuf {
    profiles_dir().join(format!("{}.json", name))
}

/// Checks a new character name: 1-12 letters, digits or spaces, not already taken
/// (ignoring case, since Windows and macOS file names ignore it too). Returns the
/// name with surrounding spaces trimmed.
pub fn validate_new_name(raw: &str, existing: &[String]) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Please enter a name.".to_string());
    }
    if name.chars().count() > MAX_NAME_LEN {
        return Err(format!("Names can be at most {} characters.", MAX_NAME_LEN));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') {
        return Err("Use only letters, digits and spaces.".to_string());
    }
    if name.contains("  ") {
        return Err("Names can't contain two spaces in a row.".to_string());
    }
    if existing.iter().any(|e| e.eq_ignore_ascii_case(name)) {
        return Err(format!("A character called {} already exists.", name));
    }
    Ok(name.to_string())
}

/// One saved character, as shown on the login screen.
#[derive(Debug, Clone)]
pub struct ProfileSummary {
    pub name: String,
    pub total_level: u32,
    pub combat_level: u32,
    /// Seconds since the file was last written, when known.
    pub age_secs: Option<u64>,
}

/// Every saved character, most recently played first. Moves an old single-file save
/// into a profile the first time it is called.
pub fn list_profiles() -> Vec<ProfileSummary> {
    migrate_legacy_save();
    let Ok(entries) = fs::read_dir(profiles_dir()) else {
        return Vec::new();
    };
    let mut out: Vec<ProfileSummary> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                return None;
            }
            let name = path.file_stem()?.to_str()?.to_string();
            let data: SaveData = serde_json::from_str(&fs::read_to_string(&path).ok()?).ok()?;
            let age_secs = e
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.elapsed().ok())
                .map(|d| d.as_secs());
            Some(ProfileSummary {
                name,
                total_level: data.skills.total_level(),
                combat_level: data.skills.combat_level(),
                age_secs,
            })
        })
        .collect();
    out.sort_by_key(|p| (p.age_secs.unwrap_or(u64::MAX), p.name.to_lowercase()));
    out
}

/// Moves `driftmoor_save.json` (from before profiles) into `profiles/<name>.json` once,
/// keeping the old file as `driftmoor_save.json.migrated`.
pub fn migrate_legacy_save() -> Option<String> {
    let old = legacy_save_path();
    let raw = fs::read_to_string(&old).ok()?;
    let mut data = serde_json::from_str::<SaveData>(&raw).ok()?;
    let existing: Vec<String> = fs::read_dir(profiles_dir())
        .map(|it| {
            it.flatten()
                .filter_map(|e| e.path().file_stem()?.to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    // The old game always saved the name "Player".
    let base = validate_new_name(&data.player_name, &[]).unwrap_or_else(|_| "Player".to_string());
    let stem: String = base.chars().take(MAX_NAME_LEN - 2).collect();
    let name = (1..100)
        .map(|n| if n == 1 { base.clone() } else { format!("{}{}", stem, n) })
        .find(|n| validate_new_name(n, &existing).is_ok())?;
    data.player_name = name.clone();
    data.guide_seen = true;
    save_profile(&name, &data).ok()?;
    let _ = fs::rename(&old, old.with_extension("json.migrated"));
    Some(name)
}

/// Writes the character's file (through a temporary file, so a crash mid-write never
/// leaves a half-written save).
pub fn save_profile(name: &str, data: &SaveData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    let path = profile_path(name);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn load_profile(name: &str) -> Result<SaveData, String> {
    let raw = fs::read_to_string(profile_path(name)).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub fn delete_profile(name: &str) -> Result<(), String> {
    fs::remove_file(profile_path(name)).map_err(|e| e.to_string())
}

fn default_true() -> bool {
    true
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
    /// False until the player has closed the getting-started guide (older saves come
    /// from experienced players, so true).
    #[serde(default = "default_true")]
    pub guide_seen: bool,
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn names_are_validated() {
        let taken = vec!["Zezima".to_string()];
        assert_eq!(validate_new_name("  Bob 2 ", &taken), Ok("Bob 2".to_string()));
        assert!(validate_new_name("", &taken).is_err());
        assert!(validate_new_name("   ", &taken).is_err());
        assert!(validate_new_name("abcdefghijklm", &taken).is_err());
        assert!(validate_new_name("abcdefghijkl", &taken).is_ok());
        assert!(validate_new_name("bad/name", &taken).is_err());
        assert!(validate_new_name("..", &taken).is_err());
        assert!(validate_new_name("zEZIMA", &taken).is_err());
    }
}
