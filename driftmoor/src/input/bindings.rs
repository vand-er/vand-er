//! Key names for the rebindable keys (`driftmoor_core::keybinds`): F1-F12, letters and
//! digits, each optionally with Shift.

use driftmoor_core::keybinds::KeyBinds;
use driftmoor_core::types::SidebarTab;
use macroquad::prelude::*;

const KEYS: [(KeyCode, &str); 48] = [
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::A, "A"),
    (KeyCode::B, "B"),
    (KeyCode::C, "C"),
    (KeyCode::D, "D"),
    (KeyCode::E, "E"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::H, "H"),
    (KeyCode::I, "I"),
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::M, "M"),
    (KeyCode::N, "N"),
    (KeyCode::O, "O"),
    (KeyCode::P, "P"),
    (KeyCode::Q, "Q"),
    (KeyCode::R, "R"),
    (KeyCode::S, "S"),
    (KeyCode::T, "T"),
    (KeyCode::U, "U"),
    (KeyCode::V, "V"),
    (KeyCode::W, "W"),
    (KeyCode::X, "X"),
    (KeyCode::Y, "Y"),
    (KeyCode::Z, "Z"),
    (KeyCode::Key0, "0"),
    (KeyCode::Key1, "1"),
    (KeyCode::Key2, "2"),
    (KeyCode::Key3, "3"),
    (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"),
    (KeyCode::Key6, "6"),
    (KeyCode::Key7, "7"),
    (KeyCode::Key8, "8"),
    (KeyCode::Key9, "9"),
];

/// The tab each tab action opens.
pub(crate) const TABS: [(&str, SidebarTab); 8] = [
    ("tab_combat", SidebarTab::Combat),
    ("tab_skills", SidebarTab::Skills),
    ("tab_quests", SidebarTab::Quests),
    ("tab_inventory", SidebarTab::Inventory),
    ("tab_equipment", SidebarTab::Equipment),
    ("tab_prayer", SidebarTab::Prayer),
    ("tab_magic", SidebarTab::Magic),
    ("tab_settings", SidebarTab::Settings),
];

fn shift_down() -> bool {
    is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
}

/// The key code and whether Shift goes with it, for a key name.
pub(crate) fn parse(name: &str) -> Option<(KeyCode, bool)> {
    let (shift, key) = match name.strip_prefix("Shift+") {
        Some(k) => (true, k),
        None => (false, name),
    };
    KEYS.iter().find(|k| k.1 == key).map(|k| (k.0, shift))
}

/// The name of a key, with "Shift+" when Shift is held.
pub(crate) fn name(code: KeyCode, shift: bool) -> Option<String> {
    let base = KEYS.iter().find(|k| k.0 == code)?.1;
    Some(if shift {
        format!("Shift+{base}")
    } else {
        base.to_string()
    })
}

/// Was the key bound to action `id` pressed this frame (with Shift held exactly when the
/// binding says so)?
pub(crate) fn pressed(binds: &KeyBinds, id: &str) -> bool {
    parse(binds.key(id)).is_some_and(|(code, shift)| is_key_pressed(code) && shift == shift_down())
}

/// The bindable key pressed this frame, named, for the Keys page.
pub(crate) fn pressed_name() -> Option<String> {
    KEYS.iter()
        .find(|k| is_key_pressed(k.0))
        .and_then(|k| name(k.0, shift_down()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_key_has_a_name_that_parses_back() {
        for (id, _, key) in driftmoor_core::keybinds::ACTIONS {
            if key.is_empty() {
                continue;
            }
            let (code, shift) = parse(key).unwrap_or_else(|| panic!("{id}: {key}"));
            assert_eq!(name(code, shift).as_deref(), Some(key));
        }
        assert_eq!(parse("Shift+Q"), Some((KeyCode::Q, true)));
        assert_eq!(parse("Ctrl+Q"), None);
    }
}
