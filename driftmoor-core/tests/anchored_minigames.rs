//! Quests, clues, the keep, bosses and Banner Clash find their places by named anchor, not
//! by old-map coordinate, so the old-map towns can be rebuilt without breaking them (#289).

use driftmoor_core::anchors::anchor;
use driftmoor_core::types::TilePos;

/// The rule files that used to read old-map coordinates.
const RULE_FILES: &[&str] = &[
    "arenas.rs",
    "banner_clash.rs",
    "clues.rs",
    "keep.rs",
    "landscape.rs",
    "pvm.rs",
    "quests.rs",
];

#[test]
fn no_rule_reads_an_old_map_coordinate() {
    for file in RULE_FILES {
        let path = format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR"));
        let src = std::fs::read_to_string(&path).unwrap();
        assert!(
            !src.contains("legacy("),
            "{file} still calls the old-map coordinate helper"
        );
    }
}

/// Where each anchor was before the move, in today's world (behaviour unchanged).
#[test]
fn anchors_sit_where_the_old_coordinates_put_them() {
    let expected: &[(&str, (i32, i32))] = &[
        ("Banner Clash Azure base", (216, 714)),
        ("Banner Clash Crimson base", (232, 726)),
        ("Banner Clash arena north-west corner", (214, 712)),
        ("Banner Clash arena south-east corner", (234, 728)),
        ("Millbrook Banner Clash lobby", (845, 617)),
        ("Keep throne room north-west corner", (590, 196)),
        ("Keep throne room south-east corner", (598, 204)),
        ("Keep Warlord Grukk", (594, 200)),
        ("Vyrnax lair Vyrnax", (680, 108)),
        ("Crypts Morvane", (1120, 559)),
        ("Crypts Ulrich", (1124, 559)),
        ("Crypts Kessa", (1128, 559)),
        ("Crypts Brannoc", (1120, 564)),
        ("Crypts Sylas", (1124, 564)),
        ("Crypts Ezrin", (1128, 564)),
        ("Ember Pits entrance", (558, 672)),
        ("Ember Pits arena", (558, 678)),
        ("Millbrook courtyard dig spot", (848, 618)),
        ("Fenwick willows dig spot", (752, 607)),
        ("Ashford anvil dig spot", (836, 451)),
        ("Raiders' camp longhouse dig spot", (738, 456)),
        ("Edgemere bank dig spot", (748, 396)),
        ("Millbrook cook", (835, 623)),
        ("Millbrook guildmaster", (847, 615)),
        ("Millbrook Pell", (845, 616)),
        ("Millbrook Elsie", (850, 621)),
        ("Millbrook Aldwin", (844, 615)),
        ("Fenwick Corwin", (748, 599)),
        ("Millbrook marsh Night Stalker", (825, 655)),
        ("Millbrook sheep farm Ada", (876, 601)),
        ("Millbrook goblin field Grubfoot", (877, 611)),
        ("Ashford Tomas", (840, 446)),
        ("Ashford Mirela", (844, 450)),
    ];
    for &(name, (x, y)) in expected {
        assert_eq!(anchor(name), TilePos::new(x, y), "{name}");
    }
}

#[test]
fn the_rules_use_the_anchors() {
    use driftmoor_core::{banner_clash, clues, keep, pvm};
    assert_eq!(keep::throne_room(), TilePos::new(592, 200));
    assert_eq!(keep::exit(), TilePos::new(587, 200));
    assert!(keep::in_throne_room(TilePos::new(590, 196)));
    assert!(keep::in_throne_room(TilePos::new(598, 204)));
    assert!(!keep::in_throne_room(TilePos::new(589, 200)));
    assert!(!keep::in_throne_room(TilePos::new(598, 205)));
    assert_eq!(banner_clash::azure_base(), TilePos::new(216, 714));
    assert_eq!(banner_clash::crimson_base(), TilePos::new(232, 726));
    assert_eq!(banner_clash::lobby(), TilePos::new(845, 617));
    assert!(banner_clash::in_arena(TilePos::new(214, 712)));
    assert!(banner_clash::in_arena(TilePos::new(234, 728)));
    assert!(!banner_clash::in_arena(TilePos::new(213, 712)));
    assert!(!banner_clash::in_arena(TilePos::new(234, 729)));
    assert_eq!(pvm::ember_pit_entrance(), TilePos::new(558, 672));
    assert_eq!(pvm::ember_pit_arena(), TilePos::new(558, 678));
    assert_eq!(clues::CLUE_STEPS[0].target(), TilePos::new(848, 618));
    assert_eq!(clues::CLUE_STEPS[4].target(), TilePos::new(748, 396));
}
