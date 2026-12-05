//! Stable per-tile variation for models: the same tile always gets the same lumps, scale
//! and turn, frame after frame and run after run, without storing anything.

use macroquad::prelude::*;

/// A small deterministic random stream (a SplitMix-style hash stepped by a counter).
pub(crate) struct Seeded(u64);

impl Seeded {
    /// The stream for the tile under world point `p` (only x and z count, so raising the
    /// ground later does not reshuffle anything).
    pub(crate) fn at(p: Vec3) -> Self {
        Self::tile(p.x.floor() as i32, p.z.floor() as i32)
    }

    /// The stream for tile (x, y).
    pub(crate) fn tile(x: i32, y: i32) -> Self {
        let k = ((x as u32 as u64) << 32) | y as u32 as u64;
        Seeded(k ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// The next raw value.
    pub(crate) fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 32) as u32
    }

    /// A value in `lo..hi`.
    pub(crate) fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let u = self.next_u32() as f32 / (u32::MAX as f32 + 1.0);
        lo + (hi - lo) * u
    }

    /// A whole number in `lo..=hi`.
    pub(crate) fn int(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.next_u32() % (hi - lo + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_tile_gives_the_same_stream_and_neighbours_differ() {
        let take = |mut s: Seeded| (0..8).map(|_| s.next_u32()).collect::<Vec<_>>();
        assert_eq!(take(Seeded::tile(617, 603)), take(Seeded::tile(617, 603)));
        assert_eq!(
            take(Seeded::at(vec3(617.5, 3.0, 603.5))),
            take(Seeded::tile(617, 603))
        );
        assert_ne!(take(Seeded::tile(617, 603)), take(Seeded::tile(618, 603)));
        assert_ne!(take(Seeded::tile(617, 603)), take(Seeded::tile(617, 604)));
        let mut s = Seeded::tile(-4, 9);
        for _ in 0..200 {
            let v = s.range(0.2, 0.5);
            assert!((0.2..0.5).contains(&v));
            assert!((2..=4).contains(&s.int(2, 4)));
        }
    }
}
