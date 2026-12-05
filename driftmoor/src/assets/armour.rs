//! Worn armour drawn on the character rig: helm, body, legs, cape, gloves, boots and
//! amulet. In OSRS each visible worn item changes the character's model, so gear reads
//! at a glance (https://oldschool.runescape.wiki/w/Equipment). The shapes here are
//! our own: chunky boxes hung on the same joints as the body (see `bodies.rs`).
//!
//! Body armour and leg armour recolour the clothes underneath (so sleeves and trouser
//! legs match) and add plates and trim on top; a helm hides the hair. Armour fits the
//! human body only: monsters wear what their body is drawn with.

use super::anim::{Batch, Look};
use super::bodies::Body;
use crate::render::palette::item_color;
use crate::types::{EquipSlot, ItemId};
use macroquad::prelude::*;

/// The cut of a body armour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// A breastplate with a ridge, a waist band and shoulder plates.
    Plate,
    /// Plate with flared shoulders and a high collar.
    Chest,
    /// Plate with spikes on the shoulders.
    Spiked,
    /// Rows of rings.
    Mail,
    /// Stitched hide, laced up the front.
    Leather,
}

/// The cut of leg armour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegCut {
    /// Thigh plates, knee cops and shin guards.
    Plate,
    /// Plate with wide hanging thigh flaps.
    Tassets,
}

/// One worn piece: its cut (for the slot), its colour and its trim (if any).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece<C> {
    pub cut: C,
    pub color: Color,
    pub trim: Option<Color>,
}

/// Everything worn that shows on the body (the weapon and shield are in `Look`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gear {
    /// The helm's crest: 0 a plain dome, 1 a ridge, 2 a tall fin.
    pub helm: Option<Piece<u8>>,
    pub body: Option<Piece<Cut>>,
    pub legs: Option<Piece<LegCut>>,
    /// The cloth and its hem.
    pub cape: Option<(Color, Color)>,
    pub gloves: Option<Color>,
    pub boots: Option<Color>,
    pub amulet: Option<Color>,
}

impl Gear {
    pub const NONE: Gear = Gear {
        helm: None,
        body: None,
        legs: None,
        cape: None,
        gloves: None,
        boots: None,
        amulet: None,
    };
}

const GOLD: Color = Color::new(0.87, 0.71, 0.24, 1.0);
const STARMETAL: Color = Color::new(0.35, 0.8, 0.89, 1.0);
const DARK: Color = Color::new(0.1, 0.08, 0.07, 1.0);
const CORD: Color = Color::new(0.4, 0.3, 0.17, 1.0);

fn piece<C>(cut: C, color: Color, trim: Option<Color>) -> Piece<C> {
    Piece { cut, color, trim }
}

/// Puts on one worn item (items that don't show on the body are ignored).
fn wear(g: &mut Gear, id: ItemId) {
    use ItemId as I;
    let col = item_color(id);
    match id {
        I::BronzeFullHelm => g.helm = Some(piece(0, col, None)),
        I::IronFullHelm => g.helm = Some(piece(1, col, None)),
        I::StarmetalFullHelm => g.helm = Some(piece(2, col, None)),
        I::StarmetalFullHelmG => g.helm = Some(piece(2, STARMETAL, Some(GOLD))),
        I::BronzePlatebody | I::IronPlatebody | I::StarmetalPlatebody => {
            g.body = Some(piece(Cut::Plate, col, None))
        }
        I::StarmetalPlatebodyG => g.body = Some(piece(Cut::Plate, STARMETAL, Some(GOLD))),
        I::DecorativePlatebody => g.body = Some(piece(Cut::Plate, col, Some(GOLD))),
        I::WarlordChestplate => g.body = Some(piece(Cut::Chest, col, Some(GOLD))),
        I::MorvanesPlatebody => {
            g.body = Some(piece(
                Cut::Spiked,
                col,
                Some(Color::new(0.45, 0.12, 0.12, 1.0)),
            ))
        }
        I::GoblinMail => g.body = Some(piece(Cut::Mail, col, None)),
        I::LeatherBody => g.body = Some(piece(Cut::Leather, col, None)),
        I::BronzePlatelegs | I::IronPlatelegs | I::StarmetalPlatelegs => {
            g.legs = Some(piece(LegCut::Plate, col, None))
        }
        I::StarmetalPlatelegsG => g.legs = Some(piece(LegCut::Plate, STARMETAL, Some(GOLD))),
        I::WarlordTassets => g.legs = Some(piece(LegCut::Tassets, col, Some(GOLD))),
        I::EmberCape => {
            g.cape = Some((
                Color::new(0.8, 0.24, 0.08, 1.0),
                Color::new(1.0, 0.66, 0.16, 1.0),
            ))
        }
        I::LeatherGloves => g.gloves = Some(col),
        I::LeatherBoots => g.boots = Some(col),
        I::AmberAmulet => g.amulet = Some(col),
        _ => {}
    }
}

/// The gear shown for a set of worn items.
pub fn gear_of(items: impl IntoIterator<Item = ItemId>) -> Gear {
    let mut g = Gear::NONE;
    for id in items {
        wear(&mut g, id);
    }
    g
}

/// A human in `clothes` (shirt, legs), `skin` and `hair`, wearing and wielding `worn`.
pub fn worn_look(
    clothes: (Color, Color),
    skin: Color,
    hair: Option<Color>,
    worn: impl IntoIterator<Item = (EquipSlot, ItemId)>,
) -> Look {
    let worn: Vec<(EquipSlot, ItemId)> = worn.into_iter().collect();
    let in_slot = |s: EquipSlot| worn.iter().find(|w| w.0 == s).map(|w| w.1);
    Look {
        shirt: clothes.0,
        legs: clothes.1,
        skin,
        hair,
        weapon: in_slot(EquipSlot::Weapon)
            .map(|id| (super::anim::weapon_shape(id), item_color(id))),
        shield: in_slot(EquipSlot::Shield).map(item_color),
        scale: 1.0,
        body: Body::Human,
        variant: 0,
        gear: gear_of(worn.iter().map(|w| w.1)),
        style: super::appearance::Style::PLAIN,
        tools: super::anim::ToolHeads::of(in_slot(EquipSlot::Weapon)),
    }
}

fn darker(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

fn lighter(c: Color, k: f32) -> Color {
    Color::new(
        (c.r * k).min(1.0),
        (c.g * k).min(1.0),
        (c.b * k).min(1.0),
        c.a,
    )
}

/// The look with its clothes swapped for the armour's colours and the hair hidden
/// under a helm: what the body underneath is drawn in.
pub fn dress(look: &Look) -> Look {
    let mut l = *look;
    if l.body != Body::Human {
        return l;
    }
    if let Some(b) = look.gear.body {
        l.shirt = b.color;
    }
    if let Some(p) = look.gear.legs {
        l.legs = p.color;
    }
    if look.gear.helm.is_some() {
        l.hair = None;
    }
    l
}

// ---------------------------------------------------------------------------
// Overlays, each in the same joint frame as the body part it sits on (+x forward,
// +y up, +z to the left), sized against the human body in `bodies.rs`.

/// Thigh and shin armour and boots. `hip` and `knee` are the joints' frames.
pub(super) fn leg(b: &mut Batch, hip: &Mat4, knee: &Mat4, look: &Look) {
    if look.body != Body::Human {
        return;
    }
    let sole = -look.body.frame().shin;
    if let Some(p) = look.gear.legs {
        let face = lighter(p.color, 1.12);
        b.cube_in(hip, vec3(0.088, -0.2, 0.0), vec3(0.02, 0.28, 0.13), face);
        b.cube_in(
            knee,
            vec3(0.082, 0.0, 0.0),
            vec3(0.05, 0.09, 0.12),
            lighter(p.color, 1.2),
        );
        b.cube_in(knee, vec3(0.08, -0.17, 0.0), vec3(0.02, 0.22, 0.11), face);
        if p.cut == LegCut::Tassets {
            // A wide flap over the front of the thigh, edged in trim.
            b.cube_in(
                hip,
                vec3(0.105, -0.12, 0.0),
                vec3(0.03, 0.24, 0.19),
                p.color,
            );
            if let Some(t) = p.trim {
                b.cube_in(hip, vec3(0.108, -0.245, 0.0), vec3(0.034, 0.03, 0.195), t);
            }
        } else if let Some(t) = p.trim {
            b.cube_in(hip, vec3(0.092, -0.34, 0.0), vec3(0.024, 0.03, 0.14), t);
        }
    }
    if let Some(c) = look.gear.boots {
        b.cube_in(
            knee,
            vec3(0.05, sole + 0.045, 0.0),
            vec3(0.28, 0.11, 0.18),
            c,
        );
        b.cube_in(knee, vec3(0.0, sole + 0.14, 0.0), vec3(0.18, 0.14, 0.17), c);
        b.cube_in(
            knee,
            vec3(0.0, sole + 0.215, 0.0),
            vec3(0.19, 0.035, 0.18),
            lighter(c, 1.25),
        );
        b.cube_in(
            knee,
            vec3(0.05, sole + 0.006, 0.0),
            vec3(0.285, 0.02, 0.185),
            darker(c, 0.45),
        );
    }
}

/// Breastplate, trim, cape and amulet, in the frame at the hips.
pub(super) fn torso(b: &mut Batch, t: &Mat4, look: &Look) {
    if look.body != Body::Human {
        return;
    }
    let g = &look.gear;
    if let Some(p) = g.body {
        let c = p.color;
        match p.cut {
            Cut::Plate | Cut::Chest | Cut::Spiked => {
                b.cube_in(
                    t,
                    vec3(0.135, 0.4, 0.0),
                    vec3(0.03, 0.3, 0.34),
                    lighter(c, 1.1),
                );
                b.cube_in(
                    t,
                    vec3(0.152, 0.4, 0.0),
                    vec3(0.02, 0.27, 0.05),
                    darker(c, 0.82),
                );
                b.cube_in(
                    t,
                    vec3(0.0, 0.14, 0.0),
                    vec3(0.28, 0.06, 0.46),
                    darker(c, 0.85),
                );
                b.cube_in(
                    t,
                    vec3(0.0, 0.2, 0.0),
                    vec3(0.275, 0.05, 0.455),
                    darker(c, 0.93),
                );
                if p.cut == Cut::Chest {
                    b.cube_in(t, vec3(0.0, 0.6, 0.0), vec3(0.3, 0.06, 0.3), c);
                }
                if let Some(tr) = p.trim {
                    b.cube_in(t, vec3(0.142, 0.555, 0.0), vec3(0.03, 0.03, 0.34), tr);
                    for z in [0.17, -0.17] {
                        b.cube_in(t, vec3(0.142, 0.4, z), vec3(0.03, 0.3, 0.03), tr);
                    }
                    b.cube_in(t, vec3(0.0, 0.112, 0.0), vec3(0.285, 0.02, 0.465), tr);
                }
            }
            Cut::Mail => {
                for row in 0..5 {
                    let y = 0.16 + row as f32 * 0.09;
                    let off = if row % 2 == 0 { 0.0 } else { 0.045 };
                    for k in -2..=2 {
                        let z = k as f32 * 0.09 + off;
                        if z.abs() < 0.2 {
                            b.cube_in(
                                t,
                                vec3(0.133, y, z),
                                vec3(0.012, 0.035, 0.05),
                                darker(c, 0.7),
                            );
                        }
                    }
                }
            }
            Cut::Leather => {
                // A laced front and a turned-down collar.
                b.cube_in(
                    t,
                    vec3(0.133, 0.42, 0.0),
                    vec3(0.012, 0.28, 0.025),
                    darker(c, 0.5),
                );
                for k in 0..4 {
                    let y = 0.32 + k as f32 * 0.065;
                    b.cube_in(
                        t,
                        vec3(0.137, y, 0.0),
                        vec3(0.012, 0.016, 0.08),
                        lighter(c, 1.35),
                    );
                }
                b.cube_in(
                    t,
                    vec3(0.02, 0.57, 0.0),
                    vec3(0.27, 0.04, 0.4),
                    darker(c, 0.8),
                );
                b.cube_in(
                    t,
                    vec3(0.0, 0.13, 0.0),
                    vec3(0.27, 0.04, 0.45),
                    darker(c, 0.7),
                );
            }
        }
    }
    if let Some((cloth, hem)) = g.cape {
        // A collar over the shoulders, the cape down the back, flaring out below the hips.
        b.cube_in(
            t,
            vec3(-0.04, 0.59, 0.0),
            vec3(0.22, 0.05, 0.47),
            darker(cloth, 0.85),
        );
        b.cube_in(t, vec3(-0.155, 0.34, 0.0), vec3(0.03, 0.48, 0.42), cloth);
        let low =
            *t * Mat4::from_translation(vec3(-0.155, 0.12, 0.0)) * Mat4::from_rotation_z(-0.16);
        b.cube_in(
            &low,
            vec3(-0.005, -0.24, 0.0),
            vec3(0.03, 0.42, 0.46),
            darker(cloth, 0.93),
        );
        b.cube_in(
            &low,
            vec3(-0.008, -0.43, 0.0),
            vec3(0.034, 0.05, 0.465),
            hem,
        );
        b.cube_in(
            &low,
            vec3(-0.01, -0.33, 0.0),
            vec3(0.034, 0.14, 0.14),
            lighter(hem, 1.05),
        );
    }
    if let Some(stone) = g.amulet {
        let front = if g.body.is_some() { 0.17 } else { 0.14 };
        for z in [0.08f32, -0.08] {
            b.rod_in(
                t,
                vec3(front - 0.02, 0.585, z),
                vec3(front, 0.49, z * 0.15),
                0.014,
                CORD,
            );
        }
        b.cube_in(t, vec3(front, 0.475, 0.0), vec3(0.03, 0.06, 0.055), stone);
        b.cube_in(
            t,
            vec3(front + 0.012, 0.485, 0.012),
            vec3(0.012, 0.018, 0.018),
            lighter(stone, 1.5),
        );
    }
}

/// A helm, in the frame at the neck.
pub(super) fn head(b: &mut Batch, h: &Mat4, look: &Look) {
    if look.body != Body::Human {
        return;
    }
    let Some(p) = look.gear.helm else { return };
    let c = p.color;
    // The shell stands well clear of the head inside it, so no skin shows through.
    b.cube_in(h, vec3(0.005, 0.24, 0.0), vec3(0.39, 0.35, 0.35), c);
    b.cube_in(
        h,
        vec3(0.0, 0.43, 0.0),
        vec3(0.32, 0.04, 0.3),
        darker(c, 0.92),
    );
    // The eye slit and breathing holes.
    b.cube_in(h, vec3(0.201, 0.25, 0.0), vec3(0.01, 0.035, 0.24), DARK);
    for z in [0.045, -0.045] {
        b.cube_in(h, vec3(0.201, 0.16, z), vec3(0.01, 0.02, 0.02), DARK);
    }
    match p.cut {
        0 => b.cube_in(
            h,
            vec3(-0.01, 0.46, 0.0),
            vec3(0.2, 0.03, 0.18),
            lighter(c, 1.1),
        ),
        1 => b.cube_in(
            h,
            vec3(0.0, 0.46, 0.0),
            vec3(0.34, 0.04, 0.05),
            darker(c, 0.75),
        ),
        _ => {
            b.cube_in(
                h,
                vec3(-0.02, 0.49, 0.0),
                vec3(0.32, 0.1, 0.04),
                darker(c, 0.75),
            );
            b.cube_in(
                h,
                vec3(-0.18, 0.44, 0.0),
                vec3(0.06, 0.08, 0.04),
                darker(c, 0.75),
            );
        }
    }
    if let Some(t) = p.trim {
        b.cube_in(h, vec3(0.005, 0.08, 0.0), vec3(0.395, 0.03, 0.355), t);
        b.cube_in(h, vec3(0.202, 0.34, 0.0), vec3(0.012, 0.1, 0.04), t);
    }
}

/// Shoulder plates and gloves. `sh` and `el` are the shoulder's and elbow's frames.
pub(super) fn arm(b: &mut Batch, sh: &Mat4, el: &Mat4, look: &Look) {
    if look.body != Body::Human {
        return;
    }
    if let Some(p) = look.gear.body {
        if matches!(p.cut, Cut::Plate | Cut::Chest | Cut::Spiked) {
            let wide = if p.cut == Cut::Chest { 1.2 } else { 1.0 };
            b.cube_in(
                sh,
                vec3(0.0, -0.02, 0.0),
                vec3(0.2, 0.12, 0.2) * wide,
                lighter(p.color, 1.05),
            );
            b.cube_in(
                sh,
                vec3(0.0, -0.095, 0.0),
                vec3(0.18, 0.04, 0.18) * wide,
                darker(p.color, 0.8),
            );
            if let Some(t) = p.trim {
                b.cube_in(
                    sh,
                    vec3(0.0, -0.075, 0.0),
                    vec3(0.205, 0.02, 0.205) * wide,
                    t,
                );
            }
            if p.cut == Cut::Spiked {
                b.cube_in(
                    sh,
                    vec3(0.0, 0.08, 0.0),
                    vec3(0.05, 0.1, 0.05),
                    darker(p.color, 0.7),
                );
                b.cube_in(
                    sh,
                    vec3(0.0, 0.15, 0.0),
                    vec3(0.025, 0.05, 0.025),
                    darker(p.color, 0.6),
                );
            }
        }
    }
    if let Some(c) = look.gear.gloves {
        let hand_y = -look.body.frame().forearm;
        b.cube_in(el, vec3(0.0, hand_y, 0.0), vec3(0.14, 0.13, 0.14), c);
        b.cube_in(
            el,
            vec3(0.0, hand_y + 0.08, 0.0),
            vec3(0.155, 0.06, 0.155),
            darker(c, 0.75),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every item worn in a slot that shows on the body has a shape for it.
    #[test]
    fn every_visible_worn_item_has_a_shape() {
        for id in ItemId::ALL {
            let shows = matches!(
                id.def().equip_slot,
                Some(
                    EquipSlot::Head
                        | EquipSlot::Body
                        | EquipSlot::Legs
                        | EquipSlot::Cape
                        | EquipSlot::Hands
                        | EquipSlot::Feet
                        | EquipSlot::Neck
                )
            );
            if shows {
                assert_ne!(gear_of([id]), Gear::NONE, "{id:?} is worn but not drawn");
            }
        }
    }

    #[test]
    fn a_full_set_fills_every_slot_and_hides_the_hair() {
        use ItemId as I;
        let g = gear_of([
            I::IronFullHelm,
            I::IronPlatebody,
            I::IronPlatelegs,
            I::EmberCape,
            I::LeatherGloves,
            I::LeatherBoots,
            I::AmberAmulet,
        ]);
        assert!(g.helm.is_some() && g.body.is_some() && g.legs.is_some() && g.cape.is_some());
        assert!(g.gloves.is_some() && g.boots.is_some() && g.amulet.is_some());
        let bare = Look {
            shirt: GREEN,
            legs: BROWN,
            skin: BEIGE,
            hair: Some(DARKBROWN),
            weapon: None,
            shield: None,
            scale: 1.0,
            body: Body::Human,
            variant: 0,
            gear: g,
            style: crate::assets::appearance::Style::PLAIN,
            tools: Default::default(),
        };
        let worn = dress(&bare);
        assert_eq!(worn.hair, None);
        assert_eq!(worn.shirt, item_color(I::IronPlatebody));
        assert_eq!(worn.legs, item_color(I::IronPlatelegs));
        // Without armour, the clothes stay.
        let plain = dress(&Look {
            gear: Gear::NONE,
            ..bare
        });
        assert_eq!((plain.shirt, plain.hair), (GREEN, Some(DARKBROWN)));
    }

    #[test]
    fn gilded_and_plain_sets_look_different() {
        use ItemId as I;
        assert_ne!(
            gear_of([I::StarmetalFullHelm]),
            gear_of([I::StarmetalFullHelmG])
        );
        assert_ne!(
            gear_of([I::StarmetalPlatebody]),
            gear_of([I::StarmetalPlatebodyG])
        );
        assert_ne!(
            gear_of([I::BronzeFullHelm]).helm.unwrap().cut,
            gear_of([I::StarmetalFullHelm]).helm.unwrap().cut
        );
    }
}
