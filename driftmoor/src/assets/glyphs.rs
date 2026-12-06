//! Small pixel glyphs for the side panel: one per skill (Skills tab), per prayer (prayer
//! book) and per spell (spellbook). Painted like the item icons (`icons::Canvas`, 24x24,
//! outlined and shadowed) into one atlas. Original designs.

use super::icons::{
    Canvas, GRID, axe, c, finish, gold, kiteshield, logs, mul, pickaxe, steel, stone, sword, vial,
    wood,
};
use crate::spells::{CombatSpell, TELEPORTS};
use crate::types::{Prayer, Skill};
use macroquad::prelude::*;
use std::collections::HashMap;

const COLS: usize = 16;

/// One glyph in the atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Glyph {
    Skill(Skill),
    Prayer(Prayer),
    Combat(CombatSpell),
    HomeTeleport,
    MinigameTeleport,
    /// A city teleport, by its index in `spells::TELEPORTS`.
    Teleport(usize),
}

impl Glyph {
    /// Every glyph, in atlas order.
    pub fn all() -> Vec<Glyph> {
        let mut all: Vec<Glyph> = Skill::ALL.iter().map(|&s| Glyph::Skill(s)).collect();
        all.extend(Prayer::ALL.iter().map(|&p| Glyph::Prayer(p)));
        all.extend(CombatSpell::ALL.iter().map(|&s| Glyph::Combat(s)));
        all.extend([Glyph::HomeTeleport, Glyph::MinigameTeleport]);
        all.extend((0..TELEPORTS.len()).map(Glyph::Teleport));
        all
    }
}

/// The prayer book's three tiers: the first prayers bronze, the stronger ones silver and
/// the Wards gold.
pub fn prayer_tier(p: Prayer) -> [f32; 3] {
    match p.required_level() {
        0..=9 => c(205, 140, 80),
        10..=30 => c(190, 205, 228),
        _ => c(240, 200, 80),
    }
}

fn paint(k: &mut Canvas, g: Glyph) {
    match g {
        Glyph::Skill(s) => paint_skill(k, s),
        Glyph::Prayer(p) => paint_prayer(k, p),
        Glyph::Combat(s) => paint_combat(k, s),
        Glyph::HomeTeleport => {
            portal(k, c(110, 180, 235));
            house(k, 12.0, 13.0, c(200, 170, 120));
        }
        Glyph::MinigameTeleport => {
            portal(k, c(110, 180, 235));
            // A small trophy cup.
            k.poly(
                &[(8.0, 7.0), (16.0, 7.0), (15.0, 12.0), (9.0, 12.0)],
                gold(),
            );
            k.rect(11, 12, 12, 15, mul(gold(), 0.8));
            k.rect(9, 16, 14, 17, mul(gold(), 0.9));
            k.line(8.0, 8.0, 6.5, 10.0, 0.4, gold());
            k.line(16.0, 8.0, 17.5, 10.0, 0.4, gold());
        }
        Glyph::Teleport(i) => {
            portal(k, c(150, 110, 220));
            // Each city has its own coloured beacon, with a dot per place in the list.
            const HUES: [(u8, u8, u8); 7] = [
                (235, 90, 70),
                (240, 190, 60),
                (235, 235, 235),
                (90, 190, 90),
                (80, 160, 235),
                (200, 130, 60),
                (230, 110, 200),
            ];
            let (r, gr, b) = HUES[i % HUES.len()];
            let hue = c(r, gr, b);
            k.poly(&[(12.0, 5.0), (16.0, 12.0), (12.0, 19.0), (8.0, 12.0)], hue);
            k.line(12.0, 6.0, 9.0, 12.0, 0.3, mul(hue, 1.35));
            for d in 0..=i / HUES.len() {
                k.set(20 - d as i32 * 2, 20, c(250, 250, 250));
            }
        }
    }
}

/// A swirling ring: the frame every teleport glyph shares.
fn portal(k: &mut Canvas, col: [f32; 3]) {
    k.ellipse(12.0, 12.0, 10.0, 10.0, col);
    k.ellipse(12.0, 12.0, 7.5, 7.5, mul(col, 0.35));
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        k.line(
            12.0 + a.cos() * 8.5,
            12.0 + a.sin() * 8.5,
            12.0 + (a + 0.7).cos() * 9.5,
            12.0 + (a + 0.7).sin() * 9.5,
            0.3,
            mul(col, 1.4),
        );
    }
}

fn house(k: &mut Canvas, cx: f32, base: f32, col: [f32; 3]) {
    k.poly(
        &[
            (cx - 6.0, base - 3.0),
            (cx, base - 9.0),
            (cx + 6.0, base - 3.0),
        ],
        c(170, 60, 45),
    );
    k.block(
        (cx - 4.0) as i32,
        (base - 3.0) as i32,
        (cx + 4.0) as i32,
        (base + 4.0) as i32,
        col,
    );
    k.rect(
        cx as i32 - 1,
        base as i32 + 1,
        cx as i32,
        base as i32 + 4,
        c(80, 50, 30),
    );
}

fn heart(k: &mut Canvas, col: [f32; 3]) {
    k.disc(8.5, 9.0, 4.5, col);
    k.disc(15.5, 9.0, 4.5, col);
    k.poly(&[(4.2, 10.5), (19.8, 10.5), (12.0, 20.0)], col);
    k.disc(8.0, 8.0, 1.3, mul(col, 1.5));
}

/// A raised, bent arm with a fist.
fn arm(k: &mut Canvas, skin: [f32; 3]) {
    k.line(4.0, 19.0, 12.0, 16.0, 2.2, skin);
    k.line(12.0, 16.0, 15.0, 7.0, 1.9, skin);
    k.ellipse(9.0, 15.0, 3.5, 2.8, mul(skin, 1.08));
    k.disc(15.5, 5.5, 3.0, skin);
    k.line(14.0, 4.0, 17.0, 4.0, 0.3, mul(skin, 0.7));
}

fn eye(k: &mut Canvas, iris: [f32; 3]) {
    k.ellipse(12.0, 12.0, 9.0, 5.0, c(240, 236, 224));
    k.disc(12.0, 12.0, 3.6, iris);
    k.disc(12.0, 12.0, 1.6, c(20, 18, 16));
    k.set(11, 10, c(255, 255, 255));
}

fn star(k: &mut Canvas, cx: f32, cy: f32, r: f32, points: usize, col: [f32; 3]) {
    let mut pts = Vec::new();
    for i in 0..points * 2 {
        let a = i as f32 * std::f32::consts::PI / points as f32 - std::f32::consts::FRAC_PI_2;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push((cx + a.cos() * rr, cy + a.sin() * rr));
    }
    k.poly(&pts, col);
}

fn fish(k: &mut Canvas, col: [f32; 3]) {
    k.ellipse(11.0, 12.0, 7.5, 4.0, col);
    k.poly(&[(17.0, 12.0), (22.0, 7.0), (22.0, 17.0)], mul(col, 0.85));
    k.line(6.0, 10.5, 13.0, 9.0, 0.3, mul(col, 1.35));
    k.set(7, 11, c(20, 20, 20));
}

fn paint_skill(k: &mut Canvas, s: Skill) {
    let skin = c(214, 160, 112);
    match s {
        Skill::Attack => sword(k, steel()),
        Skill::Strength => arm(k, skin),
        Skill::Defence => kiteshield(k, c(90, 120, 190), c(220, 220, 230)),
        Skill::Ranged => {
            // A bow with a nocked arrow.
            for i in 0..6 {
                let (a, b) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                let p = |t: f32| (6.0 + (t * 3.1).sin() * 6.0, 3.0 + t * 18.0);
                let (p0, p1) = (p(a), p(b));
                k.line(p0.0, p0.1, p1.0, p1.1, 0.9, wood());
            }
            k.line(6.0, 3.0, 6.0, 21.0, 0.2, c(230, 230, 220));
            k.line(6.0, 12.0, 20.0, 12.0, 0.4, c(150, 110, 70));
            k.poly(&[(20.0, 10.0), (23.0, 12.0), (20.0, 14.0)], steel());
        }
        Skill::Prayer => {
            star(k, 12.0, 12.0, 10.0, 4, c(250, 236, 170));
            star(k, 12.0, 12.0, 5.0, 4, c(255, 255, 240));
        }
        Skill::Magic => {
            // A pointed hat with a star.
            k.poly(&[(12.0, 2.0), (18.0, 17.0), (6.0, 17.0)], c(70, 80, 200));
            k.ellipse(12.0, 18.0, 10.0, 2.5, c(55, 60, 160));
            star(k, 12.0, 11.0, 3.0, 5, c(250, 220, 90));
        }
        Skill::Runebinding => {
            k.disc(12.0, 12.0, 9.0, stone());
            k.line(12.0, 6.0, 7.0, 16.0, 0.8, c(170, 100, 230));
            k.line(7.0, 16.0, 17.0, 16.0, 0.8, c(170, 100, 230));
            k.line(17.0, 16.0, 12.0, 6.0, 0.8, c(170, 100, 230));
        }
        Skill::Construction => house(k, 12.0, 13.0, c(200, 170, 120)),
        Skill::Hitpoints => heart(k, c(210, 40, 50)),
        Skill::Agility => {
            // A boot with speed lines.
            k.poly(
                &[
                    (10.0, 4.0),
                    (16.0, 4.0),
                    (16.0, 14.0),
                    (21.0, 16.0),
                    (21.0, 20.0),
                    (10.0, 20.0),
                ],
                c(130, 80, 45),
            );
            k.rect(10, 4, 16, 5, c(200, 170, 110));
            for (y, x0) in [(8.0, 2.0), (12.0, 4.0), (16.0, 2.0)] {
                k.line(x0, y, x0 + 5.0, y, 0.4, c(220, 230, 240));
            }
        }
        Skill::Herblore => vial(k, c(80, 190, 80)),
        Skill::Thieving => {
            // A tied coin pouch.
            k.ellipse(12.0, 14.0, 7.5, 6.5, c(130, 95, 55));
            k.poly(
                &[(9.0, 8.0), (15.0, 8.0), (17.0, 4.0), (7.0, 4.0)],
                c(130, 95, 55),
            );
            k.line(8.5, 8.0, 15.5, 8.0, 0.5, c(200, 60, 50));
            k.disc(14.0, 15.0, 2.5, gold());
        }
        Skill::Crafting => {
            // A cut gem.
            let g = c(220, 60, 90);
            k.poly(
                &[
                    (6.0, 9.0),
                    (9.0, 5.0),
                    (15.0, 5.0),
                    (18.0, 9.0),
                    (12.0, 20.0),
                ],
                g,
            );
            k.poly(&[(9.0, 5.0), (15.0, 5.0), (12.0, 9.0)], mul(g, 1.35));
            k.line(6.5, 9.0, 17.5, 9.0, 0.3, mul(g, 0.7));
        }
        Skill::Fletching => {
            k.line(4.0, 20.0, 18.0, 6.0, 0.5, c(170, 125, 75));
            k.poly(&[(17.0, 4.0), (21.0, 3.0), (20.0, 7.0)], steel());
            for (x, y) in [(4.0, 20.0), (6.0, 18.0)] {
                k.line(x, y, x - 1.0, y - 4.0, 0.5, c(235, 235, 235));
                k.line(x, y, x + 4.0, y + 1.0, 0.5, c(200, 60, 50));
            }
        }
        Skill::Slayer => {
            // A skull.
            k.ellipse(12.0, 10.0, 7.5, 7.0, c(232, 226, 204));
            k.rect(8, 14, 15, 19, c(232, 226, 204));
            k.disc(9.0, 11.0, 2.0, c(30, 20, 20));
            k.disc(15.0, 11.0, 2.0, c(30, 20, 20));
            k.poly(&[(12.0, 13.0), (13.0, 16.0), (11.0, 16.0)], c(30, 20, 20));
            for x in [9, 11, 13, 15] {
                k.rect(x, 18, x, 19, c(120, 110, 95));
            }
        }
        Skill::Hunter => {
            // A paw print.
            let paw = c(120, 85, 50);
            k.ellipse(12.0, 16.0, 5.0, 4.0, paw);
            for (x, y) in [(6.0, 10.0), (10.0, 6.5), (14.0, 6.5), (18.0, 10.0)] {
                k.ellipse(x, y, 2.0, 2.5, paw);
            }
        }
        Skill::Mining => pickaxe(k, steel()),
        Skill::Smithing => {
            // An anvil and a hammer.
            let anvil = c(95, 95, 105);
            k.poly(
                &[
                    (3.0, 11.0),
                    (19.0, 11.0),
                    (21.0, 13.0),
                    (15.0, 15.0),
                    (7.0, 15.0),
                ],
                anvil,
            );
            k.rect(9, 15, 14, 18, mul(anvil, 0.85));
            k.rect(6, 19, 17, 20, mul(anvil, 0.85));
            k.line(4.0, 11.0, 19.0, 11.0, 0.3, mul(anvil, 1.4));
            k.line(13.0, 8.0, 20.0, 2.0, 0.6, wood());
            k.block(9, 5, 14, 8, steel());
        }
        Skill::Fishing => fish(k, c(90, 150, 200)),
        Skill::Cooking => {
            // A pan with steam.
            k.ellipse(10.0, 16.0, 7.5, 3.5, c(70, 70, 75));
            k.line(17.0, 16.0, 22.0, 14.0, 0.8, c(70, 50, 35));
            k.ellipse(10.0, 15.0, 4.0, 1.8, c(200, 120, 70));
            for x in [7.0, 11.0] {
                k.line(x, 10.0, x + 1.0, 7.0, 0.3, c(225, 225, 230));
                k.line(x + 1.0, 7.0, x, 4.0, 0.3, c(225, 225, 230));
            }
        }
        Skill::Firemaking => {
            logs(k, c(110, 75, 40), c(190, 150, 95));
            k.poly(
                &[
                    (7.0, 13.0),
                    (9.0, 6.0),
                    (11.0, 9.0),
                    (13.0, 2.0),
                    (17.0, 13.0),
                ],
                c(240, 120, 30),
            );
            k.poly(&[(10.0, 13.0), (12.0, 7.0), (14.0, 13.0)], c(255, 220, 90));
        }
        Skill::Woodcutting => {
            k.rect(11, 14, 13, 21, wood());
            k.disc(12.0, 9.0, 7.0, c(60, 140, 60));
            k.disc(9.5, 7.0, 2.5, c(90, 175, 85));
            axe(k, steel());
        }
        Skill::Farming => {
            // A sprout in soil.
            k.ellipse(12.0, 18.0, 8.0, 3.0, c(110, 75, 45));
            k.line(12.0, 17.0, 12.0, 8.0, 0.5, c(80, 150, 60));
            k.ellipse(8.5, 9.0, 3.5, 2.0, c(100, 180, 70));
            k.ellipse(15.5, 7.0, 3.5, 2.0, c(100, 180, 70));
        }
    }
}

/// A ring around a symbol: the Wards' frame.
fn ward(k: &mut Canvas, col: [f32; 3]) {
    k.disc(12.0, 12.0, 10.0, col);
    k.disc(12.0, 12.0, 7.8, mul(col, 0.3));
}

fn paint_prayer(k: &mut Canvas, p: Prayer) {
    let t = prayer_tier(p);
    match p {
        Prayer::HardyHide => {
            // A round buckler.
            k.disc(12.0, 12.0, 9.0, t);
            k.disc(12.0, 12.0, 6.5, mul(t, 0.8));
            k.disc(12.0, 12.0, 2.5, mul(t, 1.3));
        }
        Prayer::StoneHide => {
            // A heater shield with a cross band.
            k.poly(
                &[
                    (4.0, 3.0),
                    (20.0, 3.0),
                    (20.0, 11.0),
                    (12.0, 21.0),
                    (4.0, 11.0),
                ],
                t,
            );
            k.rect(11, 4, 13, 18, mul(t, 0.7));
            k.rect(5, 8, 19, 10, mul(t, 0.7));
        }
        Prayer::SurgeOfMight => arm(k, t),
        Prayer::TitansMight => {
            arm(k, t);
            // Sparks round the fist.
            for (x, y) in [(20.0, 3.0), (20.0, 9.0), (11.0, 2.0)] {
                star(k, x, y, 2.5, 4, c(255, 250, 220));
            }
        }
        Prayer::KeenMind => eye(k, t),
        Prayer::QuickenedMind => {
            eye(k, t);
            for (x0, y0, x1, y1) in [
                (12.0, 1.0, 12.0, 5.0),
                (3.0, 4.0, 6.0, 7.0),
                (21.0, 4.0, 18.0, 7.0),
            ] {
                k.line(x0, y0, x1, y1, 0.5, mul(t, 1.2));
            }
        }
        Prayer::WardMagic => {
            ward(k, t);
            star(k, 12.0, 12.0, 6.0, 4, c(150, 200, 255));
        }
        Prayer::WardMissiles => {
            ward(k, t);
            k.line(7.0, 17.0, 16.0, 8.0, 0.5, c(200, 160, 110));
            k.poly(&[(14.0, 7.0), (18.0, 6.0), (17.0, 10.0)], c(220, 225, 235));
            k.line(7.0, 17.0, 6.0, 14.0, 0.4, c(240, 240, 240));
            k.line(7.0, 17.0, 10.0, 18.0, 0.4, c(240, 240, 240));
        }
        Prayer::WardMelee => {
            ward(k, t);
            k.line(8.0, 16.0, 16.0, 8.0, 0.8, c(225, 228, 235));
            k.line(7.0, 13.0, 11.0, 17.0, 0.6, c(150, 110, 60));
        }
    }
}

fn paint_combat(k: &mut Canvas, s: CombatSpell) {
    match s {
        CombatSpell::GustBolt => {
            let w = c(215, 230, 240);
            for (y, x0, x1) in [(7.0, 4.0, 18.0), (12.0, 2.0, 20.0), (17.0, 6.0, 16.0)] {
                k.line(x0, y, x1, y, 0.7, w);
                k.disc(x1, y - 1.5, 1.6, w);
            }
        }
        CombatSpell::FlameBolt => {
            k.poly(&[(3.0, 20.0), (10.0, 10.0), (14.0, 14.0)], c(240, 120, 30));
            k.disc(14.5, 9.5, 6.0, c(240, 120, 30));
            k.disc(15.0, 9.0, 3.5, c(255, 210, 80));
        }
        CombatSpell::FrostStorm => {
            let ice = c(170, 220, 255);
            for i in 0..3 {
                let a = i as f32 * std::f32::consts::PI / 3.0;
                let (dx, dy) = (a.cos() * 9.0, a.sin() * 9.0);
                k.line(12.0 - dx, 12.0 - dy, 12.0 + dx, 12.0 + dy, 0.7, ice);
            }
            k.disc(12.0, 12.0, 2.5, c(235, 250, 255));
        }
        CombatSpell::CrimsonDrain => {
            let blood = c(190, 25, 35);
            k.disc(12.0, 14.5, 6.5, blood);
            k.poly(&[(6.5, 12.0), (12.0, 2.0), (17.5, 12.0)], blood);
            k.ellipse(9.5, 14.0, 1.4, 2.4, mul(blood, 1.6));
        }
    }
}

/// Every glyph, painted once into one texture.
pub struct Glyphs {
    texture: Texture2D,
    index: HashMap<Glyph, usize>,
}

impl Glyphs {
    /// Paints every glyph. Call once after the window exists.
    pub fn build() -> Self {
        let all = Glyph::all();
        let rows = all.len().div_ceil(COLS);
        let mut img = Image::gen_image_color(
            (COLS * GRID) as u16,
            (rows * GRID) as u16,
            Color::new(0.0, 0.0, 0.0, 0.0),
        );
        let mut index = HashMap::new();
        for (n, &g) in all.iter().enumerate() {
            let mut k = Canvas::new();
            paint(&mut k, g);
            let (ox, oy) = ((n % COLS) * GRID, (n / COLS) * GRID);
            for (y, row) in finish(&k).iter().enumerate() {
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
            index.insert(g, n);
        }
        let texture = Texture2D::from_image(&img);
        texture.set_filter(FilterMode::Nearest);
        Self { texture, index }
    }

    /// Draws a glyph at a whole-number scale, centred in a `size` square and tinted (a dark
    /// tint dims it, a low alpha fades it).
    pub fn draw(&self, g: Glyph, x: f32, y: f32, size: f32, tint: Color) {
        let Some(&n) = self.index.get(&g) else {
            return;
        };
        let scale = (size / GRID as f32).floor().max(1.0);
        let px = GRID as f32 * scale;
        draw_texture_ex(
            &self.texture,
            (x + (size - px) / 2.0).round(),
            (y + (size - px) / 2.0).round(),
            tint,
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
    fn every_glyph_is_distinct_and_filled() {
        let mut seen: HashMap<Vec<u8>, Glyph> = HashMap::new();
        for g in Glyph::all() {
            let mut k = Canvas::new();
            paint(&mut k, g);
            let px = finish(&k);
            let opaque = px.iter().flatten().filter(|p| p[3] == 255).count();
            assert!(opaque > 40, "{g:?} glyph is nearly empty");
            let flat: Vec<u8> = px.iter().flatten().flatten().copied().collect();
            if let Some(other) = seen.insert(flat, g) {
                panic!("{other:?} and {g:?} look the same");
            }
        }
    }

    #[test]
    fn prayers_come_in_three_tiers() {
        let tiers: std::collections::BTreeSet<[u8; 3]> = Prayer::ALL
            .iter()
            .map(|&p| prayer_tier(p).map(|v| (v * 255.0) as u8))
            .collect();
        assert_eq!(tiers.len(), 3);
    }
}
