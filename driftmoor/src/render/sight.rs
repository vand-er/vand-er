//! The camera's line of sight to the player, for cutting away what stands in it: a wall
//! across the line is drawn as a low stub and a roof across it is left out. The test is
//! on the ground plane (a 2D segment from the camera to the player), with the sight's
//! height where it crosses, so a wall the camera looks over is left whole.

use macroquad::prelude::*;

/// How tall a cut-away wall is drawn.
pub(crate) const STUB: f32 = 0.35;

/// The line from the camera's eye to the player's chest.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sight {
    eye: Vec3,
    at: Vec3,
}

impl Sight {
    /// The sight from `eye` to a player standing at `player` (their feet).
    pub(crate) fn new(eye: Vec3, player: Vec3) -> Self {
        Sight {
            eye,
            at: player + vec3(0.0, 1.0, 0.0),
        }
    }

    /// The sight's height `t` of the way from the eye to the player.
    fn height(&self, t: f32) -> f32 {
        self.eye.y + (self.at.y - self.eye.y) * t
    }

    fn flat(v: Vec3) -> Vec2 {
        vec2(v.x, v.z)
    }

    /// Whether a wall along the ground from `a` to `b` (x, z), `top` high, hides the player.
    pub(crate) fn blocked_by_edge(&self, a: Vec2, b: Vec2, top: f32) -> bool {
        let p = Self::flat(self.eye);
        let r = Self::flat(self.at) - p;
        let s = b - a;
        let denom = r.perp_dot(s);
        if denom.abs() < 1e-6 {
            return false;
        }
        let t = (a - p).perp_dot(s) / denom;
        let u = (a - p).perp_dot(r) / denom;
        (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && self.height(t) < top
    }

    /// Whether a box over the ground rectangle `lo..hi` (x, z), `top` high, hides the
    /// player: the sight passes through it below its top.
    pub(crate) fn blocked_by_box(&self, lo: Vec2, hi: Vec2, top: f32) -> bool {
        let p = Self::flat(self.eye);
        let d = Self::flat(self.at) - p;
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (start, step, min, max) in [(p.x, d.x, lo.x, hi.x), (p.y, d.y, lo.y, hi.y)] {
            if step.abs() < 1e-6 {
                if start < min || start > max {
                    return false;
                }
                continue;
            }
            let (a, b) = ((min - start) / step, (max - start) / step);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
        t0 <= t1 && self.height(t0).min(self.height(t1)) < top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A camera south-east of and above a player at (10, 0, 10).
    fn sight() -> Sight {
        Sight::new(vec3(16.0, 6.0, 16.0), vec3(10.0, 0.0, 10.0))
    }

    #[test]
    fn a_wall_between_the_camera_and_the_player_is_cut() {
        let s = sight();
        // A tall wall just south of the player, across the line.
        assert!(s.blocked_by_edge(vec2(10.0, 10.8), vec2(12.0, 10.8), 2.2));
        // The same wall behind the player, or off to one side, is left whole.
        assert!(!s.blocked_by_edge(vec2(8.0, 9.0), vec2(10.0, 9.0), 2.2));
        assert!(!s.blocked_by_edge(vec2(13.0, 8.0), vec2(15.0, 8.0), 2.2));
        // A low fence the camera looks over is left whole.
        assert!(!s.blocked_by_edge(vec2(13.0, 14.0), vec2(15.0, 14.0), 1.0));
    }

    #[test]
    fn a_roof_across_the_sight_is_cut_and_one_beside_it_is_not() {
        let s = sight();
        assert!(s.blocked_by_box(vec2(11.0, 11.0), vec2(14.0, 14.0), 3.5));
        assert!(!s.blocked_by_box(vec2(11.0, 3.0), vec2(14.0, 7.0), 3.5));
        // The camera sees over a low roof far down the line.
        assert!(!s.blocked_by_box(vec2(14.5, 14.5), vec2(15.5, 15.5), 2.0));
    }
}
