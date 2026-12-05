//! Body shapes for the jointed character rig: the plain human, and the monsters that
//! walk on two legs but should not look like a man in a shirt (goblins, skeletons and
//! giants). Every body shares the rig's joints and animations (see `anim.rs`); what
//! changes is where the joints sit ([`Frame`]) and the boxes hung on them.
//!
//! In OSRS every monster has its own model rather than a recoloured player
//! (https://oldschool.runescape.wiki/w/Skeleton). The shapes here are our own.

use super::anim::{Batch, Look};
use crate::combat::NpcKind;
use crate::creatures::Shape;
use macroquad::prelude::*;

/// Which body a character is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Human,
    /// Short and hunched, with a big head, long ears and long arms.
    Goblin,
    /// Bare bones: rods for limbs, a ribcage you can see through, a skull.
    Skeleton,
    /// Broad and heavy, with a barrel chest, thick limbs and a small head.
    Giant,
}

/// Where a body's joints sit, in rig units (a human stands about 1.65 tall). Each
/// joint's offset is from the joint above it, as in `draw_humanoid`.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Hip joint height above the feet.
    pub hip: f32,
    /// Hip joints' distance either side of the middle.
    pub hip_z: f32,
    /// Hip to knee.
    pub thigh: f32,
    /// Knee to the sole of the foot.
    pub shin: f32,
    /// Shoulder height above the hips, and distance either side of the middle.
    pub shoulder_y: f32,
    pub shoulder_z: f32,
    /// Shoulder to elbow, elbow to the hand's grip.
    pub upper_arm: f32,
    pub forearm: f32,
    /// Neck height above the hips.
    pub neck: f32,
    /// Centre of the head above the neck.
    pub head_c: f32,
    /// Head height (for comparing proportions).
    pub head_h: f32,
    /// Extra forward stoop of the upper body, radians.
    pub hunch: f32,
}

impl Body {
    pub fn frame(self) -> Frame {
        match self {
            Body::Human | Body::Skeleton => Frame {
                hip: 0.70,
                hip_z: 0.1,
                thigh: 0.36,
                shin: 0.34,
                shoulder_y: 0.52,
                shoulder_z: 0.29,
                upper_arm: 0.27,
                forearm: 0.29,
                neck: 0.58,
                head_c: 0.22,
                head_h: 0.30,
                hunch: if self == Body::Skeleton { 0.06 } else { 0.0 },
            },
            Body::Goblin => Frame {
                hip: 0.48,
                hip_z: 0.11,
                thigh: 0.24,
                shin: 0.24,
                shoulder_y: 0.40,
                shoulder_z: 0.26,
                upper_arm: 0.25,
                forearm: 0.27,
                neck: 0.44,
                head_c: 0.2,
                head_h: 0.32,
                hunch: 0.28,
            },
            Body::Giant => Frame {
                hip: 0.72,
                hip_z: 0.16,
                thigh: 0.36,
                shin: 0.36,
                shoulder_y: 0.56,
                shoulder_z: 0.42,
                upper_arm: 0.29,
                forearm: 0.31,
                neck: 0.6,
                head_c: 0.16,
                head_h: 0.28,
                hunch: 0.14,
            },
        }
    }
}

/// The body an NPC is drawn with.
pub fn body_for(kind: NpcKind) -> Body {
    match kind {
        NpcKind::Goblin => Body::Goblin,
        NpcKind::Creature(cr) => match cr.def().shape {
            Shape::Skeleton => Body::Skeleton,
            Shape::Giant => Body::Giant,
            _ => Body::Human,
        },
        _ => Body::Human,
    }
}

const RAGS: [Color; 3] = [
    Color::new(0.43, 0.33, 0.22, 1.0),
    Color::new(0.37, 0.35, 0.24, 1.0),
    Color::new(0.47, 0.28, 0.2, 1.0),
];
const DARK_CLOTH: Color = Color::new(0.24, 0.2, 0.18, 1.0);
const SOCKET: Color = Color::new(0.08, 0.06, 0.06, 1.0);
const GOBLIN_EYE: Color = Color::new(0.95, 0.78, 0.2, 1.0);
const TOOTH: Color = Color::new(0.92, 0.9, 0.8, 1.0);

/// How an NPC drawn on the rig looks. `body` and `head` are its palette colours;
/// `id` picks small per-NPC differences (rags, ears, a missing rib) so a pack of
/// the same monster isn't a row of clones.
pub fn npc_look(
    kind: NpcKind,
    id: usize,
    body: Color,
    head: Color,
    weapon: Option<(super::anim::WeaponShape, Color)>,
    scale: f32,
) -> Look {
    let shape = body_for(kind);
    let variant = (id.wrapping_mul(7) % 251) as u8;
    let (shirt, legs, hair) = match shape {
        Body::Human => (
            body,
            crate::render::palette::TROUSERS,
            Some(Color::from_rgba(60, 45, 30, 255)),
        ),
        Body::Goblin => (RAGS[variant as usize % RAGS.len()], DARK_CLOTH, None),
        Body::Skeleton => (body, DARK_CLOTH, None),
        Body::Giant => (
            darker(body, 0.6),
            darker(body, 0.75),
            (variant % 3 != 0).then_some(darker(body, 0.4)),
        ),
    };
    Look {
        shirt,
        legs,
        skin: head,
        hair,
        weapon,
        shield: None,
        scale,
        body: shape,
        variant,
        gear: super::armour::Gear::NONE,
        tools: Default::default(),
    }
}

fn darker(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

// ---------------------------------------------------------------------------
// Parts. Each is drawn in its joint's frame: +x forward, +y up, +z to the left.

/// A leg: `hip` is the hip joint's frame, `knee` the knee's.
pub(super) fn leg(b: &mut Batch, hip: &Mat4, knee: &Mat4, look: &Look) {
    let skin = look.skin;
    // The sole of the foot, below the knee.
    let sole = -look.body.frame().shin;
    match look.body {
        Body::Human => {
            b.cube_in(
                hip,
                vec3(0.0, -0.18, 0.0),
                vec3(0.17, 0.38, 0.16),
                look.legs,
            );
            b.cube_in(
                knee,
                vec3(0.0, -0.16, 0.0),
                vec3(0.15, 0.32, 0.14),
                darker(look.legs, 0.9),
            );
            b.cube_in(
                knee,
                vec3(0.05, sole + 0.03, 0.0),
                vec3(0.25, 0.08, 0.15),
                darker(look.legs, 0.55),
            );
        }
        Body::Goblin => {
            b.cube_in(
                hip,
                vec3(0.0, -0.11, 0.0),
                vec3(0.15, 0.25, 0.15),
                look.legs,
            );
            b.cube_in(knee, vec3(0.0, -0.1, 0.0), vec3(0.12, 0.2, 0.12), skin);
            // Big bare feet with splayed toes.
            b.cube_in(
                knee,
                vec3(0.07, sole + 0.03, 0.0),
                vec3(0.25, 0.06, 0.16),
                darker(skin, 0.8),
            );
            b.cube_in(
                knee,
                vec3(0.2, sole + 0.015, 0.04),
                vec3(0.04, 0.03, 0.05),
                darker(skin, 0.7),
            );
            b.cube_in(
                knee,
                vec3(0.2, sole + 0.015, -0.04),
                vec3(0.04, 0.03, 0.05),
                darker(skin, 0.7),
            );
        }
        Body::Skeleton => {
            b.rod_in(
                hip,
                vec3(0.0, -0.02, 0.0),
                vec3(0.0, -0.33, 0.0),
                0.06,
                skin,
            );
            b.cube_in(hip, vec3(0.0, -0.05, 0.0), vec3(0.09, 0.07, 0.09), skin);
            b.cube_in(knee, Vec3::ZERO, vec3(0.1, 0.07, 0.1), darker(skin, 0.92));
            b.rod_in(
                knee,
                vec3(0.0, -0.03, 0.02),
                vec3(0.0, -0.3, 0.02),
                0.05,
                skin,
            );
            b.rod_in(
                knee,
                vec3(0.0, -0.03, -0.03),
                vec3(0.0, -0.28, -0.03),
                0.03,
                darker(skin, 0.9),
            );
            b.cube_in(
                knee,
                vec3(0.06, sole + 0.025, 0.0),
                vec3(0.22, 0.05, 0.1),
                skin,
            );
        }
        Body::Giant => {
            b.cube_in(hip, vec3(0.0, -0.18, 0.0), vec3(0.25, 0.4, 0.25), skin);
            b.cube_in(
                knee,
                vec3(0.0, -0.15, 0.0),
                vec3(0.22, 0.32, 0.22),
                darker(skin, 0.93),
            );
            b.cube_in(
                knee,
                vec3(0.0, -0.07, 0.0),
                vec3(0.235, 0.06, 0.235),
                look.shirt,
            );
            b.cube_in(
                knee,
                vec3(0.07, sole + 0.045, 0.0),
                vec3(0.34, 0.09, 0.26),
                darker(skin, 0.8),
            );
        }
    }
}

/// The trunk, in the frame at the hips (already leaned and twisted).
pub(super) fn torso(b: &mut Batch, t: &Mat4, look: &Look) {
    let skin = look.skin;
    match look.body {
        Body::Human => {
            b.cube_in(
                t,
                vec3(0.0, 0.05, 0.0),
                vec3(0.25, 0.14, 0.4),
                darker(look.legs, 0.7),
            );
            b.cube_in(t, vec3(0.0, 0.34, 0.0), vec3(0.26, 0.48, 0.44), look.shirt);
        }
        Body::Goblin => {
            // A loincloth, a bare pot belly and a ragged tunic over the chest.
            b.cube_in(t, vec3(0.0, 0.04, 0.0), vec3(0.24, 0.12, 0.36), look.legs);
            b.cube_in(t, vec3(0.13, -0.04, 0.0), vec3(0.03, 0.14, 0.16), look.legs);
            b.cube_in(t, vec3(0.03, 0.17, 0.0), vec3(0.28, 0.18, 0.34), skin);
            b.cube_in(t, vec3(-0.01, 0.32, 0.0), vec3(0.25, 0.2, 0.42), look.shirt);
            let tear = (look.variant % 3) as f32 * 0.07 - 0.07;
            for z in [-0.14, 0.0, 0.14] {
                let drop = if (z + tear).abs() < 0.05 { 0.0 } else { 0.035 };
                b.cube_in(
                    t,
                    vec3(0.0, 0.21 - drop, z),
                    vec3(0.24, 0.05, 0.12),
                    look.shirt,
                );
            }
            b.cube_in(
                t,
                vec3(0.115, 0.32, 0.08),
                vec3(0.03, 0.19, 0.035),
                darker(look.shirt, 0.6),
            );
        }
        Body::Skeleton => {
            let bone = skin;
            let shade = darker(bone, 0.85);
            if look.variant % 2 == 1 {
                b.cube_in(t, vec3(0.0, 0.0, 0.0), vec3(0.22, 0.16, 0.34), look.legs);
                b.cube_in(
                    t,
                    vec3(0.12, -0.13, 0.05),
                    vec3(0.02, 0.14, 0.14),
                    look.legs,
                );
            }
            b.cube_in(t, vec3(0.0, 0.05, 0.0), vec3(0.17, 0.1, 0.3), bone);
            b.rod_in(
                t,
                vec3(-0.07, 0.05, 0.0),
                vec3(-0.07, 0.6, 0.0),
                0.065,
                shade,
            );
            // Four ribs as open hoops (front halves, sides, joined at the spine), so
            // the spine shows through. One may be broken off.
            let broken = look.variant as usize % 6;
            for i in 0..4 {
                let y = 0.24 + i as f32 * 0.075;
                let w = 0.42 - (3 - i) as f32 * 0.035;
                for side in [1.0f32, -1.0] {
                    if broken == i && side > 0.0 {
                        b.cube_in(
                            t,
                            vec3(-0.02, y, 0.16 * side),
                            vec3(0.1, 0.035, 0.035),
                            bone,
                        );
                        continue;
                    }
                    b.cube_in(
                        t,
                        vec3(0.085, y, 0.11 * side),
                        vec3(0.035, 0.035, 0.12),
                        bone,
                    );
                    b.cube_in(
                        t,
                        vec3(0.0, y, w * 0.5 * side),
                        vec3(0.2, 0.035, 0.035),
                        bone,
                    );
                }
            }
            b.cube_in(t, vec3(0.1, 0.34, 0.0), vec3(0.03, 0.26, 0.05), bone);
            b.cube_in(t, vec3(-0.01, 0.52, 0.0), vec3(0.08, 0.05, 0.5), bone);
        }
        Body::Giant => {
            // A hide loincloth, a big belly, a barrel chest and hunched shoulders.
            b.cube_in(t, vec3(0.0, 0.05, 0.0), vec3(0.4, 0.18, 0.56), look.legs);
            b.cube_in(t, vec3(0.2, -0.1, 0.0), vec3(0.04, 0.26, 0.24), look.legs);
            b.cube_in(t, vec3(-0.2, -0.08, 0.0), vec3(0.04, 0.22, 0.3), look.legs);
            b.cube_in(
                t,
                vec3(0.06, 0.24, 0.0),
                vec3(0.44, 0.24, 0.58),
                darker(skin, 0.96),
            );
            b.cube_in(t, vec3(0.0, 0.44, 0.0), vec3(0.4, 0.28, 0.76), skin);
            b.cube_in(
                t,
                vec3(-0.04, 0.6, 0.0),
                vec3(0.32, 0.1, 0.54),
                darker(skin, 0.9),
            );
            // A hide strap over one shoulder.
            b.rod_in(
                t,
                vec3(0.2, 0.58, 0.26),
                vec3(0.24, 0.14, -0.22),
                0.08,
                look.shirt,
            );
            b.rod_in(
                t,
                vec3(-0.2, 0.58, 0.26),
                vec3(-0.2, 0.14, -0.22),
                0.08,
                look.shirt,
            );
        }
    }
}

/// The head (with neck), in the frame at the neck.
pub(super) fn head(b: &mut Batch, h: &Mat4, look: &Look) {
    let skin = look.skin;
    let Frame {
        head_c: c,
        head_h: hh,
        ..
    } = look.body.frame();
    match look.body {
        Body::Human => {
            b.cube_in(h, vec3(0.0, 0.04, 0.0), vec3(0.12, 0.1, 0.12), skin);
            b.cube_in(h, vec3(0.0, c, 0.0), vec3(0.3, hh, 0.28), skin);
            if let Some(hair) = look.hair {
                b.cube_in(h, vec3(-0.02, 0.385, 0.0), vec3(0.33, 0.07, 0.31), hair);
                b.cube_in(h, vec3(-0.13, 0.27, 0.0), vec3(0.07, 0.22, 0.31), hair);
            }
            for z in [0.07, -0.07] {
                b.cube_in(h, vec3(0.15, 0.25, z), vec3(0.02, 0.05, 0.05), SOCKET);
            }
            b.cube_in(
                h,
                vec3(0.16, 0.18, 0.0),
                vec3(0.03, 0.06, 0.05),
                darker(skin, 0.85),
            );
        }
        Body::Goblin => {
            b.cube_in(h, vec3(0.0, 0.03, 0.0), vec3(0.1, 0.08, 0.1), skin);
            b.cube_in(h, vec3(0.02, c, 0.0), vec3(0.36, hh, 0.36), skin);
            b.cube_in(
                h,
                vec3(0.19, 0.27, 0.0),
                vec3(0.06, 0.06, 0.34),
                darker(skin, 0.82),
            );
            for z in [0.085, -0.085] {
                b.cube_in(h, vec3(0.2, 0.22, z), vec3(0.02, 0.05, 0.07), GOBLIN_EYE);
                b.cube_in(h, vec3(0.21, 0.22, z), vec3(0.01, 0.03, 0.03), SOCKET);
            }
            // A long hooked nose and an underbite with two teeth.
            b.cube_in(
                h,
                vec3(0.24, 0.17, 0.0),
                vec3(0.12, 0.08, 0.08),
                darker(skin, 0.9),
            );
            b.cube_in(
                h,
                vec3(0.29, 0.13, 0.0),
                vec3(0.05, 0.06, 0.06),
                darker(skin, 0.9),
            );
            b.cube_in(h, vec3(0.2, 0.07, 0.0), vec3(0.02, 0.03, 0.2), SOCKET);
            for z in [0.06, -0.06] {
                b.cube_in(h, vec3(0.205, 0.095, z), vec3(0.02, 0.04, 0.025), TOOTH);
            }
            // Long ears sticking out sideways; some droop.
            let droop = (look.variant % 4) as f32 * 0.025;
            for side in [1.0f32, -1.0] {
                b.cube_in(
                    h,
                    vec3(-0.01, 0.23, 0.22 * side),
                    vec3(0.08, 0.12, 0.1),
                    skin,
                );
                b.cube_in(
                    h,
                    vec3(-0.04, 0.25 - droop, 0.31 * side),
                    vec3(0.06, 0.07, 0.1),
                    darker(skin, 0.92),
                );
                b.cube_in(
                    h,
                    vec3(-0.06, 0.27 - droop * 2.0, 0.38 * side),
                    vec3(0.04, 0.04, 0.06),
                    darker(skin, 0.85),
                );
            }
            if look.variant % 3 == 0 {
                b.cube_in(h, vec3(-0.04, 0.38, 0.0), vec3(0.16, 0.05, 0.1), SOCKET);
            }
        }
        Body::Skeleton => {
            let bone = skin;
            b.rod_in(
                h,
                vec3(0.0, -0.02, 0.0),
                vec3(0.0, 0.1, 0.0),
                0.05,
                darker(bone, 0.85),
            );
            b.cube_in(
                h,
                vec3(-0.01, c + 0.04, 0.0),
                vec3(0.28, hh * 0.8, 0.27),
                bone,
            );
            b.cube_in(h, vec3(0.05, 0.13, 0.0), vec3(0.18, 0.06, 0.2), bone);
            for z in [0.065, -0.065] {
                b.cube_in(h, vec3(0.13, 0.24, z), vec3(0.03, 0.08, 0.085), SOCKET);
            }
            b.cube_in(h, vec3(0.135, 0.17, 0.0), vec3(0.02, 0.04, 0.04), SOCKET);
            b.cube_in(h, vec3(0.141, 0.125, 0.0), vec3(0.01, 0.02, 0.15), SOCKET);
            // The jaw hangs a little open on some.
            let gape = (look.variant % 3) as f32 * 0.015;
            b.cube_in(
                h,
                vec3(0.06, 0.08 - gape, 0.0),
                vec3(0.16, 0.04, 0.17),
                darker(bone, 0.9),
            );
        }
        Body::Giant => {
            b.cube_in(h, vec3(0.03, 0.02, 0.0), vec3(0.2, 0.1, 0.22), skin);
            b.cube_in(h, vec3(0.04, c, 0.0), vec3(0.3, hh, 0.28), skin);
            b.cube_in(
                h,
                vec3(0.19, 0.23, 0.0),
                vec3(0.06, 0.06, 0.3),
                darker(skin, 0.78),
            );
            for z in [0.07, -0.07] {
                b.cube_in(h, vec3(0.195, 0.18, z), vec3(0.02, 0.04, 0.05), SOCKET);
            }
            b.cube_in(
                h,
                vec3(0.21, 0.13, 0.0),
                vec3(0.07, 0.09, 0.09),
                darker(skin, 0.9),
            );
            // A heavy jutting jaw with two teeth poking up.
            b.cube_in(
                h,
                vec3(0.12, 0.04, 0.0),
                vec3(0.24, 0.09, 0.26),
                darker(skin, 0.92),
            );
            for z in [0.08, -0.08] {
                b.cube_in(h, vec3(0.235, 0.1, z), vec3(0.03, 0.06, 0.03), TOOTH);
            }
            if let Some(hair) = look.hair {
                b.cube_in(h, vec3(-0.06, 0.33, 0.0), vec3(0.16, 0.08, 0.16), hair);
                b.cube_in(h, vec3(-0.12, 0.2, 0.0), vec3(0.08, 0.22, 0.24), hair);
            }
        }
    }
}

/// An arm: `sh` is the shoulder's frame, `el` the elbow's. The hand sits the body's
/// forearm length below the elbow.
pub(super) fn arm(b: &mut Batch, sh: &Mat4, el: &Mat4, look: &Look) {
    let skin = look.skin;
    let hand_y = -look.body.frame().forearm;
    match look.body {
        Body::Human => {
            b.cube_in(
                sh,
                vec3(0.0, -0.13, 0.0),
                vec3(0.14, 0.3, 0.14),
                darker(look.shirt, 0.88),
            );
            b.cube_in(
                el,
                vec3(0.0, -0.12, 0.0),
                vec3(0.125, 0.25, 0.125),
                look.shirt,
            );
            b.cube_in(el, vec3(0.0, hand_y, 0.0), vec3(0.11, 0.1, 0.11), skin);
        }
        Body::Goblin => {
            b.cube_in(sh, vec3(0.0, -0.03, 0.0), vec3(0.15, 0.1, 0.15), look.shirt);
            b.cube_in(sh, vec3(0.0, -0.13, 0.0), vec3(0.11, 0.24, 0.11), skin);
            b.cube_in(el, vec3(0.0, -0.12, 0.0), vec3(0.1, 0.24, 0.1), skin);
            b.cube_in(
                el,
                vec3(0.0, hand_y, 0.0),
                vec3(0.13, 0.11, 0.13),
                darker(skin, 0.9),
            );
        }
        Body::Skeleton => {
            b.cube_in(sh, Vec3::ZERO, vec3(0.09, 0.08, 0.09), skin);
            b.rod_in(sh, vec3(0.0, -0.02, 0.0), vec3(0.0, -0.25, 0.0), 0.05, skin);
            b.cube_in(el, Vec3::ZERO, vec3(0.07, 0.06, 0.07), darker(skin, 0.9));
            b.rod_in(
                el,
                vec3(0.0, -0.02, 0.018),
                vec3(0.0, hand_y + 0.04, 0.018),
                0.032,
                skin,
            );
            b.rod_in(
                el,
                vec3(0.0, -0.02, -0.018),
                vec3(0.0, hand_y + 0.04, -0.018),
                0.028,
                darker(skin, 0.88),
            );
            b.cube_in(el, vec3(0.0, hand_y, 0.0), vec3(0.07, 0.08, 0.09), skin);
        }
        Body::Giant => {
            b.cube_in(sh, vec3(0.0, -0.14, 0.0), vec3(0.23, 0.34, 0.23), skin);
            b.cube_in(
                el,
                vec3(0.0, -0.13, 0.0),
                vec3(0.2, 0.28, 0.2),
                darker(skin, 0.94),
            );
            b.cube_in(
                el,
                vec3(0.0, -0.23, 0.0),
                vec3(0.215, 0.07, 0.215),
                look.shirt,
            );
            b.cube_in(el, vec3(0.0, hand_y, 0.0), vec3(0.19, 0.14, 0.19), skin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::Cr;

    const ALL: [Body; 4] = [Body::Human, Body::Goblin, Body::Skeleton, Body::Giant];

    #[test]
    fn monsters_get_their_own_bodies() {
        assert_eq!(body_for(NpcKind::Goblin), Body::Goblin);
        assert_eq!(body_for(NpcKind::Creature(Cr::Skeleton)), Body::Skeleton);
        assert_eq!(body_for(NpcKind::Creature(Cr::BoneLord)), Body::Skeleton);
        for giant in [
            Cr::HillGiant,
            Cr::MossGiant,
            Cr::Ogre,
            Cr::Troll,
            Cr::Gorrumb,
        ] {
            assert_eq!(body_for(NpcKind::Creature(giant)), Body::Giant, "{giant:?}");
        }
        for human in [
            NpcKind::Guard,
            NpcKind::Man,
            NpcKind::Creature(Cr::Barbarian),
        ] {
            assert_eq!(body_for(human), Body::Human, "{human:?}");
        }
    }

    #[test]
    fn every_body_stands_on_the_ground() {
        for body in ALL {
            let f = body.frame();
            assert!(
                (f.thigh + f.shin - f.hip).abs() < 0.011,
                "{body:?} floats or sinks"
            );
        }
    }

    #[test]
    fn goblins_are_short_and_big_headed_giants_broad() {
        let (human, goblin, giant) = (
            Body::Human.frame(),
            Body::Goblin.frame(),
            Body::Giant.frame(),
        );
        let height = |f: Frame| f.hip + f.neck + f.head_c + f.head_h * 0.5;
        assert!(height(goblin) < height(human) * 0.9);
        assert!(goblin.head_h / height(goblin) > human.head_h / height(human) * 1.2);
        assert!(giant.shoulder_z > human.shoulder_z * 1.3);
        assert!(giant.head_h / height(giant) < human.head_h / height(human));
    }

    #[test]
    fn a_pack_of_the_same_monster_varies() {
        let looks: Vec<Look> = (0..6)
            .map(|id| npc_look(NpcKind::Goblin, id, WHITE, GREEN, None, 1.0))
            .collect();
        let rags: std::collections::HashSet<_> = looks
            .iter()
            .map(|l| (l.shirt.r.to_bits(), l.shirt.g.to_bits()))
            .collect();
        assert!(rags.len() > 1, "goblins all wear the same rags");
        assert!(looks
            .iter()
            .all(|l| l.body == Body::Goblin && l.hair.is_none()));
        // The same NPC always looks the same.
        assert_eq!(
            npc_look(NpcKind::Goblin, 3, WHITE, GREEN, None, 1.0).variant,
            looks[3].variant
        );
    }
}
