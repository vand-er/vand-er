//! The simulation's one source of randomness: a small seeded generator (SplitMix64).
//!
//! Every roll that changes game state (hit rolls, drops, gathering success, bot choices) goes
//! through here, never through macroquad's global `rand`. A test calls `seed(n)` and gets the same
//! rolls every run. State is per thread, so tests running in parallel don't disturb each other.
//!
//! Step 1 of the structure epic: the generator lives behind free functions so call sites only
//! changed their import. Moving it onto `GameState` and passing it explicitly comes with the
//! `driftmoor-core` split (see `docs/architecture.md`).

use std::cell::Cell;

thread_local! {
    static STATE: Cell<u64> = const { Cell::new(0x9E37_79B9_7F4A_7C15) };
}

/// Restarts the sequence. The same seed always gives the same rolls.
pub fn seed(s: u64) {
    STATE.with(|c| c.set(s));
}

fn next_u64() -> u64 {
    STATE.with(|c| {
        let s = c.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        c.set(s);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    })
}

/// A uniform value in `[low, high)`. Returns `low` when the range is empty.
pub fn gen_range<T: Roll>(low: T, high: T) -> T {
    T::roll(low, high)
}

pub trait Roll: Copy {
    fn roll(low: Self, high: Self) -> Self;
}

macro_rules! roll_int {
    ($($t:ty),*) => {$(
        impl Roll for $t {
            fn roll(low: Self, high: Self) -> Self {
                if high <= low {
                    return low;
                }
                let span = (high as i128 - low as i128) as u128;
                let pick = ((next_u64() as u128 * span) >> 64) as i128;
                (low as i128 + pick) as $t
            }
        }
    )*};
}
roll_int!(i8, u8, i16, u16, i32, u32, i64, u64, isize, usize);

macro_rules! roll_float {
    ($($t:ty),*) => {$(
        impl Roll for $t {
            fn roll(low: Self, high: Self) -> Self {
                if !(high > low) {
                    return low;
                }
                let unit = (next_u64() >> 11) as f64 / (1u64 << 53) as f64;
                (low as f64 + unit * (high as f64 - low as f64)) as $t
            }
        }
    )*};
}
roll_float!(f32, f64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_rolls() {
        seed(42);
        let a: Vec<i32> = (0..50).map(|_| gen_range(0, 100)).collect();
        seed(42);
        let b: Vec<i32> = (0..50).map(|_| gen_range(0, 100)).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn rolls_stay_in_range_and_cover_it() {
        seed(1);
        let mut seen = [false; 7];
        for _ in 0..2000 {
            let v = gen_range(-3, 4);
            assert!((-3..4).contains(&v));
            seen[(v + 3) as usize] = true;
            let f = gen_range(0.0f32, 1.0);
            assert!((0.0..1.0).contains(&f));
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(gen_range(5u32, 5), 5);
    }
}
