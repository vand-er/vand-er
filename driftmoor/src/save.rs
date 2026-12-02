use crate::clues::ClueState;
use crate::economy::{GeneralStore, TradingPost};
use crate::items::{Equipment, Inventory};
use crate::keep::KeepState;
use crate::pvm::PvmState;
use crate::quests::QuestLog;
use crate::types::{CombatStyle, ItemStack, SkillSet, TilePos};
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// Saves live in a per-user folder, never next to the executable (which may be read-only,
/// e.g. inside a macOS app bundle):
/// Windows: %APPDATA%\\Driftmoor   macOS: ~/Library/Application Support/Driftmoor
/// Linux: $XDG_DATA_HOME/driftmoor or ~/.local/share/driftmoor
/// Each character is one file, `<dir>/profiles/<name>.json`. `DRIFTMOOR_DATA_DIR`
/// overrides the folder (the tests use it so they never touch the real one).
/// In the web build characters live in the browser's localStorage instead.
pub const SAVE_VERSION: u32 = 2;

/// Longest allowed character name.
pub const MAX_NAME_LEN: usize = 12;

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
pub fn profiles_dir() -> PathBuf {
    data_dir().join("profiles")
}

/// The single save file used before profiles existed.
#[cfg(not(target_arch = "wasm32"))]
fn legacy_save_path() -> PathBuf {
    data_dir().join("driftmoor_save.json")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn profile_path(name: &str) -> PathBuf {
    profiles_dir().join(format!("{}.json", name))
}

/// Where characters are kept, for the login screen.
pub fn storage_location() -> String {
    store::location()
}

/// True when a character with this name is already stored.
pub fn profile_exists(name: &str) -> bool {
    store::exists(name)
}

/// Profiles as files in `profiles_dir()` (desktop).
#[cfg(not(target_arch = "wasm32"))]
mod store {
    use super::*;
    use std::fs;

    pub fn location() -> String {
        profiles_dir().display().to_string()
    }

    pub fn exists(name: &str) -> bool {
        profile_path(name).exists()
    }

    /// Every stored character: (name, file contents, seconds since last written).
    pub fn entries() -> Vec<(String, String, Option<u64>)> {
        let Ok(entries) = fs::read_dir(profiles_dir()) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                if path.extension().and_then(|x| x.to_str()) != Some("json") {
                    return None;
                }
                let name = path.file_stem()?.to_str()?.to_string();
                let raw = fs::read_to_string(&path).ok()?;
                let age_secs = e
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.elapsed().ok())
                    .map(|d| d.as_secs());
                Some((name, raw, age_secs))
            })
            .collect()
    }

    pub fn names() -> Vec<String> {
        fs::read_dir(profiles_dir())
            .map(|it| {
                it.flatten()
                    .filter_map(|e| e.path().file_stem()?.to_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn read_legacy() -> Option<String> {
        fs::read_to_string(legacy_save_path()).ok()
    }

    pub fn retire_legacy() {
        let old = legacy_save_path();
        let _ = fs::rename(&old, old.with_extension("json.migrated"));
    }

    /// Writes through a temporary file, so a crash mid-write never leaves a
    /// half-written save.
    pub fn write(name: &str, json: &str) -> Result<(), String> {
        let path = profile_path(name);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    pub fn read(name: &str) -> Result<String, String> {
        fs::read_to_string(profile_path(name)).map_err(|e| e.to_string())
    }

    pub fn remove(name: &str) -> Result<(), String> {
        fs::remove_file(profile_path(name)).map_err(|e| e.to_string())
    }
}

/// Profiles in the browser's localStorage (web build), through the small JavaScript
/// plugin in `web/driftmoor_storage.js`. Each character is the key
/// `driftmoor/profiles/<name>`; `driftmoor/saved/<name>` holds when it was last written.
#[cfg(target_arch = "wasm32")]
mod store {
    const PROFILE_PREFIX: &str = "driftmoor/profiles/";
    const SAVED_PREFIX: &str = "driftmoor/saved/";

    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn dm_storage_get_len(key: *const u8, key_len: usize) -> i32;
        fn dm_storage_get(key: *const u8, key_len: usize, out: *mut u8);
        fn dm_storage_set(key: *const u8, key_len: usize, val: *const u8, val_len: usize) -> i32;
        fn dm_storage_remove(key: *const u8, key_len: usize);
        fn dm_storage_keys_len(prefix: *const u8, prefix_len: usize) -> i32;
        fn dm_storage_keys(prefix: *const u8, prefix_len: usize, out: *mut u8);
    }

    /// The plugin protocol version; the JS loader checks it against the plugin's.
    #[unsafe(no_mangle)]
    pub extern "C" fn driftmoor_storage_crate_version() -> u32 {
        1
    }

    fn get(key: &str) -> Option<String> {
        let len = unsafe { dm_storage_get_len(key.as_ptr(), key.len()) };
        if len < 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { dm_storage_get(key.as_ptr(), key.len(), buf.as_mut_ptr()) };
        String::from_utf8(buf).ok()
    }

    fn set(key: &str, val: &str) -> Result<(), String> {
        match unsafe { dm_storage_set(key.as_ptr(), key.len(), val.as_ptr(), val.len()) } {
            1 => Ok(()),
            _ => Err("the browser refused to store it (storage full or blocked)".to_string()),
        }
    }

    fn remove_key(key: &str) {
        unsafe { dm_storage_remove(key.as_ptr(), key.len()) };
    }

    /// Every stored key that starts with `prefix`, with the prefix removed.
    fn keys(prefix: &str) -> Vec<String> {
        let len = unsafe { dm_storage_keys_len(prefix.as_ptr(), prefix.len()) };
        if len <= 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { dm_storage_keys(prefix.as_ptr(), prefix.len(), buf.as_mut_ptr()) };
        String::from_utf8(buf)
            .unwrap_or_default()
            .split('\n')
            .filter_map(|k| k.strip_prefix(prefix))
            .filter(|k| !k.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// Seconds since 1970, from the browser's clock.
    fn now_secs() -> f64 {
        macroquad::miniquad::date::now()
    }

    pub fn location() -> String {
        "this browser's local storage".to_string()
    }

    pub fn exists(name: &str) -> bool {
        // Matches the desktop, where file names ignore case on Windows and macOS.
        names().iter().any(|n| n.eq_ignore_ascii_case(name))
    }

    pub fn entries() -> Vec<(String, String, Option<u64>)> {
        let now = now_secs();
        names()
            .into_iter()
            .filter_map(|name| {
                let raw = get(&format!("{}{}", PROFILE_PREFIX, name))?;
                let age = get(&format!("{}{}", SAVED_PREFIX, name))
                    .and_then(|t| t.parse::<f64>().ok())
                    .map(|t| (now - t).max(0.0) as u64);
                Some((name, raw, age))
            })
            .collect()
    }

    pub fn names() -> Vec<String> {
        keys(PROFILE_PREFIX)
    }

    /// There was never a single-file save in the browser.
    pub fn read_legacy() -> Option<String> {
        None
    }

    pub fn retire_legacy() {}

    pub fn write(name: &str, json: &str) -> Result<(), String> {
        set(&format!("{}{}", PROFILE_PREFIX, name), json)?;
        let _ = set(&format!("{}{}", SAVED_PREFIX, name), &format!("{}", now_secs()));
        Ok(())
    }

    pub fn read(name: &str) -> Result<String, String> {
        get(&format!("{}{}", PROFILE_PREFIX, name)).ok_or_else(|| format!("no saved character called {}", name))
    }

    pub fn remove(name: &str) -> Result<(), String> {
        if get(&format!("{}{}", PROFILE_PREFIX, name)).is_none() {
            return Err(format!("no saved character called {}", name));
        }
        remove_key(&format!("{}{}", PROFILE_PREFIX, name));
        remove_key(&format!("{}{}", SAVED_PREFIX, name));
        Ok(())
    }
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
    let mut out: Vec<ProfileSummary> = store::entries()
        .into_iter()
        .filter_map(|(name, raw, age_secs)| {
            let data: SaveData = serde_json::from_str(&raw).ok()?;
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
    let raw = store::read_legacy()?;
    let mut data = serde_json::from_str::<SaveData>(&raw).ok()?;
    let existing = store::names();
    // The old game always saved the name "Player".
    let base = validate_new_name(&data.player_name, &[]).unwrap_or_else(|_| "Player".to_string());
    let stem: String = base.chars().take(MAX_NAME_LEN - 2).collect();
    let name = (1..100)
        .map(|n| if n == 1 { base.clone() } else { format!("{}{}", stem, n) })
        .find(|n| validate_new_name(n, &existing).is_ok())?;
    data.player_name = name.clone();
    data.guide_seen = true;
    save_profile(&name, &data).ok()?;
    store::retire_legacy();
    Some(name)
}

/// Writes the character's save.
pub fn save_profile(name: &str, data: &SaveData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    store::write(name, &json)
}

pub fn load_profile(name: &str) -> Result<SaveData, String> {
    let raw = store::read(name)?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub fn delete_profile(name: &str) -> Result<(), String> {
    store::remove(name)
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
