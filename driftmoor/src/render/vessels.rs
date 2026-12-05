//! Ships at the gangplanks and the glider platforms.
//!
//! A gangplank with open water beside it has a ship moored broadside to the quay
//! (`driftmoor_core::moorings` says where): a stepped, tarred hull with a painted band, a
//! planked deck behind a low bulwark, one mast with its sail half reefed under the yard,
//! rigging, a bit of cargo and a ramp down to the quay. Where there's only room for a
//! smaller hull it's a cutter: shorter, no stern castle. A landing with no water to float
//! a hull keeps a little boarding stage and a mooring post.
//!
//! A glider sits on a timber launch platform: canvas wings with wooden ribs, a slight
//! upward bend at the tips, a painted nose and tail fin.
//!
//! Every ship and glider is turned, stained and loaded by a hash of its tile, so no two
//! harbours look the same and nothing moves from frame to frame.

use super::lit::LitBatch;
use super::palette as pal;
use super::seed::Seeded;
use driftmoor_core::moorings::{Berth, BEAM, SHIP_HALF_LENGTH};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// Height of the deck above the water.
const DECK_Y: f32 = 0.95;
/// Width of the hull amidships (the berth gives it `BEAM` tiles of water).
const HULL_BEAM: f32 = BEAM as f32 - 0.75;

/// The frame of a hull whose middle is at `centre`, bow along +x: `along` is the quay's
/// direction (unit, flat), and the model's +z then faces the quay or the sea.
fn hull_frame(centre: Vec3, along: Vec3) -> Mat4 {
    let z = along.cross(Vec3::Y);
    Mat4::from_cols(
        along.extend(0.0),
        Vec3::Y.extend(0.0),
        z.extend(0.0),
        centre.extend(1.0),
    )
}

/// A flat board of `width` and `thick` from `a` to `c` (world points), lying level across.
fn board(b: &mut LitBatch, a: Vec3, c: Vec3, width: f32, thick: f32, col: Color) {
    let d = c - a;
    let len = d.length();
    if len < 1e-4 {
        return;
    }
    let y = d / len;
    let flat = vec3(d.x, 0.0, d.z);
    let x = if flat.length() > 1e-4 {
        vec3(-flat.z, 0.0, flat.x).normalize()
    } else {
        Vec3::X
    };
    let z = x.cross(y).normalize();
    let x = y.cross(z);
    let m = Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), a.extend(1.0));
    b.cube_in(&m, vec3(0.0, len * 0.5, 0.0), vec3(width, len, thick), col);
}

/// The ship moored at the gangplank on world tile centre `plank`.
pub(crate) fn draw_ship(b: &mut LitBatch, berth: Berth, plank: Vec3) {
    let mut s = Seeded::at(plank);
    let (dx, dy) = berth.side.offset();
    let out = vec3(dx as f32, 0.0, dy as f32);
    let (ax, ay) = berth.along();
    let along = vec3(ax as f32, 0.0, ay as f32);
    let centre = plank
        + out * (berth.gap as f32 + 1.0 + BEAM as f32 / 2.0 - 0.5)
        + along * berth.slide as f32;
    // Half the ships lie bow one way, half the other.
    let bow = if s.int(0, 1) == 0 { along } else { -along };
    let m = hull_frame(centre, bow);
    let big = berth.half_length >= SHIP_HALF_LENGTH;
    let len = (2 * berth.half_length + 1) as f32 - 2.6;
    let look = Look {
        wood: pal::HULL_WOOD[s.int(0, pal::HULL_WOOD.len() as u32 - 1) as usize],
        paint: pal::HULL_PAINT[s.int(0, pal::HULL_PAINT.len() as u32 - 1) as usize],
        len,
        big,
    };
    hull(b, &m, &look);
    deck(b, &m, &look, &mut s);
    rig(b, &m, &look, &mut s);
    // The ramp: from the gangplank's tile up to the bulwark on the quay side.
    let side_gap = berth.gap as f32 + 1.0 + (BEAM as f32 - HULL_BEAM) / 2.0 - 0.5;
    let foot = plank + out * 0.05 + vec3(0.0, 0.1, 0.0);
    let top = plank + out * (side_gap + 0.15) + vec3(0.0, DECK_Y + 0.2, 0.0);
    ramp(b, foot, top);
}

/// What one hull looks like.
struct Look {
    wood: Color,
    paint: Color,
    /// Length of the straight part of the hull, before the bow and the stern.
    len: f32,
    big: bool,
}

impl Look {
    /// How far the bow runs on past the straight sides.
    fn nose(&self) -> f32 {
        if self.big {
            1.0
        } else {
            0.85
        }
    }

    /// The end of the bowsprit, where the forestay is made fast.
    fn bowsprit_end(&self) -> Vec3 {
        vec3(self.len * 0.5 + self.nose() + 0.55, 1.4, 0.0)
    }
}

/// The hull: stepped strakes narrowing to the keel, a pointed bow built from two raked
/// planks, a flat transom, the painted band and the tarred wale.
fn hull(b: &mut LitBatch, m: &Mat4, k: &Look) {
    let (len, w) = (k.len, HULL_BEAM);
    // Strakes, from the keel up: each a bit longer and wider than the one below.
    let strakes = [
        (-0.15, 0.25, 0.62, 0.42, pal::HULL_TAR),
        (0.1, 0.3, 0.84, 0.78, k.wood),
        (0.4, 0.55, 1.0, 1.0, k.wood),
    ];
    for (y0, h, fl, fw, col) in strakes {
        b.cube_in(
            m,
            vec3(0.0, y0 + h * 0.5, 0.0),
            vec3(len * fl, h, w * fw),
            col,
        );
    }
    // The painted band and the tarred wale just under the bulwark.
    b.cube_in(
        m,
        vec3(0.0, 0.62, 0.0),
        vec3(len * 0.995, 0.14, w + 0.04),
        k.paint,
    );
    b.cube_in(
        m,
        vec3(0.0, 0.86, 0.0),
        vec3(len, 0.07, w + 0.06),
        pal::HULL_TAR,
    );

    // The bow: a stack of shortening blocks under two raked side planks meeting at the stem.
    let nose = k.nose();
    let tip = vec3(len * 0.5 + nose, 0.0, 0.0);
    for (i, frac) in [0.8_f32, 0.55, 0.3].into_iter().enumerate() {
        let l = nose * (1.0 - i as f32 * 0.28);
        b.cube_in(
            m,
            vec3(len * 0.5 + l * 0.5 - 0.05, 0.25 + DECK_Y * 0.38, 0.0),
            vec3(l, DECK_Y * 0.75, w * frac),
            k.wood,
        );
    }
    for z in [-1.0_f32, 1.0] {
        let corner = vec3(len * 0.5 - 0.05, 0.0, z * w * 0.5);
        let d = tip - corner;
        let yaw = -d.z.atan2(d.x);
        let plank = *m * Mat4::from_translation((corner + tip) * 0.5) * Mat4::from_rotation_y(yaw);
        b.cube_in(
            &plank,
            vec3(0.0, 0.55, 0.0),
            vec3(d.length() + 0.08, 0.8, 0.1),
            k.wood,
        );
        b.cube_in(
            &plank,
            vec3(0.0, 0.62, 0.0),
            vec3(d.length(), 0.14, 0.13),
            k.paint,
        );
    }
    // The stem post rising at the tip, and the bowsprit off it.
    let stem = *m * Mat4::from_translation(tip);
    b.cube_in(
        &stem,
        vec3(-0.05, 0.6, 0.0),
        vec3(0.16, 1.3, 0.16),
        pal::HULL_TAR,
    );
    b.rod_in(
        m,
        tip + vec3(-0.4, 1.05, 0.0),
        k.bowsprit_end(),
        0.08,
        k.wood,
    );

    // The stern: a squared transom, a touch higher than the waist.
    let stern = -len * 0.5 - 0.3;
    b.cube_in(
        m,
        vec3(stern + 0.1, 0.55, 0.0),
        vec3(0.6, 0.9, w * 0.82),
        k.wood,
    );
    b.cube_in(
        m,
        vec3(stern - 0.17, 0.75, 0.0),
        vec3(0.08, 0.9, w * 0.86),
        pal::HULL_TAR,
    );
    // The rudder hanging off the transom.
    b.cube_in(
        m,
        vec3(stern - 0.3, 0.35, 0.0),
        vec3(0.22, 0.95, 0.07),
        pal::HULL_TAR,
    );
}

/// The deck: planks with dark seams behind a low bulwark, a stern castle on a ship, and a
/// little cargo where the hash puts it.
fn deck(b: &mut LitBatch, m: &Mat4, k: &Look, s: &mut Seeded) {
    let (len, w) = (k.len, HULL_BEAM);
    b.cube_in(
        m,
        vec3(0.1, DECK_Y - 0.01, 0.0),
        vec3(len + 0.6, 0.06, w - 0.2),
        pal::DECK,
    );
    for z in [-0.45_f32, 0.0, 0.45] {
        b.cube_in(
            m,
            vec3(0.1, DECK_Y + 0.02, z * (w - 0.4)),
            vec3(len + 0.5, 0.02, 0.04),
            pal::DECK_SEAM,
        );
    }
    // The bulwark: a low wall along both sides, round the bow and across the stern.
    for z in [-1.0_f32, 1.0] {
        b.cube_in(
            m,
            vec3(0.0, DECK_Y + 0.14, z * (w * 0.5 - 0.05)),
            vec3(len, 0.3, 0.1),
            k.wood,
        );
        // The rail capping it, a shade darker.
        b.cube_in(
            m,
            vec3(0.0, DECK_Y + 0.3, z * (w * 0.5 - 0.05)),
            vec3(len + 0.05, 0.05, 0.16),
            pal::HULL_TAR,
        );
    }
    if k.big {
        // The stern castle: a raised deck over the back third with a rail and a lantern.
        let x = -len * 0.5 + 0.55;
        b.cube_in(m, vec3(x, DECK_Y + 0.28, 0.0), vec3(1.5, 0.56, w), k.wood);
        b.cube_in(
            m,
            vec3(x, DECK_Y + 0.58, 0.0),
            vec3(1.5, 0.05, w - 0.1),
            pal::DECK,
        );
        b.cube_in(
            m,
            vec3(x + 0.77, DECK_Y + 0.3, 0.0),
            vec3(0.06, 0.06, w),
            pal::HULL_TAR,
        );
        for z in [-1.0_f32, 1.0] {
            b.cube_in(
                m,
                vec3(x, DECK_Y + 0.75, z * (w * 0.5 - 0.06)),
                vec3(1.4, 0.05, 0.06),
                pal::HULL_TAR,
            );
            for px in [-0.6_f32, 0.0, 0.6] {
                b.cube_in(
                    m,
                    vec3(x + px, DECK_Y + 0.67, z * (w * 0.5 - 0.06)),
                    vec3(0.05, 0.18, 0.05),
                    pal::HULL_TAR,
                );
            }
        }
        // The stern lantern on its post.
        let lx = -len * 0.5 - 0.2;
        b.cube_in(
            m,
            vec3(lx, DECK_Y + 0.85, 0.0),
            vec3(0.06, 0.6, 0.06),
            pal::HULL_TAR,
        );
        b.cube_in(
            m,
            vec3(lx, DECK_Y + 1.2, 0.0),
            vec3(0.16, 0.2, 0.16),
            pal::LANTERN_GLASS,
        );
        b.cube_in(
            m,
            vec3(lx, DECK_Y + 1.33, 0.0),
            vec3(0.2, 0.05, 0.2),
            pal::HULL_TAR,
        );
    }
    // Cargo forward of the mast: a crate or two and a barrel, wherever the hash says.
    let crates = s.int(1, if k.big { 3 } else { 2 });
    for c in 0..crates {
        let size = s.range(0.32, 0.45);
        let x = len * 0.5 - 0.4 - c as f32 * 0.5 + s.range(-0.1, 0.1);
        let z = s.range(-0.35, 0.35);
        let turn = *m
            * Mat4::from_translation(vec3(x, DECK_Y + size * 0.5, z))
            * Mat4::from_rotation_y(s.range(-0.4, 0.4));
        b.cube_in(&turn, Vec3::ZERO, Vec3::splat(size), pal::CARGO_CRATE);
        b.cube_in(
            &turn,
            Vec3::ZERO,
            vec3(size + 0.02, 0.05, size + 0.02),
            pal::HULL_TAR,
        );
    }
    if s.int(0, 2) > 0 {
        let at = m.transform_point3(vec3(-0.6, DECK_Y, s.range(-0.4, 0.4)));
        b.frame = Mat4::from_translation(at);
        b.cylinder_sides(Vec3::ZERO, 0.2, 0.2, 0.5, pal::CARGO_BARREL, 7);
        b.cylinder_sides(vec3(0.0, 0.12, 0.0), 0.215, 0.215, 0.06, pal::HULL_TAR, 7);
        b.cylinder_sides(vec3(0.0, 0.34, 0.0), 0.215, 0.215, 0.06, pal::HULL_TAR, 7);
        b.frame = Mat4::IDENTITY;
    }
}

/// The mast, the yard with its half-reefed sail, the pennant and the rigging.
fn rig(b: &mut LitBatch, m: &Mat4, k: &Look, s: &mut Seeded) {
    let tall = if k.big { 4.6 } else { 3.4 };
    let mx = if k.big { 0.35 } else { 0.15 };
    let foot = m.transform_point3(vec3(mx, DECK_Y, 0.0));
    b.frame = Mat4::from_translation(foot);
    b.cylinder_sides(Vec3::ZERO, 0.12, 0.08, tall, k.wood, 6);
    b.cylinder_sides(vec3(0.0, 0.0, 0.0), 0.2, 0.2, 0.12, pal::HULL_TAR, 6);
    b.frame = Mat4::IDENTITY;
    let top = vec3(mx, DECK_Y + tall, 0.0);
    if k.big {
        // A lookout's platform near the top.
        b.cube_in(m, top - vec3(0.0, 0.7, 0.0), vec3(0.5, 0.08, 0.5), k.wood);
    }
    // The pennant at the masthead, cut to a swallowtail.
    let flutter = s.range(-0.25, 0.25);
    let pen = *m
        * Mat4::from_translation(top + vec3(0.0, 0.08, 0.0))
        * Mat4::from_rotation_y(PI + flutter);
    b.cube_in(&pen, vec3(0.3, 0.0, 0.0), vec3(0.6, 0.18, 0.03), k.paint);
    b.cube_in(&pen, vec3(0.64, 0.05, 0.0), vec3(0.14, 0.07, 0.03), k.paint);
    b.cube_in(
        &pen,
        vec3(0.64, -0.05, 0.0),
        vec3(0.14, 0.07, 0.03),
        k.paint,
    );

    // The yard across the ship, the sail furled along it and the reefed part hanging.
    let yard_y = DECK_Y + tall * 0.78;
    let span = if k.big { 2.9 } else { 2.2 };
    b.rod_in(
        m,
        vec3(mx + 0.12, yard_y, -span * 0.5),
        vec3(mx + 0.12, yard_y, span * 0.5),
        0.09,
        k.wood,
    );
    b.rod_in(
        m,
        vec3(mx + 0.2, yard_y - 0.08, -span * 0.46),
        vec3(mx + 0.2, yard_y - 0.08, span * 0.46),
        0.2,
        pal::SAIL,
    );
    let drop = if k.big { 1.5 } else { 1.0 };
    let striped = s.int(0, 1) == 0;
    let patch = s.range(-0.6, 0.6);
    // Three panels, the middle one bellied forward a little.
    for (i, z) in [-1.0_f32, 0.0, 1.0].into_iter().enumerate() {
        let belly = if i == 1 { 0.14 } else { 0.07 };
        let pw = span * 0.92 / 3.0;
        let panel = *m
            * Mat4::from_translation(vec3(mx + 0.2 + belly, yard_y - 0.15 - drop * 0.5, z * pw))
            * Mat4::from_rotation_y(-z * 0.12);
        b.cube_in(&panel, Vec3::ZERO, vec3(0.05, drop, pw + 0.02), pal::SAIL);
        if striped {
            b.cube_in(
                &panel,
                vec3(0.0, -drop * 0.1, 0.0),
                vec3(0.06, drop * 0.22, pw + 0.03),
                k.paint,
            );
        }
        if i == 1 && !striped {
            b.cube_in(
                &panel,
                vec3(0.0, drop * 0.15, patch * 0.3),
                vec3(0.06, 0.34, 0.3),
                pal::SAIL_PATCH,
            );
        }
    }
    // Rigging: a stay to the bowsprit, a backstay to the stern and two shrouds a side.
    let rope = pal::ROPE;
    b.rod_in(m, top, k.bowsprit_end(), 0.035, rope);
    b.rod_in(
        m,
        top,
        vec3(-k.len * 0.5 - 0.1, DECK_Y + 0.35, 0.0),
        0.035,
        rope,
    );
    for z in [-1.0_f32, 1.0] {
        for dxs in [-0.35_f32, -0.8] {
            b.rod_in(
                m,
                vec3(mx, DECK_Y + tall * 0.72, 0.0),
                vec3(mx + dxs, DECK_Y + 0.3, z * HULL_BEAM * 0.5),
                0.03,
                rope,
            );
        }
    }
}

/// A gangway from `foot` (on the quay) up to `top` (the bulwark), with cleats across it and
/// a rope handrail on one side.
fn ramp(b: &mut LitBatch, foot: Vec3, top: Vec3) {
    board(b, foot, top, 0.55, 0.06, pal::WOOD);
    let d = top - foot;
    let flat = vec3(d.x, 0.0, d.z).normalize_or_zero();
    let across = vec3(-flat.z, 0.0, flat.x);
    let steps = (d.length() / 0.3) as i32;
    for i in 1..steps {
        let p = foot + d * (i as f32 / steps as f32) + vec3(0.0, 0.04, 0.0);
        board(
            b,
            p - across * 0.26,
            p + across * 0.26,
            0.05,
            0.04,
            pal::HULL_TAR,
        );
    }
    let rail = across * 0.3 + vec3(0.0, 0.5, 0.0);
    b.rod_in(
        &Mat4::IDENTITY,
        foot + across * 0.3,
        foot + rail,
        0.05,
        pal::WOOD,
    );
    b.rod_in(
        &Mat4::IDENTITY,
        foot + rail,
        top + rail * 0.6,
        0.03,
        pal::ROPE,
    );
}

/// A gangplank with no water to float a ship: a boarding stage on stubby posts, a mooring
/// post with a coil of rope, waiting for the next ship in.
pub(crate) fn draw_landing(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    let turn = s.int(0, 3) as f32 * FRAC_PI_2 + s.range(-0.08, 0.08);
    let m = Mat4::from_translation(p) * Mat4::from_rotation_y(turn);
    for (x, z) in [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
        b.cube_in(&m, vec3(x, 0.08, z), vec3(0.12, 0.16, 0.12), pal::HULL_TAR);
    }
    for k in 0..4 {
        let z = -0.3 + k as f32 * 0.2;
        b.cube_in(&m, vec3(0.0, 0.18, z), vec3(0.8, 0.05, 0.18), pal::WOOD);
    }
    // The mooring post and its coil of rope.
    b.frame = m * Mat4::from_translation(vec3(0.42, 0.0, 0.38));
    b.cylinder_sides(Vec3::ZERO, 0.11, 0.09, 0.7, pal::HULL_TAR, 6);
    b.cylinder_sides(vec3(0.0, 0.7, 0.0), 0.13, 0.0, 0.08, pal::HULL_TAR, 6);
    b.frame = m * Mat4::from_translation(vec3(-0.2, 0.2, 0.2));
    b.cylinder_sides(Vec3::ZERO, 0.2, 0.2, 0.07, pal::ROPE, 7);
    b.cylinder_sides(vec3(0.0, 0.07, 0.0), 0.15, 0.15, 0.06, pal::ROPE, 7);
    b.frame = Mat4::IDENTITY;
    b.rod_in(
        &m,
        vec3(-0.05, 0.27, 0.2),
        vec3(0.4, 0.5, 0.36),
        0.04,
        pal::ROPE,
    );
}

/// A glider on its launch platform: a timber deck on braced legs with a ladder, and the
/// glider on two trestles, nose out over the edge.
pub(crate) fn draw_glider(b: &mut LitBatch, p: Vec3) {
    let mut s = Seeded::at(p);
    let turn = s.int(0, 3) as f32 * FRAC_PI_2 + s.range(-0.1, 0.1);
    let m = Mat4::from_translation(p) * Mat4::from_rotation_y(turn);
    const H: f32 = 1.0;
    // The platform.
    for (x, z) in [(-0.55, -0.55), (0.55, -0.55), (-0.55, 0.55), (0.55, 0.55)] {
        b.cube_in(&m, vec3(x, H * 0.5, z), vec3(0.14, H, 0.14), pal::WOOD);
    }
    for z in [-0.55_f32, 0.55] {
        b.rod_in(
            &m,
            vec3(-0.55, 0.1, z),
            vec3(0.55, H - 0.1, z),
            0.06,
            pal::GLIDER_RIB,
        );
    }
    for x in [-0.55_f32, 0.55] {
        b.rod_in(
            &m,
            vec3(x, 0.1, 0.55),
            vec3(x, H - 0.1, -0.55),
            0.06,
            pal::GLIDER_RIB,
        );
    }
    b.cube_in(
        &m,
        vec3(0.0, H + 0.04, 0.0),
        vec3(1.3, 0.08, 1.3),
        pal::PLOT_BOARD,
    );
    for k in 0..4 {
        let x = -0.48 + k as f32 * 0.32;
        b.cube_in(
            &m,
            vec3(x, H + 0.085, 0.0),
            vec3(0.025, 0.01, 1.28),
            pal::DECK_SEAM,
        );
    }
    // A ladder up the back.
    for z in [-0.18_f32, 0.18] {
        b.rod_in(
            &m,
            vec3(-0.68, 0.0, z),
            vec3(-0.62, H + 0.1, z),
            0.05,
            pal::WOOD,
        );
    }
    for k in 0..4 {
        let y = 0.2 + k as f32 * 0.22;
        b.cube_in(&m, vec3(-0.655, y, 0.0), vec3(0.05, 0.04, 0.36), pal::WOOD);
    }

    // The glider, nose along +x, on two trestles.
    let g = m * Mat4::from_translation(vec3(0.15, H + 0.08, 0.0));
    for x in [-0.4_f32, 0.35] {
        b.cube_in(
            &g,
            vec3(x, 0.12, 0.0),
            vec3(0.08, 0.24, 0.4),
            pal::GLIDER_RIB,
        );
    }
    let body_y = 0.33;
    b.cube_in(&g, vec3(0.0, body_y, 0.0), vec3(1.7, 0.18, 0.2), pal::WOOD);
    b.cube_in(
        &g,
        vec3(0.9, body_y, 0.0),
        vec3(0.22, 0.2, 0.22),
        pal::GLIDER_TRIM,
    );
    // The seat: a sling of canvas under the wing.
    b.cube_in(
        &g,
        vec3(0.25, body_y + 0.1, 0.0),
        vec3(0.4, 0.06, 0.28),
        pal::GLIDER_WING,
    );
    // The wing: a flat middle and two tips bent up a little, ribbed on top.
    let wing_y = body_y + 0.35;
    b.cube_in(
        &g,
        vec3(0.2, wing_y - 0.18, 0.0),
        vec3(0.08, 0.36, 0.08),
        pal::WOOD,
    );
    let chord = 0.75;
    let mid = 1.0;
    let tip_len = 1.1;
    b.cube_in(
        &g,
        vec3(0.2, wing_y, 0.0),
        vec3(chord, 0.05, mid),
        pal::GLIDER_WING,
    );
    // The leading-edge spar, darker, the length of the wing.
    b.cube_in(
        &g,
        vec3(0.2 + chord * 0.5, wing_y, 0.0),
        vec3(0.07, 0.08, mid),
        pal::GLIDER_RIB,
    );
    for z in [-1.0_f32, 1.0] {
        // Each tip bends up a little and sweeps back, narrowing as it goes, in two panels.
        let bend = g
            * Mat4::from_translation(vec3(0.2 + chord * 0.5, wing_y, z * mid * 0.5))
            * Mat4::from_rotation_x(z * 0.14)
            * Mat4::from_rotation_y(z * 0.2);
        for (k, (from, to, c)) in [(0.0, 0.6, 0.72), (0.6, tip_len, 0.56)]
            .into_iter()
            .enumerate()
        {
            let at = vec3(-c * 0.5, 0.0, z * (from + to) * 0.5);
            let col = if k == 1 {
                pal::GLIDER_TRIM
            } else {
                pal::GLIDER_WING
            };
            b.cube_in(&bend, at, vec3(c, 0.05, to - from), col);
        }
        b.cube_in(
            &bend,
            vec3(-0.035, 0.0, z * tip_len * 0.5),
            vec3(0.07, 0.08, tip_len),
            pal::GLIDER_RIB,
        );
        // One rib where the canvas meets the painted tip.
        b.cube_in(
            &bend,
            vec3(-0.36, 0.035, z * 0.6),
            vec3(0.68, 0.025, 0.04),
            pal::GLIDER_RIB,
        );
    }
    // The keel rib down the middle of the wing.
    b.cube_in(
        &g,
        vec3(0.2, wing_y + 0.035, 0.0),
        vec3(chord, 0.025, 0.04),
        pal::GLIDER_RIB,
    );
    // Bracing wires from the keel to the wing.
    for z in [-1.0_f32, 1.0] {
        b.rod_in(
            &g,
            vec3(0.2, body_y, 0.0),
            vec3(0.2, wing_y, z * 0.9),
            0.02,
            pal::ROPE,
        );
    }
    // The tail: a tailplane and a painted fin.
    b.cube_in(&g, vec3(-1.0, body_y, 0.0), vec3(0.4, 0.1, 0.12), pal::WOOD);
    b.cube_in(
        &g,
        vec3(-1.05, body_y + 0.06, 0.0),
        vec3(0.35, 0.04, 0.85),
        pal::GLIDER_WING,
    );
    b.cube_in(
        &g,
        vec3(-1.1, body_y + 0.24, 0.0),
        vec3(0.3, 0.36, 0.04),
        pal::GLIDER_TRIM,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use driftmoor_core::moorings::CUTTER_HALF_LENGTH;
    use driftmoor_core::stalls::Side;

    fn ship(berth: Berth) -> LitBatch {
        let mut b = LitBatch::new();
        draw_ship(&mut b, berth, vec3(10.5, 0.0, 20.5));
        b
    }

    /// Where the batch's shapes reach, in world x and z.
    fn reach(b: &LitBatch) -> (Vec2, Vec2) {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for (tri, _) in b.triangles() {
            for p in tri {
                lo = lo.min(p.xz());
                hi = hi.max(p.xz());
            }
        }
        (lo, hi)
    }

    #[test]
    fn a_ship_lies_on_its_berths_side_of_the_quay_and_a_cutter_is_smaller() {
        for (side, dir) in [
            (Side::North, vec2(0.0, -1.0)),
            (Side::East, vec2(1.0, 0.0)),
            (Side::South, vec2(0.0, 1.0)),
            (Side::West, vec2(-1.0, 0.0)),
        ] {
            let berth = Berth {
                side,
                gap: 1,
                slide: 0,
                half_length: SHIP_HALF_LENGTH,
            };
            let (lo, hi) = reach(&ship(berth));
            let mid = (lo + hi) * 0.5 - vec2(10.5, 20.5);
            // Its middle is well out on that side; only the ramp's foot is on the quay.
            assert!(mid.dot(dir) > 1.0, "{side:?}: middle {mid}");
            let span = hi - lo;
            let (length, beam) = if dir.x == 0.0 {
                (span.x, span.y)
            } else {
                (span.y, span.x)
            };
            assert!(length > beam * 1.5, "{side:?}: {length} x {beam}");
        }
        let big = ship(Berth {
            side: Side::North,
            gap: 0,
            slide: 0,
            half_length: SHIP_HALF_LENGTH,
        });
        let small = ship(Berth {
            side: Side::North,
            gap: 0,
            slide: 0,
            half_length: CUTTER_HALF_LENGTH,
        });
        let (bl, bh) = reach(&big);
        let (sl, sh) = reach(&small);
        assert!((bh - bl).x > (sh - sl).x + 1.0);
        assert!(big.faces() > small.faces());
    }

    #[test]
    fn the_hull_stays_inside_the_water_the_berth_found() {
        // The berth checks BEAM x (2 * half + 1) tiles; the drawn hull, bowsprit and all,
        // stays within half a tile of them.
        let berth = Berth {
            side: Side::South,
            gap: 2,
            slide: 1,
            half_length: SHIP_HALF_LENGTH,
        };
        let b = ship(berth);
        let plank = driftmoor_core::types::TilePos::new(10, 20);
        let tiles: Vec<_> = berth.hull_tiles(plank).collect();
        let tx = (
            tiles.iter().map(|t| t.x).min().unwrap(),
            tiles.iter().map(|t| t.x).max().unwrap(),
        );
        let (lo, hi) = reach(&b);
        assert!(
            lo.x >= tx.0 as f32 - 0.5 && hi.x <= tx.1 as f32 + 1.5,
            "{lo} {hi} {tx:?}"
        );
        // The far side of the hull stays off the last row of water.
        assert!(hi.y <= (plank.y + berth.gap + BEAM) as f32 + 1.0);
    }

    #[test]
    fn landings_and_gliders_have_models() {
        let mut b = LitBatch::new();
        draw_landing(&mut b, Vec3::ZERO);
        assert!(b.faces() > 30);
        let mut b = LitBatch::new();
        draw_glider(&mut b, Vec3::ZERO);
        assert!(b.faces() > 100);
        // The wing is far wider than the platform.
        let (lo, hi) = reach(&b);
        assert!((hi - lo).max_element() > 2.5);
    }
}
