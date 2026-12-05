//! Wells and fountains: chunky flat-shaded stone with a little moving water.
//!
//! Each model is built from a handful of shaded blocks and n-sided prisms. The shape is
//! varied per place from a hash of its position (stone, roof, which way it faces), so two
//! wells never look like copies, and nothing changes from frame to frame but the water.

use crate::world::Basin;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Same light as the item models, so the props sit with them.
const LIGHT: Vec3 = Vec3::new(0.45, 0.85, 0.3);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Stone sets: (block, coping).
const STONES: [[Color; 2]; 3] = [
    // Grey field stone.
    [rgb(128, 126, 120), rgb(160, 157, 148)],
    // Warm sandstone.
    [rgb(176, 150, 112), rgb(204, 182, 140)],
    // Old mossy granite.
    [rgb(112, 118, 108), rgb(142, 150, 132)],
];
const ROOFS: [Color; 3] = [rgb(122, 72, 46), rgb(88, 92, 80), rgb(140, 96, 52)];
const WOOD: Color = rgb(112, 80, 48);
const WOOD_DARK: Color = rgb(78, 54, 32);
const ROPE: Color = rgb(170, 150, 104);
const IRON: Color = rgb(70, 72, 78);
const WATER: Color = rgb(58, 112, 168);
const WATER_DEEP: Color = rgb(22, 34, 52);
const SPRAY: Color = Color::new(0.72, 0.86, 1.0, 0.7);

/// A small hash of a place, for picking its look.
fn seed(p: Vec3) -> u32 {
    let (x, z) = (p.x.floor() as i32 as u32, p.z.floor() as i32 as u32);
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ z.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// A flat-shaded mesh in the making.
struct Solid {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl Solid {
    fn new() -> Self {
        Solid {
            v: Vec::new(),
            i: Vec::new(),
        }
    }

    fn quad(&mut self, q: [Vec3; 4], col: Color) {
        let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
        let b = 0.55 + 0.45 * n.dot(LIGHT.normalize()).max(0.0);
        let rgba = [
            (col.r * b * 255.0) as u8,
            (col.g * b * 255.0) as u8,
            (col.b * b * 255.0) as u8,
            (col.a * 255.0) as u8,
        ];
        let start = self.v.len() as u16;
        for p in q {
            self.v.push(Vertex {
                position: p,
                uv: Vec2::ZERO,
                color: rgba,
                normal: n.extend(0.0),
            });
        }
        self.i
            .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    }

    /// A box centred on `c`, turned `yaw` about the vertical.
    fn block(&mut self, c: Vec3, size: Vec3, yaw: f32, col: Color) {
        self.block_rot(c, size, Quat::from_rotation_y(yaw), col);
    }

    /// A box centred on `c`, turned by `r`. No bottom face: nothing is seen from below.
    fn block_rot(&mut self, c: Vec3, size: Vec3, r: Quat, col: Color) {
        let h = size * 0.5;
        let k = |x: f32, y: f32, z: f32| c + r * vec3(x * h.x, y * h.y, z * h.z);
        let faces = [
            [
                k(-1., 1., -1.),
                k(-1., 1., 1.),
                k(1., 1., 1.),
                k(1., 1., -1.),
            ],
            [
                k(1., -1., -1.),
                k(1., 1., -1.),
                k(1., 1., 1.),
                k(1., -1., 1.),
            ],
            [
                k(-1., -1., -1.),
                k(-1., -1., 1.),
                k(-1., 1., 1.),
                k(-1., 1., -1.),
            ],
            [
                k(-1., -1., 1.),
                k(1., -1., 1.),
                k(1., 1., 1.),
                k(-1., 1., 1.),
            ],
            [
                k(-1., -1., -1.),
                k(-1., 1., -1.),
                k(1., 1., -1.),
                k(1., -1., -1.),
            ],
        ];
        for f in faces {
            self.quad(f, col);
        }
    }

    /// An n-sided prism (or frustum) standing on `base`, with a flat top.
    fn prism(&mut self, base: Vec3, r_bot: f32, r_top: f32, h: f32, sides: usize, col: Color) {
        let at = |r: f32, y: f32, k: usize| {
            let a = (k as f32 + 0.5) / sides as f32 * TAU;
            base + vec3(a.cos() * r, y, a.sin() * r)
        };
        for k in 0..sides {
            self.quad(
                [
                    at(r_bot, 0.0, k),
                    at(r_top, h, k),
                    at(r_top, h, k + 1),
                    at(r_bot, 0.0, k + 1),
                ],
                col,
            );
        }
        let top = base + vec3(0.0, h, 0.0);
        for k in 0..sides {
            let (a, b) = (at(r_top, h, k), at(r_top, h, k + 1));
            self.quad([top, b, a, a], col);
        }
    }

    fn draw(self) {
        if !self.i.is_empty() {
            draw_mesh(&Mesh {
                vertices: self.v,
                indices: self.i,
                texture: None,
            });
        }
    }
}

/// A well: a ring of fitted stones with coping on top, dark water far down, and a little
/// pitched roof on two posts with a winch, a rope and a bucket.
pub(crate) fn draw_well(p: Vec3) {
    let s = seed(p);
    let [stone, coping] = STONES[(s % 3) as usize];
    let roof = ROOFS[((s >> 3) % 3) as usize];
    // Which way the winch runs, and a slight turn of the stone courses.
    let yaw = if s & 0x40 != 0 { FRAC_PI_2 } else { 0.0 };
    let twist = ((s >> 8) % 8) as f32 * 0.05;
    let mut m = Solid::new();

    // The ring: eight stones in two courses, the top one offset by half a stone.
    const SIDES: usize = 8;
    for course in 0..2 {
        let y = 0.12 + course as f32 * 0.22;
        for k in 0..SIDES {
            let a = (k as f32 + course as f32 * 0.5) / SIDES as f32 * TAU + twist;
            let shade = if (k + course) % 2 == 0 { 1.0 } else { 0.9 };
            let col = Color::new(stone.r * shade, stone.g * shade, stone.b * shade, 1.0);
            m.block(
                p + vec3(a.cos() * 0.37, y, a.sin() * 0.37),
                vec3(0.17, 0.22, 0.31),
                -a,
                col,
            );
        }
    }
    // Coping stones, a touch wider than the wall.
    for k in 0..SIDES {
        let a = (k as f32 + 0.5) / SIDES as f32 * TAU + twist;
        m.block(
            p + vec3(a.cos() * 0.38, 0.49, a.sin() * 0.38),
            vec3(0.22, 0.07, 0.33),
            -a,
            coping,
        );
    }
    // The water, far down the shaft.
    m.prism(p, 0.3, 0.3, 0.22, SIDES, WATER_DEEP);

    // Posts, roof and winch, turned to `yaw`.
    let r = Quat::from_rotation_y(yaw);
    let at = |v: Vec3| p + r * v;
    for x in [-0.42, 0.42] {
        m.block(at(vec3(x, 0.72, 0.0)), vec3(0.09, 1.44, 0.09), yaw, WOOD);
    }
    m.block(
        at(vec3(0.0, 1.0, 0.0)),
        vec3(0.86, 0.07, 0.07),
        yaw,
        WOOD_DARK,
    );
    // The crank on one end of the axle.
    m.block(at(vec3(0.5, 1.0, 0.0)), vec3(0.06, 0.05, 0.05), yaw, IRON);
    m.block(at(vec3(0.54, 0.92, 0.0)), vec3(0.04, 0.18, 0.04), yaw, IRON);
    m.block(
        at(vec3(0.58, 0.84, 0.0)),
        vec3(0.08, 0.04, 0.04),
        yaw,
        WOOD_DARK,
    );
    // Rope wound on the axle, then down to the bucket.
    m.block(at(vec3(-0.05, 1.0, 0.0)), vec3(0.2, 0.1, 0.1), yaw, ROPE);
    let bucket_y = if s & 0x80 != 0 { 0.68 } else { 0.56 };
    m.block(
        at(vec3(-0.05, (1.0 + bucket_y) / 2.0, 0.0)),
        vec3(0.025, 1.0 - bucket_y, 0.025),
        yaw,
        ROPE,
    );
    m.prism(
        at(vec3(-0.05, bucket_y - 0.14, 0.0)),
        0.08,
        0.1,
        0.14,
        6,
        WOOD,
    );
    // Two roof boards meeting at a ridge along the axle.
    for side in [-1.0f32, 1.0] {
        let tilt = Quat::from_rotation_x(side * 0.62);
        let c = at(vec3(0.0, 1.5, side * 0.2));
        m.block_rot(c, vec3(1.12, 0.06, 0.52), r * tilt, roof);
    }
    m.block(
        at(vec3(0.0, 1.66, 0.0)),
        vec3(1.16, 0.06, 0.06),
        yaw,
        WOOD_DARK,
    );
    m.draw();
}

/// One tile of a fountain basin: its share of the rim, the water, and (on the north-west
/// tile) the centrepiece for the whole basin.
pub(crate) fn draw_fountain(b: Basin, p: Vec3) {
    // The basin's north-west tile seeds the look, so all its tiles agree.
    let origin = p - vec3(b.dx as f32, 0.0, b.dy as f32);
    let s = seed(origin);
    let [stone, coping] = STONES[(s % 3) as usize];
    let mut m = Solid::new();

    // The water's surface across the whole tile; the rim hides its edges.
    const WATER_Y: f32 = 0.3;
    let w = |x: f32, z: f32| p + vec3(x, WATER_Y, z);
    m.quad(
        [w(-0.5, -0.5), w(-0.5, 0.5), w(0.5, 0.5), w(0.5, -0.5)],
        WATER,
    );

    // The rim on every edge that is the basin's edge: a low wall with coping on top.
    const RIM: f32 = 0.2;
    const RIM_H: f32 = 0.42;
    let (west, east) = (b.dx == 0, b.dx + 1 == b.w);
    let (north, south) = (b.dy == 0, b.dy + 1 == b.h);
    for (on, dir) in [
        (west, -Vec3::X),
        (east, Vec3::X),
        (north, -Vec3::Z),
        (south, Vec3::Z),
    ] {
        if !on {
            continue;
        }
        let along = if dir.x != 0.0 { Vec3::Z } else { Vec3::X };
        let c = p + dir * (0.5 - RIM / 2.0);
        let len = along * 1.0 + dir.abs() * RIM;
        m.block(
            c + vec3(0.0, RIM_H / 2.0, 0.0),
            len + Vec3::Y * RIM_H,
            0.0,
            stone,
        );
        let cap = along * 1.0 + dir.abs() * (RIM + 0.08);
        m.block(
            c + dir * 0.03 + vec3(0.0, RIM_H + 0.035, 0.0),
            cap + Vec3::Y * 0.07,
            0.0,
            coping,
        );
    }
    // A squat post on each outer corner.
    let corners = [
        (west && north, -1.0, -1.0),
        (east && north, 1.0, -1.0),
        (west && south, -1.0, 1.0),
        (east && south, 1.0, 1.0),
    ];
    for (_, cx, cz) in corners.into_iter().filter(|c| c.0) {
        let c = p + vec3(cx * (0.5 - RIM / 2.0), 0.0, cz * (0.5 - RIM / 2.0));
        m.block(
            c + vec3(0.0, 0.3, 0.0),
            vec3(RIM + 0.1, 0.6, RIM + 0.1),
            0.0,
            stone,
        );
        m.prism(c + vec3(0.0, 0.6, 0.0), 0.12, 0.02, 0.12, 4, coping);
    }

    let mut spray = Solid::new();
    if b.dx == 0 && b.dy == 0 {
        let centre = origin + vec3((b.w as f32 - 1.0) / 2.0, 0.0, (b.h as f32 - 1.0) / 2.0);
        centrepiece(
            &mut m,
            &mut spray,
            centre,
            b.w.min(b.h) as f32,
            s,
            [stone, coping],
        );
    }
    m.draw();
    spray.draw();
}

/// A tiered stone spout in the middle of the basin, with water spilling from the bowl.
fn centrepiece(
    m: &mut Solid,
    spray: &mut Solid,
    c: Vec3,
    size: f32,
    s: u32,
    [stone, coping]: [Color; 2],
) {
    let k = 0.55 + 0.25 * size.min(2.0);
    let sides = if s & 0x100 != 0 { 6 } else { 8 };
    m.prism(c, 0.34 * k, 0.3 * k, 0.4, sides, stone);
    m.prism(
        c + vec3(0.0, 0.4, 0.0),
        0.12 * k,
        0.1 * k,
        0.55,
        sides,
        coping,
    );
    let bowl_y = 0.95;
    m.prism(
        c + vec3(0.0, bowl_y, 0.0),
        0.14 * k,
        0.5 * k,
        0.16,
        sides,
        stone,
    );
    m.prism(
        c + vec3(0.0, bowl_y + 0.1, 0.0),
        0.44 * k,
        0.44 * k,
        0.07,
        sides,
        WATER,
    );
    // Some fountains get a second, smaller tier.
    let top = if s & 0x200 != 0 {
        m.prism(
            c + vec3(0.0, bowl_y + 0.16, 0.0),
            0.07 * k,
            0.06 * k,
            0.3,
            sides,
            coping,
        );
        m.prism(
            c + vec3(0.0, bowl_y + 0.46, 0.0),
            0.08 * k,
            0.24 * k,
            0.1,
            sides,
            stone,
        );
        bowl_y + 0.56
    } else {
        bowl_y + 0.16
    };
    m.prism(c + vec3(0.0, top, 0.0), 0.06 * k, 0.0, 0.18, 4, coping);

    // Spill from the bowl's lip into the basin; the sheets swell and thin a little.
    let t = get_time() as f32 + (s % 97) as f32;
    for i in 0..sides {
        let a = (i as f32 + 0.5) / sides as f32 * TAU;
        let r = 0.5 * k;
        let fall = bowl_y + 0.1 - 0.3;
        let w = 0.05 + 0.015 * (t * 3.1 + i as f32 * 1.7).sin();
        let at = c + vec3(a.cos() * r, 0.3 + fall / 2.0, a.sin() * r);
        spray.block(at, vec3(w, fall, w), -a, SPRAY);
    }
    // A jet from the top.
    let jet = 0.22 + 0.04 * (t * 4.3).sin();
    spray.block(
        c + vec3(0.0, top + 0.18 + jet / 2.0, 0.0),
        vec3(0.05, jet, 0.05),
        0.0,
        SPRAY,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_are_fixed_per_place_and_vary_between_places() {
        let a = vec3(810.5, 0.0, 629.5);
        assert_eq!(seed(a), seed(a));
        let looks: std::collections::HashSet<u32> = (0..12)
            .map(|i| seed(vec3(800.5 + i as f32 * 7.0, 0.0, 600.5)) % 3)
            .collect();
        assert!(looks.len() > 1, "different wells pick different stone");
    }
}
