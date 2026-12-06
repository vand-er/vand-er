//! Camera feel: smooth zoom and the pitch limits shared by the keyboard and the
//! middle-mouse drag. Pure functions so they can be unit tested.

use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::ui::frame;
use driftmoor_core::settings::CameraOptions;
use driftmoor_core::world::World;
use macroquad::prelude::{Camera, Camera3D, Vec2, Vec3, vec2, vec3, vec4};

/// Closest zoom: the character fills a good part of the view.
pub const MIN_DIST: f32 = 5.0;
/// Furthest zoom: a whole town fits in view (the world is drawn 26 tiles around you).
pub const MAX_DIST: f32 = 40.0;
/// Furthest zoom with the camera's far zoom option on.
pub const FAR_MAX_DIST: f32 = 60.0;
/// Lowest and highest camera tilt (radians above the horizon).
pub const MIN_PITCH: f32 = 0.30;
pub const MAX_PITCH: f32 = 1.35;
/// How quickly the real distance catches up with the target (per second).
const ZOOM_EASE: f32 = 12.0;
/// Radians turned per pixel of middle-mouse drag.
pub const DRAG_YAW_PER_PX: f32 = 0.008;
pub const DRAG_PITCH_PER_PX: f32 = 0.006;

/// The furthest the camera may pull back with these options.
pub fn max_dist(opts: &CameraOptions) -> f32 {
    if opts.far_zoom {
        FAR_MAX_DIST
    } else {
        MAX_DIST
    }
}

pub fn clamp_pitch(p: f32) -> f32 {
    p.clamp(MIN_PITCH, MAX_PITCH)
}

/// The new target distance after `notches` of zoom (positive = zoom in). Each notch
/// moves a share of the current distance (the zoom speed), so zoom feels the same
/// near and far.
pub fn zoom_target(target: f32, notches: f32, opts: &CameraOptions) -> f32 {
    (target * (1.0 - opts.zoom_step()).powf(notches)).clamp(MIN_DIST, max_dist(opts))
}

/// Moves `dist` toward `target`, frame-rate independently.
pub fn ease_dist(dist: f32, target: f32, dt: f32) -> f32 {
    let k = 1.0 - (-ZOOM_EASE * dt.max(0.0)).exp();
    let d = dist + (target - dist) * k;
    if (d - target).abs() < 0.001 {
        target
    } else {
        d
    }
}

/// Yaw and pitch after dragging the mouse by (dx, dy) pixels with the middle button.
/// The camera follows the mouse: dragging right does what the Right arrow does,
/// dragging down raises the camera like the Up arrow. Inverted drag turns both ways round.
pub fn drag_rotate(yaw: f32, pitch: f32, dx: f32, dy: f32, opts: &CameraOptions) -> (f32, f32) {
    let k = if opts.invert_drag { -1.0 } else { 1.0 };
    (
        yaw + k * dx * DRAG_YAW_PER_PX,
        clamp_pitch(pitch + k * dy * DRAG_PITCH_PER_PX),
    )
}

/// The yaw that puts world north at the top of the screen (the eye sits at
/// (cos yaw, sin yaw) from the player, so north shows in direction (cos yaw, -sin yaw)).
pub const NORTH_YAW: f32 = std::f32::consts::FRAC_PI_2;

/// The yaw that looks toward compass point `dir` (0 north, 1 east, 2 south, 3 west):
/// each turns the view a quarter clockwise. https://oldschool.runescape.wiki/w/Compass
pub fn look_yaw(dir: u8) -> f32 {
    NORTH_YAW + (dir % 4) as f32 * std::f32::consts::FRAC_PI_2
}

/// Where the camera's eye sits from the player it looks at, for a camera turned to `yaw`,
/// tilted `pitch` up and `dist` away.
pub fn eye_offset(yaw: f32, pitch: f32, dist: f32) -> Vec3 {
    vec3(
        yaw.cos() * pitch.cos() * dist,
        pitch.sin() * dist,
        yaw.sin() * pitch.cos() * dist,
    )
}

/// Where on screen (y down) world north points at this yaw: the compass needle.
pub fn north_on_screen(yaw: f32) -> Vec2 {
    vec2(yaw.cos(), -yaw.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_step_turns_at_its_middle_tile() {
        let (a, m, b) = (TilePos::new(0, 0), TilePos::new(1, 0), TilePos::new(1, 1));
        let half = interp_run_vec3(a, Some(m), b, 0.5);
        assert!(
            half.distance(tile_to_world_vec3(m)) < 1e-4,
            "halfway is the corner tile"
        );
        let quarter = interp_run_vec3(a, Some(m), b, 0.25);
        assert!(
            (quarter.z - tile_to_world_vec3(a).z).abs() < 1e-4,
            "first leg is straight"
        );
    }

    #[test]
    fn look_directions_put_that_point_at_the_top() {
        let up = vec2(0.0, -1.0);
        // Rotating north to each point on the screen: east is a quarter clockwise.
        let points = [up, vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 0.0)];
        for (dir, north) in points.iter().enumerate() {
            let got = north_on_screen(look_yaw(dir as u8));
            assert!((got - *north).length() < 1e-4, "dir {dir}: north at {got}");
        }
        assert!((north_on_screen(NORTH_YAW) - up).length() < 1e-4);
    }

    #[test]
    fn a_click_on_a_hillside_picks_the_tile_under_the_mouse() {
        let world = World::new();
        // Find a raised tile with a raised tile in front of it.
        let mut spot = None;
        'find: for y in (100..900).step_by(3) {
            for x in (100..1300).step_by(3) {
                if world.height_at(x as f32 + 0.5, y as f32 + 0.5) > 0.8 {
                    spot = Some(TilePos::new(x, y));
                    break 'find;
                }
            }
        }
        let tile = spot.expect("the world has hills");
        let ground = tile_ground(&world, tile);
        assert!(ground.y > 0.8);
        // A camera looking down at 40 degrees from the south-east, as in play.
        let eye = ground + vec3(9.0, 11.0, 9.0);
        let dir = (ground - eye).normalize();
        assert_eq!(ray_to_tile(&world, eye, dir), Some(tile));
        // The old pick against height 0 would have landed further along the ray.
        let t = -eye.y / dir.y;
        let flat = eye + dir * t;
        let flat_tile = TilePos::new(flat.x.floor() as i32, flat.z.floor() as i32);
        assert_ne!(flat_tile, tile);
    }

    #[test]
    fn zoom_is_clamped() {
        let o = CameraOptions::default();
        assert_eq!(zoom_target(20.0, 100.0, &o), MIN_DIST);
        assert_eq!(zoom_target(20.0, -100.0, &o), MAX_DIST);
        assert!(zoom_target(20.0, 1.0, &o) < 20.0);
        assert!(zoom_target(20.0, -1.0, &o) > 20.0);
        let far = CameraOptions {
            far_zoom: true,
            ..o
        };
        assert_eq!(zoom_target(20.0, -100.0, &far), FAR_MAX_DIST);
    }

    #[test]
    fn zoom_speed_sets_the_step() {
        let mut o = CameraOptions::default();
        let usual = 20.0 - zoom_target(20.0, 1.0, &o);
        o.step_zoom_speed(2);
        assert!(20.0 - zoom_target(20.0, 1.0, &o) > usual);
        o.step_zoom_speed(-10);
        assert_eq!(o.zoom_speed, 1);
        assert!(20.0 - zoom_target(20.0, 1.0, &o) < usual);
    }

    #[test]
    fn zoom_step_is_proportional() {
        let o = CameraOptions::default();
        let near = 8.0 - zoom_target(8.0, 1.0, &o);
        let far = 30.0 - zoom_target(30.0, 1.0, &o);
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
        let o = CameraOptions::default();
        let (_, p) = drag_rotate(0.0, 0.7, 0.0, 10_000.0, &o);
        assert_eq!(p, MAX_PITCH);
        let (_, p) = drag_rotate(0.0, 0.7, 0.0, -10_000.0, &o);
        assert_eq!(p, MIN_PITCH);
        // Dragging right turns the same way as the Right arrow (yaw increases).
        let (y, _) = drag_rotate(1.0, 0.7, 100.0, 0.0, &o);
        assert!(y > 1.0);
        // Inverted, the same drag turns the other way and lowers the camera.
        let inv = CameraOptions {
            invert_drag: true,
            ..o
        };
        let (y, p) = drag_rotate(1.0, 0.7, 100.0, 50.0, &inv);
        assert!(y < 1.0 && p < 0.7);
    }
}

// ---- Projection between the world and the screen.

/// Projects a world position to screen pixels; None when behind the camera.
pub(crate) fn world_to_screen(cam: &Camera3D, p: Vec3) -> Option<Vec2> {
    let clip = cam.matrix() * vec4(p.x, p.y, p.z, 1.0);
    if clip.w <= 0.01 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    let v = frame::view_rect();
    Some(vec2(
        v.x + (ndc.x + 1.0) * 0.5 * v.w,
        v.y + (1.0 - ndc.y) * 0.5 * v.h,
    ))
}
/// True when the mouse is over an upright shape of `height` standing at `base`.
pub(crate) fn screen_pick(cam: &Camera3D, base: Vec3, height: f32, mouse: Vec2) -> bool {
    let (Some(foot), Some(head)) = (
        world_to_screen(cam, base),
        world_to_screen(cam, base + vec3(0.0, height, 0.0)),
    ) else {
        return false;
    };
    let h = (foot.y - head.y).max(8.0);
    let half_w = (h * 0.28).max(6.0);
    mouse.x >= foot.x - half_w
        && mouse.x <= foot.x + half_w
        && mouse.y >= head.y - 4.0
        && mouse.y <= foot.y + 4.0
}
pub(crate) fn tile_to_world_vec3(pos: TilePos) -> Vec3 {
    vec3(pos.x as f32 + 0.5, 0.0, pos.y as f32 + 0.5)
}
pub(crate) fn interp_tile_vec3(prev: TilePos, curr: TilePos, alpha: f32) -> Vec3 {
    let a = tile_to_world_vec3(prev);
    let b = tile_to_world_vec3(curr);
    a.lerp(b, alpha)
}
/// Like `interp_tile_vec3`, but a 2-tile run step goes through its middle tile: the first
/// half of the tick to `mid`, the second on to `curr`.
/// https://oldschool.runescape.wiki/w/Pathfinding
pub(crate) fn interp_run_vec3(
    prev: TilePos,
    mid: Option<TilePos>,
    curr: TilePos,
    alpha: f32,
) -> Vec3 {
    match mid {
        Some(m) if alpha < 0.5 => interp_tile_vec3(prev, m, alpha * 2.0),
        Some(m) => interp_tile_vec3(m, curr, (alpha - 0.5) * 2.0),
        None => interp_tile_vec3(prev, curr, alpha),
    }
}

/// The ray under the mouse at (mx, my): the camera's position and the unit direction.
pub(crate) fn screen_ray(cam: &Camera3D, mx: f32, my: f32) -> (Vec3, Vec3) {
    // Mouse position relative to the framed game view.
    let v = frame::view_rect();
    let (sw, sh) = (v.w, v.h);
    let ndc_x = (2.0 * (mx - v.x)) / sw - 1.0;
    let ndc_y = 1.0 - (2.0 * (my - v.y)) / sh;
    let forward = (cam.target - cam.position).normalize();
    let right = forward.cross(cam.up).normalize();
    let up = right.cross(forward).normalize();
    let aspect = sw / sh;
    let tan_half_fov = (cam.fovy * 0.5).tan();
    let dir = (forward + right * (ndc_x * aspect * tan_half_fov) + up * (ndc_y * tan_half_fov))
        .normalize();
    (cam.position, dir)
}

/// The tile a ray from `origin` along `dir` first lands on, over the world's raised ground
/// (`World::heights`), so a click on a hillside picks the tile under the mouse.
pub(crate) fn ray_to_tile(world: &World, origin: Vec3, dir: Vec3) -> Option<TilePos> {
    let hit = world
        .heights
        .ray_hit(origin.to_array(), dir.to_array(), PICK_REACH)?;
    let (tx, ty) = (hit[0].floor() as i32, hit[2].floor() as i32);
    (tx >= 0 && ty >= 0 && tx < MAP_WIDTH && ty < MAP_HEIGHT).then(|| TilePos::new(tx, ty))
}

/// How far along the mouse ray a click may land, in tiles.
const PICK_REACH: f32 = 400.0;

/// The tile under the mouse at (mx, my), or None off the map or above the horizon.
pub(crate) fn screen_ray_to_ground(
    cam: &Camera3D,
    world: &World,
    mx: f32,
    my: f32,
) -> Option<TilePos> {
    let (origin, dir) = screen_ray(cam, mx, my);
    ray_to_tile(world, origin, dir)
}

/// `p` raised by the height of what is under it: the ground, the water or a bridge deck
/// (`World::surface_at`).
pub(crate) fn on_ground(world: &World, p: Vec3) -> Vec3 {
    vec3(p.x, p.y + world.surface_at(p.x, p.z), p.z)
}

/// The centre of a tile, on the ground.
pub(crate) fn tile_ground(world: &World, pos: TilePos) -> Vec3 {
    on_ground(world, tile_to_world_vec3(pos))
}
