//! Run energy, in units: 10,000 is 100%, and the orb shows the whole percent. Running drains it
//! by weight and Agility level; any tick not spent running restores some by Agility level.
//! https://oldschool.runescape.wiki/w/Energy

/// Full run energy.
pub const MAX: u32 = 10_000;

/// Units lost per running tick carrying `weight_kg`, at an Agility level.
pub fn drain(weight_kg: i32, agility: u32) -> u32 {
    let base = (60 * 64 + 67 * weight_kg.clamp(0, 64) as u32) / 64;
    base * (300 - agility.min(99)) / 300
}

/// Units restored on a tick not spent running.
pub fn regen(agility: u32) -> u32 {
    agility / 10 + 15
}

/// The percentage the orb shows: rounded down.
pub fn percent(units: u32) -> u32 {
    units / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_and_regen_at_levels_1_and_99() {
        assert_eq!(drain(0, 1), 59);
        assert_eq!(drain(0, 99), 40);
        assert_eq!(drain(64, 1), 126);
        assert_eq!(regen(1), 15);
        assert_eq!(regen(99), 24);
        // Empty to full at level 1 takes about 6.7 minutes (667 ticks).
        assert_eq!(MAX.div_ceil(regen(1)), 667);
        assert_eq!(percent(99), 0);
        assert_eq!(percent(MAX), 100);
    }
}
