//! Signposts: a squared, weathered post on a little heap of stones, with a painted board
//! for each road, cut to a point at the end that names the place.
//!
//! The boards stagger down the post (north's highest) and each one sits a touch askew, by a
//! hash of the place, so no two posts are quite the same. The painted lettering is a few
//! dark dashes: the words are what Read tells you (`driftmoor_core::signposts`).

use super::lit::LitBatch;
use super::prop_mesh::rgb;
use super::seed::Seeded;
use driftmoor_core::signposts::Signpost;
use driftmoor_core::stalls::Side;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const POST: Color = rgb(96, 70, 46);
const POST_DARK: Color = rgb(72, 52, 34);
/// Board colours: weathered pale wood, a little different post to post.
const BOARDS: [Color; 3] = [rgb(196, 170, 124), rgb(182, 152, 104), rgb(204, 184, 146)];
const PAINT: Color = rgb(58, 42, 30);
const STONE: Color = rgb(128, 124, 116);
const STONE_DARK: Color = rgb(104, 100, 94);

/// The turn about the vertical that points the model's +x along `side` (north is -z).
fn yaw_for(side: Side) -> f32 {
    match side {
        Side::East => 0.0,
        Side::North => FRAC_PI_2,
        Side::West => PI,
        Side::South => -FRAC_PI_2,
    }
}

/// A short hash of a name, for the length of its painted dashes.
fn name_hash(name: &str) -> u32 {
    name.bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}

/// A signpost on the tile at `p`. With no `sign` (a post the world doesn't know), the
/// post carries one blank board.
pub(crate) fn draw_signpost(b: &mut LitBatch, sign: Option<&Signpost>, p: Vec3) {
    let mut s = Seeded::at(p);
    let lean_x = s.range(-0.05, 0.05);
    let lean_z = s.range(-0.05, 0.05);
    let turn = s.range(-0.12, 0.12);
    let board = BOARDS[s.int(0, BOARDS.len() as u32 - 1) as usize];

    // The heap of stones the post is wedged into.
    for k in 0..4 {
        let a = k as f32 * 1.6 + s.range(0.0, 0.6);
        let r = s.range(0.10, 0.14);
        let c = p + vec3(a.cos() * 0.15, r * 0.45, a.sin() * 0.15);
        let col = if k % 2 == 0 { STONE } else { STONE_DARK };
        b.ellipsoid(c, vec3(r, r * 0.7, r * 0.9), col);
    }

    // The post: squared, leaning a little, with a pyramid cap.
    const HEIGHT: f32 = 1.75;
    let frame = Mat4::from_translation(p)
        * Mat4::from_rotation_y(turn)
        * Mat4::from_rotation_x(lean_z)
        * Mat4::from_rotation_z(lean_x);
    b.cube_in(
        &frame,
        vec3(0.0, HEIGHT * 0.5, 0.0),
        vec3(0.15, HEIGHT, 0.15),
        POST,
    );
    b.cube_in(
        &frame,
        vec3(0.0, HEIGHT - 0.02, 0.0),
        vec3(0.19, 0.05, 0.19),
        POST_DARK,
    );
    let cap = frame * Mat4::from_translation(vec3(0.0, HEIGHT, 0.0));
    b.frame = cap;
    b.cylinder_sides(Vec3::ZERO, 0.13, 0.0, 0.14, POST_DARK, 4);
    b.frame = Mat4::IDENTITY;

    // The boards, north's highest, each fixed to the post's face on its side.
    let arms: Vec<(Side, u32)> = match sign {
        Some(sign) => sign
            .named_arms()
            .map(|(side, arm)| (side, name_hash(arm.to)))
            .collect(),
        None => vec![(Side::East, 0)],
    };
    for (k, &(side, h)) in arms.iter().enumerate() {
        let y = 1.5 - k as f32 * 0.23;
        let tilt = s.range(-0.07, 0.07);
        let arm = Mat4::from_translation(frame.transform_point3(vec3(0.0, y, 0.0)))
            * Mat4::from_rotation_y(yaw_for(side))
            * Mat4::from_rotation_z(tilt);
        draw_board(b, &arm, board, h);
    }
}

/// One board along +x from the post: a plank cut to a point, a nail head, and the
/// painted name as a few dark dashes on both faces.
fn draw_board(b: &mut LitBatch, m: &Mat4, col: Color, name: u32) {
    const LEN: f32 = 0.7;
    const TALL: f32 = 0.18;
    const THICK: f32 = 0.05;
    let start = 0.06;
    b.cube_in(
        m,
        vec3(start + LEN * 0.5, 0.0, 0.0),
        vec3(LEN, TALL, THICK),
        col,
    );
    // The point: a square turned on its corner, half of it past the board's end.
    let side = TALL / std::f32::consts::SQRT_2;
    let tip =
        *m * Mat4::from_translation(vec3(start + LEN, 0.0, 0.0)) * Mat4::from_rotation_z(FRAC_PI_4);
    b.cube_in(&tip, Vec3::ZERO, vec3(side, side, THICK * 0.98), col);
    // A nail head where it meets the post.
    b.cube_in(
        m,
        vec3(start + 0.07, 0.0, 0.0),
        vec3(0.035, 0.035, THICK + 0.02),
        POST_DARK,
    );
    // The name: two or three dashes of hashed lengths, painted on both faces.
    let words = 2 + (name % 2) as usize;
    let mut x = start + 0.14;
    for w in 0..words {
        let len = 0.08 + ((name >> (w * 5)) % 7) as f32 * 0.017;
        if x + len > start + LEN - 0.02 {
            break;
        }
        b.cube_in(
            m,
            vec3(x + len * 0.5, 0.0, 0.0),
            vec3(len, 0.04, THICK + 0.012),
            PAINT,
        );
        x += len + 0.04;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use driftmoor_core::signposts::Arm;
    use driftmoor_core::types::TilePos;

    fn faces(sign: Option<&Signpost>) -> usize {
        let mut b = LitBatch::new();
        draw_signpost(&mut b, sign, Vec3::ZERO);
        b.faces()
    }

    #[test]
    fn each_named_road_adds_a_board() {
        let arm = |to| Some(Arm { to, tiles: 40 });
        let two = Signpost {
            pos: TilePos::new(0, 0),
            junction: TilePos::new(1, 1),
            arms: [arm("Northby"), None, arm("Southam"), None],
        };
        let three = Signpost {
            arms: [arm("Northby"), arm("Eastwick"), arm("Southam"), None],
            ..two.clone()
        };
        let (bare, two, three) = (faces(None), faces(Some(&two)), faces(Some(&three)));
        assert!(bare > 20);
        assert!(two > bare && three > two, "{bare} {two} {three}");
    }

    #[test]
    fn every_side_points_its_board_the_right_way() {
        for (side, dir) in [
            (Side::North, vec3(0.0, 0.0, -1.0)),
            (Side::East, vec3(1.0, 0.0, 0.0)),
            (Side::South, vec3(0.0, 0.0, 1.0)),
            (Side::West, vec3(-1.0, 0.0, 0.0)),
        ] {
            let got = Mat4::from_rotation_y(yaw_for(side)).transform_vector3(Vec3::X);
            assert!(got.distance(dir) < 1e-5, "{side:?} points {got}");
        }
    }
}
