//! Procedurally painted 32x32 texture atlas (16x16 tiles of 32px = 512x512).
//! No image files are needed; every block and item sprite is generated here.

use macroquad::prelude::*;

pub const TILE_SIZE: usize = 32;
pub const ATLAS_TILES: usize = 16;
pub const ATLAS_PX: usize = TILE_SIZE * ATLAS_TILES;

pub struct TextureAtlas {
    pub texture: Texture2D,
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Noise in [0, 1) scaled to `range / 255`.
fn n(x: i32, y: i32, seed: u32, range: u32) -> f32 {
    (hash(x, y, seed) % range) as f32 / 255.0
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0), 1.0)
}

fn dist(x: i32, y: i32, cx: f32, cy: f32) -> f32 {
    ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt()
}

/// True when (x, y) lies on the bottom-left to top-right diagonal within `w` pixels.
fn on_diag(x: i32, y: i32, w: i32) -> bool {
    (x - (31 - y)).abs() <= w
}

const HANDLE: Color = Color::new(0.56, 0.38, 0.18, 1.0);

fn grass_top(x: i32, y: i32) -> Color {
    let v = n(x, y, 1, 30);
    rgb(0.30 + v * 0.5, 0.66 + v, 0.18 + v * 0.3)
}

fn dirt(x: i32, y: i32) -> Color {
    let v = n(x, y, 3, 28);
    let pebble = if hash(x / 3, y / 3, 4) % 11 == 0 {
        -0.08
    } else {
        0.0
    };
    rgb(
        0.50 + v + pebble,
        0.34 + v * 0.8 + pebble,
        0.20 + v * 0.6 + pebble,
    )
}

fn stone(x: i32, y: i32) -> Color {
    let v = 0.48
        + n(x / 2, y, 6, 24)
        + if hash(x / 4, y / 3, 7) % 9 == 0 {
            -0.06
        } else {
            0.0
        };
    rgb(v, v, v)
}

fn cobble(x: i32, y: i32) -> Color {
    let ox = if (y / 8) % 2 == 0 { 0 } else { 4 };
    let border = (x + ox) % 8 == 0 || y % 8 == 0;
    let tone = n((x + ox) / 8, y / 8, 8, 35) + n(x, y, 9, 12);
    let v = if border { 0.26 } else { 0.42 + tone };
    rgb(v, v, v)
}

fn planks(x: i32, y: i32) -> Color {
    if y % 8 == 0 {
        return rgb(0.34, 0.22, 0.10);
    }
    let seam = (x + (y / 8) * 11) % 32 == 0;
    if seam {
        return rgb(0.40, 0.27, 0.13);
    }
    let grain = n(x / 3, y, 10, 22);
    rgb(0.66 + grain, 0.50 + grain * 0.8, 0.28 + grain * 0.5)
}

fn ore(x: i32, y: i32, seed: u32, freq: u32, col: Color) -> Color {
    if hash(x / 3, y / 3, seed) % freq == 0 && (3..29).contains(&x) && (3..29).contains(&y) {
        let v = n(x, y, seed + 1, 30);
        rgb(col.r + v, col.g + v, col.b + v)
    } else {
        stone(x, y)
    }
}

impl TextureAtlas {
    pub fn generate() -> Self {
        let mut img = Image::gen_image_color(ATLAS_PX as u16, ATLAS_PX as u16, BLANK);
        let mut tile = |slot: usize, f: &dyn Fn(i32, i32) -> Color| {
            let tx = (slot % ATLAS_TILES) * TILE_SIZE;
            let ty = (slot / ATLAS_TILES) * TILE_SIZE;
            for y in 0..TILE_SIZE {
                for x in 0..TILE_SIZE {
                    img.set_pixel((tx + x) as u32, (ty + y) as u32, f(x as i32, y as i32));
                }
            }
        };

        // ---------------- Blocks ----------------
        tile(0, &grass_top);
        tile(1, &dirt);
        tile(2, &|x, y| {
            let fringe = 5 + (hash(x, 0, 5) % 6) as i32;
            if y < fringe {
                grass_top(x, y)
            } else {
                dirt(x, y)
            }
        });
        tile(3, &stone);
        tile(4, &cobble);
        tile(5, &planks);
        tile(6, &|x, y| {
            // log bark
            let ridge = if (x + hash(0, y / 6, 11) as i32 % 2) % 5 == 0 {
                -0.09
            } else {
                0.03
            };
            let v = n(x, y / 2, 11, 20);
            rgb(
                0.38 + ridge + v,
                0.27 + ridge + v * 0.7,
                0.14 + ridge + v * 0.4,
            )
        });
        tile(7, &|x, y| {
            // log end rings
            let d = dist(x, y, 15.5, 15.5);
            if d > 13.5 {
                rgb(0.35, 0.24, 0.12)
            } else if (d as i32) % 4 == 0 {
                rgb(0.58, 0.44, 0.24)
            } else {
                rgb(0.70, 0.55, 0.32)
            }
        });
        tile(8, &|x, y| {
            let h = hash(x / 2, y / 2, 12) % 7;
            if h == 0 {
                Color::new(0.0, 0.0, 0.0, 0.0)
            } else if h < 3 {
                rgb(0.10, 0.36, 0.08)
            } else {
                rgb(0.20 + n(x, y, 13, 20), 0.58 + n(x, y, 14, 30), 0.14)
            }
        });
        tile(9, &|x, y| {
            let v = n(x, y, 14, 18);
            rgb(0.86 + v, 0.80 + v, 0.56 + v)
        });
        tile(10, &|x, y| {
            let wave = ((x as f32 * 0.35).sin() + (y as f32 * 0.35).cos()) * 0.04;
            Color::new(0.14 + wave, 0.34 + wave, 0.88 + wave, 0.70)
        });
        tile(11, &|x, y| {
            let v = n(x / 2, y / 2, 15, 70);
            rgb(0.10 + v, 0.10 + v, 0.10 + v)
        });
        tile(12, &|x, y| ore(x, y, 16, 5, rgb(0.08, 0.08, 0.10)));
        tile(13, &|x, y| ore(x, y, 17, 6, rgb(0.78, 0.60, 0.48)));
        tile(14, &|x, y| ore(x, y, 18, 8, rgb(0.30, 0.86, 0.84)));
        tile(15, &|x, y| {
            // crafting table top: framed planks with a grid
            if !(3..=28).contains(&x) || !(3..=28).contains(&y) {
                rgb(0.45, 0.30, 0.15)
            } else if (x - 3) % 9 == 0 || (y - 3) % 9 == 0 {
                rgb(0.25, 0.16, 0.08)
            } else {
                planks(x, y)
            }
        });
        tile(16, &|x, y| {
            // torch sprite
            if (14..=17).contains(&x) && (8..=30).contains(&y) {
                if y < 13 {
                    rgb(1.0, 0.86 + n(x, y, 19, 30), 0.30)
                } else {
                    HANDLE
                }
            } else if dist(x, y, 15.5, 9.0) < 4.0 {
                Color::new(1.0, 0.75, 0.2, 0.55)
            } else {
                BLANK
            }
        });
        tile(17, &|x, y| {
            let streak = if hash(x / 2, y / 3, 20) % 6 == 0 {
                0.14
            } else {
                0.0
            };
            rgb(0.10 + streak, 0.06 + streak * 0.3, 0.18 + streak * 1.4)
        });
        tile(18, &|x, y| {
            // cinderrock: dark basalt with glowing ember veins
            let vein = ((x as f32 * 0.4 + (y as f32 * 0.25).sin() * 3.0).sin()).abs() < 0.12;
            if vein && hash(x / 2, y / 2, 21) % 3 != 0 {
                rgb(0.95, 0.42 + n(x, y, 22, 40), 0.10)
            } else {
                let v = n(x / 2, y / 2, 23, 30);
                rgb(0.22 + v, 0.17 + v, 0.18 + v)
            }
        });
        tile(19, &|x, y| {
            // glowshard: pale crystal facets
            let facet = ((x / 6 + y / 5) % 3) as f32 * 0.06;
            if hash(x / 4, y / 4, 24) % 5 == 0 {
                rgb(0.55, 0.85, 0.95)
            } else {
                rgb(0.80 + facet, 0.96, 0.92 + facet)
            }
        });
        tile(20, &|x, y| {
            let swirl = (((x as f32 * 0.3).sin() + (y as f32 * 0.3).cos()) * 0.15).abs();
            Color::new(0.20 + swirl, 0.75 + swirl, 0.65 + swirl * 0.5, 0.72)
        });
        tile(21, &|x, y| {
            // furnace front
            if (8..=23).contains(&x) && (18..=26).contains(&y) {
                rgb(0.10, 0.10, 0.10)
            } else if (8..=23).contains(&x) && (7..=11).contains(&y) {
                rgb(0.20, 0.20, 0.20)
            } else {
                cobble(x, y)
            }
        });
        tile(22, &|x, y| {
            let wave = (((x as f32 * 0.4).sin() + (y as f32 * 0.4).cos()) * 0.15).abs();
            rgb(0.95, 0.32 + wave * 2.0, 0.05)
        });
        tile(23, &|x, y| {
            if !(2..=29).contains(&x) || !(2..=29).contains(&y) {
                Color::new(0.85, 0.95, 0.98, 0.9)
            } else if (10..=12).contains(&(x + y)) || (22..=23).contains(&(x + y)) {
                Color::new(0.95, 1.0, 1.0, 0.75)
            } else {
                Color::new(0.8, 0.92, 0.96, 0.10)
            }
        });
        tile(24, &|x, y| {
            let weave = if (x / 2 + y / 2) % 2 == 0 {
                0.04
            } else {
                -0.04
            };
            let v = 0.88 + weave + n(x, y, 27, 14);
            rgb(v, v, v)
        });
        tile(25, &|x, y| {
            // TNT side
            if (10..=21).contains(&y) {
                if (12..=19).contains(&y)
                    && (6..=25).contains(&x)
                    && hash(x / 3, y / 4, 26) % 2 == 0
                {
                    rgb(0.15, 0.15, 0.15)
                } else {
                    rgb(0.92, 0.92, 0.92)
                }
            } else {
                let stripe = if x % 4 == 0 { -0.10 } else { 0.0 };
                rgb(0.85 + stripe, 0.16, 0.14)
            }
        });
        tile(26, &|x, y| {
            if (x - 16).abs() < 3 && (y - 16).abs() < 3 {
                rgb(0.15, 0.15, 0.15)
            } else {
                rgb(0.82, 0.18, 0.16)
            }
        });
        tile(27, &|x, y| {
            let stem = (15..=16).contains(&x) && (16..=31).contains(&y);
            let leaves = dist(x, y, 15.5, 12.0) < 7.5 && hash(x, y, 29) % 4 != 0;
            if stem {
                rgb(0.45, 0.30, 0.14)
            } else if leaves {
                rgb(0.24, 0.62, 0.16)
            } else {
                BLANK
            }
        });
        tile(28, &|x, y| {
            // chest side with latch
            if x < 2 || x > 29 || y < 2 || y > 29 || y == 12 {
                rgb(0.24, 0.15, 0.06)
            } else if (14..=17).contains(&x) && (10..=15).contains(&y) {
                rgb(0.82, 0.82, 0.85)
            } else {
                let v = n(x, y, 30, 16);
                rgb(0.64 + v, 0.46 + v * 0.8, 0.22 + v * 0.5)
            }
        });
        tile(29, &|x, y| {
            // crafting table side: planks with tools hanging
            if (6..=9).contains(&x) && (8..=24).contains(&y) {
                HANDLE
            } else if (20..=26).contains(&x) && (6..=12).contains(&y) {
                rgb(0.55, 0.55, 0.58)
            } else if (22..=23).contains(&x) && (12..=24).contains(&y) {
                HANDLE
            } else if y < 4 {
                rgb(0.45, 0.30, 0.15)
            } else {
                planks(x, y)
            }
        });
        tile(30, &cobble); // furnace side
        tile(31, &|x, y| {
            // chest top
            if x < 2 || x > 29 || y < 2 || y > 29 {
                rgb(0.24, 0.15, 0.06)
            } else {
                let v = n(x, y, 31, 16);
                rgb(0.60 + v, 0.43 + v * 0.8, 0.20 + v * 0.5)
            }
        });

        // ---------------- Items ----------------
        tile(32, &|x, y| {
            if on_diag(x, y, 1) && (6..=25).contains(&x) {
                HANDLE
            } else {
                BLANK
            }
        });
        tile(33, &|x, y| {
            if dist(x, y, 16.0, 16.0) < 9.0 - (hash(x, y, 32) % 3) as f32 {
                rgb(0.14 + n(x, y, 33, 20), 0.14, 0.16)
            } else {
                BLANK
            }
        });
        tile(34, &|x, y| {
            if (7..=24).contains(&x) && (11..=21).contains(&y) {
                if y < 15 {
                    rgb(0.92, 0.92, 0.94)
                } else {
                    rgb(0.72, 0.72, 0.75)
                }
            } else {
                BLANK
            }
        });
        tile(35, &|x, y| {
            let d = (x - 16).abs() + (y - 16).abs();
            if d < 10 {
                if x < 16 && y < 16 {
                    rgb(0.70, 1.0, 1.0)
                } else {
                    rgb(0.30, 0.90, 0.88)
                }
            } else {
                BLANK
            }
        });
        tile(36, &|x, y| {
            if dist(x, y, 15.0, 16.0) < 9.0 && x < 26 {
                if dist(x, y, 21.0, 18.0) < 3.0 {
                    rgb(0.96, 0.92, 0.86)
                } else {
                    rgb(0.92, 0.52, 0.52)
                }
            } else {
                BLANK
            }
        });
        tile(37, &|x, y| {
            if dist(x, y, 15.0, 16.0) < 9.0 && x < 26 {
                if dist(x, y, 21.0, 18.0) < 3.0 {
                    rgb(0.96, 0.92, 0.86)
                } else {
                    rgb(0.62, 0.38, 0.20)
                }
            } else {
                BLANK
            }
        });
        tile(38, &|x, y| {
            if (9..=22).contains(&x) && (9..=22).contains(&y) && (x < 14 || y > 17) {
                rgb(0.75, 0.75, 0.78)
            } else if dist(x, y, 22.0, 10.0) < 3.5 {
                rgb(0.25, 0.25, 0.28)
            } else {
                BLANK
            }
        });

        // Tools 40..55: pickaxe, axe, shovel, sword x (wood, stone, iron, diamond)
        let tier_colors = [
            rgb(0.66, 0.50, 0.28),
            rgb(0.55, 0.55, 0.55),
            rgb(0.88, 0.88, 0.90),
            rgb(0.30, 0.94, 0.92),
        ];
        for (t, &head) in tier_colors.iter().enumerate() {
            tile(40 + t, &move |x, y| {
                let handle = on_diag(x, y, 1) && (5..=23).contains(&x);
                let pick = (33..=37).contains(&(x + y)) && x >= 11 && y <= 20
                    || (x >= 21 && (4..=9).contains(&y) && x <= 27);
                if pick && (x + y >= 28) {
                    head
                } else if handle {
                    HANDLE
                } else {
                    BLANK
                }
            });
            tile(44 + t, &move |x, y| {
                let handle = on_diag(x, y, 1) && (5..=24).contains(&x);
                let blade = (15..=25).contains(&x) && (6..=16).contains(&y) && x + y >= 26;
                if blade {
                    head
                } else if handle {
                    HANDLE
                } else {
                    BLANK
                }
            });
            tile(48 + t, &move |x, y| {
                let handle = on_diag(x, y, 1) && (5..=21).contains(&x);
                let scoop = dist(x, y, 23.0, 9.0) < 5.5;
                if scoop {
                    head
                } else if handle {
                    HANDLE
                } else {
                    BLANK
                }
            });
            tile(52 + t, &move |x, y| {
                let handle = on_diag(x, y, 1) && (5..=11).contains(&x);
                let guard =
                    (29..=31).contains(&(x + y)) && (8..=16).contains(&x) && (x - y).abs() < 8;
                let blade = on_diag(x, y, 2) && (12..=27).contains(&x);
                if blade {
                    head
                } else if guard || handle {
                    HANDLE
                } else {
                    BLANK
                }
            });
        }

        tile(56, &|x, y| {
            if dist(x, y, 16.0, 18.0) < 9.0 && hash(x, y, 28) % 3 != 0 {
                rgb(0.32, 0.32, 0.34)
            } else {
                BLANK
            }
        });
        tile(57, &|x, y| {
            let shaft = on_diag(x, y, 2) && (7..=24).contains(&x);
            if shaft || dist(x, y, 8.0, 23.0) < 4.5 || dist(x, y, 23.0, 8.0) < 4.5 {
                rgb(0.92, 0.91, 0.86)
            } else {
                BLANK
            }
        });
        tile(58, &|x, y| {
            if on_diag(x, y, 4) && (7..=26).contains(&x) {
                if on_diag(x, y, 0) {
                    rgb(0.75, 0.75, 0.78)
                } else {
                    rgb(0.95, 0.95, 0.98)
                }
            } else {
                BLANK
            }
        });

        // Armor 60..63 iron, 64..67 diamond (helmet, chestplate, leggings, boots)
        for (base, col) in [
            (60usize, rgb(0.84, 0.84, 0.88)),
            (64usize, rgb(0.28, 0.92, 0.90)),
        ] {
            tile(base, &move |x, y| {
                let shell = (7..=24).contains(&x) && (8..=20).contains(&y);
                let visor = (11..=20).contains(&x) && (14..=20).contains(&y);
                if shell && !visor { col } else { BLANK }
            });
            tile(base + 1, &move |x, y| {
                let body = (6..=25).contains(&x) && (6..=26).contains(&y);
                let neck = (12..=19).contains(&x) && y <= 10;
                let arms = (10..=21).contains(&x) && (6..=12).contains(&y) && !(x <= 11 || x >= 20);
                if body && !neck && !arms { col } else { BLANK }
            });
            tile(base + 2, &move |x, y| {
                let waist = (8..=23).contains(&x) && (5..=10).contains(&y);
                let legs =
                    ((8..=14).contains(&x) || (17..=23).contains(&x)) && (5..=27).contains(&y);
                if waist || legs { col } else { BLANK }
            });
            tile(base + 3, &move |x, y| {
                let left = (5..=12).contains(&x) && (14..=25).contains(&y)
                    || (5..=14).contains(&x) && (21..=25).contains(&y);
                let right = (19..=26).contains(&x) && (14..=25).contains(&y)
                    || (17..=26).contains(&x) && (21..=25).contains(&y);
                if left || right { col } else { BLANK }
            });
        }

        let texture = Texture2D::from_image(&img);
        texture.set_filter(FilterMode::Nearest);
        Self { texture }
    }

    /// UV rectangle (min, max) for an atlas slot, inset slightly to avoid bleeding.
    pub fn uv_rect(slot: usize) -> (Vec2, Vec2) {
        let step = 1.0 / ATLAS_TILES as f32;
        let tx = (slot % ATLAS_TILES) as f32 * step;
        let ty = (slot / ATLAS_TILES) as f32 * step;
        let pad = 0.0005;
        (
            vec2(tx + pad, ty + pad),
            vec2(tx + step - pad, ty + step - pad),
        )
    }
}
