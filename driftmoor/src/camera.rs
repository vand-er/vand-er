//! Camera feel: smooth zoom and the pitch limits shared by the keyboard and the
//! middle-mouse drag. Pure functions so they can be unit tested.

/// Closest zoom: the character fills a good part of the view.
pub const MIN_DIST: f32 = 5.0;
/// Furthest zoom: a whole town fits in view (the world is drawn 26 tiles around you).
pub const MAX_DIST: f32 = 40.0;
/// Lowest and highest camera tilt (radians above the horizon).
pub const MIN_PITCH: f32 = 0.30;
pub const MAX_PITCH: f32 = 1.35;
/// Each wheel notch moves this fraction of the current distance, so zoom feels the
/// same near and far.
const ZOOM_PER_NOTCH: f32 = 0.12;
/// How quickly the real distance catches up with the target (per second).
const ZOOM_EASE: f32 = 12.0;
/// Radians turned per pixel of middle-mouse drag.
pub const DRAG_YAW_PER_PX: f32 = 0.008;
pub const DRAG_PITCH_PER_PX: f32 = 0.006;

pub fn clamp_dist(d: f32) -> f32 {
    d.clamp(MIN_DIST, MAX_DIST)
}

pub fn clamp_pitch(p: f32) -> f32 {
    p.clamp(MIN_PITCH, MAX_PITCH)
}

/// The new target distance after `notches` of zoom (positive = zoom in).
pub fn zoom_target(target: f32, notches: f32) -> f32 {
    clamp_dist(target * (1.0 - ZOOM_PER_NOTCH).powf(notches))
}

/// Moves `dist` toward `target`, frame-rate independently.
pub fn ease_dist(dist: f32, target: f32, dt: f32) -> f32 {
    let k = 1.0 - (-ZOOM_EASE * dt.max(0.0)).exp();
    let d = dist + (target - dist) * k;
    if (d - target).abs() < 0.001 { target } else { d }
}

/// Yaw and pitch after dragging the mouse by (dx, dy) pixels with the middle button.
/// It feels like grabbing the world: dragging right does what the Left arrow does,
/// dragging up raises the camera like the Up arrow (as in OSRS).
pub fn drag_rotate(yaw: f32, pitch: f32, dx: f32, dy: f32) -> (f32, f32) {
    (yaw - dx * DRAG_YAW_PER_PX, clamp_pitch(pitch - dy * DRAG_PITCH_PER_PX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_is_clamped() {
        assert_eq!(zoom_target(20.0, 100.0), MIN_DIST);
        assert_eq!(zoom_target(20.0, -100.0), MAX_DIST);
        assert!(zoom_target(20.0, 1.0) < 20.0);
        assert!(zoom_target(20.0, -1.0) > 20.0);
    }

    #[test]
    fn zoom_step_is_proportional() {
        let near = 8.0 - zoom_target(8.0, 1.0);
        let far = 30.0 - zoom_target(30.0, 1.0);
        assert!((near / 8.0 - far / 30.0).abs() < 1e-4);
    }

    #[test]
    fn ease_converges_without_overshoot() {
        let mut d = 30.0;
        for _ in 0..240 {
            let next = ease_dist(d, 10.0, 1.0 / 60.0);
            assert!(next <= d && next >= 10.0);
            d = next;
        }
        assert_eq!(d, 10.0);
        // A huge frame time lands on the target, never past it.
        assert_eq!(ease_dist(30.0, 10.0, 10.0), 10.0);
    }

    #[test]
    fn drag_pitch_is_clamped() {
        let (_, p) = drag_rotate(0.0, 0.7, 0.0, -10_000.0);
        assert_eq!(p, MAX_PITCH);
        let (_, p) = drag_rotate(0.0, 0.7, 0.0, 10_000.0);
        assert_eq!(p, MIN_PITCH);
        // Dragging right turns the same way as the Left arrow (yaw decreases).
        let (y, _) = drag_rotate(1.0, 0.7, 100.0, 0.0);
        assert!(y < 1.0);
    }
}
