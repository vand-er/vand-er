//! Hit delay: ticks between a distance attack and its damage landing, from the Chebyshev
//! distance between attacker and target. Melee lands at once.
//! https://oldschool.runescape.wiki/w/Hit_delay

/// Bows: 1 + floor((3 + distance) / 6).
pub fn bow(distance: u32) -> u32 {
    1 + (3 + distance) / 6
}

/// Most spells and magic projectiles, dragonfire included: 1 + floor((1 + distance) / 3).
pub fn magic(distance: u32) -> u32 {
    1 + (1 + distance) / 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bow_table() {
        // The wiki's table for distances 1 to 10.
        let want = [1, 1, 2, 2, 2, 2, 2, 2, 3, 3];
        for (d, w) in (1..=10).zip(want) {
            assert_eq!(bow(d), w, "distance {d}");
        }
    }

    #[test]
    fn magic_table() {
        let want = [1, 2, 2, 2, 3, 3, 3, 4, 4, 4];
        for (d, w) in (1..=10).zip(want) {
            assert_eq!(magic(d), w, "distance {d}");
        }
    }
}
