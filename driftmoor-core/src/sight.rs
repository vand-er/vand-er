//! The camera's line of sight to the player, for cutting away what stands in it: a wall
//! across the line is drawn low and a roof across it is left out (`buildings::Building::
//! roof_shown`). The test is on the ground plane (a 2D segment from the camera to the
//! player), with the sight's height where it crosses, so a wall or roof the camera looks
//! over is left whole.
//!
//! OSRS has no such rule: its camera simply sees through nothing, and the player hides
//! roofs with the "Hide roofs" setting. Driftmoor's freer camera cuts away what would hide
//! the player instead. https://oldschool.runescape.wiki/w/Settings
//!
//! Points are in world units: a ground point is `[x, y]` in tiles (tile (x, y) spans
//! x..x+1, y..y+1), and a point in space is `[x, height, y]` (the renderer's x, y, z).

/// The line from the camera's eye to the player's chest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    eye: [f32; 3],
    at: [f32; 3],
}

/// How far above a player's feet the camera looks: their chest.
pub const CHEST: f32 = 1.0;

impl Sight {
    /// The sight from `eye` to a player whose feet are at `player`.
    pub fn new(eye: [f32; 3], player: [f32; 3]) -> Self {
        Sight {
            eye,
            at: [player[0], player[1] + CHEST, player[2]],
        }
    }

    /// The sight's height `t` of the way from the eye to the player.
    fn height(&self, t: f32) -> f32 {
        self.eye[1] + (self.at[1] - self.eye[1]) * t
    }

    /// The eye on the ground plane, and the step from it to the player.
    fn flat(&self) -> ([f32; 2], [f32; 2]) {
        let p = [self.eye[0], self.eye[2]];
        (p, [self.at[0] - p[0], self.at[2] - p[1]])
    }

    /// Whether a wall along the ground from `a` to `b`, `top` high, hides the player.
    pub fn crosses_edge(&self, a: [f32; 2], b: [f32; 2], top: f32) -> bool {
        let perp = |u: [f32; 2], v: [f32; 2]| u[0] * v[1] - u[1] * v[0];
        let (p, r) = self.flat();
        let s = [b[0] - a[0], b[1] - a[1]];
        let denom = perp(r, s);
        if denom.abs() < 1e-6 {
            return false;
        }
        let ap = [a[0] - p[0], a[1] - p[1]];
        let t = perp(ap, s) / denom;
        let u = perp(ap, r) / denom;
        (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && self.height(t) < top
    }

    /// Whether a box over the ground rectangle `lo..hi`, `top` high, hides the player: the
    /// sight passes through it below its top.
    pub fn crosses_box(&self, lo: [f32; 2], hi: [f32; 2], top: f32) -> bool {
        let (p, d) = self.flat();
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for k in 0..2 {
            let (start, step) = (p[k], d[k]);
            if step.abs() < 1e-6 {
                if start < lo[k] || start > hi[k] {
                    return false;
                }
                continue;
            }
            let (a, b) = ((lo[k] - start) / step, (hi[k] - start) / step);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
        t0 <= t1 && self.height(t0).min(self.height(t1)) < top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A camera south-east of and above a player standing at (10, 10).
    fn sight() -> Sight {
        Sight::new([16.0, 6.0, 16.0], [10.0, 0.0, 10.0])
    }

    #[test]
    fn a_wall_between_the_camera_and_the_player_is_crossed() {
        let s = sight();
        // A tall wall just south of the player, across the line.
        assert!(s.crosses_edge([10.0, 10.8], [12.0, 10.8], 2.2));
        // The same wall behind the player, or off to one side, is not.
        assert!(!s.crosses_edge([8.0, 9.0], [10.0, 9.0], 2.2));
        assert!(!s.crosses_edge([13.0, 8.0], [15.0, 8.0], 2.2));
        // A low fence the camera looks over is not.
        assert!(!s.crosses_edge([13.0, 14.0], [15.0, 14.0], 1.0));
    }

    #[test]
    fn a_roof_across_the_sight_is_crossed_and_one_beside_it_is_not() {
        let s = sight();
        assert!(s.crosses_box([11.0, 11.0], [14.0, 14.0], 3.5));
        assert!(!s.crosses_box([11.0, 3.0], [14.0, 7.0], 3.5));
        // The camera sees over a low roof far down the line.
        assert!(!s.crosses_box([14.5, 14.5], [15.5, 15.5], 2.0));
        // A roof behind the player is not in the way.
        assert!(!s.crosses_box([5.0, 5.0], [9.0, 9.0], 3.5));
    }

    #[test]
    fn a_camera_straight_above_sees_past_everything_beside_the_player() {
        let s = Sight::new([10.5, 30.0, 10.5], [10.5, 0.0, 10.5]);
        assert!(!s.crosses_box([11.0, 11.0], [14.0, 14.0], 3.5));
        // ...but a roof right over the player is still in the way.
        assert!(s.crosses_box([9.0, 9.0], [12.0, 12.0], 3.5));
    }
}
