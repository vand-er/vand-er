//! The icon atlas for every item (inventory, bank, shop, equipment, trade), and the flat
//! 2D pixel-art icons painted by hand. The atlas renders each icon from the item's ground
//! model (model_icons.rs); the painted icon here is the fallback when a model is too small.
//!
//! Each icon is painted on a 24x24 grid from simple shapes, then gets an automatic dark
//! outline and a soft drop shadow, and is shown at 2x with nearest-neighbour filtering.
//! `paint` is an exhaustive match, so a new item without an icon fails to compile.

use crate::types::ItemId;
use macroquad::prelude::*;
use std::collections::HashMap;

pub const GRID: usize = 24;
const COLS: usize = 16;

type Px = Option<[f32; 3]>;

pub(super) struct Canvas {
    px: [[Px; GRID]; GRID],
}

pub(super) fn c(r: u8, g: u8, b: u8) -> [f32; 3] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}
pub(super) fn mul(a: [f32; 3], f: f32) -> [f32; 3] {
    [
        (a[0] * f).min(1.0),
        (a[1] * f).min(1.0),
        (a[2] * f).min(1.0),
    ]
}

impl Canvas {
    pub(super) fn new() -> Self {
        Self {
            px: [[None; GRID]; GRID],
        }
    }
    pub(super) fn set(&mut self, x: i32, y: i32, col: [f32; 3]) {
        if (0..GRID as i32).contains(&x) && (0..GRID as i32).contains(&y) {
            self.px[y as usize][x as usize] = Some(col);
        }
    }
    pub(super) fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, col: [f32; 3]) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, col);
            }
        }
    }
    /// Rectangle with a light top-left edge and dark bottom-right edge.
    pub(super) fn block(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, col: [f32; 3]) {
        self.rect(x0, y0, x1, y1, col);
        self.rect(x0, y0, x1, y0, mul(col, 1.25));
        self.rect(x0, y0, x0, y1, mul(col, 1.15));
        self.rect(x0, y1, x1, y1, mul(col, 0.7));
        self.rect(x1, y0, x1, y1, mul(col, 0.8));
    }
    pub(super) fn disc(&mut self, cx: f32, cy: f32, r: f32, col: [f32; 3]) {
        for y in 0..GRID as i32 {
            for x in 0..GRID as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d2 = dx * dx + dy * dy;
                if d2 <= r * r {
                    // Spherical shading: light from the top-left.
                    let shade = 1.0 + (-(dx + dy) / (r * 2.0)).clamp(-0.4, 0.35);
                    self.set(x, y, mul(col, shade));
                }
            }
        }
    }
    pub(super) fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: [f32; 3]) {
        for y in 0..GRID as i32 {
            for x in 0..GRID as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    let shade = 1.0 + (-(dx + dy) * 0.25).clamp(-0.35, 0.3);
                    self.set(x, y, mul(col, shade));
                }
            }
        }
    }
    /// A thick line; `w` is the half-width.
    pub(super) fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, col: [f32; 3]) {
        let steps = ((x1 - x0).abs().max((y1 - y0).abs()) * 3.0) as i32 + 1;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            let r = w.ceil() as i32;
            for oy in -r..=r {
                for ox in -r..=r {
                    if ((ox * ox + oy * oy) as f32) <= w * w + 0.3 {
                        self.set(
                            (x + ox as f32).round() as i32,
                            (y + oy as f32).round() as i32,
                            col,
                        );
                    }
                }
            }
        }
    }
    pub(super) fn poly(&mut self, pts: &[(f32, f32)], col: [f32; 3]) {
        for y in 0..GRID as i32 {
            for x in 0..GRID as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                if inside {
                    self.set(x, y, col);
                }
            }
        }
    }
}

// Palette
pub(super) fn wood() -> [f32; 3] {
    c(130, 86, 44)
}
pub(super) fn dark_wood() -> [f32; 3] {
    c(88, 56, 30)
}
pub(super) fn gold() -> [f32; 3] {
    c(226, 184, 62)
}
pub(super) fn steel() -> [f32; 3] {
    c(186, 190, 198)
}
pub(super) fn bone() -> [f32; 3] {
    c(232, 226, 204)
}
pub(super) fn paper() -> [f32; 3] {
    c(238, 228, 196)
}
pub(super) fn stone() -> [f32; 3] {
    c(140, 134, 126)
}
const BRONZE: [f32; 3] = [0.72, 0.45, 0.2];
const IRON: [f32; 3] = [0.55, 0.55, 0.58];
const STEEL_M: [f32; 3] = [0.7, 0.72, 0.76];
const COBALT: [f32; 3] = [0.25, 0.4, 0.85];
const ORICHALCUM: [f32; 3] = [0.35, 0.65, 0.45];
const STARMETAL: [f32; 3] = [0.35, 0.8, 0.9];

// ------------------------------------------------------------------ shapes

pub(super) fn blade(k: &mut Canvas, from: (f32, f32), to: (f32, f32), w: f32, col: [f32; 3]) {
    k.line(from.0, from.1, to.0, to.1, w, col);
    // Bright edge along the blade.
    k.line(
        from.0 - 0.6,
        from.1 - 0.6,
        to.0 - 0.6,
        to.1 - 0.6,
        0.2,
        mul(col, 1.35),
    );
}

pub(super) fn hilt(k: &mut Canvas, at: (f32, f32), guard: [f32; 3]) {
    k.line(at.0 - 2.5, at.1 - 2.5, at.0 + 2.5, at.1 + 2.5, 0.8, guard);
    k.line(
        at.0 - 1.0,
        at.1 + 1.0,
        at.0 - 4.0,
        at.1 + 4.0,
        0.9,
        c(96, 60, 32),
    );
    k.disc(at.0 - 4.5, at.1 + 4.5, 1.3, guard);
}

pub(super) fn sword(k: &mut Canvas, col: [f32; 3]) {
    blade(k, (8.0, 15.0), (20.0, 3.0), 1.2, col);
    hilt(k, (7.5, 15.5), gold());
}

fn scimitar(k: &mut Canvas, col: [f32; 3]) {
    let pts = [
        (8.0, 15.0),
        (11.0, 11.0),
        (14.0, 7.5),
        (17.0, 5.0),
        (20.5, 3.5),
    ];
    for w in pts.windows(2) {
        k.line(w[0].0, w[0].1, w[1].0, w[1].1, 1.4, col);
        k.line(
            w[0].0 - 0.8,
            w[0].1 - 0.9,
            w[1].0 - 0.8,
            w[1].1 - 0.9,
            0.2,
            mul(col, 1.35),
        );
    }
    hilt(k, (7.5, 15.5), mul(col, 0.75));
}

fn dagger(k: &mut Canvas, col: [f32; 3]) {
    blade(k, (9.0, 14.0), (16.0, 7.0), 1.1, col);
    hilt(k, (8.5, 14.5), mul(col, 0.75));
}

pub(super) fn axe(k: &mut Canvas, head: [f32; 3]) {
    k.line(5.0, 20.0, 16.0, 5.0, 0.9, wood());
    k.poly(
        &[
            (13.0, 3.0),
            (20.0, 4.0),
            (21.0, 11.0),
            (16.0, 10.0),
            (14.0, 7.0),
        ],
        head,
    );
    k.line(14.0, 4.0, 19.5, 4.5, 0.3, mul(head, 1.35));
}

pub(super) fn pickaxe(k: &mut Canvas, head: [f32; 3]) {
    k.line(6.0, 21.0, 15.0, 6.0, 0.9, wood());
    k.line(4.0, 9.0, 10.0, 4.5, 1.0, head);
    k.line(10.0, 4.5, 16.0, 4.5, 1.2, head);
    k.line(16.0, 4.5, 21.0, 9.5, 1.0, head);
    k.line(5.0, 8.0, 15.0, 3.6, 0.2, mul(head, 1.35));
}

fn platebody(k: &mut Canvas, col: [f32; 3], trim: Option<[f32; 3]>) {
    k.poly(
        &[
            (4.0, 5.0),
            (9.0, 3.0),
            (15.0, 3.0),
            (20.0, 5.0),
            (21.0, 12.0),
            (18.0, 12.0),
            (17.5, 21.0),
            (6.5, 21.0),
            (6.0, 12.0),
            (3.0, 12.0),
        ],
        col,
    );
    k.poly(&[(9.0, 3.0), (15.0, 3.0), (12.0, 7.0)], c(30, 26, 22));
    k.line(12.0, 8.0, 12.0, 20.0, 0.3, mul(col, 0.75));
    k.line(5.0, 5.5, 9.0, 4.0, 0.3, mul(col, 1.35));
    if let Some(t) = trim {
        k.line(6.5, 20.5, 17.5, 20.5, 0.6, t);
        k.line(12.0, 8.0, 12.0, 20.0, 0.5, t);
        k.line(4.0, 5.0, 9.0, 3.0, 0.5, t);
        k.line(15.0, 3.0, 20.0, 5.0, 0.5, t);
    }
}

fn platelegs(k: &mut Canvas, col: [f32; 3], trim: Option<[f32; 3]>) {
    k.block(6, 3, 18, 6, col);
    k.poly(&[(6.0, 6.0), (11.5, 6.0), (11.0, 21.0), (6.5, 21.0)], col);
    k.poly(
        &[(12.5, 6.0), (18.0, 6.0), (17.5, 21.0), (13.0, 21.0)],
        mul(col, 0.9),
    );
    k.line(7.0, 7.0, 7.0, 20.0, 0.3, mul(col, 1.3));
    if let Some(t) = trim {
        k.rect(6, 3, 18, 3, t);
        k.rect(6, 20, 11, 20, t);
        k.rect(13, 20, 17, 20, t);
    }
}

fn helm(k: &mut Canvas, col: [f32; 3], trim: Option<[f32; 3]>) {
    k.ellipse(12.0, 9.5, 7.0, 7.0, col);
    k.rect(5, 9, 18, 19, col);
    k.rect(5, 9, 5, 19, mul(col, 1.2));
    k.rect(18, 9, 18, 19, mul(col, 0.75));
    k.rect(7, 11, 16, 12, c(25, 22, 20));
    k.rect(11, 13, 12, 17, c(25, 22, 20));
    if let Some(t) = trim {
        k.rect(5, 19, 18, 19, t);
        k.line(12.0, 3.0, 12.0, 9.0, 0.4, t);
    }
}

pub(super) fn kiteshield(k: &mut Canvas, col: [f32; 3], emblem: [f32; 3]) {
    k.poly(
        &[
            (5.0, 3.0),
            (19.0, 3.0),
            (19.0, 11.0),
            (12.0, 21.5),
            (5.0, 11.0),
        ],
        col,
    );
    k.line(5.5, 3.5, 18.5, 3.5, 0.3, mul(col, 1.35));
    k.poly(
        &[
            (9.0, 6.0),
            (15.0, 6.0),
            (15.0, 10.0),
            (12.0, 15.0),
            (9.0, 10.0),
        ],
        emblem,
    );
}

pub(super) fn logs(k: &mut Canvas, bark: [f32; 3], end: [f32; 3]) {
    for (y, x0) in [(15.0, 3.0), (9.0, 6.0)] {
        k.line(x0 + 2.0, y, x0 + 14.0, y, 3.0, bark);
        k.line(x0 + 2.0, y - 2.0, x0 + 14.0, y - 2.0, 0.4, mul(bark, 1.3));
        k.disc(x0 + 15.0, y, 3.2, end);
        k.disc(x0 + 15.0, y, 1.2, mul(end, 0.75));
    }
}

fn ore(k: &mut Canvas, speck: [f32; 3]) {
    k.poly(
        &[
            (4.0, 14.0),
            (7.0, 6.0),
            (13.0, 4.0),
            (19.0, 7.0),
            (21.0, 14.0),
            (17.0, 20.0),
            (8.0, 20.0),
        ],
        stone(),
    );
    k.line(7.0, 7.0, 13.0, 4.5, 0.4, mul(stone(), 1.3));
    for (x, y, r) in [
        (9.0, 10.0, 1.6),
        (15.0, 9.0, 1.4),
        (12.0, 15.0, 1.8),
        (17.0, 15.0, 1.2),
        (7.5, 15.5, 1.0),
    ] {
        k.disc(x, y, r, speck);
    }
}

fn rune(k: &mut Canvas, sym: [f32; 3]) {
    k.disc(12.0, 12.0, 8.5, c(176, 170, 160));
    k.line(12.0, 7.0, 12.0, 17.0, 0.9, sym);
    k.line(7.5, 12.0, 16.5, 12.0, 0.9, sym);
    k.disc(12.0, 12.0, 2.0, sym);
}

fn coins(k: &mut Canvas) {
    coin_pile(k, COIN_TIERS.len() - 1);
}

/// The stack sizes where the coins icon changes (OSRS wiki: Coins): 1, 2, 3, 4, 5, 25,
/// 100, 250, 1,000 and 10,000 or more.
pub const COIN_TIERS: [u32; 10] = [1, 2, 3, 4, 5, 25, 100, 250, 1_000, 10_000];

/// Which coin picture a stack of `amount` uses.
pub fn coin_tier(amount: u32) -> usize {
    COIN_TIERS.iter().rposition(|&t| amount >= t).unwrap_or(0)
}

/// A pile of coins growing with the tier: single coins up to five, then stacks, then a
/// heap with more and taller columns.
fn coin_pile(k: &mut Canvas, tier: usize) {
    let coin = |k: &mut Canvas, x: f32, y: f32| {
        k.ellipse(x, y, 4.0, 3.0, mul(gold(), 0.8));
        k.ellipse(x, y - 0.8, 4.0, 3.0, gold());
        k.ellipse(x, y - 1.4, 2.4, 1.4, mul(gold(), 1.2));
    };
    // Loose coins for 1 to 5.
    const LOOSE: [(f32, f32); 5] = [
        (12.0, 13.0),
        (8.0, 16.0),
        (16.0, 16.0),
        (9.0, 9.0),
        (16.0, 10.0),
    ];
    if tier < 5 {
        for &(x, y) in &LOOSE[..=tier] {
            coin(k, x, y);
        }
        return;
    }
    // Stacks: (x, base y, height in coins), more and taller with each tier.
    let stacks: &[(f32, f32, usize)] = match tier {
        5 => &[(9.0, 17.0, 3), (15.0, 17.0, 2)],
        6 => &[(8.0, 18.0, 4), (14.0, 18.0, 3), (11.0, 13.0, 2)],
        7 => &[
            (7.0, 18.0, 5),
            (13.0, 19.0, 4),
            (17.0, 15.0, 3),
            (10.0, 13.0, 2),
        ],
        8 => &[
            (6.0, 19.0, 6),
            (12.0, 19.0, 5),
            (17.0, 18.0, 6),
            (9.0, 14.0, 4),
            (15.0, 13.0, 3),
        ],
        _ => &[
            (5.0, 20.0, 7),
            (10.0, 20.0, 8),
            (15.0, 20.0, 7),
            (19.0, 19.0, 6),
            (8.0, 14.0, 6),
            (14.0, 13.0, 6),
        ],
    };
    for &(x, y, h) in stacks {
        for n in 0..h {
            coin(k, x, y - n as f32 * 1.6);
        }
    }
}

pub(super) fn vial(k: &mut Canvas, liquid: [f32; 3]) {
    k.rect(10, 3, 13, 5, c(120, 80, 45));
    k.rect(10, 6, 13, 8, c(200, 225, 230));
    k.disc(11.5, 15.0, 6.0, c(200, 225, 230));
    k.ellipse(11.5, 16.5, 5.0, 4.0, liquid);
    k.rect(8, 11, 8, 13, c(250, 255, 255));
}

fn herb(k: &mut Canvas, leaf: [f32; 3]) {
    k.line(12.0, 21.0, 12.0, 8.0, 0.6, mul(leaf, 0.7));
    for (x, y, rx, ry) in [
        (8.5, 9.0, 3.0, 5.0),
        (15.5, 9.0, 3.0, 5.0),
        (8.0, 15.0, 3.2, 2.5),
        (16.0, 15.0, 3.2, 2.5),
        (12.0, 5.0, 2.5, 3.5),
    ] {
        k.ellipse(x, y, rx, ry, leaf);
    }
}

fn letter(k: &mut Canvas, seal: [f32; 3]) {
    k.block(3, 6, 20, 18, paper());
    k.line(3.5, 6.5, 12.0, 12.0, 0.4, mul(paper(), 0.75));
    k.line(20.0, 6.5, 12.0, 12.0, 0.4, mul(paper(), 0.75));
    k.disc(12.0, 12.5, 2.4, seal);
}

/// Three slim fish side by side.
fn anchovies(k: &mut Canvas, col: [f32; 3]) {
    for (i, y) in [7.0f32, 12.0, 17.0].into_iter().enumerate() {
        let x = 5.0 + i as f32 * 1.5;
        k.ellipse(x + 6.0, y, 6.0, 1.6, col);
        k.poly(&[(x, y), (x - 3.0, y - 2.0), (x - 3.0, y + 2.0)], col);
    }
}

fn shrimps(k: &mut Canvas, col: [f32; 3]) {
    for (cx, cy) in [(8.0, 14.0), (15.0, 10.0)] {
        for i in 0..7 {
            let a = i as f32 * 0.6;
            k.disc(
                cx + a.cos() * 3.5,
                cy + a.sin() * 3.5,
                1.7 - i as f32 * 0.12,
                col,
            );
        }
    }
}

fn meat(k: &mut Canvas, col: [f32; 3]) {
    k.ellipse(11.0, 12.0, 8.0, 6.0, col);
    k.ellipse(10.0, 11.0, 4.0, 2.5, mul(col, 1.3));
    k.line(17.0, 14.0, 21.0, 18.0, 1.0, bone());
    k.disc(21.0, 18.5, 1.5, bone());
}

fn bones(k: &mut Canvas, col: [f32; 3], s: f32) {
    let (a, b) = (12.0 - 6.0 * s, 12.0 + 6.0 * s);
    k.line(a, b, b, a, 1.3 * s, col);
    for (x, y) in [
        (a - 1.5, b - 1.0),
        (a + 1.0, b + 1.5),
        (b - 1.0, a - 1.5),
        (b + 1.5, a + 1.0),
    ] {
        k.disc(x, y, 1.8 * s, col);
    }
}

fn platebody_color(id: ItemId) -> Option<([f32; 3], Option<[f32; 3]>)> {
    use ItemId as I;
    Some(match id {
        I::BronzePlatebody => (BRONZE, None),
        I::IronPlatebody => (IRON, None),
        I::StarmetalPlatebody => (STARMETAL, None),
        I::StarmetalPlatebodyG => (STARMETAL, Some(gold())),
        I::MorvanesPlatebody => (c(60, 60, 68), Some(c(120, 30, 30))),
        I::DecorativePlatebody => (c(170, 35, 35), Some(gold())),
        I::WarlordChestplate => (c(120, 95, 60), Some(gold())),
        I::GoblinMail => (c(96, 112, 78), None),
        I::LeatherBody => (c(120, 76, 40), None),
        _ => return None,
    })
}

/// Paints one item's icon.
fn paint(k: &mut Canvas, id: ItemId) {
    use ItemId as I;
    if let Some((col, trim)) = platebody_color(id) {
        platebody(k, col, trim);
        return;
    }
    match id {
        I::BronzePlatebody
        | I::IronPlatebody
        | I::StarmetalPlatebody
        | I::StarmetalPlatebodyG
        | I::MorvanesPlatebody
        | I::DecorativePlatebody
        | I::WarlordChestplate
        | I::GoblinMail
        | I::LeatherBody => {}
        I::BronzeSword => sword(k, BRONZE),
        I::IronScimitar => scimitar(k, IRON),
        I::SteelScimitar => scimitar(k, STEEL_M),
        I::CobaltScimitar => scimitar(k, COBALT),
        I::OrichalcumScimitar => scimitar(k, ORICHALCUM),
        I::StarmetalScimitar => scimitar(k, STARMETAL),
        I::VenomfangDagger => {
            dagger(k, c(50, 50, 56));
            k.line(13.0, 10.0, 16.0, 7.0, 0.5, c(100, 210, 60));
            k.disc(16.5, 12.0, 1.0, c(100, 210, 60));
        }
        I::Knife => dagger(k, steel()),
        I::WarlordGreatsword => {
            blade(k, (8.0, 15.0), (20.0, 3.0), 2.0, c(165, 155, 135));
            k.line(10.0, 13.0, 19.0, 4.0, 0.3, gold());
            hilt(k, (7.0, 16.0), gold());
        }
        I::MorvanesGreataxe => {
            k.line(4.0, 21.0, 16.0, 4.0, 0.9, dark_wood());
            k.poly(
                &[
                    (11.0, 4.0),
                    (17.0, 2.0),
                    (21.0, 8.0),
                    (19.0, 13.0),
                    (14.0, 9.0),
                ],
                c(75, 75, 82),
            );
            k.poly(
                &[(9.0, 8.0), (13.0, 10.0), (11.0, 15.0), (6.0, 13.0)],
                c(75, 75, 82),
            );
        }
        I::UlrichsFlail => {
            k.line(4.0, 21.0, 11.0, 12.0, 0.9, dark_wood());
            for (x, y) in [(12.5, 10.5), (14.0, 9.0), (15.5, 7.8)] {
                k.disc(x, y, 0.9, IRON);
            }
            k.disc(18.0, 6.0, 3.2, c(70, 70, 78));
            for (x, y) in [(18.0, 2.0), (22.0, 6.0), (14.5, 4.0), (21.0, 9.5)] {
                k.set(x as i32, y as i32, steel());
            }
        }
        I::KessasWarspear => {
            k.line(3.0, 22.0, 17.0, 7.0, 0.7, dark_wood());
            k.poly(&[(15.0, 7.0), (21.0, 2.0), (19.0, 9.0)], c(80, 80, 88));
            k.line(13.0, 6.0, 17.0, 10.5, 0.5, c(80, 80, 88));
        }
        I::VoidlashWhip => {
            k.line(3.0, 21.0, 7.0, 17.0, 1.0, c(70, 35, 80));
            let mut prev = (7.0, 17.0);
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let p = (7.0 + t * 14.0, 17.0 - t * 13.0 + (t * 9.0).sin() * 3.0);
                k.line(prev.0, prev.1, p.0, p.1, 0.7, c(120, 65, 140));
                prev = p;
            }
        }
        I::Shortbow => {
            let mut prev = (5.0, 4.0);
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let p = (
                    5.0 + t * 14.0 + (t * std::f32::consts::PI).sin() * 4.0,
                    4.0 + t * 16.0 - (t * std::f32::consts::PI).sin() * 4.0,
                );
                k.line(prev.0, prev.1, p.0, p.1, 0.8, wood());
                prev = p;
            }
            k.line(5.0, 4.0, 19.0, 20.0, 0.2, paper());
        }
        I::ArrowShaft | I::HeadlessArrow => {
            for o in [-3.0, 0.0, 3.0] {
                k.line(5.0 + o, 19.0, 17.0 + o, 7.0, 0.4, wood());
                if id == I::HeadlessArrow {
                    k.line(4.0 + o, 18.0, 6.0 + o, 21.0, 0.6, c(240, 240, 240));
                }
            }
        }
        I::BronzeArrowtips => {
            for (x, y) in [(7.0, 9.0), (15.0, 8.0), (11.0, 16.0)] {
                k.poly(
                    &[(x, y - 3.0), (x + 3.0, y + 2.5), (x - 3.0, y + 2.5)],
                    BRONZE,
                );
            }
        }
        I::Bowstring => {
            k.disc(12.0, 12.0, 7.0, c(225, 215, 185));
            k.disc(12.0, 12.0, 4.5, c(70, 55, 40));
            k.line(17.0, 15.0, 21.0, 21.0, 0.3, c(225, 215, 185));
        }
        I::UnstrungShortbow => {
            let mut prev = (5.0, 4.0);
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let p = (
                    5.0 + t * 14.0 + (t * std::f32::consts::PI).sin() * 4.0,
                    4.0 + t * 16.0 - (t * std::f32::consts::PI).sin() * 4.0,
                );
                k.line(prev.0, prev.1, p.0, p.1, 0.8, wood());
                prev = p;
            }
        }
        I::BronzeArrow => {
            for o in [-3.0, 0.0, 3.0] {
                k.line(5.0 + o, 19.0, 17.0 + o, 7.0, 0.4, wood());
                k.poly(&[(17.0 + o, 4.0), (19.0 + o, 8.0), (15.5 + o, 7.5)], BRONZE);
                k.line(4.0 + o, 18.0, 6.0 + o, 21.0, 0.6, c(240, 240, 240));
            }
        }
        I::WoodenShield => {
            k.disc(12.0, 12.0, 9.0, wood());
            k.line(4.0, 12.0, 20.0, 12.0, 0.3, dark_wood());
            k.line(12.0, 4.0, 12.0, 20.0, 0.3, dark_wood());
            k.disc(12.0, 12.0, 2.5, IRON);
        }
        I::IronKiteshield => kiteshield(k, IRON, c(165, 40, 40)),
        I::StarmetalKiteshield => kiteshield(k, STARMETAL, gold()),
        I::AntiDragonShield => {
            kiteshield(k, c(150, 150, 158), c(205, 85, 30));
            k.poly(&[(10.0, 7.0), (14.0, 7.0), (12.0, 11.0)], c(60, 60, 60));
        }
        I::BronzePlatelegs => platelegs(k, BRONZE, None),
        I::IronPlatelegs => platelegs(k, IRON, None),
        I::StarmetalPlatelegs => platelegs(k, STARMETAL, None),
        I::StarmetalPlatelegsG => platelegs(k, STARMETAL, Some(gold())),
        I::WarlordTassets => platelegs(k, c(120, 95, 60), Some(gold())),
        I::BronzeFullHelm => helm(k, BRONZE, None),
        I::IronFullHelm => helm(k, IRON, None),
        I::StarmetalFullHelm => helm(k, STARMETAL, None),
        I::StarmetalFullHelmG => helm(k, STARMETAL, Some(gold())),
        I::EmberCape => {
            k.poly(
                &[(7.0, 3.0), (17.0, 3.0), (20.0, 21.0), (4.0, 21.0)],
                c(205, 65, 20),
            );
            k.poly(
                &[
                    (9.0, 9.0),
                    (12.0, 5.0),
                    (15.0, 9.0),
                    (16.0, 19.0),
                    (8.0, 19.0),
                ],
                c(250, 160, 40),
            );
            k.poly(
                &[
                    (10.5, 14.0),
                    (12.0, 10.0),
                    (13.5, 14.0),
                    (13.5, 18.0),
                    (10.5, 18.0),
                ],
                c(255, 225, 90),
            );
            k.rect(7, 3, 17, 4, c(120, 30, 15));
        }
        I::BronzeAxe => axe(k, BRONZE),
        I::StarmetalAxe => axe(k, STARMETAL),
        I::BronzePickaxe => pickaxe(k, BRONZE),
        I::StarmetalPickaxe => pickaxe(k, STARMETAL),
        I::SmallFishingNet => {
            k.line(3.0, 21.0, 8.0, 16.0, 0.9, wood());
            k.disc(14.0, 10.0, 7.0, c(205, 195, 160));
            for i in 0..5 {
                let o = i as f32 * 3.0;
                k.line(8.0 + o, 4.0, 8.0 + o, 16.0, 0.15, dark_wood());
                k.line(8.0, 4.0 + o, 20.0, 4.0 + o, 0.15, dark_wood());
            }
        }
        I::Tinderbox => {
            k.block(5, 8, 19, 18, c(160, 125, 80));
            k.block(4, 6, 20, 9, dark_wood());
            k.rect(11, 12, 13, 14, IRON);
        }
        I::Spade => {
            k.line(4.0, 20.0, 14.0, 10.0, 0.8, wood());
            k.line(2.0, 18.0, 6.0, 22.0, 0.8, wood());
            k.poly(&[(13.0, 8.0), (18.0, 3.0), (22.0, 7.0), (17.0, 12.0)], IRON);
        }
        I::Needle => {
            k.line(5.0, 19.0, 19.0, 5.0, 0.4, steel());
            k.set(17, 6, c(40, 40, 40));
            k.line(18.0, 6.0, 21.0, 9.0, 0.3, c(170, 35, 35));
        }
        I::Hammer => {
            k.line(5.0, 20.0, 14.0, 9.0, 0.9, wood());
            k.poly(&[(10.0, 6.0), (15.0, 2.0), (21.0, 8.0), (16.0, 12.0)], IRON);
        }
        I::BoxTrap => {
            k.block(4, 7, 20, 19, c(120, 85, 45));
            for x in [7, 10, 13, 16] {
                k.rect(x, 8, x, 18, dark_wood());
            }
            k.rect(4, 7, 20, 8, dark_wood());
        }
        I::Stake => {
            k.line(5.0, 19.0, 15.0, 9.0, 1.3, wood());
            k.poly(&[(14.0, 7.0), (20.0, 4.0), (17.0, 10.0)], mul(wood(), 0.85));
        }
        I::Logs => logs(k, wood(), c(200, 160, 100)),
        I::OakLogs => logs(k, c(100, 78, 48), c(190, 150, 95)),
        I::WillowLogs => logs(k, c(112, 110, 70), c(210, 190, 130)),
        I::Plank => {
            k.poly(
                &[(3.0, 15.0), (17.0, 4.0), (21.0, 9.0), (7.0, 20.0)],
                c(180, 132, 80),
            );
            k.line(5.0, 16.5, 18.0, 6.0, 0.2, wood());
            k.line(6.5, 18.0, 19.5, 7.5, 0.2, wood());
        }
        I::Nails => {
            for (x, y) in [(6.0, 8.0), (11.0, 6.0), (15.0, 10.0)] {
                k.line(x, y, x + 3.0, y + 10.0, 0.9, c(150, 150, 158));
                k.line(x - 1.5, y, x + 1.5, y - 0.5, 0.9, c(185, 185, 195));
            }
        }
        I::GlimmerStaff => {
            k.line(5.0, 20.0, 17.0, 6.0, 1.4, c(120, 92, 60));
            k.disc(18.0, 5.0, 3.0, c(130, 220, 230));
            k.disc(17.3, 4.3, 1.0, c(230, 255, 255));
        }
        I::CopperOre => ore(k, c(215, 115, 55)),
        I::TinOre => ore(k, c(210, 215, 220)),
        I::IronOre => ore(k, c(140, 70, 50)),
        I::Coal => {
            k.disc(10.0, 13.0, 6.0, c(38, 38, 42));
            k.disc(15.5, 15.0, 4.5, c(48, 48, 52));
            k.disc(14.0, 8.5, 3.5, c(44, 44, 48));
        }
        I::RawEssence => {
            k.disc(12.0, 12.0, 8.5, c(215, 215, 228));
            k.disc(10.0, 10.0, 3.0, c(240, 240, 250));
        }
        I::Cowhide => {
            k.poly(
                &[
                    (3.0, 8.0),
                    (8.0, 3.0),
                    (17.0, 4.0),
                    (21.0, 9.0),
                    (20.0, 18.0),
                    (14.0, 21.0),
                    (5.0, 19.0),
                ],
                c(240, 236, 228),
            );
            k.ellipse(9.0, 10.0, 3.0, 2.0, c(40, 34, 30));
            k.ellipse(15.0, 15.0, 3.5, 2.5, c(40, 34, 30));
        }
        I::Leather => {
            // A tanned hide, folded once, with a stitched edge.
            k.poly(
                &[
                    (4.0, 7.0),
                    (9.0, 4.0),
                    (18.0, 5.0),
                    (20.0, 10.0),
                    (19.0, 18.0),
                    (12.0, 20.0),
                    (5.0, 18.0),
                ],
                c(150, 100, 58),
            );
            k.poly(
                &[(4.0, 7.0), (9.0, 4.0), (12.0, 20.0), (5.0, 18.0)],
                c(122, 80, 44),
            );
            k.line(9.0, 4.0, 12.0, 20.0, 0.4, c(95, 60, 32));
        }
        I::TrackingGem => {
            // A cut violet gem with a light catching its top face.
            k.poly(
                &[(12.0, 3.0), (20.0, 10.0), (12.0, 21.0), (4.0, 10.0)],
                c(130, 50, 160),
            );
            k.poly(&[(12.0, 3.0), (20.0, 10.0), (4.0, 10.0)], c(185, 110, 210));
            k.line(8.0, 7.0, 11.0, 5.0, 0.4, c(240, 220, 250));
        }
        I::Thread => {
            // A spool: wooden ends and pale thread wound between them.
            k.rect(8, 6, 16, 18, c(225, 222, 210));
            for y in [8, 11, 14] {
                k.rect(8, y, 16, y, c(195, 190, 175));
            }
            k.rect(6, 4, 18, 6, c(150, 105, 60));
            k.rect(6, 18, 18, 20, c(150, 105, 60));
            k.line(16.0, 12.0, 21.0, 16.0, 0.3, c(225, 222, 210));
        }
        I::Feather => {
            k.line(5.0, 20.0, 18.0, 4.0, 0.3, c(200, 195, 180));
            k.poly(
                &[(9.0, 13.0), (17.0, 3.0), (20.0, 6.0), (12.0, 16.0)],
                c(246, 246, 250),
            );
        }
        I::BronzeBar | I::IronBar | I::SteelBar => {
            let metal = match id {
                I::BronzeBar => BRONZE,
                I::IronBar => IRON,
                _ => STEEL_M,
            };
            k.poly(&[(4.0, 15.0), (8.0, 9.0), (20.0, 9.0), (16.0, 15.0)], metal);
            k.poly(
                &[(4.0, 15.0), (16.0, 15.0), (16.0, 18.0), (4.0, 18.0)],
                [metal[0] * 0.7, metal[1] * 0.7, metal[2] * 0.7],
            );
            k.poly(
                &[(16.0, 15.0), (20.0, 9.0), (20.0, 12.0), (16.0, 18.0)],
                [metal[0] * 0.55, metal[1] * 0.55, metal[2] * 0.55],
            );
        }
        I::SeedDibber => {
            k.line(12.0, 21.0, 12.0, 8.0, 1.2, wood());
            k.line(7.0, 6.0, 17.0, 6.0, 1.2, dark_wood());
        }
        I::FineSilk => {
            k.poly(
                &[(4.0, 9.0), (18.0, 5.0), (20.0, 15.0), (6.0, 19.0)],
                c(200, 60, 120),
            );
            k.line(6.0, 12.0, 19.0, 9.0, 0.4, c(235, 130, 180));
            k.line(7.0, 16.0, 19.0, 13.0, 0.4, c(235, 130, 180));
        }
        I::Wool => {
            k.disc(12.0, 12.0, 8.0, c(242, 242, 236));
            k.line(6.0, 9.0, 18.0, 15.0, 0.3, c(210, 210, 204));
            k.line(7.0, 15.0, 17.0, 8.0, 0.3, c(210, 210, 204));
        }
        I::Bones => bones(k, bone(), 1.0),
        I::BigBones => bones(k, bone(), 1.25),
        I::DragonBones => bones(k, c(205, 225, 195), 1.35),
        I::GrimySagewort => herb(k, c(72, 92, 42)),
        I::CleanSagewort => herb(k, c(90, 185, 60)),
        I::SagewortSeed => {
            for (x, y) in [(9.0, 10.0), (14.0, 12.0), (11.0, 15.0)] {
                k.ellipse(x, y, 2.2, 1.6, c(125, 88, 42));
            }
        }
        I::Sparkhopper => {
            k.disc(11.0, 14.0, 6.0, c(232, 142, 42));
            k.disc(16.0, 9.0, 3.8, c(242, 162, 62));
            k.rect(14, 3, 15, 6, c(242, 162, 62));
            k.rect(18, 3, 19, 6, c(242, 162, 62));
            k.set(17, 9, c(20, 20, 20));
            k.disc(5.0, 15.0, 2.0, c(255, 232, 120));
        }
        I::AirRune => rune(k, c(240, 244, 250)),
        I::MindRune => rune(k, c(232, 150, 40)),
        I::WaterRune => rune(k, c(50, 110, 222)),
        I::EarthRune => rune(k, c(110, 78, 40)),
        I::FireRune => rune(k, c(228, 62, 30)),
        I::LawRune => rune(k, c(40, 60, 200)),
        I::NatureRune => rune(k, c(50, 140, 50)),
        I::ChaosRune => rune(k, c(235, 150, 40)),
        I::CosmicRune => rune(k, c(215, 215, 70)),
        I::BodyRune => rune(k, c(120, 90, 170)),
        I::LeatherGloves => {
            // A pair of mitts, thumbs out, with darker cuffs.
            for (x, flip) in [(7.5f32, -1.0f32), (16.5, 1.0)] {
                k.ellipse(x, 11.0, 3.6, 4.8, c(118, 76, 42));
                k.ellipse(x + 3.2 * flip, 12.5, 1.4, 2.4, c(118, 76, 42));
                k.rect(x as i32 - 3, 15, x as i32 + 3, 19, c(80, 50, 28));
            }
        }
        I::LeatherBoots => {
            for x in [5.0f32, 13.0] {
                k.rect(x as i32, 6, x as i32 + 4, 17, c(104, 66, 36));
                k.rect(x as i32, 15, x as i32 + 7, 19, c(104, 66, 36));
                k.rect(x as i32, 18, x as i32 + 7, 19, c(58, 38, 22));
                k.rect(x as i32, 6, x as i32 + 4, 7, c(140, 96, 56));
            }
        }
        I::AmberAmulet => {
            // A cord hanging in a V to a brass clasp and the stone.
            for (a, b) in [
                ((6.0, 3.0), (7.5, 10.0)),
                ((7.5, 10.0), (11.0, 14.0)),
                ((18.0, 3.0), (16.5, 10.0)),
                ((16.5, 10.0), (13.0, 14.0)),
            ] {
                k.line(a.0, a.1, b.0, b.1, 0.6, c(120, 95, 50));
            }
            k.rect(11, 13, 13, 14, c(200, 160, 60));
            k.disc(12.0, 17.0, 3.2, c(205, 120, 30));
            k.disc(11.0, 16.0, 1.1, c(250, 200, 110));
        }
        I::WoodAsh => {
            k.disc(12.0, 15.0, 7.5, c(110, 106, 100));
            k.disc(10.0, 13.0, 4.5, c(150, 146, 140));
            k.disc(15.0, 14.0, 3.0, c(176, 172, 166));
        }
        I::DeathRune => rune(k, c(28, 28, 28)),
        I::BloodRune => rune(k, c(165, 15, 25)),
        I::Coins => coins(k),
        I::RawShrimps => shrimps(k, c(210, 152, 152)),
        I::Shrimps => shrimps(k, c(238, 122, 90)),
        I::BurntShrimps => shrimps(k, c(48, 38, 32)),
        I::RawAnchovies => anchovies(k, c(150, 160, 175)),
        I::Anchovies => anchovies(k, c(190, 140, 95)),
        I::BurntAnchovies => anchovies(k, c(48, 38, 32)),
        I::RawBeef => meat(k, c(195, 70, 70)),
        I::CookedMeat => meat(k, c(124, 66, 35)),
        I::BurntMeat => meat(k, c(46, 36, 30)),
        I::Baguette => {
            k.line(4.0, 18.0, 20.0, 6.0, 2.6, c(214, 162, 92));
            for i in 0..3 {
                let o = i as f32 * 4.5;
                k.line(
                    7.0 + o,
                    15.0 - o * 0.75,
                    9.0 + o,
                    13.0 - o * 0.75,
                    0.3,
                    c(245, 215, 155),
                );
            }
        }
        I::Kebab => {
            k.line(3.0, 21.0, 21.0, 3.0, 0.3, c(190, 180, 160));
            for (i, col) in [
                c(140, 75, 40),
                c(90, 165, 60),
                c(140, 75, 40),
                c(205, 60, 40),
            ]
            .iter()
            .enumerate()
            {
                let o = 6.0 + i as f32 * 3.5;
                k.disc(o, 24.0 - o, 2.2, *col);
            }
        }
        I::Beer => {
            k.block(6, 6, 16, 20, c(160, 118, 64));
            k.rect(6, 4, 16, 7, c(250, 245, 228));
            k.line(17.0, 9.0, 19.5, 12.0, 0.8, c(130, 95, 50));
            k.line(19.5, 12.0, 17.0, 16.0, 0.8, c(130, 95, 50));
        }
        I::PotOfFlour => {
            k.ellipse(12.0, 14.5, 7.5, 6.5, c(172, 110, 70));
            k.ellipse(12.0, 8.5, 6.0, 2.0, c(250, 248, 240));
        }
        I::BucketOfMilk => {
            k.poly(
                &[(5.0, 7.0), (19.0, 7.0), (17.5, 20.0), (6.5, 20.0)],
                c(150, 150, 160),
            );
            k.ellipse(12.0, 7.5, 7.0, 1.8, c(250, 250, 250));
            k.line(5.0, 7.0, 12.0, 2.0, 0.3, IRON);
            k.line(12.0, 2.0, 19.0, 7.0, 0.3, IRON);
        }
        I::Egg => k.ellipse(12.0, 13.0, 5.5, 7.0, c(246, 238, 220)),
        I::Bucket | I::BucketOfWater => {
            k.poly(
                &[(5.0, 7.0), (19.0, 7.0), (17.5, 20.0), (6.5, 20.0)],
                c(150, 150, 160),
            );
            let inside = if id == I::Bucket {
                c(70, 70, 78)
            } else {
                c(80, 140, 225)
            };
            k.ellipse(12.0, 7.5, 7.0, 1.8, inside);
            k.line(5.0, 7.0, 12.0, 2.0, 0.3, IRON);
            k.line(12.0, 2.0, 19.0, 7.0, 0.3, IRON);
        }
        I::VialOfWater => vial(k, c(90, 150, 232)),
        I::AttackPotion => vial(k, c(70, 172, 232)),
        I::AttackPotion2 | I::AttackPotion1 => {
            vial(k, c(200, 225, 230));
            let h = if id == I::AttackPotion2 { 3.0 } else { 1.8 };
            k.ellipse(11.5, 20.0 - h, 5.0, h, c(70, 172, 232));
        }
        I::Vial => {
            k.rect(10, 3, 13, 8, c(200, 225, 230));
            k.disc(11.5, 15.0, 6.0, c(200, 225, 230));
            k.rect(8, 11, 8, 13, c(250, 255, 255));
        }
        I::SagewortPotionUnf => vial(k, c(110, 160, 90)),
        I::MarshBeetle => {
            k.ellipse(12.0, 13.0, 5.0, 6.5, c(40, 70, 45));
            k.line(12.0, 7.0, 12.0, 19.0, 0.3, c(20, 35, 25));
            k.disc(12.0, 5.5, 2.2, c(30, 45, 30));
            for (y, d) in [(10.0, 1.0), (13.0, 1.0), (16.0, 1.0)] {
                k.line(7.0, y, 4.0, y + d, 0.3, c(30, 40, 30));
                k.line(17.0, y, 20.0, y + d, 0.3, c(30, 40, 30));
            }
        }
        I::Antipoison => vial(k, c(160, 222, 92)),
        I::ClueScroll => {
            k.poly(
                &[(4.0, 9.0), (18.0, 9.0), (20.0, 17.0), (6.0, 17.0)],
                paper(),
            );
            k.disc(5.0, 13.0, 3.5, mul(paper(), 0.9));
            k.disc(19.0, 13.0, 3.5, mul(paper(), 0.9));
            k.rect(11, 9, 12, 17, c(170, 30, 35));
        }
        I::RewardCasket => {
            k.block(4, 9, 20, 19, c(115, 72, 36));
            k.ellipse(12.0, 8.5, 8.5, 3.5, c(95, 58, 26));
            k.rect(8, 6, 8, 19, gold());
            k.rect(16, 6, 16, 19, gold());
            k.rect(11, 11, 13, 13, gold());
        }
        I::GenieLamp => {
            k.ellipse(11.0, 14.0, 6.5, 4.0, gold());
            k.line(16.0, 13.0, 21.0, 9.0, 1.0, gold());
            k.line(5.0, 12.0, 3.0, 16.0, 0.8, gold());
            k.disc(11.0, 9.5, 1.8, mul(gold(), 0.85));
            k.ellipse(11.0, 18.5, 4.0, 1.5, mul(gold(), 0.8));
        }
        I::LoveLetter => letter(k, c(205, 60, 115)),
        I::ReplyLetter => letter(k, c(95, 60, 175)),
        I::ResearchNotes => {
            k.block(3, 5, 11, 19, paper());
            k.block(12, 5, 20, 19, paper());
            for y in [8, 11, 14] {
                k.rect(5, y, 9, y, c(120, 110, 90));
                k.rect(14, y, 18, y, c(120, 110, 90));
            }
            k.rect(11, 5, 12, 19, c(115, 40, 40));
        }
        I::StrangeTalisman => {
            k.line(8.0, 3.0, 12.0, 8.0, 0.3, c(120, 90, 60));
            k.line(16.0, 3.0, 12.0, 8.0, 0.3, c(120, 90, 60));
            k.disc(12.0, 14.0, 7.0, c(182, 192, 202));
            k.line(12.0, 9.5, 12.0, 18.5, 0.6, c(250, 252, 255));
            k.line(7.5, 14.0, 16.5, 14.0, 0.6, c(250, 252, 255));
        }
        I::ClashTicket => {
            k.block(3, 7, 20, 17, c(205, 52, 52));
            k.rect(6, 10, 17, 14, gold());
            k.rect(10, 11, 13, 13, c(60, 92, 205));
        }
    }
}

/// Outline and drop shadow, then convert to RGBA.
pub(super) fn finish(k: &Canvas) -> [[[u8; 4]; GRID]; GRID] {
    let mut out = [[[0u8; 4]; GRID]; GRID];
    let filled = |x: i32, y: i32| {
        (0..GRID as i32).contains(&x)
            && (0..GRID as i32).contains(&y)
            && k.px[y as usize][x as usize].is_some()
    };
    for y in 0..GRID as i32 {
        for x in 0..GRID as i32 {
            let (ux, uy) = (x as usize, y as usize);
            if let Some(col) = k.px[uy][ux] {
                out[uy][ux] = [
                    (col[0] * 255.0) as u8,
                    (col[1] * 255.0) as u8,
                    (col[2] * 255.0) as u8,
                    255,
                ];
            } else if filled(x - 1, y) || filled(x + 1, y) || filled(x, y - 1) || filled(x, y + 1) {
                out[uy][ux] = [18, 14, 10, 255];
            } else if filled(x - 1, y - 1) || filled(x - 2, y - 2) {
                out[uy][ux] = [0, 0, 0, 70];
            }
        }
    }
    out
}

pub struct Icons {
    texture: Texture2D,
    index: HashMap<ItemId, usize>,
    /// Atlas cells of the coin piles, by `coin_tier`.
    coin_cells: [usize; COIN_TIERS.len()],
}

impl Icons {
    /// Renders every item's icon into one texture atlas.
    pub fn build(items: &[ItemId]) -> Self {
        let rows = (items.len() + COIN_TIERS.len()).div_ceil(COLS).max(1);
        let mut img = Image::gen_image_color(
            (COLS * GRID) as u16,
            (rows * GRID) as u16,
            Color::new(0.0, 0.0, 0.0, 0.0),
        );
        let mut index = HashMap::new();
        // Every item, then the coin piles after them.
        let cells = items
            .iter()
            .map(|&id| Some(id))
            .chain([None; COIN_TIERS.len()]);
        let mut coin_cells = [0; COIN_TIERS.len()];
        for (n, id) in cells.enumerate() {
            let mut k = Canvas::new();
            match id {
                Some(id) => {
                    if !super::model_icons::paint_item(&mut k, id) {
                        paint(&mut k, id);
                    }
                }
                None => {
                    let tier = n - items.len();
                    super::model_icons::paint_coins(&mut k, tier);
                    coin_cells[tier] = n;
                }
            }
            let px = finish(&k);
            let (ox, oy) = ((n % COLS) * GRID, (n / COLS) * GRID);
            for (y, row) in px.iter().enumerate() {
                for (x, p) in row.iter().enumerate() {
                    if p[3] > 0 {
                        img.set_pixel(
                            (ox + x) as u32,
                            (oy + y) as u32,
                            Color::from_rgba(p[0], p[1], p[2], p[3]),
                        );
                    }
                }
            }
            if let Some(id) = id {
                index.insert(id, n);
            }
        }
        let texture = Texture2D::from_image(&img);
        texture.set_filter(FilterMode::Nearest);
        Self {
            texture,
            index,
            coin_cells,
        }
    }

    /// Draws a stack's icon: coins show a pile sized to the amount.
    pub fn draw_stack(&self, id: ItemId, amount: u32, x: f32, y: f32, size: f32) {
        if id == ItemId::Coins {
            self.draw_cell(self.coin_cells[coin_tier(amount)], x, y, size);
        } else {
            self.draw(id, x, y, size);
        }
    }

    /// Draws an icon at a whole-number scale (crisp pixels), centred in a `size` square.
    pub fn draw(&self, id: ItemId, x: f32, y: f32, size: f32) {
        if let Some(&n) = self.index.get(&id) {
            self.draw_cell(n, x, y, size);
        }
    }

    fn draw_cell(&self, n: usize, x: f32, y: f32, size: f32) {
        let scale = (size / GRID as f32).round().max(1.0);
        let px = GRID as f32 * scale;
        let (dx, dy) = (
            (x + (size - px) / 2.0).round(),
            (y + (size - px) / 2.0).round(),
        );
        draw_texture_ex(
            &self.texture,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(px, px)),
                source: Some(Rect::new(
                    ((n % COLS) * GRID) as f32,
                    ((n / COLS) * GRID) as f32,
                    GRID as f32,
                    GRID as f32,
                )),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_tiers_follow_the_stack_size() {
        let tiers: Vec<usize> = [
            0, 1, 4, 5, 24, 25, 99, 100, 999, 1_000, 9_999, 10_000, 1_000_000,
        ]
        .iter()
        .map(|&n| coin_tier(n))
        .collect();
        assert_eq!(tiers, vec![0, 0, 3, 4, 4, 5, 5, 6, 7, 8, 8, 9, 9]);
    }

    #[test]
    fn every_item_has_a_distinct_icon() {
        let mut seen: HashMap<Vec<u8>, ItemId> = HashMap::new();
        for id in crate::assets::item_models::all_items() {
            let mut k = Canvas::new();
            paint(&mut k, id);
            let px = finish(&k);
            let opaque = px.iter().flatten().filter(|p| p[3] == 255).count();
            assert!(opaque > 30, "{:?} icon is nearly empty", id);
            let flat: Vec<u8> = px.iter().flatten().flatten().copied().collect();
            if let Some(other) = seen.insert(flat, id) {
                panic!("{:?} and {:?} have identical icons", other, id);
            }
        }
    }
}
