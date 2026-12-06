//! Procedural animation for the player, bots and NPCs.
//!
//! Game logic only records *what* the player is doing ([`ActionState`]: an [`Act`],
//! a target tile and how many ticks it lasts). Everything else happens at draw time:
//! an [`Animator`] per character turns that into a running clock, a facing and a
//! walk cycle, [`pose`] turns the clock into joint angles, [`draw_humanoid`] draws a
//! jointed body from boxes, and [`draw_fx`] adds the small effects (wood chips,
//! sparks, splashes, glows) that make each action readable at a glance.
//!
//! Local model space: +x is forward, +y is up, +z is the character's right.

use super::{armour, bodies};
use crate::types::{HitSplat, ItemId, TilePos};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

/// How the player swings a melee weapon (from the weapon type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing {
    Stab,
    Slash,
    Crush,
    Lash,
    Punch,
}

/// A weapon's special attack, each with its own move and burst on the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spec {
    /// Venomfang dagger: two quick stabs from a crouch, green venom on the target.
    TwinFang,
    /// Voidlash whip: a full spin before the crack, a violet ring.
    Lash,
    /// Warlord greatsword: a leap and a two-handed slam, the ground cracks.
    Earthsplitter,
    /// Starmetal scimitar: a lunging cut, red sparks.
    Rend,
}

/// The special a weapon carries, if any.
pub fn spec_for(weapon: Option<ItemId>) -> Option<Spec> {
    match weapon? {
        ItemId::VenomfangDagger => Some(Spec::TwinFang),
        ItemId::VoidlashWhip => Some(Spec::Lash),
        ItemId::WarlordGreatsword => Some(Spec::Earthsplitter),
        ItemId::StarmetalScimitar => Some(Spec::Rend),
        _ => None,
    }
}

/// The colour of a combat spell's glow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Air,
    Fire,
    Ice,
    Blood,
}

/// Everything the player can be seen doing. `None` means "walk or stand".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Act {
    #[default]
    None,
    Chop,
    Mine,
    Fish,
    Cook,
    Firemake,
    Smelt,
    Smith,
    Fletch,
    Craft,
    Herblore,
    Construct,
    Melee(Swing),
    /// A weapon special attack.
    Special(Spec),
    Ranged,
    Cast(Element),
    Teleport,
    Eat,
    Drink,
    Bury,
    Pray,
    PrayAltar,
    Pickup,
    Drop,
    Talk,
    Bank,
    Agility,
    Climb,
    /// Hand over hand up and over a rock ridge (a climbing shortcut).
    Clamber,
    /// Side-on along a ledge, back to the rock (a ledge shortcut).
    Sidle,
    /// Crouched, crawling through a crack (a squeeze shortcut).
    Squeeze,
    Board,
    Thieve,
    Farm,
    LayTrap,
    Dig,
    Runebind,
    Push,
    Loot,
    Read,
    Rub,
    Equip,
    Death,
}

impl Act {
    /// Seconds per cycle for looping actions; the length of one-shot actions.
    pub fn period(self) -> f32 {
        match self {
            Act::Chop | Act::Mine => 1.2,
            Act::Fish => 2.4,
            Act::Cook | Act::Smelt | Act::Smith | Act::Fletch | Act::Craft | Act::Herblore => 1.8,
            Act::Construct | Act::Farm | Act::Dig | Act::Runebind | Act::Read | Act::PrayAltar => {
                1.8
            }
            Act::Talk | Act::Bank => 1.8,
            Act::Firemake | Act::Agility | Act::Clamber | Act::Sidle | Act::Squeeze => 2.4,
            Act::Teleport => 1.8,
            Act::Death => 3.0,
            Act::Melee(_) | Act::Ranged | Act::Cast(_) => 0.9,
            Act::Special(_) => 1.2,
            Act::Push | Act::Equip => 0.9,
            _ => 1.2,
        }
    }

    /// Whether the motion repeats while the action is held (skilling) rather than
    /// playing once and settling into its end pose.
    pub fn loops(self) -> bool {
        matches!(
            self,
            Act::Chop
                | Act::Mine
                | Act::Fish
                | Act::Cook
                | Act::Smith
                | Act::Fletch
                | Act::Craft
                | Act::Herblore
                | Act::Construct
                | Act::Farm
                | Act::Dig
                | Act::Talk
                | Act::Bank
        )
    }

    /// Actions that carry the player from `ActionState::from` to where they stand: the
    /// renderer slides them along and the walk cycle stays off.
    pub fn carries_player(self) -> bool {
        matches!(
            self,
            Act::Agility | Act::Clamber | Act::Sidle | Act::Squeeze
        )
    }

    /// Actions that only need the arms, so the legs keep walking underneath them.
    fn upper_body(self) -> bool {
        matches!(
            self,
            Act::Eat
                | Act::Drink
                | Act::Cast(_)
                | Act::Ranged
                | Act::Melee(_)
                | Act::Pray
                | Act::Read
                | Act::Rub
                | Act::Equip
                | Act::Talk
        )
    }
}

/// What the player is doing, as far as the game logic is concerned. Lives in the
/// game state (so it works headless); the renderer reads it every frame.
#[derive(Clone, Debug, Default)]
pub struct ActionState {
    pub act: Act,
    pub target: Option<TilePos>,
    /// Where an action that moves the player started (log balance).
    pub from: Option<TilePos>,
    /// Bumped whenever an action (re)starts, so the animation clock restarts too.
    pub seq: u32,
    /// Game ticks left before the action ends and the player goes back to idle.
    pub hold: u8,
}

impl ActionState {
    /// Starts `act` afresh (a new swing, a new bite), lasting `ticks` game ticks.
    pub fn play(&mut self, act: Act, target: Option<TilePos>, ticks: u8) {
        self.act = act;
        self.target = target;
        self.from = None;
        self.seq = self.seq.wrapping_add(1);
        self.hold = ticks.max(1);
    }

    /// Keeps a repeating action going (chopping, fishing) without restarting its
    /// motion; starts it if the player was doing something else.
    pub fn keep(&mut self, act: Act, target: Option<TilePos>, ticks: u8) {
        if self.act == act && self.target == target && self.hold > 0 {
            self.hold = self.hold.max(ticks);
        } else {
            self.play(act, target, ticks);
        }
    }

    /// Called once per game tick.
    pub fn tick(&mut self) {
        if self.hold > 0 {
            self.hold -= 1;
            if self.hold == 0 {
                self.act = Act::None;
                self.target = None;
                self.from = None;
            }
        }
    }
}

/// The melee swing for a weapon (None = unarmed).
pub fn swing_for(weapon: Option<ItemId>) -> Swing {
    use ItemId as I;
    match weapon {
        None => Swing::Punch,
        Some(
            I::VenomfangDagger
            | I::KessasWarspear
            | I::BronzePickaxe
            | I::StarmetalPickaxe
            | I::Stake,
        ) => Swing::Stab,
        Some(I::VoidlashWhip) => Swing::Lash,
        Some(
            I::UlrichsFlail | I::MorvanesGreataxe | I::BronzeAxe | I::StarmetalAxe | I::Hammer,
        ) => Swing::Crush,
        Some(_) => Swing::Slash,
    }
}

/// The shape of a held weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponShape {
    Sword,
    Scimitar,
    Dagger,
    Greatsword,
    Spear,
    Whip,
    Flail,
    Greataxe,
    Axe,
    Pickaxe,
    Bow,
    Hammer,
    Club,
}

pub fn weapon_shape(id: ItemId) -> WeaponShape {
    use ItemId as I;
    match id {
        I::IronScimitar
        | I::SteelScimitar
        | I::CobaltScimitar
        | I::OrichalcumScimitar
        | I::StarmetalScimitar => WeaponShape::Scimitar,
        I::VenomfangDagger | I::Stake => WeaponShape::Dagger,
        I::WarlordGreatsword => WeaponShape::Greatsword,
        I::KessasWarspear => WeaponShape::Spear,
        I::VoidlashWhip => WeaponShape::Whip,
        I::UlrichsFlail => WeaponShape::Flail,
        I::MorvanesGreataxe => WeaponShape::Greataxe,
        I::BronzeAxe | I::StarmetalAxe => WeaponShape::Axe,
        I::BronzePickaxe | I::StarmetalPickaxe => WeaponShape::Pickaxe,
        I::Shortbow => WeaponShape::Bow,
        I::Hammer => WeaponShape::Hammer,
        _ => WeaponShape::Sword,
    }
}

/// How a character looks: clothes, skin and what they carry.
#[derive(Clone, Copy)]
pub struct Look {
    pub shirt: Color,
    pub legs: Color,
    pub skin: Color,
    /// None for the bald (and for skulls).
    pub hair: Option<Color>,
    pub weapon: Option<(WeaponShape, Color)>,
    pub shield: Option<Color>,
    pub scale: f32,
    /// The body shape the rig is dressed in.
    pub body: super::bodies::Body,
    /// Picks small per-character differences within a body (0 for none).
    pub variant: u8,
    /// Worn armour, cape and jewellery.
    pub gear: super::armour::Gear,
    /// Hair style, beard, boots and build (humans only).
    pub style: super::appearance::Style,
    /// The head colours of the axe and pickaxe swung when chopping and mining: the
    /// tool's own colour (bronze, starmetal), or None for a plain iron head.
    pub tools: ToolHeads,
}

/// The head colours of a character's gathering tools (see `Look::tools`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToolHeads {
    pub axe: Option<Color>,
    pub pickaxe: Option<Color>,
}

impl ToolHeads {
    /// Heads tinted by whichever axe and pickaxe are among `items`.
    pub fn of(items: impl IntoIterator<Item = ItemId>) -> Self {
        let mut t = Self::default();
        for id in items {
            match weapon_shape(id) {
                WeaponShape::Axe => t.axe = Some(crate::render::palette::item_color(id)),
                WeaponShape::Pickaxe => t.pickaxe = Some(crate::render::palette::item_color(id)),
                _ => {}
            }
        }
        t
    }
}

// ---------------------------------------------------------------------------
// Animation clock

/// A debug/tour override: when set, every animator reports this action time.
static FROZEN_T: AtomicU32 = AtomicU32::new(u32::MAX);

/// Freezes every animation clock at `t` seconds (None resumes). Used by the visual
/// tour to capture a chosen moment of an action.
pub fn freeze_time(t: Option<f32>) {
    FROZEN_T.store(t.map(f32::to_bits).unwrap_or(u32::MAX), Ordering::Relaxed);
}

fn frozen_time() -> Option<f32> {
    let bits = FROZEN_T.load(Ordering::Relaxed);
    (bits != u32::MAX).then(|| f32::from_bits(bits))
}

/// Per-character animation state kept by the renderer.
#[derive(Clone, Debug)]
pub struct Animator {
    seq: u32,
    /// Seconds since the current action started.
    pub t: f32,
    /// Facing angle (radians, 0 = +x world).
    pub yaw: f32,
    walk: f32,
    last_pos: Option<Vec3>,
    /// Smoothed ground speed in tiles per second.
    pub speed: f32,
    /// Seconds since the last hit landed on this character (large = none).
    pub flinch: f32,
    seen_tick: u64,
    seen_splats: usize,
    seen_surviving: usize,
    idle_seed: f32,
    /// Seconds since this character died (kept by the renderer for NPC corpses).
    pub dead_for: Option<f32>,
    /// Pose blending: the pose shown last frame, the one to blend from, and how
    /// long ago the blend started.
    shown: Option<Pose>,
    blend_from: Option<Pose>,
    blend_t: f32,
    last_act: Act,
    restarted: bool,
}

impl Animator {
    pub fn new(yaw: f32, seed: usize) -> Self {
        Self {
            seq: 0,
            t: 0.0,
            yaw,
            walk: 0.0,
            last_pos: None,
            speed: 0.0,
            flinch: 99.0,
            seen_tick: 0,
            seen_splats: 0,
            seen_surviving: 0,
            idle_seed: (seed % 97) as f32 * 0.37,
            dead_for: None,
            shown: None,
            blend_from: None,
            blend_t: 0.0,
            last_act: Act::None,
            restarted: false,
        }
    }

    /// Advances the clock. `seq` restarts it, `pos` is where the character is drawn,
    /// `face` is what it should turn towards (else it faces where it walks),
    /// `hits`/`tick` detect fresh hitsplats to trigger a flinch.
    pub fn update(
        &mut self,
        dt: f32,
        seq: u32,
        pos: Vec3,
        face: Option<Vec3>,
        hits: &[HitSplat],
        tick: u64,
    ) {
        if seq != self.seq {
            self.restarted = true;
            self.seq = seq;
            self.t = 0.0;
        } else {
            self.t += dt;
        }
        if let Some(t) = frozen_time() {
            self.t = t;
        }
        let delta = self.last_pos.map(|l| pos - l).unwrap_or(Vec3::ZERO);
        let step = vec2(delta.x, delta.z);
        let dist = step.length();
        // A jump of several tiles is a teleport, not a step.
        let dist = if dist > 2.5 { 0.0 } else { dist };
        self.last_pos = Some(pos);
        if dt > 0.0 {
            let inst = dist / dt;
            let k = (dt * 12.0).min(1.0);
            self.speed += (inst - self.speed) * k;
        }
        self.walk = (self.walk + dist * TAU / 1.5) % (TAU * 64.0);
        let desired = match face {
            Some(f) if vec2(f.x - pos.x, f.z - pos.z).length() > 0.05 => {
                Some((f.z - pos.z).atan2(f.x - pos.x))
            }
            _ if dist > 1e-4 => Some(step.y.atan2(step.x)),
            _ => None,
        };
        if let Some(d) = desired {
            let mut diff = (d - self.yaw) % TAU;
            if diff > PI {
                diff -= TAU;
            } else if diff < -PI {
                diff += TAU;
            }
            let turn = 11.0 * dt.max(0.0);
            self.yaw += diff.clamp(-turn, turn);
        }
        // Flinch when a hitsplat appears that wasn't there before.
        let expected = if tick != self.seen_tick {
            self.seen_surviving
        } else {
            self.seen_splats
        };
        if hits.len() > expected && hits.iter().any(|h| h.kind != crate::types::SplatKind::Heal) {
            self.flinch = 0.0;
        } else {
            self.flinch += dt;
        }
        self.seen_tick = tick;
        self.seen_splats = hits.len();
        self.seen_surviving = hits.iter().filter(|h| h.ticks_remaining > 1).count();
    }

    /// Eases from the previous pose into `target` whenever the action changes, so
    /// starting or stopping an action never snaps.
    pub fn settle(&mut self, act: Act, target: Pose, dt: f32) -> Pose {
        if act != self.last_act || self.restarted {
            self.blend_from = self.shown;
            self.blend_t = 0.0;
            self.last_act = act;
            self.restarted = false;
        }
        self.blend_t += dt;
        let k = smooth(self.blend_t / 0.18);
        let pose = match self.blend_from {
            Some(from) if k < 1.0 => Pose::lerp(&from, &target, k),
            _ => target,
        };
        self.shown = Some(pose);
        pose
    }

    pub fn moving(&self) -> bool {
        self.speed > 0.35
    }

    pub fn running(&self) -> bool {
        self.speed > 2.6
    }
}

// ---------------------------------------------------------------------------
// Poses

#[derive(Clone, Copy, Default, Debug)]
pub struct Arm {
    /// Swing forward (+) / back (-) at the shoulder.
    pub pitch: f32,
    /// Raise out to the side (+) / across the body (-).
    pub roll: f32,
    /// Forearm bend (+ = forward).
    pub elbow: f32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Leg {
    pub hip: f32,
    pub knee: f32,
}

/// Something held in a hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    None,
    /// The equipped weapon (or nothing when unarmed).
    Weapon,
    Axe,
    Pickaxe,
    Net,
    Pan,
    Tinderbox,
    Hammer,
    Tongs,
    Knife,
    Needle,
    Vial,
    Herb,
    Food,
    Bone,
    Bow,
    Arrow,
    Spade,
    Trowel,
    Scroll,
    Lamp,
    Ore,
    Log,
    Leather,
    Trap,
    Coin,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub y: f32,
    pub x: f32,
    pub lean: f32,
    pub twist: f32,
    pub sway: f32,
    pub fall: f32,
    pub head: f32,
    pub head_turn: f32,
    pub r: Arm,
    pub l: Arm,
    pub rl: Leg,
    pub ll: Leg,
    pub r_held: Held,
    pub l_held: Held,
    pub r_grip: f32,
    pub l_grip: f32,
    pub shield: bool,
    /// Bow string pulled back to the right hand.
    pub drawn: bool,
    pub alpha: f32,
    pub flash: f32,
}

impl Pose {
    fn rest(armed: bool) -> Self {
        let r = if armed {
            Arm {
                pitch: 0.15,
                roll: 0.1,
                elbow: 0.85,
            }
        } else {
            Arm {
                pitch: 0.05,
                roll: 0.08,
                elbow: 0.15,
            }
        };
        Self {
            y: 0.0,
            x: 0.0,
            lean: 0.0,
            twist: 0.0,
            sway: 0.0,
            fall: 0.0,
            head: 0.0,
            head_turn: 0.0,
            r,
            l: Arm {
                pitch: 0.05,
                roll: 0.08,
                elbow: 0.2,
            },
            rl: Leg::default(),
            ll: Leg::default(),
            r_held: Held::Weapon,
            l_held: Held::None,
            r_grip: 0.9,
            l_grip: 0.0,
            shield: true,
            drawn: false,
            alpha: 1.0,
            flash: 0.0,
        }
    }

    /// Both hands on a two-handed tool held in the right hand.
    fn both_hands(&mut self) {
        self.l = Arm {
            pitch: self.r.pitch - 0.1,
            roll: -0.25,
            elbow: self.r.elbow + 0.15,
        };
        self.r.roll = -0.2;
        self.shield = false;
    }

    /// Bends both knees, lowering the hips by `drop` with the feet planted.
    fn crouch(&mut self, drop: f32) {
        let a = ((LEG_LEN - drop) / LEG_LEN).clamp(0.0, 1.0).acos();
        self.rl = Leg {
            hip: a,
            knee: -2.0 * a,
        };
        self.ll = Leg {
            hip: a,
            knee: -2.0 * a,
        };
        self.y -= drop;
    }

    /// Down on the left knee (k = 0..1 blends in).
    fn kneel(&mut self, k: f32) {
        self.y -= 0.28 * k;
        self.ll = Leg {
            hip: -0.1 * k,
            knee: -1.5 * k,
        };
        self.rl = Leg {
            hip: 1.35 * k,
            knee: -1.35 * k,
        };
    }

    /// Walking (or running) legs at stride phase `w`, faded in by `k` (0..1).
    fn walk_legs(&mut self, w: f32, run: bool, k: f32) {
        let amp = if run { 0.75 } else { 0.45 } * k;
        let s = w.sin();
        let knee = |ph: f32| -k * (0.12 + if run { 1.1 } else { 0.55 } * (ph + 1.3).sin().max(0.0));
        self.rl = Leg {
            hip: amp * s,
            knee: knee(w),
        };
        self.ll = Leg {
            hip: -amp * s,
            knee: knee(w + PI),
        };
        self.y += k * (if run { 0.05 } else { 0.025 } * (2.0 * w).cos() - 0.02);
    }

    /// Blends every joint from `a` towards `b` (props and flags come from `b`).
    fn lerp(a: &Pose, b: &Pose, k: f32) -> Pose {
        let f = |x: f32, y: f32| lerp(x, y, k);
        let arm = |x: Arm, y: Arm| Arm {
            pitch: f(x.pitch, y.pitch),
            roll: f(x.roll, y.roll),
            elbow: f(x.elbow, y.elbow),
        };
        let leg = |x: Leg, y: Leg| Leg {
            hip: f(x.hip, y.hip),
            knee: f(x.knee, y.knee),
        };
        Pose {
            y: f(a.y, b.y),
            x: f(a.x, b.x),
            lean: f(a.lean, b.lean),
            twist: f(a.twist, b.twist),
            sway: f(a.sway, b.sway),
            fall: f(a.fall, b.fall),
            head: f(a.head, b.head),
            head_turn: f(a.head_turn, b.head_turn),
            r: arm(a.r, b.r),
            l: arm(a.l, b.l),
            rl: leg(a.rl, b.rl),
            ll: leg(a.ll, b.ll),
            r_grip: f(a.r_grip, b.r_grip),
            l_grip: f(a.l_grip, b.l_grip),
            alpha: f(a.alpha, b.alpha),
            ..*b
        }
    }
}

const LEG_LEN: f32 = 0.70;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 → 1 → 0 over `t` in 0..len (a smooth bump).
fn bump(t: f32, len: f32) -> f32 {
    (PI * (t / len).clamp(0.0, 1.0)).sin()
}

/// The pose for `act` at `t` seconds. `anim` supplies the walk cycle and flinch.
pub fn pose(act: Act, t: f32, anim: &Animator, armed: bool) -> Pose {
    let mut p = Pose::rest(armed);
    let moving = anim.moving();
    let breathe = (t * 1.9 + anim.idle_seed).sin();
    let period = act.period();
    let ph = if act.loops() {
        (t / period).fract()
    } else {
        (t / period).min(1.0)
    };

    let body_act = if moving && !act.upper_body() && !act.carries_player() && act != Act::Death {
        Act::None
    } else {
        act
    };
    match body_act {
        Act::None => {
            // Idle breathing.
            p.y += 0.008 * breathe;
            p.lean += 0.015 * breathe;
            p.r.pitch += 0.03 * breathe;
            p.l.pitch += 0.03 * breathe;
            p.head += 0.03 * (t * 0.7 + anim.idle_seed).sin();
        }
        Act::Chop => {
            // Wind up over the shoulder, then a fast chop into the trunk.
            let (pitch, lean, twist) = if ph < 0.5 {
                let k = smooth(ph / 0.5);
                (lerp(1.0, 2.75, k), lerp(0.12, -0.12, k), lerp(0.0, 0.35, k))
            } else if ph < 0.62 {
                let k = smooth((ph - 0.5) / 0.12);
                (
                    lerp(2.75, 1.05, k),
                    lerp(-0.12, 0.18, k),
                    lerp(0.35, -0.15, k),
                )
            } else {
                let k = smooth((ph - 0.62) / 0.38);
                (lerp(1.05, 1.0, k), lerp(0.18, 0.12, k), lerp(-0.15, 0.0, k))
            };
            p.r = Arm {
                pitch,
                roll: -0.15,
                elbow: 0.35,
            };
            p.r_held = Held::Axe;
            p.r_grip = 0.25;
            p.both_hands();
            p.lean = lean;
            p.twist = twist;
            p.rl.hip = 0.25;
            p.rl.knee = -0.25;
            p.ll.hip = -0.2;
        }
        Act::Mine => {
            let (pitch, lean) = if ph < 0.48 {
                let k = smooth(ph / 0.48);
                (lerp(0.8, 2.9, k), lerp(0.3, -0.1, k))
            } else if ph < 0.6 {
                let k = smooth((ph - 0.48) / 0.12);
                (lerp(2.9, 0.75, k), lerp(-0.1, 0.45, k))
            } else {
                let k = smooth((ph - 0.6) / 0.4);
                (lerp(0.75, 0.8, k), lerp(0.45, 0.3, k))
            };
            p.r = Arm {
                pitch,
                roll: -0.15,
                elbow: 0.25,
            };
            p.r_held = Held::Pickaxe;
            p.r_grip = 0.2;
            p.both_hands();
            p.lean = lean;
            p.crouch(0.08);
            p.rl.hip += 0.25;
            p.ll.hip -= 0.15;
        }
        Act::Fish => {
            // Lift the net, sweep it down into the water, hold, haul it out.
            let (pitch, lean) = if ph < 0.3 {
                let k = smooth(ph / 0.3);
                (lerp(0.7, 1.7, k), lerp(0.25, 0.0, k))
            } else if ph < 0.45 {
                let k = smooth((ph - 0.3) / 0.15);
                (lerp(1.7, 0.55, k), lerp(0.0, 0.5, k))
            } else if ph < 0.85 {
                let k = (ph - 0.45) / 0.4;
                (0.55 + 0.06 * (k * TAU * 2.0).sin(), 0.5)
            } else {
                let k = smooth((ph - 0.85) / 0.15);
                (lerp(0.55, 0.7, k), lerp(0.5, 0.25, k))
            };
            p.r = Arm {
                pitch,
                roll: -0.15,
                elbow: 0.2,
            };
            p.r_held = Held::Net;
            p.r_grip = 0.1;
            p.both_hands();
            p.lean = lean;
            p.crouch(0.1);
            p.head = 0.25;
        }
        Act::Cook => {
            // Hold the pan over the heat and give it a shake now and then.
            let shake = (t * 14.0).sin() * 0.06 * bump((ph - 0.3).max(0.0), 0.4);
            p.r = Arm {
                pitch: 1.05 + shake,
                roll: -0.05,
                elbow: 0.35,
            };
            p.r_held = Held::Pan;
            p.r_grip = 1.45;
            p.l = Arm {
                pitch: 0.4,
                roll: 0.15,
                elbow: 0.6,
            };
            p.shield = false;
            p.lean = 0.22;
            p.crouch(0.12);
            p.head = 0.35;
        }
        Act::Firemake => {
            let k = smooth(t / 0.35);
            p.kneel(k);
            p.lean = 0.35 * k;
            p.head = 0.4 * k;
            let strike = if t > 0.35 && t < 1.5 {
                (t * 22.0).sin() * 0.12
            } else {
                0.0
            };
            p.r = Arm {
                pitch: lerp(0.1, 0.75, k) + strike,
                roll: -0.35 * k,
                elbow: 0.7 * k,
            };
            p.l = Arm {
                pitch: lerp(0.1, 0.65, k),
                roll: -0.3 * k,
                elbow: 0.8 * k,
            };
            p.r_held = Held::Tinderbox;
            p.r_grip = 0.0;
            p.shield = false;
            if t > 1.6 {
                // Sit back and watch it catch.
                let b = smooth((t - 1.6) / 0.5);
                p.r.pitch = lerp(p.r.pitch, 0.3, b);
                p.l.pitch = lerp(p.l.pitch, 0.3, b);
                p.lean = lerp(p.lean, 0.1, b);
            }
        }
        Act::Smelt => {
            // Feed the ore into the furnace mouth, then step back from the heat.
            let push = bump(t, 1.1);
            p.r = Arm {
                pitch: 1.0 + 0.45 * push,
                roll: -0.25,
                elbow: 0.7 - 0.5 * push,
            };
            p.l = Arm {
                pitch: 1.0 + 0.45 * push,
                roll: -0.25,
                elbow: 0.7 - 0.5 * push,
            };
            p.r_held = if t < 0.8 { Held::Ore } else { Held::None };
            p.r_grip = 0.0;
            p.shield = false;
            p.x = 0.12 * push;
            p.lean = 0.15 + 0.15 * push;
            p.head = -0.1 * bump((t - 1.0).max(0.0), 0.8);
        }
        Act::Smith => {
            // Hammer on the anvil three times per cycle, holding the bar in tongs.
            let sub = (ph * 3.0).fract();
            let pitch = if sub < 0.55 {
                lerp(1.0, 2.3, smooth(sub / 0.55))
            } else {
                lerp(2.3, 1.0, smooth((sub - 0.55) / 0.12))
            };
            p.r = Arm {
                pitch,
                roll: -0.1,
                elbow: 0.6,
            };
            p.r_held = Held::Hammer;
            p.r_grip = 1.2;
            p.l = Arm {
                pitch: 0.9,
                roll: -0.2,
                elbow: 0.5,
            };
            p.l_held = Held::Tongs;
            p.l_grip = 1.4;
            p.shield = false;
            p.lean = 0.25;
            p.head = 0.35;
        }
        Act::Fletch | Act::Craft => {
            // Work an item held in the left hand: whittle strokes or stitches.
            let stroke = if act == Act::Fletch {
                (t * 9.0).sin()
            } else {
                (t * 6.0).sin().max(-0.2)
            };
            p.l = Arm {
                pitch: 0.55,
                roll: -0.25,
                elbow: 1.05,
            };
            p.l_held = if act == Act::Fletch {
                Held::Log
            } else {
                Held::Leather
            };
            p.l_grip = 1.5;
            p.r = Arm {
                pitch: 0.5 + 0.12 * stroke,
                roll: -0.35,
                elbow: 1.15 - 0.2 * stroke,
            };
            p.r_held = if act == Act::Fletch {
                Held::Knife
            } else {
                Held::Needle
            };
            p.r_grip = 1.3;
            p.shield = false;
            p.head = 0.45;
            p.lean = 0.1;
        }
        Act::Herblore => {
            // Drop the herb into the vial and swirl it.
            p.l = Arm {
                pitch: 0.7,
                roll: -0.25,
                elbow: 0.9,
            };
            p.l_held = Held::Vial;
            p.l_grip = 0.0;
            let swirl = (t * 7.0).sin();
            p.r = Arm {
                pitch: 0.75 + 0.1 * swirl,
                roll: -0.3,
                elbow: 1.0 + 0.1 * (t * 7.0).cos(),
            };
            p.r_held = if ph < 0.5 { Held::Herb } else { Held::None };
            p.r_grip = 0.5;
            p.shield = false;
            p.head = 0.4;
        }
        Act::Construct => {
            p.kneel(1.0);
            p.lean = 0.45;
            p.head = 0.3;
            let sub = (ph * 3.0).fract();
            let pitch = if sub < 0.6 {
                lerp(0.6, 1.7, smooth(sub / 0.6))
            } else {
                lerp(1.7, 0.6, smooth((sub - 0.6) / 0.12))
            };
            p.r = Arm {
                pitch,
                roll: -0.1,
                elbow: 0.5,
            };
            p.r_held = Held::Hammer;
            p.r_grip = 1.3;
            p.l = Arm {
                pitch: 0.55,
                roll: -0.25,
                elbow: 0.3,
            };
            p.shield = false;
        }
        Act::Melee(swing) => melee_pose(&mut p, swing, t, armed),
        Act::Special(spec) => special_pose(&mut p, spec, t, armed),
        Act::Ranged => {
            // Side-on stance, bow arm out, draw to the cheek, loose.
            p.twist = 0.55;
            p.head_turn = -0.5;
            p.l = Arm {
                pitch: PI / 2.0,
                roll: -0.1,
                elbow: 0.0,
            };
            p.l_held = Held::Bow;
            p.l_grip = 0.0;
            p.shield = false;
            let draw = smooth(t / 0.4);
            let loosed = t > 0.45;
            p.r = if !loosed {
                Arm {
                    pitch: lerp(1.2, 1.55, draw),
                    roll: 0.05,
                    elbow: lerp(0.3, 2.6, draw),
                }
            } else {
                let k = smooth((t - 0.45) / 0.3);
                Arm {
                    pitch: lerp(1.55, 1.3, k),
                    roll: lerp(0.05, 0.4, k),
                    elbow: lerp(2.7, 1.8, k),
                }
            };
            p.r_held = if loosed { Held::None } else { Held::Arrow };
            p.r_grip = 1.57;
            p.drawn = !loosed && t > 0.05;
            p.rl.hip = 0.2;
            p.ll.hip = -0.2;
        }
        Act::Cast(_) => {
            // Gather the spell, then thrust the palm at the target.
            let (pitch, elbow) = if t < 0.35 {
                let k = smooth(t / 0.35);
                (lerp(0.2, 2.3, k), lerp(0.3, 1.2, k))
            } else if t < 0.5 {
                let k = smooth((t - 0.35) / 0.15);
                (lerp(2.3, 1.55, k), lerp(1.2, 0.0, k))
            } else {
                let k = smooth((t - 0.5) / 0.4);
                (lerp(1.55, 0.3, k), lerp(0.0, 0.3, k))
            };
            p.r = Arm {
                pitch,
                roll: 0.0,
                elbow,
            };
            p.r_held = Held::None;
            p.l = Arm {
                pitch: 0.6 * bump(t, 0.9),
                roll: 0.35,
                elbow: 0.5,
            };
            p.lean = -0.08 * bump(t, 0.4) + 0.1 * bump((t - 0.35).max(0.0), 0.3);
            p.x = 0.06 * bump((t - 0.35).max(0.0), 0.3);
        }
        Act::Teleport => {
            let k = bump(t, period);
            p.r = Arm {
                pitch: 2.6 * k + 0.05,
                roll: 0.45 * k,
                elbow: 0.2,
            };
            p.l = Arm {
                pitch: 2.6 * k + 0.05,
                roll: 0.45 * k,
                elbow: 0.2,
            };
            p.r_held = Held::None;
            p.head = -0.35 * k;
            p.y += 0.12 * k;
            p.alpha = smooth(t / 0.9).max(0.15);
        }
        Act::Eat | Act::Drink => {
            // Raise it to the mouth, bite/sip twice, lower it.
            let up = smooth(t / 0.3) * (1.0 - smooth((t - 0.95) / 0.25));
            let chew = if t > 0.3 && t < 0.95 {
                (t * 16.0).sin() * 0.06
            } else {
                0.0
            };
            p.r = Arm {
                pitch: lerp(0.1, 1.2, up) + chew,
                roll: -0.45 * up,
                elbow: lerp(0.2, 2.25, up),
            };
            p.r_held = if act == Act::Eat {
                Held::Food
            } else {
                Held::Vial
            };
            p.r_grip = if act == Act::Eat { 1.2 } else { 0.0 };
            p.head = if act == Act::Drink {
                -0.4 * up
            } else {
                0.1 * up + chew
            };
        }
        Act::Bury => {
            let k = bump(t, period);
            p.kneel(smooth(t / 0.25) * (1.0 - smooth((t - 0.95) / 0.25)));
            p.lean = 0.55 * k;
            p.head = 0.3 * k;
            p.r = Arm {
                pitch: 0.95 * k,
                roll: -0.1,
                elbow: 0.1,
            };
            p.r_held = if t < 0.7 { Held::Bone } else { Held::None };
            p.r_grip = 1.4;
        }
        Act::Pray | Act::PrayAltar => {
            let k = smooth(t / 0.3);
            if act == Act::PrayAltar {
                p.kneel(k);
                p.lean = 0.1 * k;
            }
            p.r = Arm {
                pitch: 0.75 * k,
                roll: -0.55 * k,
                elbow: 1.55 * k,
            };
            p.l = Arm {
                pitch: 0.75 * k,
                roll: -0.55 * k,
                elbow: 1.55 * k,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.head = 0.35 * k;
        }
        Act::Pickup | Act::Drop | Act::LayTrap => {
            let len = if act == Act::LayTrap { period } else { 0.9 };
            let k = bump(t, len);
            p.crouch(0.32 * k);
            p.lean = 0.6 * k;
            p.head = 0.25 * k;
            p.r = Arm {
                pitch: 0.35 * k + 0.05,
                roll: -0.1,
                elbow: 0.1,
            };
            p.r_held = match act {
                Act::Pickup if t > len * 0.5 => Held::Coin,
                Act::Drop if t < len * 0.5 => Held::Coin,
                Act::LayTrap if t < len * 0.55 => Held::Trap,
                _ => Held::None,
            };
            p.r_grip = 1.5;
            if act == Act::LayTrap {
                p.l = p.r;
                p.l.roll = -0.2;
                p.shield = false;
            }
        }
        Act::Talk => {
            let gesture = (t * 3.2).sin();
            p.r = Arm {
                pitch: 0.45 + 0.15 * gesture,
                roll: 0.15,
                elbow: 1.1 + 0.2 * gesture,
            };
            p.r_held = Held::None;
            p.head = 0.06 * (t * 5.0).sin();
        }
        Act::Bank => {
            let reach = bump(ph, 0.6);
            p.r = Arm {
                pitch: 0.4 + 0.9 * reach,
                roll: -0.1,
                elbow: 0.7 - 0.4 * reach,
            };
            p.r_held = if ph < 0.3 { Held::Coin } else { Held::None };
            p.r_grip = 1.5;
            p.head = 0.15;
        }
        Act::Agility => {
            // Arms out for balance, careful steps, wobbling.
            p.walk_legs(t * 5.0, false, 1.0);
            p.r = Arm {
                pitch: 0.1,
                roll: 1.35 + 0.15 * (t * 4.0).sin(),
                elbow: 0.15,
            };
            p.l = Arm {
                pitch: 0.1,
                roll: 1.35 - 0.15 * (t * 4.0).sin(),
                elbow: 0.15,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.sway = 0.1 * (t * 4.0).sin();
            p.head = 0.25;
        }
        Act::Clamber => {
            // Reaching up for holds one hand at a time, knees high, leaning into the rock.
            let c = (t * 4.0).sin();
            p.r = Arm {
                pitch: 2.3 + 0.45 * c,
                roll: 0.2,
                elbow: 0.5 - 0.3 * c,
            };
            p.l = Arm {
                pitch: 2.3 - 0.45 * c,
                roll: 0.2,
                elbow: 0.5 + 0.3 * c,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.rl = Leg {
                hip: 0.7 + 0.5 * c,
                knee: -1.1 - 0.4 * c,
            };
            p.ll = Leg {
                hip: 0.7 - 0.5 * c,
                knee: -1.1 + 0.4 * c,
            };
            p.lean = 0.35;
            p.head = -0.35;
        }
        Act::Sidle => {
            // Arms spread flat against the rock behind, small side steps.
            let c = (t * 5.0).sin();
            p.r = Arm {
                pitch: -0.25,
                roll: 1.2,
                elbow: 0.1,
            };
            p.l = Arm {
                pitch: -0.25,
                roll: 1.2,
                elbow: 0.1,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.rl = Leg {
                hip: 0.1 + 0.15 * c.max(0.0),
                knee: -0.25 * c.max(0.0),
            };
            p.ll = Leg {
                hip: 0.1 + 0.15 * (-c).max(0.0),
                knee: -0.25 * (-c).max(0.0),
            };
            p.sway = 0.12 * c;
            p.lean = -0.12;
            p.head_turn = 0.9;
        }
        Act::Squeeze => {
            // Low and turned side-on, shuffling through, arms tucked in front.
            let c = (t * 6.0).sin();
            p.crouch(0.32);
            p.r = Arm {
                pitch: 1.0 + 0.2 * c,
                roll: 0.1,
                elbow: 1.4,
            };
            p.l = Arm {
                pitch: 1.0 - 0.2 * c,
                roll: 0.1,
                elbow: 1.4,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.lean = 0.5;
            p.twist = 0.9;
            p.head = 0.2;
        }
        Act::Climb => {
            let c = (t * 7.0).sin();
            p.r = Arm {
                pitch: 2.6 + 0.35 * c,
                roll: 0.15,
                elbow: 0.4,
            };
            p.l = Arm {
                pitch: 2.6 - 0.35 * c,
                roll: 0.15,
                elbow: 0.4,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.rl = Leg {
                hip: 0.5 + 0.4 * c,
                knee: -0.9 - 0.5 * c,
            };
            p.ll = Leg {
                hip: 0.5 - 0.4 * c,
                knee: -0.9 + 0.5 * c,
            };
            p.head = -0.3;
            p.alpha = smooth(t / 0.4).max(0.2);
            p.y += 0.25 * (1.0 - smooth(t / period));
        }
        Act::Board => {
            // A little hop on board, arms swinging up.
            let hop = bump(t - 0.15, 0.55).max(0.0);
            if t < 0.2 {
                p.crouch(0.18 * bump(t, 0.4));
            }
            p.y += 0.35 * hop;
            p.r = Arm {
                pitch: 0.9 * hop,
                roll: 0.4 * hop,
                elbow: 0.3,
            };
            p.l = Arm {
                pitch: 0.9 * hop,
                roll: 0.4 * hop,
                elbow: 0.3,
            };
            p.rl = Leg {
                hip: 0.5 * hop,
                knee: -0.9 * hop,
            };
            p.ll = Leg {
                hip: 0.2 * hop,
                knee: -0.6 * hop,
            };
            p.alpha = smooth(t / 0.3).max(0.3);
        }
        Act::Thieve => {
            // Glance around, snatch, tuck it away.
            p.crouch(0.12);
            p.lean = 0.15;
            p.head_turn = if t < 0.35 {
                0.6 * bump(t, 0.35)
            } else {
                -0.4 * bump(t - 0.7, 0.5).max(0.0)
            };
            let grab = bump((t - 0.2).max(0.0), 0.55);
            p.r = Arm {
                pitch: 0.3 + 1.2 * grab,
                roll: -0.1,
                elbow: 0.9 - 0.7 * grab,
            };
            p.r_held = if t > 0.48 { Held::Coin } else { Held::None };
            p.r_grip = 1.5;
            if t > 0.75 {
                p.r = Arm {
                    pitch: -0.15,
                    roll: 0.1,
                    elbow: 1.2,
                };
            }
        }
        Act::Farm => {
            p.kneel(1.0);
            p.lean = 0.5;
            p.head = 0.35;
            let dig = (t * 8.0).sin();
            p.r = Arm {
                pitch: 0.75 + 0.15 * dig,
                roll: -0.15,
                elbow: 0.3 + 0.2 * dig,
            };
            p.r_held = Held::Trowel;
            p.r_grip = 0.6;
            p.l = Arm {
                pitch: 0.7,
                roll: -0.05,
                elbow: 0.2,
            };
            p.shield = false;
        }
        Act::Dig => {
            // Stamp the spade in, lever the earth up.
            let k = if ph < 0.45 {
                smooth(ph / 0.45)
            } else {
                1.0 - smooth((ph - 0.45) / 0.55)
            };
            p.r = Arm {
                pitch: lerp(1.0, 0.55, k),
                roll: -0.2,
                elbow: lerp(0.7, 0.4, k),
            };
            p.r_held = Held::Spade;
            p.r_grip = 0.0;
            p.both_hands();
            p.lean = lerp(0.1, 0.45, k);
            p.rl = Leg {
                hip: 0.6 * (1.0 - k),
                knee: -0.8 * (1.0 - k),
            };
        }
        Act::Runebind => {
            let k = smooth(t / 0.4);
            let pulse = 0.08 * (t * 9.0).sin();
            p.r = Arm {
                pitch: 1.9 * k + pulse,
                roll: 0.15,
                elbow: 0.15,
            };
            p.l = Arm {
                pitch: 1.9 * k - pulse,
                roll: 0.15,
                elbow: 0.15,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.head = -0.2 * k;
            p.lean = -0.05 * k;
        }
        Act::Push => {
            let k = bump(t, period);
            p.r = Arm {
                pitch: 1.45 * k + 0.05,
                roll: -0.05,
                elbow: 0.8 * (1.0 - k) + 0.1,
            };
            p.r_held = Held::None;
            p.x = 0.12 * k;
            p.lean = 0.2 * k;
            p.rl.hip = -0.3 * k;
            p.ll.hip = 0.3 * k;
        }
        Act::Loot => {
            p.crouch(0.25 * smooth(t / 0.3));
            p.lean = 0.35;
            let lift = smooth((t - 0.3) / 0.5);
            p.r = Arm {
                pitch: 0.8 + 0.6 * lift,
                roll: -0.15,
                elbow: 0.3,
            };
            p.l = p.r;
            p.r_held = Held::None;
            p.shield = false;
            p.head = 0.2;
        }
        Act::Read => {
            p.r = Arm {
                pitch: 0.55,
                roll: -0.35,
                elbow: 1.5,
            };
            p.l = Arm {
                pitch: 0.55,
                roll: -0.35,
                elbow: 1.5,
            };
            p.r_held = Held::Scroll;
            p.r_grip = 1.57;
            p.shield = false;
            p.head = 0.35 + 0.05 * (t * 1.3).sin();
        }
        Act::Rub => {
            let rub = (t * 14.0).sin();
            p.l = Arm {
                pitch: 0.6,
                roll: -0.35,
                elbow: 1.2,
            };
            p.l_held = Held::Lamp;
            p.l_grip = 1.57;
            p.r = Arm {
                pitch: 0.65 + 0.08 * rub,
                roll: -0.45,
                elbow: 1.25,
            };
            p.r_held = Held::None;
            p.shield = false;
            p.head = 0.3;
        }
        Act::Equip => {
            let k = bump(t, period);
            p.r = Arm {
                pitch: 0.5 * k + 0.1,
                roll: -0.6 * k,
                elbow: 1.6 * k + 0.2,
            };
            p.l = Arm {
                pitch: 0.4 * k + 0.05,
                roll: -0.4 * k,
                elbow: 1.3 * k + 0.2,
            };
            p.head = 0.25 * k;
        }
        Act::Death => {
            // Stagger, buckle, fall backwards, fade away.
            let k = smooth(t / 0.9);
            p.crouch(0.2 * bump(t, 0.6));
            p.fall = 1.5 * smooth((t - 0.25) / 0.7);
            p.r = Arm {
                pitch: 0.3 + 1.6 * k,
                roll: 0.5 * k,
                elbow: 0.4,
            };
            p.l = Arm {
                pitch: 0.3 + 1.6 * k,
                roll: 0.5 * k,
                elbow: 0.4,
            };
            p.head = -0.4 * k;
            p.y -= 0.12 * k;
            p.alpha = 1.0 - smooth((t - 1.6) / 1.0);
        }
    }

    if moving && !body_act.carries_player() && body_act != Act::Death {
        // Walking or running legs (and arm swing when the arms are free).
        let run = anim.running();
        p.walk_legs(anim.walk, run, (anim.speed / 1.5).clamp(0.0, 1.0));
        if body_act == Act::None {
            let amp = if run { 0.7 } else { 0.4 };
            let s = anim.walk.sin();
            p.r.pitch = p.r.pitch * 0.5 - amp * s;
            p.l.pitch = 0.05 + amp * s;
            if run {
                p.r.elbow = p.r.elbow.max(1.3);
                p.l.elbow = 1.3;
                p.lean = 0.25;
            } else {
                p.l.elbow = 0.3;
            }
        }
    }

    // A fresh hit: rock back, with a faint red tint (the splat and bar carry the damage).
    if anim.flinch < 0.35 && act != Act::Death {
        let k = 1.0 - anim.flinch / 0.35;
        p.lean -= 0.22 * k;
        p.x -= 0.08 * k;
        p.head -= 0.25 * k;
        p.l.pitch += 0.4 * k;
        p.flash = 0.15 * k;
    }
    p
}

/// A special attack: the weapon's own swing, wrapped in a bigger body move.
fn special_pose(p: &mut Pose, spec: Spec, t: f32, armed: bool) {
    match spec {
        Spec::TwinFang => {
            // Two stabs in the time of one, from a low crouch.
            melee_pose(p, Swing::Stab, (t * 2.0) % 0.6, armed);
            p.y -= 0.12 * bump(t, 1.2);
            p.lean += 0.25 * bump(t, 1.2);
            p.l = Arm {
                pitch: 1.2,
                roll: -0.2,
                elbow: 0.6,
            };
        }
        Spec::Lash => {
            // A full turn on the spot, then the crack.
            melee_pose(p, Swing::Lash, (t - 0.35).max(0.0), armed);
            p.twist += TAU * smooth(t / 0.45);
        }
        Spec::Earthsplitter => {
            // Up into the air with the blade overhead, down into a slam.
            let air = bump(t, 0.55);
            p.y += 0.35 * air;
            p.rl.hip = -0.5 * air;
            p.ll.hip = -0.5 * air;
            p.rl.knee = 1.0 * air;
            p.ll.knee = 1.0 * air;
            let pitch = if t < 0.3 {
                lerp(0.2, 3.0, smooth(t / 0.3))
            } else {
                lerp(3.0, 0.9, smooth((t - 0.35) / 0.2))
            };
            p.r = Arm {
                pitch,
                roll: 0.0,
                elbow: 0.1,
            };
            p.l = Arm {
                pitch,
                roll: 0.25,
                elbow: 0.3,
            };
            p.r_grip = 1.4;
            p.lean = 0.35 * smooth((t - 0.4) / 0.2) * (1.0 - smooth((t - 0.8) / 0.3));
            p.shield = false;
        }
        Spec::Rend => {
            // A long lunge into a wide cut.
            melee_pose(p, Swing::Slash, t, armed);
            let lunge = bump(t, 0.8);
            p.x += 0.3 * lunge;
            p.lean += 0.3 * lunge;
            p.rl.hip = -0.6 * lunge;
            p.rl.knee = 0.7 * lunge;
            p.ll.hip = 0.4 * lunge;
        }
    }
}

fn melee_pose(p: &mut Pose, swing: Swing, t: f32, armed: bool) {
    let guard = smooth((t - 0.55) / 0.3);
    match swing {
        Swing::Slash => {
            // Draw the blade across the chest, then sweep it out wide.
            let (pitch, roll, twist) = if t < 0.25 {
                let k = smooth(t / 0.25);
                (lerp(0.6, 1.7, k), lerp(0.1, -0.9, k), lerp(0.0, -0.5, k))
            } else if t < 0.4 {
                let k = smooth((t - 0.25) / 0.15);
                (lerp(1.7, 1.25, k), lerp(-0.9, 0.9, k), lerp(-0.5, 0.45, k))
            } else {
                (1.25, 0.9, 0.45)
            };
            p.r = Arm {
                pitch,
                roll,
                elbow: 0.25,
            };
            p.r_grip = 1.2;
            p.twist = twist;
            p.x = 0.08 * bump(t - 0.2, 0.35).max(0.0);
        }
        Swing::Stab | Swing::Punch => {
            let (pitch, elbow) = if t < 0.25 {
                let k = smooth(t / 0.25);
                (lerp(0.5, 0.35, k), lerp(0.9, 1.8, k))
            } else if t < 0.37 {
                let k = smooth((t - 0.25) / 0.12);
                (lerp(0.35, 1.5, k), lerp(1.8, 0.0, k))
            } else {
                (1.5, 0.0)
            };
            p.r = Arm {
                pitch,
                roll: -0.15,
                elbow,
            };
            p.r_grip = if armed { 1.5 } else { 0.0 };
            p.twist = if t < 0.25 {
                0.3 * smooth(t / 0.25)
            } else {
                0.3 - 0.6 * smooth((t - 0.25) / 0.12)
            };
            p.x = 0.14 * bump(t - 0.22, 0.4).max(0.0);
            p.rl.hip = 0.3 * bump(t - 0.2, 0.5).max(0.0);
            p.ll.hip = -0.25 * bump(t - 0.2, 0.5).max(0.0);
        }
        Swing::Crush | Swing::Lash => {
            // Overhead, then down hard (the whip snaps from the elbow).
            let (pitch, elbow, lean) = if t < 0.28 {
                let k = smooth(t / 0.28);
                (
                    lerp(0.6, 2.9, k),
                    lerp(0.6, if swing == Swing::Lash { 1.6 } else { 0.5 }, k),
                    lerp(0.0, -0.15, k),
                )
            } else if t < 0.4 {
                let k = smooth((t - 0.28) / 0.12);
                (
                    lerp(2.9, 1.0, k),
                    lerp(if swing == Swing::Lash { 1.6 } else { 0.5 }, 0.05, k),
                    lerp(-0.15, 0.25, k),
                )
            } else {
                (1.0, 0.05, 0.25)
            };
            p.r = Arm {
                pitch,
                roll: -0.1,
                elbow,
            };
            p.r_grip = if swing == Swing::Lash { 0.4 } else { 0.9 };
            p.lean = lean;
        }
    }
    p.l = Arm {
        pitch: 0.7,
        roll: 0.0,
        elbow: 0.9,
    };
    // Settle into a guard stance until the next swing.
    let g = Pose::guard();
    p.r.pitch = lerp(p.r.pitch, g.r.pitch, guard);
    p.r.roll = lerp(p.r.roll, g.r.roll, guard);
    p.r.elbow = lerp(p.r.elbow, g.r.elbow, guard);
    p.r_grip = lerp(p.r_grip, g.r_grip, guard);
    p.twist *= 1.0 - guard;
    p.lean *= 1.0 - guard;
    p.x *= 1.0 - guard;
    p.rl.hip = lerp(p.rl.hip, 0.2, guard);
    p.ll.hip = lerp(p.ll.hip, -0.2, guard);
}

impl Pose {
    fn guard() -> Pose {
        let mut g = Pose::rest(true);
        g.r = Arm {
            pitch: 0.55,
            roll: 0.05,
            elbow: 1.0,
        };
        g.r_grip = 1.1;
        g
    }
}

// ---------------------------------------------------------------------------
// Drawing

/// World positions of a drawn character's key points, for effects.
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    pub base: Vec3,
    pub fwd: Vec3,
    pub r_hand: Vec3,
    pub l_hand: Vec3,
    pub r_tip: Vec3,
    pub head: Vec3,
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

/// A hand net: a pole, then a hoop of short rod segments with twine strung across it
/// both ways. In the frame `m` the hand is at the origin and the pole runs along -y.
fn draw_net(b: &mut Batch, m: &Mat4) {
    const TWINE: Color = Color::new(0.82, 0.78, 0.66, 1.0);
    const SEGMENTS: usize = 12;
    let (centre, rx, ry) = (vec3(0.0, -0.98, 0.0), 0.18, 0.2);
    b.rod_in(
        m,
        vec3(0.0, 0.05, 0.0),
        centre + vec3(0.0, ry, 0.0),
        0.04,
        WOOD,
    );
    let rim = |a: f32| centre + vec3(rx * a.cos(), ry * a.sin(), 0.0);
    for i in 0..SEGMENTS {
        let a0 = i as f32 / SEGMENTS as f32 * TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * TAU;
        b.rod_in(m, rim(a0), rim(a1), 0.025, WOOD);
    }
    // Cross-hatching: strands across the hoop, clipped to its ellipse.
    for k in [-0.6f32, -0.2, 0.2, 0.6] {
        let half = (1.0 - k * k).sqrt();
        let (x, y) = (k * rx, k * ry);
        b.rod_in(
            m,
            centre + vec3(x, -ry * half, 0.0),
            centre + vec3(x, ry * half, 0.0),
            0.008,
            TWINE,
        );
        b.rod_in(
            m,
            centre + vec3(-rx * half, y, 0.0),
            centre + vec3(rx * half, y, 0.0),
            0.008,
            TWINE,
        );
    }
}

/// Characters are lit like the rest of the world: one shared light and batch.
pub(super) type Batch = crate::render::lit::LitBatch;

const WOOD: Color = Color::new(0.48, 0.32, 0.17, 1.0);
const IRON: Color = Color::new(0.58, 0.58, 0.62, 1.0);
const DARK: Color = Color::new(0.12, 0.1, 0.1, 1.0);

/// Draws something held in a hand. In the frame `m` the hand is at the origin and
/// the "handle" direction is -y. Returns the far tip of the item.
fn draw_held(b: &mut Batch, m: &Mat4, held: Held, look: &Look) -> Vec3 {
    let o = Vec3::ZERO;
    let tip = |l: f32| vec3(0.0, -l, 0.0);
    let end = match held {
        Held::None => o,
        Held::Weapon => match look.weapon {
            None => o,
            Some((shape, col)) => draw_weapon(b, m, shape, col),
        },
        Held::Axe => {
            let head = look.tools.axe.unwrap_or(IRON);
            b.rod_in(m, tip(-0.1), tip(0.62), 0.05, WOOD);
            b.cube_in(m, tip(0.55), vec3(0.16, 0.12, 0.04), head);
            b.cube_in(
                m,
                tip(0.55) + vec3(-0.1, 0.0, 0.0),
                vec3(0.05, 0.2, 0.04),
                lighter(head, 1.2),
            );
            tip(0.6)
        }
        Held::Pickaxe => {
            let head = look.tools.pickaxe.unwrap_or(IRON);
            b.rod_in(m, tip(-0.1), tip(0.62), 0.05, WOOD);
            b.rod_in(
                m,
                tip(0.6) + vec3(-0.3, 0.06, 0.0),
                tip(0.6) + vec3(0.3, 0.06, 0.0),
                0.06,
                head,
            );
            tip(0.62) + vec3(-0.3, 0.06, 0.0)
        }
        Held::Net => {
            draw_net(b, m);
            tip(1.0)
        }
        Held::Pan => {
            b.rod_in(m, tip(-0.02), tip(0.3), 0.04, DARK);
            b.cube_in(m, tip(0.42), vec3(0.04, 0.26, 0.26), DARK);
            b.cube_in(
                m,
                tip(0.42) + vec3(0.04, 0.0, 0.0),
                vec3(0.04, 0.12, 0.08),
                Color::new(0.95, 0.55, 0.45, 1.0),
            );
            tip(0.42)
        }
        Held::Tinderbox => {
            b.cube_in(
                m,
                tip(0.06),
                vec3(0.12, 0.08, 0.1),
                Color::new(0.55, 0.4, 0.2, 1.0),
            );
            tip(0.1)
        }
        Held::Hammer => {
            b.rod_in(m, tip(-0.05), tip(0.32), 0.04, WOOD);
            b.cube_in(m, tip(0.32), vec3(0.18, 0.08, 0.08), DARK);
            tip(0.32)
        }
        Held::Tongs => {
            b.rod_in(m, tip(0.0), tip(0.4), 0.03, DARK);
            b.cube_in(
                m,
                tip(0.42),
                vec3(0.04, 0.06, 0.16),
                Color::new(1.0, 0.45, 0.15, 1.0),
            );
            tip(0.42)
        }
        Held::Knife => {
            b.rod_in(m, tip(-0.02), tip(0.08), 0.035, WOOD);
            b.cube_in(m, tip(0.16), vec3(0.04, 0.14, 0.015), IRON);
            tip(0.22)
        }
        Held::Needle => {
            b.rod_in(m, tip(0.0), tip(0.12), 0.015, IRON);
            tip(0.12)
        }
        Held::Vial => {
            b.cube_in(
                m,
                tip(0.02) + vec3(0.0, 0.06, 0.0),
                vec3(0.08, 0.16, 0.08),
                Color::new(0.4, 0.65, 0.95, 0.85),
            );
            o
        }
        Held::Herb => {
            b.cube_in(
                m,
                tip(0.06),
                vec3(0.03, 0.1, 0.08),
                Color::new(0.25, 0.6, 0.2, 1.0),
            );
            tip(0.06)
        }
        Held::Food => {
            b.cube_in(
                m,
                tip(0.05),
                vec3(0.12, 0.08, 0.1),
                Color::new(0.8, 0.5, 0.3, 1.0),
            );
            tip(0.05)
        }
        Held::Bone => {
            b.rod_in(
                m,
                tip(-0.08),
                tip(0.12),
                0.05,
                Color::new(0.92, 0.9, 0.82, 1.0),
            );
            tip(0.12)
        }
        Held::Bow => {
            // The bow runs along the hand's x axis, limbs bending away from the archer.
            let wood = look.weapon.map(|w| w.1).unwrap_or(WOOD);
            let up = vec3(0.5, -0.02, 0.0);
            let upper_tip = vec3(0.5, -0.14, 0.0);
            let lower = vec3(-0.5, -0.02, 0.0);
            let lower_tip = vec3(-0.5, -0.14, 0.0);
            b.rod_in(
                m,
                vec3(-0.08, 0.0, 0.0),
                vec3(0.08, 0.0, 0.0),
                0.06,
                darker(wood, 0.7),
            );
            b.rod_in(m, vec3(0.06, 0.0, 0.0), up, 0.045, wood);
            b.rod_in(m, up, upper_tip, 0.035, wood);
            b.rod_in(m, vec3(-0.06, 0.0, 0.0), lower, 0.045, wood);
            b.rod_in(m, lower, lower_tip, 0.035, wood);
            o
        }
        Held::Arrow => {
            b.rod_in(m, tip(-0.1), tip(0.55), 0.025, WOOD);
            b.cube_in(m, tip(0.58), vec3(0.04, 0.07, 0.04), IRON);
            tip(0.6)
        }
        Held::Spade => {
            b.rod_in(m, tip(-0.15), tip(0.75), 0.045, WOOD);
            b.cube_in(m, tip(0.88), vec3(0.2, 0.24, 0.03), IRON);
            tip(0.98)
        }
        Held::Trowel => {
            b.rod_in(m, tip(-0.02), tip(0.12), 0.035, WOOD);
            b.cube_in(m, tip(0.2), vec3(0.07, 0.14, 0.02), IRON);
            tip(0.26)
        }
        Held::Scroll => {
            b.cube_in(
                m,
                tip(0.0),
                vec3(0.03, 0.08, 0.36),
                Color::new(0.93, 0.89, 0.75, 1.0),
            );
            o
        }
        Held::Lamp => {
            b.cube_in(
                m,
                tip(0.02),
                vec3(0.18, 0.08, 0.1),
                Color::new(0.9, 0.72, 0.25, 1.0),
            );
            b.cube_in(
                m,
                tip(0.02) + vec3(0.12, 0.03, 0.0),
                vec3(0.08, 0.03, 0.03),
                Color::new(0.9, 0.72, 0.25, 1.0),
            );
            o
        }
        Held::Ore => {
            b.cube_in(
                m,
                tip(0.06),
                vec3(0.14, 0.12, 0.14),
                Color::new(0.55, 0.4, 0.32, 1.0),
            );
            o
        }
        Held::Log => {
            b.rod_in(m, vec3(0.0, 0.0, -0.18), vec3(0.0, 0.0, 0.18), 0.09, WOOD);
            o
        }
        Held::Leather => {
            b.cube_in(
                m,
                tip(0.04),
                vec3(0.2, 0.02, 0.2),
                Color::new(0.55, 0.36, 0.2, 1.0),
            );
            o
        }
        Held::Trap => {
            b.cube_in(
                m,
                tip(0.1) + vec3(0.0, 0.0, -0.12),
                vec3(0.22, 0.18, 0.3),
                Color::new(0.45, 0.3, 0.15, 1.0),
            );
            o
        }
        Held::Coin => {
            b.cube_in(
                m,
                tip(0.04),
                vec3(0.08, 0.06, 0.08),
                Color::new(0.95, 0.8, 0.3, 1.0),
            );
            o
        }
    };
    m.transform_point3(end)
}

fn draw_weapon(b: &mut Batch, m: &Mat4, shape: WeaponShape, col: Color) -> Vec3 {
    let tip = |l: f32| vec3(0.0, -l, 0.0);
    let hilt = Color::new(0.35, 0.22, 0.12, 1.0);
    match shape {
        WeaponShape::Sword
        | WeaponShape::Scimitar
        | WeaponShape::Dagger
        | WeaponShape::Greatsword => {
            let (len, w) = match shape {
                WeaponShape::Dagger => (0.28, 0.05),
                WeaponShape::Greatsword => (1.05, 0.11),
                WeaponShape::Scimitar => (0.62, 0.08),
                _ => (0.68, 0.065),
            };
            b.rod_in(m, tip(-0.12), tip(0.04), 0.04, hilt);
            b.cube_in(m, tip(0.05), vec3(0.06, 0.04, 0.2), darker(col, 0.7));
            b.cube_in(m, tip(0.07 + len * 0.5), vec3(w, len, 0.02), col);
            if shape == WeaponShape::Scimitar {
                b.cube_in(
                    m,
                    tip(0.07 + len) + vec3(0.03, 0.02, 0.0),
                    vec3(w * 0.8, 0.1, 0.02),
                    col,
                );
            }
            tip(0.07 + len)
        }
        WeaponShape::Spear => {
            b.rod_in(m, tip(-0.45), tip(1.0), 0.045, WOOD);
            b.cube_in(m, tip(1.1), vec3(0.08, 0.22, 0.03), col);
            tip(1.2)
        }
        WeaponShape::Whip => {
            b.rod_in(m, tip(-0.05), tip(0.12), 0.04, darker(col, 0.6));
            b.rod_in(m, tip(0.12), tip(0.45) + vec3(0.06, 0.0, 0.0), 0.03, col);
            b.rod_in(
                m,
                tip(0.45) + vec3(0.06, 0.0, 0.0),
                tip(0.85) + vec3(0.18, 0.0, 0.0),
                0.02,
                col,
            );
            tip(0.85) + vec3(0.18, 0.0, 0.0)
        }
        WeaponShape::Flail => {
            b.rod_in(m, tip(-0.05), tip(0.35), 0.045, WOOD);
            b.rod_in(m, tip(0.35), tip(0.5) + vec3(0.04, 0.0, 0.0), 0.02, IRON);
            b.cube_in(
                m,
                tip(0.56) + vec3(0.05, 0.0, 0.0),
                vec3(0.14, 0.14, 0.14),
                col,
            );
            tip(0.6)
        }
        WeaponShape::Greataxe | WeaponShape::Axe => {
            let big = shape == WeaponShape::Greataxe;
            let len = if big { 0.95 } else { 0.55 };
            b.rod_in(m, tip(-0.12), tip(len), 0.05, WOOD);
            let s = if big { 1.8 } else { 1.0 };
            b.cube_in(
                m,
                tip(len - 0.05) + vec3(-0.08 * s, 0.0, 0.0),
                vec3(0.14 * s, 0.2 * s, 0.035),
                col,
            );
            tip(len)
        }
        WeaponShape::Pickaxe => {
            b.rod_in(m, tip(-0.1), tip(0.6), 0.05, WOOD);
            b.rod_in(
                m,
                tip(0.58) + vec3(-0.28, 0.05, 0.0),
                tip(0.58) + vec3(0.28, 0.05, 0.0),
                0.055,
                col,
            );
            tip(0.6)
        }
        WeaponShape::Hammer | WeaponShape::Club => {
            b.rod_in(m, tip(-0.05), tip(0.4), 0.05, WOOD);
            b.cube_in(m, tip(0.42), vec3(0.16, 0.12, 0.12), col);
            tip(0.45)
        }
        WeaponShape::Bow => {
            // Carried at rest: held vertically like a staff.
            b.rod_in(m, vec3(0.0, 0.55, 0.0), vec3(0.0, -0.55, 0.0), 0.045, col);
            tip(0.55)
        }
    }
}

/// Draws a jointed humanoid at `pos` facing `yaw` in `pose`.
pub fn draw_humanoid(pos: Vec3, yaw: f32, look: &Look, pose: &Pose) -> Rig {
    let look = &armour::dress(look);
    let alpha = pose.alpha.clamp(0.0, 1.0);
    draw_cylinder(
        pos + vec3(0.0, 0.02, 0.0),
        0.3 * look.scale,
        0.3 * look.scale,
        0.02,
        None,
        Color::from_rgba(0, 0, 0, (90.0 * alpha) as u8),
    );
    let mut b = Batch::tinted(alpha, pose.flash);
    let base = Mat4::from_translation(pos)
        * Mat4::from_rotation_y(-yaw)
        * Mat4::from_scale(Vec3::splat(look.scale));
    let root = base
        * Mat4::from_translation(vec3(pose.x, pose.y, 0.0))
        * Mat4::from_rotation_z(pose.fall)
        * Mat4::from_rotation_x(pose.sway);
    let f = look.body.frame();
    for (side, leg) in [(1.0f32, pose.rl), (-1.0, pose.ll)] {
        let hip = root
            * Mat4::from_translation(vec3(0.0, f.hip, f.hip_z * side))
            * Mat4::from_rotation_z(leg.hip);
        let knee = hip
            * Mat4::from_translation(vec3(0.0, -f.thigh, 0.0))
            * Mat4::from_rotation_z(leg.knee);
        bodies::leg(&mut b, &hip, &knee, look);
        armour::leg(&mut b, &hip, &knee, look);
    }
    let torso = root
        * Mat4::from_translation(vec3(0.0, f.hip, 0.0))
        * Mat4::from_rotation_z(-pose.lean - f.hunch)
        * Mat4::from_rotation_y(pose.twist);
    bodies::torso(&mut b, &torso, look);
    armour::torso(&mut b, &torso, look);
    let head = torso
        * Mat4::from_translation(vec3(0.0, f.neck, 0.0))
        * Mat4::from_rotation_y(pose.head_turn)
        * Mat4::from_rotation_z(-pose.head + f.hunch * 0.8);
    bodies::head(&mut b, &head, look);
    armour::head(&mut b, &head, look);
    let mut hands = [Vec3::ZERO; 2];
    let mut r_tip = Vec3::ZERO;
    let mut bow: Option<(Vec3, Vec3)> = None;
    for (n, (side, arm, held, grip)) in [
        (1.0f32, pose.r, pose.r_held, pose.r_grip),
        (-1.0, pose.l, pose.l_held, pose.l_grip),
    ]
    .into_iter()
    .enumerate()
    {
        let sh = torso
            * Mat4::from_translation(vec3(0.0, f.shoulder_y, f.shoulder_z * side))
            * Mat4::from_rotation_x(-side * arm.roll)
            * Mat4::from_rotation_z(arm.pitch);
        let el = sh
            * Mat4::from_translation(vec3(0.0, -f.upper_arm, 0.0))
            * Mat4::from_rotation_z(arm.elbow);
        bodies::arm(&mut b, &sh, &el, look);
        armour::arm(&mut b, &sh, &el, look);
        let hand =
            el * Mat4::from_translation(vec3(0.0, -f.forearm, 0.0)) * Mat4::from_rotation_z(grip);
        hands[n] = hand.transform_point3(Vec3::ZERO);
        if side > 0.0 {
            r_tip = draw_held(&mut b, &hand, held, look);
        } else {
            draw_held(&mut b, &hand, held, look);
            if held == Held::Bow {
                bow = Some((
                    hand.transform_point3(vec3(0.5, -0.14, 0.0)),
                    hand.transform_point3(vec3(-0.5, -0.14, 0.0)),
                ));
            }
            if let (Some(sc), true) = (look.shield, pose.shield && held == Held::None) {
                b.cube_in(&el, vec3(0.0, -0.14, -0.1), vec3(0.4, 0.44, 0.05), sc);
                b.cube_in(
                    &el,
                    vec3(0.0, -0.14, -0.13),
                    vec3(0.1, 0.1, 0.03),
                    darker(sc, 0.6),
                );
            }
        }
    }
    if let Some((top, bottom)) = bow {
        let string = Color::new(0.9, 0.9, 0.85, 1.0);
        let id = Mat4::IDENTITY;
        if pose.drawn {
            b.rod_in(&id, top, hands[0], 0.012, string);
            b.rod_in(&id, hands[0], bottom, 0.012, string);
        } else {
            b.rod_in(&id, top, bottom, 0.012, string);
        }
    }
    b.flush();
    Rig {
        base: pos,
        fwd: vec3(yaw.cos(), 0.0, yaw.sin()),
        r_hand: hands[0],
        l_hand: hands[1],
        r_tip,
        head: head.transform_point3(vec3(0.0, f.head_c, 0.0)),
    }
}

// ---------------------------------------------------------------------------
// Effects

fn hash(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65536.0
}

/// A burst of small cubes thrown out from `at`, `age` seconds after it started.
#[allow(clippy::too_many_arguments)]
fn burst(
    at: Vec3,
    age: f32,
    life: f32,
    n: u32,
    speed: f32,
    up: f32,
    size: f32,
    color: Color,
    seed: u32,
) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let fade = 1.0 - age / life;
    for i in 0..n {
        let a = hash(i, seed) * TAU;
        let s = speed * (0.5 + hash(i, seed + 1));
        let v = vec3(
            a.cos() * s,
            up * (0.6 + hash(i, seed + 2) * 0.8),
            a.sin() * s,
        );
        let p = at + v * age + vec3(0.0, -4.5 * age * age, 0.0);
        if p.y < 0.01 {
            continue;
        }
        draw_cube(
            p,
            Vec3::splat(size * (0.6 + 0.4 * fade)),
            None,
            Color::new(color.r, color.g, color.b, color.a * fade.sqrt()),
        );
    }
}

/// Puffs that drift upward (smoke, steam, motes).
fn rise(at: Vec3, t: f32, n: u32, spread: f32, height: f32, size: f32, color: Color, seed: u32) {
    for i in 0..n {
        let life = 1.2 + hash(i, seed) * 0.6;
        let age = (t + hash(i, seed + 3) * life) % life;
        let k = age / life;
        let a = hash(i, seed + 5) * TAU + t * 0.6;
        let p = at
            + vec3(
                a.cos() * spread * (0.3 + k),
                height * k,
                a.sin() * spread * (0.3 + k),
            );
        draw_cube(
            p,
            Vec3::splat(size * (0.5 + k)),
            None,
            Color::new(color.r, color.g, color.b, color.a * (1.0 - k)),
        );
    }
}

fn glow(at: Vec3, r: f32, color: Color) {
    draw_sphere(at, r, None, color);
}

fn element_color(e: Element) -> Color {
    match e {
        Element::Air => Color::new(0.8, 0.95, 1.0, 0.8),
        Element::Fire => Color::new(1.0, 0.5, 0.1, 0.85),
        Element::Ice => Color::new(0.55, 0.85, 1.0, 0.85),
        Element::Blood => Color::new(0.8, 0.05, 0.15, 0.85),
    }
}

/// Effects that go with an action. `target` is the world position of what the
/// character is working on (if any).
pub fn draw_fx(act: Act, t: f32, rig: &Rig, target: Option<Vec3>) {
    let period = act.period();
    let cycle = (t / period).floor() as u32;
    let ph_t = t % period;
    // Where a tool meets the target: at the target's near side.
    let toward = |h: f32, back: f32| match target {
        Some(tp) => {
            let d = vec3(rig.base.x - tp.x, 0.0, rig.base.z - tp.z).normalize_or_zero();
            vec3(tp.x, rig.base.y + h, tp.z) + d * back
        }
        None => rig.base + rig.fwd * 0.7 + vec3(0.0, h, 0.0),
    };
    match act {
        Act::Chop => {
            let at = toward(0.75, 0.22);
            burst(
                at,
                ph_t - 0.62 * period,
                0.5,
                7,
                1.2,
                1.6,
                0.06,
                Color::new(0.72, 0.55, 0.3, 1.0),
                cycle,
            );
        }
        Act::Mine => {
            let at = toward(0.4, 0.4);
            burst(
                at,
                ph_t - 0.6 * period,
                0.3,
                6,
                2.2,
                2.0,
                0.035,
                Color::new(1.0, 0.85, 0.3, 1.0),
                cycle * 7,
            );
            burst(
                at,
                ph_t - 0.6 * period,
                0.5,
                5,
                1.0,
                1.4,
                0.06,
                Color::new(0.5, 0.48, 0.45, 1.0),
                cycle * 7 + 3,
            );
        }
        Act::Fish => {
            let at = toward(0.04, 0.0);
            let age = ph_t - 0.45 * period;
            burst(
                at,
                age,
                0.6,
                9,
                0.7,
                2.2,
                0.06,
                Color::new(0.75, 0.88, 1.0, 0.9),
                cycle,
            );
            if (0.0..1.1).contains(&age) {
                let r = 0.15 + age * 0.45;
                draw_cylinder_wires(
                    at,
                    r,
                    r,
                    0.01,
                    None,
                    Color::new(0.9, 0.95, 1.0, 1.0 - age / 1.1),
                );
            }
        }
        Act::Cook => {
            let at = toward(0.75, 0.0);
            rise(
                at,
                t,
                5,
                0.12,
                0.9,
                0.08,
                Color::new(0.95, 0.95, 0.95, 0.55),
                11,
            );
            burst(
                rig.r_tip + vec3(0.0, 0.05, 0.0),
                (t % 0.45) - 0.05,
                0.25,
                3,
                0.6,
                1.2,
                0.025,
                Color::new(1.0, 0.8, 0.3, 1.0),
                (t / 0.45) as u32,
            );
        }
        Act::Firemake => {
            let at = toward(0.08, 0.0);
            if (0.35..1.6).contains(&t) {
                let k = ((t - 0.35) / 0.12).floor() as u32;
                burst(
                    rig.r_hand,
                    (t - 0.35) % 0.12,
                    0.25,
                    3,
                    0.8,
                    0.6,
                    0.03,
                    Color::new(1.0, 0.9, 0.4, 1.0),
                    k,
                );
            }
            if t > 1.0 {
                let k = smooth((t - 1.0) / 0.8);
                glow(
                    at + vec3(0.0, 0.1 * k, 0.0),
                    0.06 + 0.12 * k,
                    Color::new(1.0, 0.55, 0.1, 0.75),
                );
                rise(
                    at + vec3(0.0, 0.2, 0.0),
                    t,
                    4,
                    0.08,
                    0.9,
                    0.07,
                    Color::new(0.4, 0.4, 0.4, 0.5 * k),
                    23,
                );
            }
        }
        Act::Smelt => {
            let at = toward(0.5, 0.42);
            let k = bump(t, period);
            glow(
                at,
                0.1 + 0.08 * k,
                Color::new(1.0, 0.55, 0.1, 0.25 + 0.35 * k),
            );
            rise(
                at + vec3(0.0, 0.2, 0.0),
                t,
                5,
                0.1,
                0.8,
                0.035,
                Color::new(1.0, 0.75, 0.25, 0.9),
                31,
            );
        }
        Act::Smith => {
            let at = toward(0.82, 0.12);
            let sub = period / 3.0;
            let strike = ph_t % sub - 0.67 * sub;
            burst(
                at,
                strike,
                0.3,
                8,
                1.8,
                1.5,
                0.03,
                Color::new(1.0, 0.75, 0.2, 1.0),
                (t / sub) as u32,
            );
        }
        Act::Fletch => {
            burst(
                rig.l_hand,
                (t % 0.35) - 0.05,
                0.6,
                2,
                0.3,
                0.3,
                0.035,
                Color::new(0.85, 0.7, 0.45, 1.0),
                (t / 0.35) as u32,
            );
        }
        Act::Herblore => {
            rise(
                rig.l_hand + vec3(0.0, 0.1, 0.0),
                t,
                4,
                0.05,
                0.4,
                0.03,
                Color::new(0.4, 1.0, 0.4, 0.8),
                41,
            );
        }
        Act::Construct => {
            let sub = period / 3.0;
            burst(
                rig.r_tip,
                ph_t % sub - 0.7 * sub,
                0.35,
                5,
                0.6,
                0.8,
                0.04,
                Color::new(0.7, 0.6, 0.45, 0.9),
                (t / sub) as u32,
            );
        }
        Act::Melee(swing) => {
            let hit = match swing {
                Swing::Stab | Swing::Punch => 0.33,
                Swing::Slash => 0.33,
                Swing::Crush | Swing::Lash => 0.38,
            };
            let at = toward(1.0, 0.25);
            let col = if swing == Swing::Crush {
                Color::new(1.0, 0.9, 0.6, 1.0)
            } else {
                Color::new(1.0, 1.0, 1.0, 0.9)
            };
            burst(at, t - hit, 0.25, 6, 1.6, 0.8, 0.035, col, 3);
        }
        Act::Special(spec) => {
            let at = toward(0.8, 0.1);
            match spec {
                Spec::TwinFang => {
                    let green = Color::new(0.35, 0.9, 0.25, 1.0);
                    burst(at, t - 0.2, 0.4, 8, 1.2, 1.0, 0.04, green, 11);
                    burst(at, t - 0.5, 0.4, 8, 1.2, 1.0, 0.04, green, 12);
                }
                Spec::Lash => {
                    let k = smooth((t - 0.4) / 0.5);
                    if (0.4..0.9).contains(&t) {
                        let ground = vec3(at.x, 0.05, at.z);
                        let r = 0.2 + 0.6 * k;
                        draw_cylinder_wires(
                            ground,
                            r,
                            r,
                            0.03,
                            None,
                            Color::new(0.65, 0.3, 0.95, 1.0 - k),
                        );
                    }
                    burst(
                        at,
                        t - 0.4,
                        0.45,
                        10,
                        1.4,
                        0.6,
                        0.035,
                        Color::new(0.75, 0.45, 1.0, 1.0),
                        13,
                    );
                }
                Spec::Earthsplitter => {
                    let ground = vec3(at.x, 0.02, at.z);
                    burst(
                        ground,
                        t - 0.55,
                        0.6,
                        14,
                        1.6,
                        2.2,
                        0.07,
                        Color::new(0.55, 0.42, 0.28, 1.0),
                        14,
                    );
                    if (0.55..1.15).contains(&t) {
                        let k = (t - 0.55) / 0.6;
                        let r = 0.3 + 0.9 * k;
                        draw_cylinder_wires(
                            ground,
                            r,
                            r,
                            0.02,
                            None,
                            Color::new(1.0, 0.8, 0.4, 1.0 - k),
                        );
                    }
                }
                Spec::Rend => {
                    burst(
                        at,
                        t - 0.33,
                        0.4,
                        12,
                        2.0,
                        0.7,
                        0.03,
                        Color::new(1.0, 0.25, 0.15, 1.0),
                        15,
                    );
                }
            }
        }
        Act::Cast(e) => {
            let col = element_color(e);
            let k = if t < 0.5 {
                smooth(t / 0.35)
            } else {
                1.0 - smooth((t - 0.5) / 0.25)
            };
            if k > 0.01 {
                glow(rig.r_hand, 0.07 + 0.1 * k, col);
                let r = 0.45 + 0.1 * (t * 10.0).sin();
                draw_cylinder_wires(
                    rig.base + vec3(0.0, 0.02, 0.0),
                    r,
                    r,
                    0.02,
                    None,
                    Color::new(col.r, col.g, col.b, k),
                );
            }
            rise(
                rig.r_hand,
                t,
                3,
                0.08,
                0.35,
                0.03,
                Color::new(col.r, col.g, col.b, col.a * k),
                7,
            );
        }
        Act::Teleport => {
            let k = 1.0 - smooth((t - 0.6) / 1.2);
            if k > 0.0 {
                draw_cylinder(
                    rig.base,
                    0.55,
                    0.35,
                    2.6,
                    None,
                    Color::new(0.75, 0.6, 1.0, 0.28 * k),
                );
                for i in 0..10 {
                    let a = i as f32 * TAU / 10.0 + t * 5.0;
                    let h = ((t * 1.4 + hash(i, 5)) % 1.0) * 2.4;
                    draw_cube(
                        rig.base + vec3(a.cos() * 0.5, h, a.sin() * 0.5),
                        Vec3::splat(0.06),
                        None,
                        Color::new(1.0, 0.95, 0.6, k),
                    );
                }
            }
        }
        Act::Bury | Act::Dig | Act::Farm => {
            let at = match act {
                Act::Dig => rig.r_tip,
                Act::Farm => rig.r_tip,
                _ => rig.base + rig.fwd * 0.55 + vec3(0.0, 0.05, 0.0),
            };
            let (age, seed) = match act {
                Act::Bury => (t - 0.55, 1),
                Act::Dig => (ph_t - 0.45 * period, cycle),
                _ => (t % 0.4 - 0.1, (t / 0.4) as u32),
            };
            burst(
                vec3(at.x, at.y.max(0.08), at.z),
                age,
                0.5,
                5,
                0.6,
                1.4,
                0.06,
                Color::new(0.4, 0.28, 0.16, 1.0),
                seed,
            );
            if act == Act::Farm && t > period * 0.6 {
                let k = smooth((t - period * 0.6) / 0.5);
                let s = rig.base + rig.fwd * 0.65;
                draw_cube(
                    s + vec3(0.0, 0.08 * k, 0.0),
                    vec3(0.03, 0.16 * k, 0.03),
                    None,
                    Color::new(0.3, 0.75, 0.25, 1.0),
                );
                draw_cube(
                    s + vec3(0.0, 0.16 * k, 0.0),
                    vec3(0.12 * k, 0.03, 0.06 * k),
                    None,
                    Color::new(0.35, 0.8, 0.3, 1.0),
                );
            }
        }
        Act::Pray | Act::PrayAltar => {
            let k = bump(t, period);
            rise(
                rig.base + vec3(0.0, 0.2, 0.0),
                t,
                8,
                0.4,
                1.8,
                0.05,
                Color::new(0.85, 0.95, 1.0, 0.8 * k),
                61,
            );
            if act == Act::PrayAltar {
                if let Some(tp) = target {
                    glow(
                        tp + vec3(0.0, 1.25, 0.0),
                        0.12 + 0.08 * k,
                        Color::new(1.0, 0.95, 0.7, 0.6 * k),
                    );
                }
            }
        }
        Act::Runebind => {
            let at = toward(1.2, 0.0);
            let k = smooth(t / 0.5);
            glow(
                at,
                0.15 + 0.1 * (t * 8.0).sin().abs(),
                Color::new(0.85, 0.85, 1.0, 0.5 * k),
            );
            rise(
                at - vec3(0.0, 0.6, 0.0),
                t,
                8,
                0.3,
                1.4,
                0.05,
                Color::new(0.75, 0.9, 1.0, 0.9 * k),
                71,
            );
            burst(
                at,
                t - 1.0,
                0.6,
                12,
                1.4,
                1.0,
                0.05,
                Color::new(0.9, 0.95, 1.0, 1.0),
                9,
            );
        }
        Act::Board => {
            burst(
                rig.base + vec3(0.0, 0.05, 0.0),
                t - 0.68,
                0.45,
                8,
                0.9,
                0.4,
                0.07,
                Color::new(0.8, 0.75, 0.65, 0.7),
                13,
            );
        }
        Act::Climb => {
            let k = 1.0 - smooth(t / 0.8);
            draw_cylinder(
                rig.base,
                0.4,
                0.4,
                2.0,
                None,
                Color::new(0.05, 0.05, 0.05, 0.35 * k),
            );
        }
        Act::Thieve => {
            if (0.48..0.9).contains(&t) {
                glow(
                    rig.r_hand,
                    0.05 + 0.04 * (t * 30.0).sin().abs(),
                    Color::new(1.0, 0.95, 0.5, 0.8),
                );
            }
        }
        Act::Loot => {
            let at = toward(0.95, 0.0);
            rise(
                at,
                t,
                6,
                0.25,
                0.8,
                0.04,
                Color::new(1.0, 0.85, 0.3, 0.9 * smooth((t - 0.4) / 0.3)),
                81,
            );
        }
        Act::Rub => {
            rise(
                rig.l_hand + vec3(0.0, 0.1, 0.0),
                t,
                7,
                0.15,
                0.9,
                0.04,
                Color::new(0.75, 0.6, 1.0, 0.85),
                91,
            );
        }
        Act::Eat => {
            if (0.3..0.95).contains(&t) {
                burst(
                    rig.head + rig.fwd * 0.15 - vec3(0.0, 0.08, 0.0),
                    t % 0.2,
                    0.3,
                    2,
                    0.3,
                    0.2,
                    0.025,
                    Color::new(0.8, 0.6, 0.35, 1.0),
                    (t / 0.2) as u32,
                );
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Creatures

/// Body motion for a non-humanoid creature: applied to its whole model.
#[derive(Clone, Copy, Debug, Default)]
pub struct CreatureMotion {
    pub lift: f32,
    pub lunge: f32,
    pub pitch: f32,
    pub roll: f32,
    pub squash: f32,
    pub flash: f32,
    pub alpha: f32,
}

impl CreatureMotion {
    /// `attack` is the 0..1 progress of a bite/swipe, `death` the seconds since it
    /// died; `seed` staggers idle bobbing between creatures.
    pub fn compute(
        anim: &Animator,
        time: f32,
        attack: Option<f32>,
        death: Option<f32>,
        seed: usize,
    ) -> Self {
        let mut m = CreatureMotion {
            alpha: 1.0,
            ..Default::default()
        };
        let s = (seed % 13) as f32;
        if let Some(d) = death {
            m.roll = 1.45 * smooth(d / 0.5);
            m.lift = -0.9 * smooth((d - 0.8) / 1.0);
            m.alpha = 1.0 - smooth((d - 0.9) / 0.9);
            return m;
        }
        if anim.moving() {
            let w = anim.walk * 1.4;
            m.lift = 0.06 * (w * 2.0).sin().abs();
            m.pitch = 0.06 * (w * 2.0).cos();
        } else {
            m.lift = 0.015 * (time * 2.2 + s).sin();
            m.squash = 0.02 * (time * 2.2 + s).sin();
        }
        if let Some(a) = attack {
            // Rear back, then lunge forward with the head down.
            let back = bump(a, 0.35);
            let fwd = bump(a - 0.3, 0.45).max(0.0) * (a > 0.3) as u8 as f32;
            m.lunge = 0.16 * fwd - 0.1 * back;
            m.pitch += -0.25 * back + 0.25 * fwd;
            m.lift += 0.08 * back;
        }
        if anim.flinch < 0.35 {
            let k = 1.0 - anim.flinch / 0.35;
            m.lunge -= 0.15 * k;
            m.pitch -= 0.15 * k;
            m.flash = 0.6 * k;
        }
        m
    }

    /// The model matrix for a creature at `pos` facing `yaw`.
    pub fn matrix(&self, pos: Vec3, yaw: f32) -> Mat4 {
        Mat4::from_translation(pos)
            * Mat4::from_rotation_y(-yaw)
            * Mat4::from_translation(vec3(self.lunge, self.lift, 0.0))
            * Mat4::from_rotation_x(self.roll)
            * Mat4::from_rotation_z(-self.pitch)
            * Mat4::from_scale(vec3(1.0, 1.0 + self.squash, 1.0))
    }

    pub fn tint(&self, c: Color) -> Color {
        let f = self.flash;
        Color::new(
            lerp(c.r, 0.95, f),
            lerp(c.g, 0.12, f),
            lerp(c.b, 0.1, f),
            c.a * self.alpha,
        )
    }
}

/// Pose for a humanoid NPC or bot that isn't driven by an [`ActionState`].
pub fn npc_pose(
    anim: &mut Animator,
    act: Act,
    attack: Option<(Swing, f32)>,
    death: Option<f32>,
    armed: bool,
    dt: f32,
) -> Pose {
    let (act, t) = match (death, attack) {
        (Some(d), _) => (Act::Death, d),
        (None, Some((swing, a))) => (Act::Melee(swing), a),
        _ => (act, anim.t),
    };
    let target = pose(act, t, anim, armed);
    anim.settle(act, target, dt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looping_actions_keep_their_clock() {
        let mut s = ActionState::default();
        s.keep(Act::Chop, Some(TilePos::new(1, 1)), 2);
        let seq = s.seq;
        s.tick();
        s.keep(Act::Chop, Some(TilePos::new(1, 1)), 2);
        assert_eq!(s.seq, seq, "re-keeping the same action must not restart it");
        s.tick();
        s.tick();
        assert_eq!(s.act, Act::None, "action ends once it is no longer kept");
        s.play(Act::Eat, None, 2);
        assert_ne!(s.seq, seq);
    }

    #[test]
    fn every_action_has_a_finite_pose() {
        let anim = Animator::new(0.0, 1);
        let acts = [
            Act::None,
            Act::Chop,
            Act::Mine,
            Act::Fish,
            Act::Cook,
            Act::Firemake,
            Act::Smelt,
            Act::Smith,
            Act::Fletch,
            Act::Craft,
            Act::Herblore,
            Act::Construct,
            Act::Melee(Swing::Stab),
            Act::Melee(Swing::Slash),
            Act::Melee(Swing::Crush),
            Act::Melee(Swing::Lash),
            Act::Melee(Swing::Punch),
            Act::Special(Spec::TwinFang),
            Act::Special(Spec::Lash),
            Act::Special(Spec::Earthsplitter),
            Act::Special(Spec::Rend),
            Act::Ranged,
            Act::Cast(Element::Fire),
            Act::Teleport,
            Act::Eat,
            Act::Drink,
            Act::Bury,
            Act::Pray,
            Act::PrayAltar,
            Act::Pickup,
            Act::Drop,
            Act::Talk,
            Act::Bank,
            Act::Agility,
            Act::Climb,
            Act::Clamber,
            Act::Sidle,
            Act::Squeeze,
            Act::Board,
            Act::Thieve,
            Act::Farm,
            Act::LayTrap,
            Act::Dig,
            Act::Runebind,
            Act::Push,
            Act::Loot,
            Act::Read,
            Act::Rub,
            Act::Equip,
            Act::Death,
        ];
        for act in acts {
            for i in 0..40 {
                let p = pose(act, i as f32 * 0.1, &anim, true);
                for v in [
                    p.y, p.x, p.lean, p.twist, p.fall, p.r.pitch, p.r.elbow, p.l.pitch, p.rl.hip,
                    p.ll.knee, p.alpha,
                ] {
                    assert!(
                        v.is_finite(),
                        "{act:?} produced a non-finite pose at t={}",
                        i as f32 * 0.1
                    );
                }
            }
        }
    }
}
