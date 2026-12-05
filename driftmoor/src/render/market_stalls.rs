//! Market stalls: a plank counter on four posts under a striped cloth awning, with the
//! stall's wares laid out on top.
//!
//! The counter faces the open, paved side (`stalls::front`). The awning colours, stripe
//! count and the odd crate or barrel beside it come from a hash of the place, so a row of
//! stalls never reads as one model pasted down.

use super::prop_mesh::{rgb, seed, Solid};
use crate::world::{ObjectKind, Wares};
use driftmoor_core::stalls::Side;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const WOOD: Color = rgb(122, 86, 52);
const WOOD_DARK: Color = rgb(84, 58, 36);
const BOARD: Color = rgb(164, 124, 80);
const CREAM: Color = rgb(226, 212, 176);
/// Awning stripe colours that go with cream.
const CLOTHS: [Color; 5] = [
    rgb(164, 52, 44),
    rgb(72, 116, 70),
    rgb(58, 84, 138),
    rgb(194, 142, 50),
    rgb(120, 72, 52),
];
const SILK_CLOTH: Color = rgb(124, 58, 138);
const WICKER: Color = rgb(170, 132, 74);
const STRAW: Color = rgb(200, 182, 118);
const HESSIAN: Color = rgb(150, 124, 86);
const CLAY: Color = rgb(176, 96, 58);
const CLAY_PALE: Color = rgb(206, 170, 120);

/// The wares a stall object shows, if it is a stall.
pub(crate) fn wares_of(kind: ObjectKind) -> Option<Wares> {
    match kind {
        ObjectKind::SilkStall => Some(Wares::Silk),
        ObjectKind::MarketStall(w) => Some(w),
        _ => None,
    }
}

/// The turn that brings the model's front (+z) round to `side`.
fn yaw_for(side: Side) -> f32 {
    match side {
        Side::South => 0.0,
        Side::East => FRAC_PI_2,
        Side::North => PI,
        Side::West => -FRAC_PI_2,
    }
}

/// A stall on the tile at `p`. `stocked` is false while a robbed stall waits to restock:
/// the counter stands empty.
pub(crate) fn draw_stall(wares: Wares, front: Side, stocked: bool, p: Vec3) {
    let s = seed(p);
    let yaw = yaw_for(front);
    let r = Quat::from_rotation_y(yaw);
    let at = |v: Vec3| p + r * v;
    let mut m = Solid::new();

    // The counter: a plank box with a lighter top board and the planks picked out.
    const TOP: f32 = 0.66;
    m.block(at(vec3(0.0, 0.32, 0.16)), vec3(0.94, 0.64, 0.46), yaw, WOOD);
    m.block(at(vec3(0.0, TOP, 0.18)), vec3(1.02, 0.05, 0.54), yaw, BOARD);
    for x in [-0.24, 0.0, 0.24] {
        m.block(
            at(vec3(x, 0.32, 0.395)),
            vec3(0.025, 0.6, 0.02),
            yaw,
            WOOD_DARK,
        );
    }
    // A low bench behind, where the trader keeps the spare stock.
    m.block(
        at(vec3(0.0, 0.18, -0.3)),
        vec3(0.8, 0.36, 0.26),
        yaw,
        WOOD_DARK,
    );

    // Posts: taller at the back so the awning sheds rain to the front.
    let (front_h, back_h) = (1.22, 1.52);
    for x in [-0.46, 0.46] {
        m.block(
            at(vec3(x, front_h / 2.0, 0.42)),
            vec3(0.07, front_h, 0.07),
            yaw,
            WOOD,
        );
        m.block(
            at(vec3(x, back_h / 2.0, -0.42)),
            vec3(0.07, back_h, 0.07),
            yaw,
            WOOD,
        );
    }
    // A beam along the front for hanging things off.
    m.block(
        at(vec3(0.0, front_h - 0.03, 0.42)),
        vec3(0.98, 0.06, 0.06),
        yaw,
        WOOD_DARK,
    );

    // The awning: cream and a colour in stripes running front to back, overhanging the
    // counter, with a hanging valance of alternating flaps along the front edge.
    let cloth = if wares == Wares::Silk {
        SILK_CLOTH
    } else {
        CLOTHS[(s % CLOTHS.len() as u32) as usize]
    };
    let stripes = if s & 0x10 != 0 { 5 } else { 6 };
    let (z0, y0) = (-0.5, back_h + 0.04);
    let (z1, y1) = (0.6, front_h + 0.04 - 0.08);
    let tilt = Quat::from_rotation_x(((y0 - y1) / (z1 - z0)).atan());
    let len = ((z1 - z0).powi(2) + (y0 - y1).powi(2)).sqrt();
    let width = 1.14;
    let sw = width / stripes as f32;
    for i in 0..stripes {
        let x = -width / 2.0 + sw * (i as f32 + 0.5);
        let col = if i % 2 == 0 { cloth } else { CREAM };
        let c = at(vec3(x, (y0 + y1) / 2.0, (z0 + z1) / 2.0));
        m.block_rot(c, vec3(sw, 0.04, len), r * tilt, col);
        let drop = if i % 2 == 0 { 0.17 } else { 0.13 };
        m.block(
            at(vec3(x, y1 - drop / 2.0, z1 + 0.01)),
            vec3(sw * 0.92, drop, 0.02),
            yaw,
            col,
        );
    }

    if stocked {
        wares_on_top(&mut m, wares, s, TOP + 0.025, &at, yaw);
    }

    // Now and then a crate or a barrel stands at one end.
    let side = if s & 0x20 != 0 { 1.0 } else { -1.0 };
    match (s >> 6) % 3 {
        0 => m.prism(at(vec3(side * 0.56, 0.0, -0.1)), 0.13, 0.14, 0.4, 8, WOOD),
        1 => m.block(
            at(vec3(side * 0.6, 0.15, -0.05)),
            vec3(0.28, 0.3, 0.3),
            yaw + 0.2 * side,
            BOARD,
        ),
        _ => {}
    }
    m.draw();
}

/// The goods for each kind of stall, laid on the counter top at height `y`.
fn wares_on_top(m: &mut Solid, wares: Wares, s: u32, y: f32, at: &dyn Fn(Vec3) -> Vec3, yaw: f32) {
    // A little give in where things sit, fixed per stall.
    let j = |k: u32| (((s >> k) & 7) as f32 - 3.5) * 0.012;
    match wares {
        Wares::Silk => {
            let bolts = [rgb(160, 70, 170), rgb(60, 140, 150), rgb(212, 172, 64)];
            for (i, col) in bolts.into_iter().enumerate() {
                let x = -0.3 + i as f32 * 0.3 + j(i as u32 * 3);
                m.block(
                    at(vec3(x, y + 0.05, 0.12)),
                    vec3(0.24, 0.1, 0.13),
                    yaw + 0.1,
                    col,
                );
            }
            m.block(
                at(vec3(0.0, y + 0.15, 0.08)),
                vec3(0.26, 0.09, 0.12),
                yaw - 0.15,
                bolts[0],
            );
            // A length of silk draped over the front.
            m.block(
                at(vec3(0.2, y - 0.16, 0.42)),
                vec3(0.2, 0.34, 0.015),
                yaw,
                bolts[1],
            );
        }
        Wares::Bread => {
            m.prism(at(vec3(-0.2, y, 0.16)), 0.15, 0.19, 0.08, 7, WICKER);
            for (dx, dz) in [(-0.26, 0.12), (-0.15, 0.2), (-0.2, 0.08)] {
                m.prism(
                    at(vec3(dx, y + 0.07, dz)),
                    0.07,
                    0.04,
                    0.07,
                    6,
                    rgb(196, 140, 66),
                );
            }
            for (i, dz) in [0.08, 0.24].into_iter().enumerate() {
                m.block(
                    at(vec3(0.24 + j(i as u32 * 4), y + 0.035, dz)),
                    vec3(0.3, 0.07, 0.08),
                    yaw + 0.15 - i as f32 * 0.3,
                    rgb(180, 120, 56),
                );
            }
        }
        Wares::Fruit => {
            let fruit = [rgb(186, 44, 36), rgb(120, 168, 58), rgb(222, 190, 60)];
            for (c, cx) in [-0.24f32, 0.2].into_iter().enumerate() {
                m.block(
                    at(vec3(cx, y + 0.05, 0.17)),
                    vec3(0.36, 0.1, 0.3),
                    yaw,
                    WOOD_DARK,
                );
                let col = fruit[(c + (s as usize >> 9)) % 3];
                for k in 0..6 {
                    let (fx, fz) = ((k % 3) as f32 * 0.1 - 0.1, (k / 3) as f32 * 0.12 - 0.06);
                    m.prism(
                        at(vec3(cx + fx, y + 0.1, 0.17 + fz)),
                        0.05,
                        0.035,
                        0.06,
                        5,
                        col,
                    );
                }
            }
            // A third crate on the ground in front.
            let col = fruit[(s as usize >> 11) % 3];
            m.block(
                at(vec3(-0.25, 0.1, 0.62)),
                vec3(0.34, 0.2, 0.26),
                yaw + 0.12,
                WOOD,
            );
            for k in 0..3 {
                m.prism(
                    at(vec3(-0.35 + k as f32 * 0.1, 0.2, 0.62)),
                    0.05,
                    0.035,
                    0.06,
                    5,
                    col,
                );
            }
        }
        Wares::Fish => {
            m.block(
                at(vec3(0.0, y + 0.015, 0.17)),
                vec3(0.8, 0.03, 0.36),
                yaw,
                STRAW,
            );
            for k in 0..5 {
                let x = -0.3 + k as f32 * 0.15;
                let col = if k % 2 == 0 {
                    rgb(150, 164, 176)
                } else {
                    rgb(120, 132, 120)
                };
                m.block(
                    at(vec3(x, y + 0.05, 0.17 + j(k * 3))),
                    vec3(0.06, 0.04, 0.26),
                    yaw + 0.25 * (k as f32 - 2.0) / 2.0,
                    col,
                );
            }
            // Two fish hung from the front beam.
            for x in [-0.3, 0.32] {
                m.block(
                    at(vec3(x, 0.98, 0.42)),
                    vec3(0.01, 0.14, 0.01),
                    yaw,
                    WOOD_DARK,
                );
                m.block(
                    at(vec3(x, 0.82, 0.42)),
                    vec3(0.06, 0.2, 0.035),
                    yaw,
                    rgb(150, 164, 176),
                );
            }
        }
        Wares::Pottery => {
            for (i, x) in [-0.3f32, -0.08, 0.16].into_iter().enumerate() {
                let col = if i == 1 { CLAY_PALE } else { CLAY };
                m.prism(at(vec3(x, y, 0.18)), 0.07, 0.09, 0.1, 7, col);
                m.prism(at(vec3(x, y + 0.1, 0.18)), 0.09, 0.04, 0.06, 7, col);
                m.prism(at(vec3(x, y + 0.16, 0.18)), 0.035, 0.045, 0.05, 7, col);
            }
            m.prism(at(vec3(0.34, y, 0.2)), 0.05, 0.11, 0.05, 8, CLAY_PALE);
            // A big crock on the ground by the counter.
            m.prism(at(vec3(0.3, 0.0, 0.62)), 0.12, 0.17, 0.22, 8, CLAY);
            m.prism(at(vec3(0.3, 0.22, 0.62)), 0.17, 0.09, 0.08, 8, CLAY);
        }
        Wares::Spice => {
            let tops = [
                rgb(196, 64, 30),
                rgb(222, 170, 40),
                rgb(170, 96, 36),
                rgb(110, 120, 50),
            ];
            for (i, col) in tops.into_iter().enumerate() {
                let x = -0.33 + i as f32 * 0.22;
                let z = 0.12 + (i % 2) as f32 * 0.1;
                m.prism(at(vec3(x, y, z)), 0.08, 0.07, 0.13, 6, HESSIAN);
                m.prism(at(vec3(x, y + 0.13, z)), 0.07, 0.02, 0.04, 6, col);
            }
        }
        Wares::Furs => {
            let pelts = [rgb(120, 84, 54), rgb(150, 146, 136), rgb(206, 196, 170)];
            for (i, col) in pelts.into_iter().enumerate() {
                let x = -0.3 + i as f32 * 0.3 + j(i as u32 * 3);
                m.block(
                    at(vec3(x, y - 0.2, 0.415)),
                    vec3(0.24, 0.42, 0.02),
                    yaw,
                    col,
                );
            }
            m.block(
                at(vec3(0.0, y + 0.03, 0.15)),
                vec3(0.6, 0.06, 0.34),
                yaw + 0.08,
                pelts[0],
            );
            m.block(
                at(vec3(0.0, 0.92, 0.42)),
                vec3(0.3, 0.36, 0.02),
                yaw,
                pelts[1],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_stalls_have_wares() {
        assert_eq!(wares_of(ObjectKind::SilkStall), Some(Wares::Silk));
        assert_eq!(
            wares_of(ObjectKind::MarketStall(Wares::Fish)),
            Some(Wares::Fish)
        );
        assert_eq!(wares_of(ObjectKind::Well), None);
    }

    #[test]
    fn the_front_turns_to_face_each_side() {
        for side in [Side::North, Side::East, Side::South, Side::West] {
            let (dx, dz) = side.offset();
            let f = Quat::from_rotation_y(yaw_for(side)) * Vec3::Z;
            assert!(
                (f - vec3(dx as f32, 0.0, dz as f32)).length() < 1e-5,
                "{side:?}"
            );
        }
    }
}
