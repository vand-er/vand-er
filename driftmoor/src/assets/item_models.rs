//! A small 3D model for every item, built from shaded boxes, cylinders and spheres.
//!
//! The model is drawn for items lying on the ground, and the inventory icons are rendered
//! from the same model (model_icons.rs), so the two can't drift apart.
//!
//! `item_model` is an exhaustive match, so adding an item without a model fails to compile.

use crate::types::ItemId;
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Shape {
    Box(Vec3),
    /// Radius at the bottom, radius at the top, height (along the local Y axis).
    Cyl(f32, f32, f32),
    Sphere(f32),
}

#[derive(Clone, Copy)]
pub(super) struct Part {
    shape: Shape,
    pos: Vec3,
    rot: Quat,
    color: Color,
}

fn bx(pos: Vec3, size: Vec3, color: Color) -> Part {
    Part {
        shape: Shape::Box(size),
        pos,
        rot: Quat::IDENTITY,
        color,
    }
}
fn cyl(pos: Vec3, r_bot: f32, r_top: f32, h: f32, color: Color) -> Part {
    Part {
        shape: Shape::Cyl(r_bot, r_top, h),
        pos,
        rot: Quat::IDENTITY,
        color,
    }
}
fn ball(pos: Vec3, r: f32, color: Color) -> Part {
    Part {
        shape: Shape::Sphere(r),
        pos,
        rot: Quat::IDENTITY,
        color,
    }
}
impl Part {
    fn rot_y(mut self, a: f32) -> Self {
        self.rot = Quat::from_rotation_y(a) * self.rot;
        self
    }
    fn rot_z(mut self, a: f32) -> Self {
        self.rot = Quat::from_rotation_z(a) * self.rot;
        self
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

// Palette
const WOOD: Color = rgb(122, 82, 44);
const DARK_WOOD: Color = rgb(84, 55, 30);
const LEATHER: Color = rgb(110, 70, 38);
const GOLD: Color = rgb(222, 180, 60);
const BRONZE: Color = rgb(184, 115, 51);
const IRON: Color = rgb(140, 140, 148);
const STEEL: Color = rgb(178, 182, 190);
const COBALT: Color = rgb(64, 102, 216);
const ORICHALCUM: Color = rgb(88, 166, 115);
const STARMETAL: Color = rgb(90, 205, 228);
const PAPER: Color = rgb(236, 226, 196);
const STONE: Color = rgb(128, 124, 118);
const BONE: Color = rgb(232, 226, 205);
const GLASS: Color = Color::new(0.82, 0.92, 0.95, 1.0);
const RED_WAX: Color = rgb(170, 30, 35);

// ------------------------------------------------------------------ shape builders
// Items lie on the ground: long items run along +X, y = 0 is the floor.

fn hilt(at: f32, guard: Color, grip: Color) -> Vec<Part> {
    vec![
        bx(vec3(at, 0.03, 0.0), vec3(0.04, 0.04, 0.16), guard),
        bx(vec3(at - 0.08, 0.03, 0.0), vec3(0.12, 0.035, 0.035), grip),
        ball(vec3(at - 0.15, 0.03, 0.0), 0.028, guard),
    ]
}

fn sword(blade: Color, len: f32, width: f32) -> Vec<Part> {
    let mut v = hilt(-0.12, GOLD, LEATHER);
    v.push(bx(
        vec3(-0.1 + len / 2.0, 0.025, 0.0),
        vec3(len, 0.02, width),
        blade,
    ));
    v.push(bx(
        vec3(-0.1 + len + 0.03, 0.025, 0.0),
        vec3(0.06, 0.02, width * 0.5),
        blade,
    ));
    v
}

fn scimitar(blade: Color) -> Vec<Part> {
    let mut v = hilt(-0.14, darker(blade, 0.7), LEATHER);
    v.push(bx(vec3(0.0, 0.025, 0.0), vec3(0.24, 0.02, 0.07), blade));
    v.push(bx(vec3(0.2, 0.025, 0.035), vec3(0.2, 0.02, 0.065), blade).rot_y(-0.35));
    v.push(bx(vec3(0.34, 0.025, 0.1), vec3(0.1, 0.02, 0.045), blade).rot_y(-0.7));
    v
}

fn dagger(blade: Color) -> Vec<Part> {
    let mut v = hilt(-0.05, darker(blade, 0.7), LEATHER);
    v.push(bx(vec3(0.07, 0.025, 0.0), vec3(0.18, 0.02, 0.05), blade));
    v.push(bx(vec3(0.18, 0.025, 0.0), vec3(0.05, 0.02, 0.025), blade));
    v
}

fn axe(head: Color) -> Vec<Part> {
    vec![
        bx(vec3(0.0, 0.03, 0.0), vec3(0.5, 0.04, 0.04), WOOD),
        bx(vec3(0.2, 0.035, 0.07), vec3(0.1, 0.05, 0.12), head),
        bx(vec3(0.2, 0.035, 0.15), vec3(0.14, 0.04, 0.05), head),
    ]
}

fn pickaxe(head: Color) -> Vec<Part> {
    vec![
        bx(vec3(0.0, 0.03, 0.0), vec3(0.5, 0.04, 0.04), WOOD),
        bx(vec3(0.23, 0.04, 0.0), vec3(0.06, 0.05, 0.42), head),
        bx(vec3(0.21, 0.04, 0.22), vec3(0.04, 0.04, 0.06), head).rot_y(0.4),
        bx(vec3(0.21, 0.04, -0.22), vec3(0.04, 0.04, 0.06), head).rot_y(-0.4),
    ]
}

fn platebody(col: Color, trim: Option<Color>) -> Vec<Part> {
    let mut v = vec![
        bx(vec3(0.0, 0.06, 0.0), vec3(0.32, 0.12, 0.38), col),
        bx(vec3(0.0, 0.07, 0.25), vec3(0.18, 0.1, 0.14), col),
        bx(vec3(0.0, 0.07, -0.25), vec3(0.18, 0.1, 0.14), col),
        bx(
            vec3(0.14, 0.13, 0.0),
            vec3(0.06, 0.02, 0.12),
            darker(col, 0.5),
        ),
    ];
    if let Some(t) = trim {
        v.push(bx(vec3(0.0, 0.125, 0.0), vec3(0.33, 0.012, 0.04), t));
        v.push(bx(vec3(-0.15, 0.125, 0.0), vec3(0.03, 0.012, 0.38), t));
    }
    v
}

fn platelegs(col: Color, trim: Option<Color>) -> Vec<Part> {
    let mut v = vec![
        bx(vec3(0.17, 0.05, 0.0), vec3(0.1, 0.09, 0.3), col),
        bx(vec3(-0.06, 0.045, 0.08), vec3(0.36, 0.08, 0.12), col),
        bx(vec3(-0.06, 0.045, -0.08), vec3(0.36, 0.08, 0.12), col),
    ];
    if let Some(t) = trim {
        v.push(bx(vec3(0.17, 0.1, 0.0), vec3(0.03, 0.012, 0.3), t));
    }
    v
}

fn helm(col: Color, trim: Option<Color>) -> Vec<Part> {
    let mut v = vec![
        bx(vec3(0.0, 0.13, 0.0), vec3(0.24, 0.26, 0.24), col),
        bx(vec3(0.0, 0.27, 0.0), vec3(0.18, 0.04, 0.18), col),
        bx(
            vec3(0.122, 0.15, 0.0),
            vec3(0.01, 0.03, 0.16),
            darker(col, 0.3),
        ),
    ];
    if let Some(t) = trim {
        v.push(bx(vec3(0.0, 0.03, 0.0), vec3(0.25, 0.03, 0.25), t));
    }
    v
}

fn kiteshield(col: Color, emblem: Color) -> Vec<Part> {
    vec![
        bx(vec3(0.05, 0.03, 0.0), vec3(0.26, 0.05, 0.3), col),
        bx(vec3(-0.12, 0.03, 0.0), vec3(0.16, 0.05, 0.16), col).rot_y(std::f32::consts::FRAC_PI_4),
        bx(vec3(0.03, 0.06, 0.0), vec3(0.14, 0.015, 0.1), emblem),
    ]
}

fn logs(bark: Color, end: Color) -> Vec<Part> {
    let mut v = Vec::new();
    for (z, y) in [(-0.07, 0.07), (0.07, 0.07), (0.0, 0.18)] {
        v.push(cyl(vec3(-0.22, y, z), 0.07, 0.07, 0.44, bark).rot_z(-std::f32::consts::FRAC_PI_2));
        v.push(cyl(vec3(0.225, y, z), 0.06, 0.06, 0.01, end).rot_z(-std::f32::consts::FRAC_PI_2));
    }
    v
}

/// A lump of ore: stone tinted towards its metal, with big chunks of the metal in it.
fn ore(speck: Color) -> Vec<Part> {
    let body = Color::new(
        STONE.r + (speck.r - STONE.r) * 0.3,
        STONE.g + (speck.g - STONE.g) * 0.3,
        STONE.b + (speck.b - STONE.b) * 0.3,
        1.0,
    );
    vec![
        ball(vec3(0.0, 0.09, 0.0), 0.13, body),
        ball(vec3(0.1, 0.06, 0.06), 0.08, darker(body, 0.85)),
        ball(vec3(0.03, 0.18, 0.06), 0.05, speck),
        ball(vec3(-0.08, 0.13, -0.05), 0.055, speck),
        ball(vec3(0.12, 0.1, -0.05), 0.045, speck),
        ball(vec3(0.0, 0.08, 0.13), 0.045, speck),
    ]
}

fn anchovies(col: Color) -> Vec<Part> {
    [-0.06, 0.0, 0.06]
        .into_iter()
        .map(|z| bx(vec3(z * 0.5, 0.015, z), vec3(0.2, 0.025, 0.035), col))
        .collect()
}

fn shrimps(col: Color) -> Vec<Part> {
    let mut v = Vec::new();
    for (i, (x, z)) in [(0.0, 0.0), (0.09, 0.07), (-0.08, 0.06)].iter().enumerate() {
        for k in 0..4 {
            let a = k as f32 * 0.7 + i as f32;
            v.push(ball(
                vec3(x + a.cos() * 0.05, 0.035, z + a.sin() * 0.05),
                0.03 - k as f32 * 0.004,
                col,
            ));
        }
    }
    v
}

fn bones(scale: f32, col: Color) -> Vec<Part> {
    vec![
        bx(
            vec3(0.0, 0.03, 0.0) * scale,
            vec3(0.3, 0.04, 0.05) * scale,
            col,
        ),
        ball(vec3(0.16, 0.035, 0.03) * scale, 0.04 * scale, col),
        ball(vec3(0.16, 0.035, -0.03) * scale, 0.04 * scale, col),
        ball(vec3(-0.16, 0.035, 0.03) * scale, 0.04 * scale, col),
        ball(vec3(-0.16, 0.035, -0.03) * scale, 0.04 * scale, col),
    ]
}

fn rune(symbol: Color) -> Vec<Part> {
    vec![
        bx(
            vec3(0.0, 0.03, 0.0),
            vec3(0.18, 0.06, 0.18),
            rgb(176, 170, 160),
        ),
        bx(vec3(0.0, 0.065, 0.0), vec3(0.09, 0.012, 0.03), symbol),
        bx(vec3(0.0, 0.065, 0.0), vec3(0.03, 0.012, 0.09), symbol),
        ball(vec3(0.0, 0.07, 0.0), 0.025, symbol),
    ]
}

fn coins() -> Vec<Part> {
    coin_pile(crate::assets::icons::COIN_TIERS.len() - 1)
}

/// The ground model for a coin stack, growing with the same tiers as the icon
/// (`icons::COIN_TIERS`): loose coins for one to five, then more and taller stacks.
/// https://oldschool.runescape.wiki/w/Coins
pub(super) fn coin_pile(tier: usize) -> Vec<Part> {
    // (x, z, height in coins) for each column.
    const LOOSE: [(f32, f32); 5] = [
        (0.0, 0.0),
        (0.08, 0.05),
        (-0.07, 0.06),
        (0.05, -0.08),
        (-0.08, -0.05),
    ];
    let columns: Vec<(f32, f32, usize)> = match tier {
        0..=4 => LOOSE[..=tier].iter().map(|&(x, z)| (x, z, 1)).collect(),
        5 => vec![(0.0, 0.0, 3), (0.09, 0.05, 2), (-0.07, 0.06, 1)],
        6 => vec![
            (0.0, 0.0, 3),
            (0.09, 0.05, 2),
            (-0.07, 0.07, 2),
            (0.04, -0.09, 1),
        ],
        7 => vec![
            (0.0, 0.0, 4),
            (0.09, 0.05, 2),
            (-0.07, 0.07, 3),
            (0.04, -0.09, 1),
            (-0.1, -0.05, 2),
        ],
        8 => vec![
            (0.0, 0.0, 5),
            (0.1, 0.04, 4),
            (-0.08, 0.07, 3),
            (0.04, -0.1, 3),
            (-0.1, -0.06, 2),
            (0.09, -0.08, 2),
        ],
        _ => vec![
            (0.0, 0.0, 7),
            (0.1, 0.04, 5),
            (-0.08, 0.08, 5),
            (0.04, -0.1, 4),
            (-0.11, -0.06, 4),
            (0.1, -0.09, 3),
            (0.02, 0.12, 3),
            (-0.13, 0.03, 2),
        ],
    };
    let mut v = Vec::new();
    for (x, z, stack) in columns {
        for k in 0..stack {
            v.push(cyl(
                vec3(x, 0.012 + k as f32 * 0.022, z),
                0.05,
                0.05,
                0.02,
                if k % 2 == 0 { GOLD } else { darker(GOLD, 0.85) },
            ));
        }
    }
    v
}

fn vial(liquid: Color) -> Vec<Part> {
    vec![
        cyl(vec3(0.0, 0.0, 0.0), 0.06, 0.06, 0.2, GLASS),
        // A hair wider than the glass so the colour shows through (the meshes are opaque).
        cyl(vec3(0.0, 0.0, 0.0), 0.062, 0.062, 0.13, liquid),
        cyl(vec3(0.0, 0.2, 0.0), 0.03, 0.03, 0.05, GLASS),
        cyl(vec3(0.0, 0.245, 0.0), 0.032, 0.032, 0.03, DARK_WOOD),
    ]
}

/// A potion with fewer doses left shows less liquid.
fn dosed_vial(liquid: Color, doses: f32) -> Vec<Part> {
    vec![
        cyl(vec3(0.0, 0.0, 0.0), 0.06, 0.06, 0.2, GLASS),
        // A hair wider than the glass so the colour shows. (The model check compares
        // footprints, so the radius changes a touch with the doses too.)
        cyl(
            vec3(0.0, 0.0, 0.0),
            0.064 + 0.002 * doses,
            0.064 + 0.002 * doses,
            0.04 * doses + 0.01,
            liquid,
        ),
        cyl(vec3(0.0, 0.2, 0.0), 0.03, 0.03, 0.05, GLASS),
        cyl(vec3(0.0, 0.245, 0.0), 0.032, 0.032, 0.03, DARK_WOOD),
    ]
}

fn letter(seal: Color) -> Vec<Part> {
    vec![
        bx(vec3(0.0, 0.006, 0.0), vec3(0.26, 0.012, 0.18), PAPER),
        bx(
            vec3(0.0, 0.014, 0.0),
            vec3(0.26, 0.004, 0.01),
            darker(PAPER, 0.85),
        )
        .rot_y(0.6),
        bx(
            vec3(0.0, 0.014, 0.0),
            vec3(0.26, 0.004, 0.01),
            darker(PAPER, 0.85),
        )
        .rot_y(-0.6),
        cyl(vec3(0.0, 0.012, 0.0), 0.035, 0.035, 0.012, seal),
    ]
}

fn herb(leaf: Color) -> Vec<Part> {
    vec![
        bx(
            vec3(0.0, 0.02, 0.0),
            vec3(0.24, 0.02, 0.02),
            darker(leaf, 0.7),
        ),
        bx(vec3(0.06, 0.03, 0.05), vec3(0.12, 0.015, 0.07), leaf).rot_y(0.5),
        bx(vec3(0.06, 0.03, -0.05), vec3(0.12, 0.015, 0.07), leaf).rot_y(-0.5),
        bx(vec3(-0.04, 0.03, 0.05), vec3(0.1, 0.015, 0.06), leaf).rot_y(-0.4),
        bx(vec3(-0.04, 0.03, -0.05), vec3(0.1, 0.015, 0.06), leaf).rot_y(0.4),
        bx(vec3(0.14, 0.03, 0.0), vec3(0.08, 0.015, 0.06), leaf),
    ]
}

fn darker(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}

/// The parts that make up an item's model.
pub(super) fn item_model(id: ItemId) -> Vec<Part> {
    use ItemId as I;
    match id {
        // --- weapons
        I::BronzeSword => sword(BRONZE, 0.42, 0.06),
        I::IronScimitar => scimitar(IRON),
        I::SteelScimitar => scimitar(STEEL),
        I::CobaltScimitar => scimitar(COBALT),
        I::OrichalcumScimitar => scimitar(ORICHALCUM),
        I::StarmetalScimitar => scimitar(STARMETAL),
        I::VenomfangDagger => {
            let mut v = dagger(rgb(40, 40, 46));
            v.push(bx(
                vec3(0.12, 0.04, 0.0),
                vec3(0.12, 0.01, 0.02),
                rgb(90, 200, 60),
            ));
            v.push(ball(vec3(0.21, 0.03, 0.0), 0.018, rgb(90, 200, 60)));
            v
        }
        I::Knife => dagger(STEEL),
        I::WarlordGreatsword => {
            let mut v = hilt(-0.2, GOLD, rgb(70, 50, 30));
            v.push(bx(
                vec3(0.12, 0.03, 0.0),
                vec3(0.56, 0.03, 0.13),
                rgb(160, 150, 130),
            ));
            v.push(bx(vec3(0.12, 0.048, 0.0), vec3(0.5, 0.006, 0.03), GOLD));
            v.push(bx(
                vec3(0.43, 0.03, 0.0),
                vec3(0.08, 0.03, 0.07),
                rgb(160, 150, 130),
            ));
            v
        }
        I::MorvanesGreataxe => vec![
            bx(vec3(0.0, 0.03, 0.0), vec3(0.62, 0.04, 0.04), DARK_WOOD),
            bx(
                vec3(0.24, 0.04, 0.1),
                vec3(0.16, 0.05, 0.2),
                rgb(70, 70, 78),
            ),
            bx(
                vec3(0.24, 0.04, -0.1),
                vec3(0.16, 0.05, 0.2),
                rgb(70, 70, 78),
            ),
        ],
        I::UlrichsFlail => vec![
            bx(vec3(-0.12, 0.03, 0.0), vec3(0.28, 0.04, 0.04), DARK_WOOD),
            ball(vec3(0.04, 0.03, 0.0), 0.02, IRON),
            ball(vec3(0.09, 0.03, 0.02), 0.02, IRON),
            ball(vec3(0.14, 0.03, 0.05), 0.02, IRON),
            ball(vec3(0.21, 0.06, 0.09), 0.06, rgb(70, 70, 78)),
            bx(vec3(0.21, 0.06, 0.09), vec3(0.16, 0.02, 0.02), IRON),
            bx(vec3(0.21, 0.06, 0.09), vec3(0.02, 0.02, 0.16), IRON),
        ],
        I::KessasWarspear => vec![
            bx(vec3(-0.05, 0.03, 0.0), vec3(0.6, 0.03, 0.03), DARK_WOOD),
            bx(
                vec3(0.3, 0.03, 0.0),
                vec3(0.14, 0.02, 0.07),
                rgb(70, 70, 78),
            ),
            bx(
                vec3(0.39, 0.03, 0.0),
                vec3(0.05, 0.02, 0.035),
                rgb(70, 70, 78),
            ),
            bx(
                vec3(0.2, 0.03, 0.0),
                vec3(0.03, 0.03, 0.12),
                rgb(70, 70, 78),
            ),
        ],
        I::VoidlashWhip => {
            let mut v = vec![bx(
                vec3(-0.18, 0.03, 0.0),
                vec3(0.12, 0.04, 0.04),
                rgb(60, 30, 70),
            )];
            for k in 0..9 {
                let t = k as f32 / 8.0;
                v.push(ball(
                    vec3(-0.1 + t * 0.34, 0.025, (t * 6.0).sin() * 0.08),
                    0.022,
                    rgb(110, 60, 130),
                ));
            }
            v
        }
        I::Shortbow => {
            let mut v = Vec::new();
            for k in 0..7 {
                let a = (k as f32 / 6.0 - 0.5) * 2.0;
                v.push(
                    bx(
                        vec3(a * 0.2, 0.025, -0.06 * (1.0 - a * a)),
                        vec3(0.08, 0.025, 0.03),
                        WOOD,
                    )
                    .rot_y(a * 0.5),
                );
            }
            v.push(bx(vec3(0.0, 0.02, 0.0), vec3(0.4, 0.006, 0.006), PAPER));
            v
        }
        I::ArrowShaft | I::HeadlessArrow => {
            let mut v = Vec::new();
            for z in [-0.05, 0.0, 0.05] {
                v.push(bx(vec3(0.0, 0.015, z), vec3(0.36, 0.012, 0.012), WOOD));
                if id == I::HeadlessArrow {
                    v.push(bx(vec3(-0.16, 0.02, z), vec3(0.06, 0.02, 0.004), PAPER));
                }
            }
            v
        }
        I::BronzeArrowtips => {
            let mut v = Vec::new();
            for (x, z) in [(-0.06, -0.04), (0.05, 0.0), (-0.02, 0.06)] {
                v.push(bx(vec3(x, 0.012, z), vec3(0.05, 0.012, 0.035), BRONZE).rot_y(0.6));
            }
            v
        }
        I::Bowstring => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.1, 0.1, 0.012, PAPER),
            cyl(vec3(0.0, 0.0, 0.0), 0.08, 0.08, 0.014, rgb(200, 190, 160)),
        ],
        I::UnstrungShortbow => {
            let mut v = Vec::new();
            for k in 0..7 {
                let a = (k as f32 / 6.0 - 0.5) * 2.0;
                v.push(
                    bx(
                        vec3(a * 0.2, 0.025, -0.06 * (1.0 - a * a)),
                        vec3(0.08, 0.025, 0.03),
                        WOOD,
                    )
                    .rot_y(a * 0.5),
                );
            }
            v
        }
        I::BronzeArrow => {
            let mut v = Vec::new();
            for z in [-0.05, 0.0, 0.05] {
                v.push(bx(vec3(0.0, 0.015, z), vec3(0.36, 0.012, 0.012), WOOD));
                v.push(bx(vec3(0.19, 0.015, z), vec3(0.04, 0.012, 0.03), BRONZE));
                v.push(bx(vec3(-0.16, 0.02, z), vec3(0.06, 0.02, 0.004), PAPER));
            }
            v
        }
        // --- armour
        I::WoodenShield => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.18, 0.18, 0.04, WOOD),
            cyl(vec3(0.0, 0.04, 0.0), 0.05, 0.04, 0.03, IRON),
            bx(vec3(0.0, 0.042, 0.0), vec3(0.36, 0.006, 0.03), DARK_WOOD),
        ],
        I::IronKiteshield => kiteshield(IRON, rgb(160, 40, 40)),
        I::StarmetalKiteshield => kiteshield(STARMETAL, GOLD),
        I::AntiDragonShield => kiteshield(rgb(140, 140, 150), rgb(200, 80, 30)),
        I::BronzePlatebody => platebody(BRONZE, None),
        I::IronPlatebody => platebody(IRON, None),
        I::StarmetalPlatebody => platebody(STARMETAL, None),
        I::StarmetalPlatebodyG => platebody(STARMETAL, Some(GOLD)),
        I::MorvanesPlatebody => platebody(rgb(60, 60, 68), Some(rgb(110, 30, 30))),
        I::DecorativePlatebody => platebody(rgb(170, 35, 35), Some(GOLD)),
        I::WarlordChestplate => platebody(rgb(120, 95, 60), Some(GOLD)),
        I::GoblinMail => platebody(rgb(96, 110, 80), None),
        I::LeatherBody => platebody(LEATHER, Some(DARK_WOOD)),
        I::BronzePlatelegs => platelegs(BRONZE, None),
        I::IronPlatelegs => platelegs(IRON, None),
        I::StarmetalPlatelegs => platelegs(STARMETAL, None),
        I::StarmetalPlatelegsG => platelegs(STARMETAL, Some(GOLD)),
        I::WarlordTassets => platelegs(rgb(120, 95, 60), Some(GOLD)),
        I::BronzeFullHelm => helm(BRONZE, None),
        I::IronFullHelm => helm(IRON, None),
        I::StarmetalFullHelm => helm(STARMETAL, None),
        I::StarmetalFullHelmG => helm(STARMETAL, Some(GOLD)),
        I::EmberCape => vec![
            bx(
                vec3(0.0, 0.015, 0.0),
                vec3(0.4, 0.02, 0.3),
                rgb(200, 60, 20),
            ),
            bx(
                vec3(-0.05, 0.028, 0.0),
                vec3(0.2, 0.006, 0.18),
                rgb(250, 160, 40),
            ),
            bx(
                vec3(0.08, 0.03, 0.05),
                vec3(0.12, 0.006, 0.05),
                rgb(255, 220, 80),
            ),
            bx(
                vec3(0.2, 0.025, 0.0),
                vec3(0.04, 0.03, 0.18),
                rgb(120, 30, 15),
            ),
        ],
        // --- tools
        I::BronzeAxe => axe(BRONZE),
        I::StarmetalAxe => axe(STARMETAL),
        I::BronzePickaxe => pickaxe(BRONZE),
        I::StarmetalPickaxe => pickaxe(STARMETAL),
        I::SmallFishingNet => {
            let mut v = vec![bx(vec3(-0.18, 0.03, 0.0), vec3(0.14, 0.03, 0.03), WOOD)];
            v.push(cyl(
                vec3(0.05, 0.0, 0.0),
                0.15,
                0.15,
                0.02,
                rgb(200, 190, 160),
            ));
            for k in -2..=2 {
                v.push(bx(
                    vec3(0.05 + k as f32 * 0.05, 0.022, 0.0),
                    vec3(0.006, 0.006, 0.26),
                    DARK_WOOD,
                ));
                v.push(bx(
                    vec3(0.05, 0.022, k as f32 * 0.05),
                    vec3(0.26, 0.006, 0.006),
                    DARK_WOOD,
                ));
            }
            v
        }
        I::Tinderbox => vec![
            bx(
                vec3(0.0, 0.04, 0.0),
                vec3(0.18, 0.08, 0.12),
                rgb(150, 120, 80),
            ),
            bx(vec3(0.0, 0.085, 0.0), vec3(0.19, 0.012, 0.13), DARK_WOOD),
            bx(vec3(0.06, 0.095, 0.0), vec3(0.03, 0.008, 0.03), IRON),
        ],
        I::Spade => vec![
            bx(vec3(-0.08, 0.025, 0.0), vec3(0.4, 0.035, 0.035), WOOD),
            bx(vec3(-0.29, 0.025, 0.0), vec3(0.03, 0.035, 0.12), WOOD),
            bx(vec3(0.2, 0.02, 0.0), vec3(0.18, 0.02, 0.15), IRON),
        ],
        I::Needle => vec![
            bx(vec3(0.0, 0.01, 0.0), vec3(0.2, 0.012, 0.012), STEEL),
            bx(
                vec3(-0.08, 0.02, 0.0),
                vec3(0.04, 0.006, 0.02),
                rgb(160, 30, 30),
            ),
        ],
        I::Hammer => vec![
            bx(vec3(-0.05, 0.03, 0.0), vec3(0.3, 0.035, 0.035), WOOD),
            bx(vec3(0.12, 0.045, 0.0), vec3(0.07, 0.07, 0.16), IRON),
        ],
        I::BoxTrap => {
            let mut v = vec![bx(vec3(0.0, 0.01, 0.0), vec3(0.26, 0.02, 0.2), DARK_WOOD)];
            for k in -2..=2 {
                v.push(bx(
                    vec3(k as f32 * 0.06, 0.08, 0.0),
                    vec3(0.012, 0.14, 0.2),
                    WOOD,
                ));
            }
            v.push(bx(vec3(0.0, 0.16, 0.0), vec3(0.26, 0.02, 0.2), WOOD));
            v
        }
        I::Stake => vec![
            cyl(vec3(-0.15, 0.04, 0.0), 0.035, 0.035, 0.24, WOOD)
                .rot_z(-std::f32::consts::FRAC_PI_2),
            cyl(vec3(0.09, 0.04, 0.0), 0.035, 0.0, 0.12, darker(WOOD, 0.85))
                .rot_z(-std::f32::consts::FRAC_PI_2),
        ],
        // --- resources
        I::Logs => logs(WOOD, rgb(196, 160, 100)),
        I::OakLogs => logs(rgb(100, 80, 50), rgb(190, 150, 95)),
        I::WillowLogs => logs(rgb(110, 110, 70), rgb(210, 190, 130)),
        I::Plank => vec![
            bx(
                vec3(0.0, 0.02, 0.0),
                vec3(0.46, 0.04, 0.14),
                rgb(176, 130, 80),
            ),
            bx(vec3(0.0, 0.041, 0.03), vec3(0.44, 0.003, 0.006), WOOD),
            bx(vec3(0.0, 0.041, -0.03), vec3(0.44, 0.003, 0.006), WOOD),
        ],
        I::Nails => (0..3)
            .map(|k| {
                let x = -0.06 + k as f32 * 0.06;
                bx(
                    vec3(x, 0.015, 0.0),
                    vec3(0.012, 0.012, 0.16),
                    rgb(150, 150, 158),
                )
            })
            .collect(),
        I::GlimmerStaff => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.025, 0.025, 0.62, rgb(120, 92, 60)),
            ball(vec3(0.0, 0.66, 0.0), 0.06, rgb(130, 220, 230)),
        ],
        I::CopperOre => ore(rgb(210, 110, 50)),
        I::TinOre => ore(rgb(200, 205, 210)),
        I::IronOre => ore(rgb(140, 70, 50)),
        I::Coal => vec![
            ball(vec3(0.0, 0.07, 0.0), 0.09, rgb(30, 30, 34)),
            ball(vec3(0.09, 0.05, 0.05), 0.06, rgb(42, 42, 46)),
            ball(vec3(-0.07, 0.05, 0.06), 0.055, rgb(36, 36, 40)),
        ],
        I::RawEssence => vec![
            bx(
                vec3(0.0, 0.035, 0.0),
                vec3(0.18, 0.07, 0.18),
                rgb(210, 210, 220),
            ),
            bx(
                vec3(0.0, 0.075, 0.0),
                vec3(0.12, 0.01, 0.12),
                rgb(235, 235, 245),
            ),
        ],
        I::Leather => vec![
            bx(vec3(0.0, 0.01, 0.0), vec3(0.36, 0.02, 0.28), LEATHER),
            bx(
                vec3(-0.08, 0.025, 0.0),
                vec3(0.18, 0.012, 0.26),
                rgb(150, 100, 58),
            ),
        ],
        I::Thread => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.07, 0.07, 0.02, rgb(150, 105, 60)),
            cyl(vec3(0.0, 0.02, 0.0), 0.05, 0.05, 0.08, PAPER),
            cyl(vec3(0.0, 0.1, 0.0), 0.07, 0.07, 0.02, rgb(150, 105, 60)),
        ],
        I::Cowhide => vec![
            bx(
                vec3(0.0, 0.01, 0.0),
                vec3(0.4, 0.02, 0.3),
                rgb(235, 232, 225),
            ),
            bx(
                vec3(0.08, 0.022, 0.05),
                vec3(0.12, 0.006, 0.1),
                rgb(40, 35, 30),
            ),
            bx(
                vec3(-0.1, 0.022, -0.06),
                vec3(0.1, 0.006, 0.08),
                rgb(40, 35, 30),
            ),
            bx(
                vec3(0.22, 0.01, 0.0),
                vec3(0.06, 0.02, 0.1),
                rgb(235, 232, 225),
            ),
        ],
        I::Feather => vec![
            bx(
                vec3(0.0, 0.01, 0.0),
                vec3(0.24, 0.006, 0.008),
                rgb(220, 215, 200),
            ),
            bx(
                vec3(0.03, 0.012, 0.0),
                vec3(0.18, 0.006, 0.07),
                rgb(245, 245, 250),
            )
            .rot_y(0.1),
        ],
        I::BronzeBar => vec![bx(vec3(0.0, 0.03, 0.0), vec3(0.24, 0.06, 0.1), BRONZE)],
        I::IronBar => vec![bx(vec3(0.0, 0.03, 0.0), vec3(0.24, 0.06, 0.1), IRON)],
        I::SteelBar => vec![bx(vec3(0.0, 0.03, 0.0), vec3(0.24, 0.06, 0.1), STEEL)],
        I::SeedDibber => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.012, 0.03, 0.18, WOOD).rot_y(0.0),
            bx(vec3(0.0, 0.2, 0.0), vec3(0.1, 0.03, 0.03), DARK_WOOD),
        ],
        I::FineSilk => vec![
            bx(
                vec3(0.0, 0.02, 0.0),
                vec3(0.26, 0.04, 0.16),
                rgb(200, 60, 120),
            ),
            bx(
                vec3(0.0, 0.045, 0.0),
                vec3(0.22, 0.012, 0.12),
                rgb(230, 120, 170),
            ),
        ],
        I::Wool => vec![
            ball(vec3(0.0, 0.09, 0.0), 0.09, rgb(240, 240, 235)),
            bx(
                vec3(0.0, 0.09, 0.0),
                vec3(0.185, 0.02, 0.02),
                rgb(215, 215, 210),
            )
            .rot_y(0.5),
            bx(
                vec3(0.0, 0.11, 0.0),
                vec3(0.17, 0.02, 0.02),
                rgb(215, 215, 210),
            )
            .rot_y(-0.6),
        ],
        I::Bones => bones(1.0, BONE),
        I::BigBones => bones(1.4, BONE),
        I::DragonBones => bones(1.6, rgb(210, 225, 200)),
        I::GrimySagewort => herb(rgb(70, 90, 40)),
        I::CleanSagewort => herb(rgb(90, 180, 60)),
        I::SagewortSeed => vec![
            ball(vec3(0.0, 0.02, 0.0), 0.02, rgb(120, 85, 40)),
            ball(vec3(0.04, 0.02, 0.03), 0.018, rgb(110, 80, 35)),
            ball(vec3(-0.03, 0.02, 0.04), 0.018, rgb(130, 90, 45)),
        ],
        I::Sparkhopper => vec![
            ball(vec3(0.0, 0.08, 0.0), 0.08, rgb(230, 140, 40)),
            ball(vec3(0.07, 0.12, 0.0), 0.05, rgb(240, 160, 60)),
            ball(vec3(0.11, 0.14, 0.025), 0.012, BLACK),
            ball(vec3(0.11, 0.14, -0.025), 0.012, BLACK),
            bx(
                vec3(0.06, 0.18, 0.03),
                vec3(0.02, 0.06, 0.02),
                rgb(240, 160, 60),
            ),
            bx(
                vec3(0.06, 0.18, -0.03),
                vec3(0.02, 0.06, 0.02),
                rgb(240, 160, 60),
            ),
            ball(vec3(-0.09, 0.1, 0.0), 0.03, rgb(255, 230, 120)),
        ],
        // --- runes and coins
        I::AirRune => rune(rgb(235, 240, 245)),
        I::MindRune => rune(rgb(230, 150, 40)),
        I::WaterRune => rune(rgb(50, 110, 220)),
        I::EarthRune => rune(rgb(110, 80, 40)),
        I::FireRune => rune(rgb(225, 60, 30)),
        I::LawRune => rune(rgb(40, 60, 200)),
        I::NatureRune => rune(rgb(50, 140, 50)),
        I::ChaosRune => rune(rgb(235, 150, 40)),
        I::CosmicRune => rune(rgb(215, 215, 70)),
        I::BodyRune => rune(rgb(120, 90, 170)),
        I::LeatherGloves => {
            let mut v = Vec::new();
            for z in [-0.09f32, 0.09] {
                v.push(bx(vec3(0.03, 0.025, z), vec3(0.16, 0.05, 0.11), LEATHER));
                v.push(bx(
                    vec3(0.06, 0.025, z + 0.07 * z.signum()),
                    vec3(0.06, 0.04, 0.04),
                    LEATHER,
                ));
                v.push(bx(vec3(-0.08, 0.03, z), vec3(0.07, 0.06, 0.12), DARK_WOOD));
            }
            v
        }
        I::LeatherBoots => {
            let mut v = Vec::new();
            for z in [-0.08f32, 0.08] {
                v.push(bx(vec3(0.0, 0.03, z), vec3(0.26, 0.06, 0.11), LEATHER));
                v.push(bx(vec3(-0.08, 0.1, z), vec3(0.1, 0.14, 0.11), LEATHER));
                v.push(bx(vec3(0.0, 0.004, z), vec3(0.27, 0.01, 0.115), DARK_WOOD));
            }
            v
        }
        I::AmberAmulet => vec![
            bx(
                vec3(-0.05, 0.006, 0.0),
                vec3(0.2, 0.012, 0.22),
                rgb(120, 95, 50),
            ),
            bx(
                vec3(-0.05, 0.008, 0.0),
                vec3(0.16, 0.012, 0.18),
                rgb(60, 50, 40),
            ),
            bx(
                vec3(0.08, 0.02, 0.0),
                vec3(0.08, 0.04, 0.07),
                rgb(205, 120, 30),
            ),
            bx(
                vec3(0.06, 0.035, 0.0),
                vec3(0.02, 0.01, 0.02),
                rgb(250, 200, 110),
            ),
        ],
        I::WoodAsh => vec![
            bx(
                vec3(0.0, 0.02, 0.0),
                vec3(0.24, 0.04, 0.18),
                rgb(120, 116, 110),
            ),
            ball(vec3(0.03, 0.07, 0.02), 0.05, rgb(160, 156, 150)),
        ],
        I::DeathRune => rune(rgb(30, 30, 30)),
        I::BloodRune => rune(rgb(160, 15, 25)),
        I::Coins => coins(),
        // --- food and drink
        I::RawShrimps => shrimps(rgb(205, 150, 150)),
        I::Shrimps => shrimps(rgb(235, 120, 90)),
        I::BurntShrimps => shrimps(rgb(45, 35, 30)),
        I::RawAnchovies => anchovies(rgb(150, 160, 175)),
        I::Anchovies => anchovies(rgb(190, 140, 95)),
        I::BurntAnchovies => anchovies(rgb(45, 35, 30)),
        I::RawBeef => vec![
            bx(
                vec3(0.0, 0.03, 0.0),
                vec3(0.24, 0.05, 0.16),
                rgb(190, 70, 70),
            ),
            bx(
                vec3(0.0, 0.057, 0.0),
                vec3(0.2, 0.006, 0.12),
                rgb(225, 150, 150),
            ),
            bx(vec3(0.15, 0.03, 0.0), vec3(0.08, 0.03, 0.03), BONE),
        ],
        I::BurntMeat => vec![
            bx(
                vec3(0.0, 0.03, 0.0),
                vec3(0.24, 0.05, 0.16),
                rgb(42, 34, 28),
            ),
            bx(vec3(0.15, 0.03, 0.0), vec3(0.08, 0.03, 0.03), BONE),
        ],
        I::CookedMeat => vec![
            bx(
                vec3(0.0, 0.03, 0.0),
                vec3(0.24, 0.05, 0.16),
                rgb(120, 65, 35),
            ),
            bx(
                vec3(0.0, 0.057, 0.0),
                vec3(0.2, 0.006, 0.12),
                rgb(150, 90, 50),
            ),
            bx(vec3(0.15, 0.03, 0.0), vec3(0.08, 0.03, 0.03), BONE),
        ],
        I::Baguette => vec![
            cyl(vec3(-0.2, 0.05, 0.0), 0.045, 0.045, 0.4, rgb(210, 160, 90))
                .rot_z(-std::f32::consts::FRAC_PI_2),
            bx(
                vec3(0.0, 0.09, 0.0),
                vec3(0.3, 0.008, 0.02),
                rgb(240, 210, 150),
            )
            .rot_y(0.3),
        ],
        I::Kebab => vec![
            bx(
                vec3(0.0, 0.04, 0.0),
                vec3(0.4, 0.01, 0.01),
                rgb(190, 180, 160),
            ),
            ball(vec3(-0.1, 0.05, 0.0), 0.04, rgb(140, 75, 40)),
            ball(vec3(-0.02, 0.05, 0.0), 0.035, rgb(90, 160, 60)),
            ball(vec3(0.06, 0.05, 0.0), 0.04, rgb(140, 75, 40)),
            ball(vec3(0.13, 0.05, 0.0), 0.035, rgb(200, 60, 40)),
        ],
        I::Beer => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.07, 0.07, 0.18, rgb(150, 110, 60)),
            cyl(vec3(0.0, 0.18, 0.0), 0.065, 0.065, 0.02, rgb(250, 245, 230)),
            bx(
                vec3(0.09, 0.09, 0.0),
                vec3(0.04, 0.1, 0.02),
                rgb(130, 95, 50),
            ),
        ],
        I::PotOfFlour => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.09, 0.08, 0.14, rgb(170, 110, 70)),
            cyl(vec3(0.0, 0.14, 0.0), 0.08, 0.06, 0.03, rgb(250, 248, 240)),
        ],
        I::BucketOfMilk => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.08, 0.1, 0.16, rgb(150, 150, 160)),
            cyl(vec3(0.0, 0.15, 0.0), 0.095, 0.095, 0.01, rgb(250, 250, 250)),
            bx(vec3(0.0, 0.2, 0.0), vec3(0.2, 0.01, 0.01), IRON),
        ],
        I::Bucket => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.08, 0.1, 0.16, rgb(150, 150, 160)),
            cyl(vec3(0.0, 0.15, 0.0), 0.095, 0.095, 0.01, rgb(70, 70, 78)),
            bx(vec3(0.0, 0.2, 0.0), vec3(0.2, 0.01, 0.01), IRON),
        ],
        I::BucketOfWater => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.08, 0.1, 0.16, rgb(150, 150, 160)),
            cyl(vec3(0.0, 0.15, 0.0), 0.095, 0.095, 0.01, rgb(80, 140, 225)),
            bx(vec3(0.0, 0.2, 0.0), vec3(0.2, 0.01, 0.01), IRON),
        ],
        I::Egg => vec![
            ball(vec3(0.0, 0.05, 0.0), 0.05, rgb(245, 238, 220)),
            ball(vec3(0.0, 0.085, 0.0), 0.04, rgb(245, 238, 220)),
        ],
        // --- potions
        I::VialOfWater => vial(rgb(90, 150, 230)),
        I::AttackPotion => vial(rgb(70, 170, 230)),
        I::AttackPotion2 => dosed_vial(rgb(70, 170, 230), 2.0),
        I::AttackPotion1 => dosed_vial(rgb(70, 170, 230), 1.0),
        I::Vial => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.06, 0.06, 0.2, GLASS),
            cyl(vec3(0.0, 0.2, 0.0), 0.03, 0.03, 0.05, GLASS),
        ],
        I::SagewortPotionUnf => vial(rgb(110, 160, 90)),
        I::MarshBeetle => vec![bx(
            vec3(0.0, 0.03, 0.0),
            vec3(0.08, 0.05, 0.12),
            rgb(40, 70, 45),
        )],
        I::Antipoison => vial(rgb(160, 220, 90)),
        // --- quest and treasure items
        I::ClueScroll => vec![
            cyl(vec3(-0.13, 0.04, 0.0), 0.04, 0.04, 0.26, PAPER)
                .rot_z(-std::f32::consts::FRAC_PI_2),
            cyl(vec3(0.0, 0.04, 0.0), 0.043, 0.043, 0.03, RED_WAX)
                .rot_z(-std::f32::consts::FRAC_PI_2),
        ],
        I::RewardCasket => vec![
            bx(
                vec3(0.0, 0.07, 0.0),
                vec3(0.26, 0.14, 0.18),
                rgb(110, 70, 35),
            ),
            bx(
                vec3(0.0, 0.15, 0.0),
                vec3(0.27, 0.03, 0.19),
                rgb(90, 55, 25),
            ),
            bx(vec3(0.08, 0.08, 0.0), vec3(0.02, 0.15, 0.19), GOLD),
            bx(vec3(-0.08, 0.08, 0.0), vec3(0.02, 0.15, 0.19), GOLD),
            bx(vec3(0.0, 0.1, 0.095), vec3(0.04, 0.04, 0.01), GOLD),
        ],
        I::GenieLamp => vec![
            ball(vec3(0.0, 0.06, 0.0), 0.07, GOLD),
            bx(vec3(0.1, 0.07, 0.0), vec3(0.12, 0.02, 0.025), GOLD).rot_z(0.4),
            bx(vec3(-0.08, 0.07, 0.0), vec3(0.04, 0.05, 0.02), GOLD),
            ball(vec3(0.0, 0.12, 0.0), 0.02, darker(GOLD, 0.8)),
        ],
        I::LoveLetter => letter(rgb(200, 60, 110)),
        I::ReplyLetter => letter(rgb(90, 60, 170)),
        I::ResearchNotes => vec![
            bx(vec3(-0.07, 0.012, 0.0), vec3(0.14, 0.024, 0.2), PAPER).rot_z(0.08),
            bx(vec3(0.07, 0.012, 0.0), vec3(0.14, 0.024, 0.2), PAPER).rot_z(-0.08),
            bx(
                vec3(0.0, 0.006, 0.0),
                vec3(0.3, 0.012, 0.22),
                rgb(110, 40, 40),
            ),
        ],
        I::TrackingGem => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.07, 0.04, 0.05, rgb(130, 50, 160)),
            cyl(vec3(0.0, 0.05, 0.0), 0.04, 0.07, 0.025, rgb(185, 110, 210)),
        ],
        I::StrangeTalisman => vec![
            cyl(vec3(0.0, 0.0, 0.0), 0.09, 0.09, 0.03, rgb(180, 190, 200)),
            bx(
                vec3(0.0, 0.034, 0.0),
                vec3(0.1, 0.008, 0.02),
                rgb(240, 245, 250),
            ),
            bx(
                vec3(0.0, 0.034, 0.0),
                vec3(0.02, 0.008, 0.1),
                rgb(240, 245, 250),
            ),
            bx(
                vec3(0.0, 0.01, 0.11),
                vec3(0.01, 0.01, 0.05),
                rgb(120, 90, 60),
            ),
        ],
        I::ClashTicket => vec![
            bx(
                vec3(0.0, 0.006, 0.0),
                vec3(0.22, 0.012, 0.12),
                rgb(200, 50, 50),
            ),
            bx(vec3(0.0, 0.014, 0.0), vec3(0.16, 0.004, 0.07), GOLD),
            bx(
                vec3(0.0, 0.017, 0.0),
                vec3(0.04, 0.004, 0.04),
                rgb(60, 90, 200),
            ),
        ],
    }
}

// ------------------------------------------------------------------ meshing

/// Items are lit by the same light as the rest of the world.
fn shade(c: Color, normal: Vec3) -> [u8; 4] {
    let b = crate::render::lit::brightness(normal);
    [
        (c.r * b * 255.0) as u8,
        (c.g * b * 255.0) as u8,
        (c.b * b * 255.0) as u8,
        255,
    ]
}

/// One flat-coloured triangle of a model before lighting: corners, face normal (not
/// always unit length) and colour. The icon renderer lights these its own way.
#[derive(Clone, Copy)]
pub(super) struct Tri {
    pub p: [Vec3; 3],
    pub n: Vec3,
    pub color: Color,
}

struct MeshBuf {
    v: Vec<Vertex>,
    i: Vec<u16>,
    /// Every triangle unlit, as added.
    tris: Vec<Tri>,
}

impl MeshBuf {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, n: Vec3, col: Color) {
        self.tris.push(Tri {
            p: [a, b, c],
            n,
            color: col,
        });
        let start = self.v.len() as u16;
        let rgba = shade(col, n);
        for p in [a, b, c] {
            self.v.push(Vertex {
                position: p,
                uv: Vec2::ZERO,
                color: rgba,
                normal: n.extend(0.0),
            });
        }
        self.i.extend_from_slice(&[start, start + 1, start + 2]);
    }
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, n: Vec3, col: Color) {
        self.tri(a, b, c, n, col);
        self.tri(a, c, d, n, col);
    }
}

fn add_part(m: &mut MeshBuf, p: &Part) {
    let xf = |v: Vec3| p.pos + p.rot * v;
    let nf = |n: Vec3| p.rot * n;
    match p.shape {
        Shape::Box(s) => {
            let h = s * 0.5;
            let c = |x: f32, y: f32, z: f32| xf(vec3(x * h.x, y * h.y, z * h.z));
            let faces = [
                (
                    vec3(0.0, 1.0, 0.0),
                    [
                        c(-1., 1., -1.),
                        c(-1., 1., 1.),
                        c(1., 1., 1.),
                        c(1., 1., -1.),
                    ],
                ),
                (
                    vec3(0.0, -1.0, 0.0),
                    [
                        c(-1., -1., -1.),
                        c(1., -1., -1.),
                        c(1., -1., 1.),
                        c(-1., -1., 1.),
                    ],
                ),
                (
                    vec3(1.0, 0.0, 0.0),
                    [
                        c(1., -1., -1.),
                        c(1., 1., -1.),
                        c(1., 1., 1.),
                        c(1., -1., 1.),
                    ],
                ),
                (
                    vec3(-1.0, 0.0, 0.0),
                    [
                        c(-1., -1., -1.),
                        c(-1., -1., 1.),
                        c(-1., 1., 1.),
                        c(-1., 1., -1.),
                    ],
                ),
                (
                    vec3(0.0, 0.0, 1.0),
                    [
                        c(-1., -1., 1.),
                        c(1., -1., 1.),
                        c(1., 1., 1.),
                        c(-1., 1., 1.),
                    ],
                ),
                (
                    vec3(0.0, 0.0, -1.0),
                    [
                        c(-1., -1., -1.),
                        c(-1., 1., -1.),
                        c(1., 1., -1.),
                        c(1., -1., -1.),
                    ],
                ),
            ];
            for (n, q) in faces {
                m.quad(q[0], q[1], q[2], q[3], nf(n), p.color);
            }
        }
        Shape::Cyl(rb, rt, h) => {
            const SEG: usize = 10;
            let ring = |r: f32, y: f32, k: usize| {
                let a = k as f32 / SEG as f32 * std::f32::consts::TAU;
                vec3(a.cos() * r, y, a.sin() * r)
            };
            for k in 0..SEG {
                let (b0, b1) = (ring(rb, 0.0, k), ring(rb, 0.0, k + 1));
                let (t0, t1) = (ring(rt, h, k), ring(rt, h, k + 1));
                let mid = (k as f32 + 0.5) / SEG as f32 * std::f32::consts::TAU;
                let n = vec3(mid.cos(), (rb - rt) / h.max(0.001), mid.sin());
                m.quad(xf(b0), xf(t0), xf(t1), xf(b1), nf(n), p.color);
                if rt > 0.0 {
                    m.tri(xf(vec3(0.0, h, 0.0)), xf(t1), xf(t0), nf(Vec3::Y), p.color);
                }
                m.tri(xf(Vec3::ZERO), xf(b0), xf(b1), nf(-Vec3::Y), p.color);
            }
        }
        Shape::Sphere(r) => {
            const LAT: usize = 6;
            const LON: usize = 10;
            let pt = |i: usize, j: usize| {
                let th = i as f32 / LAT as f32 * std::f32::consts::PI;
                let ph = j as f32 / LON as f32 * std::f32::consts::TAU;
                vec3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin())
            };
            for i in 0..LAT {
                for j in 0..LON {
                    let (a, b, c, d) = (pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1));
                    let n = (a + b + c + d).normalize();
                    m.quad(xf(a * r), xf(b * r), xf(c * r), xf(d * r), nf(n), p.color);
                }
            }
        }
    }
}

fn build(parts: &[Part]) -> MeshBuf {
    let mut m = MeshBuf {
        v: Vec::new(),
        i: Vec::new(),
        tris: Vec::new(),
    };
    for p in parts {
        add_part(&mut m, p);
    }
    m
}

/// A model's triangles, unlit, for rendering its icon.
pub(super) fn triangles(parts: &[Part]) -> Vec<Tri> {
    build(parts).tris
}

fn bake(parts: &[Part]) -> (Mesh, Vec3, Vec3) {
    let m = build(parts);
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for v in &m.v {
        lo = lo.min(v.position);
        hi = hi.max(v.position);
    }
    (
        Mesh {
            vertices: m.v,
            indices: m.i,
            texture: None,
        },
        lo,
        hi,
    )
}

// ------------------------------------------------------------------ public API

pub struct ItemModels {
    meshes: HashMap<ItemId, (Mesh, Vec3, Vec3)>,
    /// Coin piles by `icons::coin_tier`, baked on first use.
    coin_meshes: HashMap<usize, (Mesh, Vec3, Vec3)>,
    icons: Option<crate::assets::icons::Icons>,
    /// Skill, prayer and spell glyphs for the side panel.
    glyphs: Option<crate::assets::glyphs::Glyphs>,
}

impl ItemModels {
    pub fn new() -> Self {
        Self {
            meshes: HashMap::new(),
            coin_meshes: HashMap::new(),
            icons: None,
            glyphs: None,
        }
    }

    fn mesh(&mut self, id: ItemId) -> &(Mesh, Vec3, Vec3) {
        self.meshes
            .entry(id)
            .or_insert_with(|| bake(&item_model(id)))
    }

    /// Draws a stack lying on the ground. `seed` varies the angle so piles look natural.
    /// Coins show a pile sized to the amount, like their icon.
    pub fn draw_ground(&mut self, stack: crate::types::ItemStack, pos: Vec3, seed: usize) {
        let yaw = (seed.wrapping_mul(2654435761) % 628) as f32 / 100.0;
        let (mesh, ..) = if stack.id == ItemId::Coins && !stack.noted {
            let tier = crate::assets::icons::coin_tier(stack.amount);
            self.coin_meshes
                .entry(tier)
                .or_insert_with(|| bake(&coin_pile(tier)))
        } else {
            self.mesh(stack.id)
        };
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.push_model_matrix(
            Mat4::from_translation(pos + vec3(0.0, 0.005, 0.0))
                * Mat4::from_rotation_y(yaw)
                * Mat4::from_scale(Vec3::splat(1.25)),
        );
        draw_mesh(mesh);
        gl.pop_model_matrix();
    }

    /// Renders every item's icon from its model (falling back to the painted 2D icon).
    /// Call once after the window exists.
    pub fn build_icons(&mut self, items: &[ItemId]) {
        self.icons = Some(crate::assets::icons::Icons::build(items));
        self.glyphs = Some(crate::assets::glyphs::Glyphs::build());
    }

    /// Draws a side-panel glyph into a `size`-pixel square, tinted. Nothing before
    /// `build_icons`.
    pub fn draw_glyph(
        &self,
        g: crate::assets::glyphs::Glyph,
        x: f32,
        y: f32,
        size: f32,
        tint: Color,
    ) {
        if let Some(glyphs) = &self.glyphs {
            glyphs.draw(g, x, y, size, tint);
        }
    }

    /// A stack's icon: like `draw_icon`, but coins show a pile sized to the amount.
    pub fn draw_stack_icon(&self, stack: crate::types::ItemStack, x: f32, y: f32, size: f32) {
        match &self.icons {
            Some(icons) => icons.draw_stack(stack.id, stack.amount, x, y, size),
            None => self.draw_icon(stack.id, x, y, size),
        }
    }

    /// Draws an item's icon into a `size`-pixel square.
    pub fn draw_icon(&self, id: ItemId, x: f32, y: f32, size: f32) {
        match &self.icons {
            Some(icons) => icons.draw(id, x, y, size),
            None => draw_rectangle(
                x + size * 0.2,
                y + size * 0.2,
                size * 0.6,
                size * 0.6,
                crate::render::palette::item_color(id),
            ),
        }
    }
}

/// Every item in the game (used to build the icon atlas and by the tests).
pub fn all_items() -> Vec<ItemId> {
    ItemId::ALL.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_piles_grow_with_the_stack() {
        use crate::assets::icons::COIN_TIERS;
        let sizes: Vec<usize> = (0..COIN_TIERS.len()).map(|t| coin_pile(t).len()).collect();
        assert!(
            sizes.windows(2).all(|w| w[0] < w[1]),
            "each tier adds coins: {sizes:?}"
        );
        assert_eq!(sizes[0], 1, "a single coin is one coin");
        for t in 0..COIN_TIERS.len() {
            let (_, lo, hi) = bake(&coin_pile(t));
            assert!(lo.y >= -0.05 && (hi - lo).max_element() < 0.9, "tier {t}");
        }
    }

    #[test]
    fn every_item_has_a_distinct_model() {
        let items = all_items();
        let mut seen: HashMap<Vec<u32>, ItemId> = HashMap::new();
        for id in items {
            let (mesh, lo, hi) = bake(&item_model(id));
            assert!(!mesh.vertices.is_empty(), "{:?} has no model", id);
            assert!(mesh.vertices.len() < u16::MAX as usize);
            assert!(lo.y >= -0.05, "{:?} sinks into the ground", id);
            assert!(
                (hi - lo).max_element() < 0.9,
                "{:?} is bigger than a tile",
                id
            );
            // Fingerprint shape + colours; no two items may look identical.
            let fp: Vec<u32> = mesh
                .vertices
                .iter()
                .flat_map(|v| {
                    [
                        (v.position.x * 1000.0) as i32 as u32,
                        (v.position.z * 1000.0) as i32 as u32,
                        u32::from_le_bytes(v.color),
                    ]
                })
                .collect();
            if let Some(other) = seen.insert(fp, id) {
                panic!("{:?} and {:?} have identical models", other, id);
            }
        }
    }
}
