//! The camera's line of sight to the player (`driftmoor_core::sight::Sight`, where the
//! rule lives and is tested), in the renderer's vector types: a wall across the line is
//! drawn as a low stub and a roof across it is left out.

use macroquad::prelude::*;

/// How tall a cut-away wall is drawn.
pub(crate) const STUB: f32 = 0.35;

/// The line from the camera's eye to the player's chest.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sight(pub(crate) driftmoor_core::sight::Sight);

impl Sight {
    /// The sight from `eye` to a player standing at `player` (their feet).
    pub(crate) fn new(eye: Vec3, player: Vec3) -> Self {
        Sight(driftmoor_core::sight::Sight::new(
            eye.to_array(),
            player.to_array(),
        ))
    }

    /// Whether a wall along the ground from `a` to `b` (x, z), `top` high, hides the player.
    pub(crate) fn blocked_by_edge(&self, a: Vec2, b: Vec2, top: f32) -> bool {
        self.0.crosses_edge(a.to_array(), b.to_array(), top)
    }

    /// Whether a box over the ground rectangle `lo..hi` (x, z), `top` high, hides the
    /// player: the sight passes through it below its top.
    pub(crate) fn blocked_by_box(&self, lo: Vec2, hi: Vec2, top: f32) -> bool {
        self.0.crosses_box(lo.to_array(), hi.to_array(), top)
    }
}
