//! A tiny flat-shaded mesh builder for chunky props (wells, fountains, stalls): shaded
//! blocks and n-sided prisms gathered into one mesh, lit from a fixed direction so the
//! props sit with the item models.

use macroquad::prelude::*;
use std::f32::consts::TAU;

/// Same light as the item models, so the props sit with them.
const LIGHT: Vec3 = Vec3::new(0.45, 0.85, 0.3);

pub(crate) const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// A small hash of a place, for picking its look.
pub(crate) fn seed(p: Vec3) -> u32 {
    let (x, z) = (p.x.floor() as i32 as u32, p.z.floor() as i32 as u32);
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ z.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// A flat-shaded mesh in the making.
pub(crate) struct Solid {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl Solid {
    pub(crate) fn new() -> Self {
        Solid {
            v: Vec::new(),
            i: Vec::new(),
        }
    }

    pub(crate) fn quad(&mut self, q: [Vec3; 4], col: Color) {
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
    pub(crate) fn block(&mut self, c: Vec3, size: Vec3, yaw: f32, col: Color) {
        self.block_rot(c, size, Quat::from_rotation_y(yaw), col);
    }

    /// A box centred on `c`, turned by `r`. No bottom face: nothing is seen from below.
    pub(crate) fn block_rot(&mut self, c: Vec3, size: Vec3, r: Quat, col: Color) {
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
    pub(crate) fn prism(
        &mut self,
        base: Vec3,
        r_bot: f32,
        r_top: f32,
        h: f32,
        sides: usize,
        col: Color,
    ) {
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

    pub(crate) fn draw(self) {
        if !self.i.is_empty() {
            draw_mesh(&Mesh {
                vertices: self.v,
                indices: self.i,
                texture: None,
            });
        }
    }
}
