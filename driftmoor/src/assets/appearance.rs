//! The shapes of a character's chosen look: the two builds, the hair styles and the
//! beards (see `driftmoor_core::appearance` for the choices themselves and
//! `render/palette.rs` for their colours). Chunky boxes on the human head and torso,
//! in the same joint frames as `bodies.rs`.

use super::anim::{Batch, Look};
use crate::render::palette;
use crate::types::{EquipSlot, ItemId};
use driftmoor_core::appearance::{Appearance, Build};
use macroquad::prelude::*;

/// The parts of a look that only the human body has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Index into `HAIR_STYLE_NAMES` (0 is the plain crop every NPC wears).
    pub hair_style: u8,
    /// Index into `BEARD_NAMES` (0 is clean-shaven).
    pub beard: u8,
    /// Kept apart from `Look::hair`, which a helm clears: a beard shows under a helm.
    pub beard_colour: Color,
    /// None for boots a shade darker than the trousers.
    pub shoes: Option<Color>,
    pub slight: bool,
}

impl Style {
    /// Short hair, no beard, the broad build: how townsfolk and bots are drawn.
    pub const PLAIN: Style = Style {
        hair_style: 0,
        beard: 0,
        beard_colour: palette::NPC_HAIR,
        shoes: None,
        slight: false,
    };
}

/// A human with `app`'s look, wearing and wielding `worn`.
pub fn look_for(app: &Appearance, worn: impl IntoIterator<Item = (EquipSlot, ItemId)>) -> Look {
    let clothes = (
        palette::TOPS[app.normalised().top as usize],
        palette::BOTTOMS[app.normalised().bottoms as usize],
    );
    dressed(app, clothes, worn)
}

/// A bot: its own build, skin, hair and beard from `app`, in its own `clothes`
/// colours (tunic, trousers) under whatever it wears.
pub fn bot_look(
    app: &Appearance,
    clothes: (Color, Color),
    worn: impl IntoIterator<Item = (EquipSlot, ItemId)>,
) -> Look {
    dressed(app, clothes, worn)
}

fn dressed(
    app: &Appearance,
    clothes: (Color, Color),
    worn: impl IntoIterator<Item = (EquipSlot, ItemId)>,
) -> Look {
    let app = app.normalised();
    let hair = palette::HAIR[app.hair as usize];
    let mut look = super::armour::worn_look(
        clothes,
        palette::SKIN[app.skin as usize],
        (app.hair_style != 1).then_some(hair),
        worn,
    );
    look.style = Style {
        hair_style: app.hair_style,
        beard: app.beard,
        beard_colour: hair,
        shoes: Some(palette::SHOES[app.shoes as usize]),
        slight: app.build == Build::Slight,
    };
    look
}

fn darker(c: Color, k: f32) -> Color {
    // palette: computed (a shade of a palette colour)
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    // palette: computed (a blend of two palette colours)
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

/// The boots' colour.
pub(super) fn shoes(look: &Look) -> Color {
    look.style.shoes.unwrap_or_else(|| darker(look.legs, 0.55))
}

/// The human torso, in the frame at the hips: belt and tunic for the broad build; a
/// narrower chest, a waist and a tunic that flares over the hips for the slight one.
pub(super) fn torso(b: &mut Batch, t: &Mat4, look: &Look) {
    let belt = darker(look.legs, 0.7);
    if !look.style.slight {
        b.cube_in(t, vec3(0.0, 0.05, 0.0), vec3(0.25, 0.14, 0.4), belt);
        b.cube_in(t, vec3(0.0, 0.34, 0.0), vec3(0.26, 0.48, 0.44), look.shirt);
        return;
    }
    let shirt = look.shirt;
    // The hem, out over the hips, a little lighter where it catches the light.
    b.cube_in(
        t,
        vec3(0.0, 0.03, 0.0),
        vec3(0.28, 0.16, 0.44),
        darker(shirt, 0.92),
    );
    b.cube_in(t, vec3(0.0, 0.14, 0.0), vec3(0.24, 0.06, 0.36), belt);
    b.cube_in(t, vec3(0.0, 0.25, 0.0), vec3(0.22, 0.16, 0.34), shirt);
    b.cube_in(t, vec3(0.005, 0.42, 0.0), vec3(0.24, 0.2, 0.38), shirt);
    // The shoulders stay wide enough to meet the arms.
    b.cube_in(t, vec3(0.0, 0.54, 0.0), vec3(0.22, 0.08, 0.44), shirt);
}

/// Hair on the human head, in the frame at the neck (the head's centre is `c` up).
pub(super) fn hair(b: &mut Batch, h: &Mat4, look: &Look) {
    let Some(hair) = look.hair else {
        return;
    };
    let shade = darker(hair, 0.82);
    let cap = |b: &mut Batch, top: f32| {
        b.cube_in(h, vec3(-0.02, top, 0.0), vec3(0.33, 0.07, 0.31), hair);
    };
    match look.style.hair_style {
        // Bald: `look_for` leaves the hair out.
        1 => {}
        2 => {
            // Long: down past the ears and over the collar.
            cap(b, 0.385);
            b.cube_in(h, vec3(-0.13, 0.19, 0.0), vec3(0.08, 0.38, 0.32), hair);
            for z in [0.15, -0.15] {
                b.cube_in(h, vec3(-0.03, 0.22, z), vec3(0.2, 0.3, 0.04), shade);
            }
        }
        3 => {
            // Topknot: pulled back tight, a knot on the crown tied with a band.
            b.cube_in(h, vec3(-0.03, 0.38, 0.0), vec3(0.3, 0.05, 0.3), hair);
            b.cube_in(h, vec3(-0.13, 0.28, 0.0), vec3(0.06, 0.2, 0.3), hair);
            b.cube_in(h, vec3(-0.06, 0.43, 0.0), vec3(0.1, 0.04, 0.1), shade);
            b.cube_in(h, vec3(-0.06, 0.49, 0.0), vec3(0.13, 0.09, 0.13), hair);
        }
        4 => {
            // Crest: the sides shaved, one tall ridge from brow to nape.
            b.cube_in(h, vec3(-0.01, 0.41, 0.0), vec3(0.32, 0.09, 0.1), hair);
            b.cube_in(h, vec3(0.1, 0.43, 0.0), vec3(0.08, 0.1, 0.09), hair);
            b.cube_in(h, vec3(-0.14, 0.3, 0.0), vec3(0.05, 0.16, 0.1), shade);
        }
        5 => {
            // Braid: a crop with one thick plait down the back.
            cap(b, 0.385);
            b.cube_in(h, vec3(-0.13, 0.27, 0.0), vec3(0.07, 0.22, 0.31), hair);
            for (i, y) in [0.13f32, 0.03, -0.07, -0.17].into_iter().enumerate() {
                let s = 0.085 - i as f32 * 0.01;
                let c = if i % 2 == 0 { hair } else { shade };
                b.cube_in(
                    h,
                    vec3(-0.18 - i as f32 * 0.012, y, 0.0),
                    vec3(s, 0.1, s),
                    c,
                );
            }
            b.cube_in(
                h,
                vec3(-0.22, -0.24, 0.0),
                vec3(0.05, 0.05, 0.05),
                darker(hair, 0.6),
            );
        }
        6 => {
            // Shaggy: thick on top, a ragged fringe and a long back.
            cap(b, 0.395);
            b.cube_in(h, vec3(-0.13, 0.24, 0.0), vec3(0.08, 0.28, 0.32), hair);
            for (z, drop) in [(0.1f32, 0.07f32), (0.0, 0.04), (-0.1, 0.09)] {
                b.cube_in(
                    h,
                    vec3(0.13, 0.36 - drop / 2.0, z),
                    vec3(0.06, drop + 0.04, 0.1),
                    shade,
                );
            }
            for z in [0.15, -0.15] {
                b.cube_in(h, vec3(-0.06, 0.3, z), vec3(0.16, 0.14, 0.03), hair);
            }
        }
        // Cropped (and anything unknown).
        _ => {
            cap(b, 0.385);
            b.cube_in(h, vec3(-0.13, 0.27, 0.0), vec3(0.07, 0.22, 0.31), hair);
        }
    }
}

/// A beard or moustache on the human head, in the frame at the neck.
pub(super) fn beard(b: &mut Batch, h: &Mat4, look: &Look) {
    let style = look.style;
    let c = style.beard_colour;
    let moustache = |b: &mut Batch| {
        b.cube_in(h, vec3(0.16, 0.145, 0.0), vec3(0.035, 0.035, 0.14), c);
        for z in [0.065, -0.065] {
            b.cube_in(h, vec3(0.16, 0.115, z), vec3(0.035, 0.05, 0.03), c);
        }
    };
    let full = |b: &mut Batch| {
        b.cube_in(h, vec3(0.08, 0.1, 0.0), vec3(0.17, 0.09, 0.3), c);
        b.cube_in(h, vec3(0.15, 0.085, 0.0), vec3(0.05, 0.08, 0.2), c);
        for z in [0.145, -0.145] {
            b.cube_in(h, vec3(0.02, 0.19, z), vec3(0.09, 0.13, 0.025), c);
        }
    };
    match style.beard {
        1 => {
            // Stubble: a shadow round the jaw.
            let shadow = mix(look.skin, c, 0.45);
            b.cube_in(h, vec3(0.1, 0.1, 0.0), vec3(0.11, 0.06, 0.29), shadow);
        }
        2 => moustache(b),
        3 => {
            full(b);
            moustache(b);
        }
        4 => {
            full(b);
            moustache(b);
            b.cube_in(h, vec3(0.15, 0.0, 0.0), vec3(0.07, 0.14, 0.18), c);
            b.cube_in(
                h,
                vec3(0.15, -0.09, 0.0),
                vec3(0.06, 0.06, 0.1),
                darker(c, 0.85),
            );
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use driftmoor_core::appearance::Part;

    #[test]
    fn every_choice_has_a_colour_and_the_default_is_the_old_look() {
        // The tables are sized by the core's counts, so every index has a colour; check
        // the default still matches the look every character had before.
        let old = look_for(&Appearance::default(), []);
        assert_eq!(old.shirt, Color::from_rgba(45, 95, 50, 255));
        assert_eq!(old.legs, Color::from_rgba(75, 55, 40, 255));
        assert_eq!(old.skin, Color::from_rgba(230, 190, 155, 255));
        assert_eq!(old.hair, Some(Color::from_rgba(95, 62, 32, 255)));
        assert_eq!(
            (old.style.hair_style, old.style.beard, old.style.slight),
            (0, 0, false)
        );
    }

    #[test]
    fn each_row_changes_the_look() {
        let base = look_for(&Appearance::default(), []);
        for part in Part::ALL {
            let mut a = Appearance::default();
            a.cycle(part, 1);
            let l = look_for(&a, []);
            let changed = (l.shirt, l.legs, l.skin, l.hair, l.style)
                != (base.shirt, base.legs, base.skin, base.hair, base.style);
            assert!(changed, "{part:?} changes nothing");
        }
        // Bald has no hair to hide; a beard still shows under a helm.
        let bald = Appearance {
            hair_style: 1,
            beard: 3,
            ..Appearance::default()
        };
        let l = look_for(&bald, [(EquipSlot::Head, ItemId::BronzeFullHelm)]);
        assert_eq!(l.hair, None);
        assert_eq!(super::super::armour::dress(&l).style.beard, 3);
    }

    #[test]
    fn bots_keep_their_clothes_but_wear_their_own_faces() {
        let bots = driftmoor_core::bots::SimBot::spawn_mmo_population();
        let looks: Vec<Look> = bots
            .iter()
            .map(|b| {
                let clothes = (palette::rgb(b.shirt_color), palette::rgb(b.legs_color));
                bot_look(&b.appearance, clothes, [])
            })
            .collect();
        for (b, l) in bots.iter().zip(&looks) {
            assert_eq!(l.shirt, palette::rgb(b.shirt_color), "{}", b.name);
            assert_eq!(l.skin, palette::SKIN[b.appearance.skin as usize]);
        }
        let skins: std::collections::HashSet<_> =
            looks.iter().map(|l| format!("{:?}", l.skin)).collect();
        assert!(skins.len() >= 5);
        assert!(looks.iter().any(|l| l.style.beard != 0));
        assert!(looks.iter().any(|l| l.style.slight));
    }
}
