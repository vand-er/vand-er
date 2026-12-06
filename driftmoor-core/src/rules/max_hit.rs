//! Max hit modifiers from worn equipment.

/// A combat spell's max hit raised by the worn magic damage bonus (in percent), rounded
/// down. https://oldschool.runescape.wiki/w/Maximum_magic_hit
pub fn magic(base: u32, magic_damage: i32) -> u32 {
    let pct = (100 + magic_damage).max(0) as u32;
    base * pct / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_damage_multiplies_and_rounds_down() {
        assert_eq!(magic(20, 0), 20);
        // +15% on a 24 max hit is 27.6, so 27.
        assert_eq!(magic(24, 15), 27);
        assert_eq!(magic(10, 5), 10);
    }
}
