//! Architecture rule 8 (`driftmoor/docs/architecture.md`): `main.rs` stays a thin entry point.

#[test]
fn main_rs_stays_within_200_lines() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs");
    let lines = std::fs::read_to_string(path).unwrap().lines().count();
    assert!(
        lines <= 200,
        "driftmoor/src/main.rs has {lines} lines; the budget is 200. Move the new code into a module."
    );
}
