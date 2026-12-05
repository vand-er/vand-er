//! Rebindable keys: which key does each action (open a tab, help, save, the map...), shown
//! and changed on the Settings tab's Keys page. Keys are named ("F5", "Shift+F1", "Q"); an
//! empty name means unbound. The defaults keep the original F-keys and put the sidebar tabs
//! on Shift + F1-F7, so nothing clashes out of the box.
//! https://oldschool.runescape.wiki/w/Update:Custom_F-Keys_%26_Music_Cape

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Every bindable action: (id, label, default key).
pub const ACTIONS: [(&str, &str, &str); 16] = [
    ("help", "Help", "F1"),
    ("run", "Run", "F2"),
    ("map", "World map", "F3"),
    ("save", "Save", "F5"),
    ("music", "Music", "F6"),
    ("leaderboard", "Leaderboard", "F7"),
    ("screenshot", "Screenshot", "F8"),
    ("load", "Load", "F9"),
    ("tab_combat", "Combat tab", "Shift+F1"),
    ("tab_skills", "Skills tab", "Shift+F2"),
    ("tab_quests", "Quests tab", "Shift+F3"),
    ("tab_inventory", "Inventory", "Shift+F4"),
    ("tab_equipment", "Equipment", "Shift+F5"),
    ("tab_prayer", "Prayer tab", "Shift+F6"),
    ("tab_magic", "Magic tab", "Shift+F7"),
    ("tab_settings", "Settings tab", ""),
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBinds {
    /// Changed bindings, by action id; the rest use their default.
    pub keys: BTreeMap<String, String>,
    /// W, A, S and D turn and tilt the camera (not while typing; the W map key then rests).
    pub wasd_camera: bool,
}

fn default_key(id: &str) -> &'static str {
    ACTIONS.iter().find(|a| a.0 == id).map_or("", |a| a.2)
}

impl KeyBinds {
    /// The key bound to `id` ("" when none).
    pub fn key(&self, id: &str) -> &str {
        self.keys
            .get(id)
            .map(String::as_str)
            .unwrap_or_else(|| default_key(id))
    }

    /// Binds `key` to `id` ("" unbinds it). An action that had the same key loses it.
    pub fn bind(&mut self, id: &str, key: &str) {
        if !key.is_empty() {
            for (other, _, _) in ACTIONS {
                if other != id && self.key(other) == key {
                    self.keys.insert(other.to_string(), String::new());
                }
            }
        }
        if key == default_key(id) {
            self.keys.remove(id);
        } else {
            self.keys.insert(id.to_string(), key.to_string());
        }
    }

    /// Every action back to its default key.
    pub fn reset(&mut self) {
        self.keys.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_never_share_a_key() {
        let b = KeyBinds::default();
        for (i, a) in ACTIONS.iter().enumerate() {
            assert!(
                a.2.is_empty() || ACTIONS[i + 1..].iter().all(|o| o.2 != a.2),
                "{} shares its key",
                a.0
            );
            assert_eq!(b.key(a.0), a.2);
        }
    }

    #[test]
    fn binding_a_taken_key_moves_it() {
        let mut b = KeyBinds::default();
        b.bind("tab_inventory", "F1");
        assert_eq!(b.key("tab_inventory"), "F1");
        assert_eq!(b.key("help"), "", "help kept F1");
        b.bind("help", "Shift+F12");
        assert_eq!(b.key("help"), "Shift+F12");
        b.bind("tab_inventory", "Shift+F4");
        assert!(
            !b.keys.contains_key("tab_inventory"),
            "a default is stored as no change"
        );
        b.reset();
        assert_eq!(b.key("help"), "F1");
    }
}
