//! Saves from older versions of the game still load, and saves round-trip unchanged.
//! `fixtures/save_v2.json` was written by the game when saves were at version 2, and
//! `fixtures/save_v11.json` at version 11 (the first with a chosen look), and
//! `fixtures/save_v14.json` at version 14 (the last before music tracks were saved).

use driftmoor_core::save::{self, SAVE_VERSION};
use driftmoor_core::settings::{ChatFilter, Settings};
use driftmoor_core::types::{ItemId, Skill, TilePos};

const V2: &str = include_str!("fixtures/save_v2.json");
const V11: &str = include_str!("fixtures/save_v11.json");
const V14: &str = include_str!("fixtures/save_v14.json");

/// The fixture with some of its fields replaced.
fn v2_with(edit: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(V2).unwrap();
    edit(&mut value);
    value.to_string()
}

#[test]
fn a_version_2_save_loads_as_the_current_version() {
    let data = save::from_json(V2).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.pos, TilePos::new(700, 500));
    assert!(
        data.bank
            .iter()
            .any(|s| s.id == ItemId::Shrimps && s.amount == 25)
    );
    // Settings did not exist in version 2: everything starts at its default.
    assert_eq!(data.settings, Settings::default());
}

#[test]
fn settings_saved_before_auto_retaliate_load_with_it_on() {
    let json = v2_with(|v| {
        v["version"] = 3.into();
        v["settings"] = serde_json::json!({ "music_muted": true, "chat_filter": "Trade" });
    });
    let data = save::from_json(&json).unwrap();
    assert!(data.settings.music_muted);
    assert!(data.settings.auto_retaliate);
}

#[test]
fn settings_saved_before_the_client_layout_load_in_fixed() {
    let json = v2_with(|v| {
        v["version"] = 3.into();
        v["settings"] = serde_json::json!({ "display": { "status_bars": true } });
    });
    let data = save::from_json(&json).unwrap();
    assert!(data.settings.display.status_bars);
    assert_eq!(
        data.settings.display.layout,
        driftmoor_core::settings::ClientLayout::Fixed
    );
}

#[test]
fn a_save_from_the_original_small_map_moves_onto_the_continent() {
    let raw = v2_with(|v| {
        v["version"] = 0.into();
        v["pos"] = serde_json::json!({ "x": 34, "y": 107 });
    });
    assert_eq!(
        save::from_json(&raw).unwrap().pos,
        driftmoor_core::anchors::anchor("Millbrook start")
    );
    // A spot that is not part of the continent any more: home instead.
    let gone = v2_with(|v| {
        v["version"] = 0.into();
        v["pos"] = serde_json::json!({ "x": 9000, "y": 9000 });
    });
    assert_eq!(
        save::from_json(&gone).unwrap().pos,
        driftmoor_core::anchors::anchor("Millbrook start")
    );
}

#[test]
fn a_save_round_trips_unchanged() {
    let data = save::from_json(V2).unwrap();
    let once = save::to_json(&data).unwrap();
    let twice = save::to_json(&save::from_json(&once).unwrap()).unwrap();
    assert_eq!(once, twice);
}

#[test]
fn settings_are_kept_with_the_save() {
    let mut data = save::from_json(V2).unwrap();
    data.settings.music_muted = true;
    data.settings.chat_filter = ChatFilter::Trade;
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert!(back.settings.music_muted);
    assert_eq!(back.settings.chat_filter, ChatFilter::Trade);
}

#[test]
fn a_save_from_a_newer_game_is_refused() {
    let raw = v2_with(|v| v["version"] = (SAVE_VERSION + 1).into());
    assert!(save::from_json(&raw).is_err());
}

#[test]
fn a_grave_and_stored_items_are_kept_with_the_save() {
    use driftmoor_core::rules::death::Grave;
    use driftmoor_core::types::ItemStack;
    let mut data = save::from_json(V2).unwrap();
    assert_eq!(data.grave, None, "a version 2 save has no grave");
    let logs = ItemStack {
        id: ItemId::Logs,
        amount: 3,
        noted: false,
    };
    data.grave = Some(Grave {
        pos: TilePos::new(700, 510),
        items: vec![logs],
        ticks_left: 900,
    });
    data.death_storage = vec![logs];
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert_eq!(back.grave, data.grave);
    assert_eq!(back.death_storage, vec![logs]);
}

#[test]
fn bank_notes_are_kept_and_older_stacks_load_as_items() {
    let mut data = save::from_json(V2).unwrap();
    assert!(
        data.inventory.slots.iter().flatten().all(|s| !s.noted),
        "a version 2 save has no notes"
    );
    data.inventory = Default::default();
    assert!(data.inventory.add_noted(ItemId::Logs, 40));
    data.settings.bank_withdraw_noted = true;
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert_eq!(back.inventory.count_noted(ItemId::Logs), 40);
    assert_eq!(back.inventory.count(ItemId::Logs), 0);
    assert!(back.settings.bank_withdraw_noted);
}

#[test]
fn a_version_10_save_loads_with_the_old_look() {
    use driftmoor_core::appearance::Appearance;
    let json = v2_with(|v| v["version"] = 10.into());
    let data = save::from_json(&json).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.appearance, Appearance::default());
}

#[test]
fn a_version_11_save_keeps_its_look() {
    use driftmoor_core::appearance::{Appearance, Build};
    let data = save::from_json(V11).unwrap();
    let look = Appearance {
        build: Build::Slight,
        skin: 5,
        hair_style: 5,
        hair: 4,
        beard: 0,
        top: 3,
        bottoms: 2,
        shoes: 4,
    };
    assert_eq!(data.appearance, look);
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert_eq!(back.appearance, look);
}

#[test]
fn whole_xp_from_before_version_13_becomes_tenths() {
    // The fixture has 2,000 Woodcutting XP and 1,154 Hitpoints XP (level 10).
    let data = save::from_json(V2).unwrap();
    assert_eq!(data.skills.get_xp(Skill::Woodcutting), 2000);
    assert_eq!(data.skills.get_xp_tenths(Skill::Woodcutting), 20_000);
    assert_eq!(data.skills.get_level(Skill::Hitpoints), 10);
    // A version 12 save is scaled too, up to the 200M cap.
    let raw = v2_with(|v| {
        v["version"] = 12.into();
        v["skills"]["xp"]["Attack"] = 200_000_000.into();
    });
    let ten = save::from_json(&raw).unwrap();
    assert_eq!(ten.skills.get_xp(Skill::Attack), 200_000_000);
    assert_eq!(ten.skills.get_xp(Skill::Woodcutting), 2000);
    // A current save keeps its tenths as they are.
    let mut now = save::from_json(V2).unwrap();
    now.skills.add_xp_tenths(Skill::Mining, 175);
    let back = save::from_json(&save::to_json(&now).unwrap()).unwrap();
    assert_eq!(back.skills.get_xp_tenths(Skill::Mining), 175);
    assert_eq!(back.skills.get_xp(Skill::Woodcutting), 2000);
}

#[test]
fn a_version_14_save_loads_with_only_the_starting_track() {
    use driftmoor_core::music::{CAVES, MOOR, MusicLog};
    let mut data = save::from_json(V14).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.music, MusicLog::default());
    assert!(data.music.is_unlocked(MOOR));
    assert_eq!(data.music.count(), 1);
    // Unlocks made since are kept with the save.
    assert!(data.music.unlock(CAVES));
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert!(back.music.is_unlocked(CAVES));
    assert_eq!(back.music.count(), 2);
}

#[test]
fn a_save_on_an_old_tower_floor_loads_at_the_tower_stairs() {
    let mut value: serde_json::Value = serde_json::from_str(V14).unwrap();
    value["version"] = 15.into();
    value["pos"] = serde_json::json!({ "x": 330, "y": 1260 });
    let data = save::from_json(&value.to_string()).unwrap();
    assert_eq!(data.pos, TilePos::new(1016, 354));
    // Anywhere else stays put.
    let data = save::from_json(V14).unwrap();
    assert_ne!(data.pos, TilePos::new(1016, 354));
}

#[test]
fn a_version_16_save_loads_with_no_slayer_points_and_keeps_them_after() {
    let mut value: serde_json::Value = serde_json::from_str(V14).unwrap();
    value["version"] = 16.into();
    // A task saved with the old fixed XP per kill still loads.
    value["pvm"]["slayer_task"] = serde_json::json!({
        "target_kind": "Goblin",
        "target_name": "Goblin",
        "remaining": 7,
        "xp_per_kill": 10
    });
    let mut data = save::from_json(&value.to_string()).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.pvm.slayer_points, 0);
    assert_eq!(data.pvm.slayer_task.as_ref().map(|t| t.remaining), Some(7));
    data.pvm.slayer_points = 48;
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert_eq!(back.pvm.slayer_points, 48);
}

#[test]
fn a_version_17_save_loads_with_no_slayer_rewards_and_keeps_them_after() {
    use driftmoor_core::combat::NpcKind;
    use driftmoor_core::slayer_rewards::Unlock;
    let mut value: serde_json::Value = serde_json::from_str(V14).unwrap();
    value["version"] = 17.into();
    value["pvm"]["slayer_points"] = 90.into();
    let mut data = save::from_json(&value.to_string()).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.pvm.slayer_points, 90);
    assert!(data.pvm.rewards.blocked.is_empty());
    assert!(data.pvm.rewards.unlocked.is_empty());
    data.pvm.rewards.blocked.push(NpcKind::Cow);
    data.pvm.rewards.unlocked.push(Unlock::LongerHunts);
    data.pvm.rewards.switched_off.push(Unlock::LongerHunts);
    let back = save::from_json(&save::to_json(&data).unwrap()).unwrap();
    assert_eq!(back.pvm.rewards, data.pvm.rewards);
}
