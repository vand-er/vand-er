//! Scripted demo scenes for trailers and store-page screenshots.
//!
//! `DRIFTMOOR_DEMO=<scene> driftmoor` logs in a throwaway character, stages the scene
//! (see `SCENES`), then plays it in real time while a timeline drives the player and
//! a "hand" drives the camera and a drawn cursor the way a person at the mouse would:
//! short middle-drag turns that overshoot a little and settle, pauses, a few wheel
//! notches of zoom at a time, and clicks on the ground, monsters and the interface.
//! It prints `DEMO-START` when the scene's clock starts (after a short warm-up), so a
//! screen recorder can start in sync, and exits after the scene.
//!
//! * `DRIFTMOOR_DEMO_SECS=8` how long the scene runs (default 8 s).
//! * `DRIFTMOOR_DEMO_SHOTS=2.5,4` also saves `<scene>-2.5.png`... at those times.
//! * `DRIFTMOOR_DEMO_OUT=<dir>` where the shots and the throwaway save go (default `.`).
//! * `DRIFTMOOR_DEMO_ZOOM=0.7` scales the scene's starting camera distance.
//! * `DRIFTMOOR_DEMO_SEED=3` varies the hand and the dice (default: one per scene).
//! * `DRIFTMOOR_DEMO_CURSOR=0` hides the drawn cursor and click crosses.
//! * `DRIFTMOOR_DEMO_STILL=1` keeps the hand off the camera (for screenshots).
//! * `DRIFTMOOR_DEMO_NAME=dev` the character's name (default Demo).
//! * `DRIFTMOOR_DEMO_SAY="1:hello;6:bye"` the player says these lines (overhead and in
//!   chat) at those scene times.
//! * `DRIFTMOOR_DEMO_BANNER=text` shows `text` in the area banner at the start.
//! * `DRIFTMOOR_DEMO_MUSIC=0` mutes the music (sound effects still play).
//! * `DRIFTMOOR_DEMO_AT=x,y` (chop) the tile to look for a tree near.
//! * `DRIFTMOOR_DEMO_BOSS=<name>` (boss) which boss to fight (default Vyrnax).
//! * `DRIFTMOOR_DEMO_WAVE=4` (pits) the Ember Pits wave to start on.
//! * `DRIFTMOOR_DEMO_BARE=1` hides the whole interface (side panel, chat, minimap,
//!   tracker, banners, XP drops) and draws the 3D view across the whole window
//!   (1020 x 671 unless `DRIFTMOOR_WINDOW` says otherwise), for banner art.
//! * `DRIFTMOOR_DEMO_FOV=0.5` the camera's vertical field of view (default 0.78).
//! * `DRIFTMOOR_DEMO_TITLE=driftmoor` the player's overhead text, drawn huge (each
//!   pixel of the game font a `DRIFTMOOR_DEMO_TITLE_SCALE`-pixel block, default 6, with
//!   the overhead text's shadow); `DRIFTMOOR_DEMO_SUB=text` a second, smaller line
//!   under it in cyan (as with a "cyan:" chat effect), `DRIFTMOOR_DEMO_SUB_SCALE` (2).
//! * `DRIFTMOOR_DEMO_TITLE_LIFT=40` raises both lines this many pixels further.
//! * `DRIFTMOOR_DEMO_CROP=y,h` saves shots as just the band of rows `y..y+h`, with the
//!   frame's walnut-and-brass edge drawn round it.
//! * `DRIFTMOOR_DEMO_YAW=a` / `DRIFTMOOR_DEMO_PITCH=p` / `DRIFTMOOR_DEMO_DIST=d` override
//!   the scene's camera heading, tilt and distance.
//!
//! Nothing here runs unless `DRIFTMOOR_DEMO` is set.

use crate::GameState;
use crate::banner_clash::{self, CwTeam};
use crate::combat::NpcKind;
use crate::quests::{QuestId, QuestStatus};
use crate::sim::command::Command;
use crate::types::{EquipSlot, ItemId, ItemStack, Prayer, SidebarTab, Skill, TilePos};
use crate::world::{ObjectKind, TransportKind};
use macroquad::prelude::*;
use std::collections::VecDeque;

/// The scenes `DRIFTMOOR_DEMO` accepts.
pub const SCENES: &[&str] = &[
    "town", "explore", "chop", "fish", "mine", "combat", "quest", "boss", "map", "pits", "crypts",
    "keep", "blight", "clash", "market", "skills", "lineup", "pkers", "dragon", "teams",
];

/// A bot in a staged crowd: its name, where it stands relative to the player in
/// camera terms (tiles to the right, tiles away from the camera), and its line.
type Spot = (&'static str, f32, f32, &'static str);

/// The banner crowds. Lines are the bots' own sort of chatter.
const LINEUP: &[Spot] = &[
    ("doubling_money", -8.0, 3.0, "doubling money!! trust"),
    ("aldric_fan99", -6.5, 0.0, "buying gf 10k"),
    ("ShrimpCatcher", -6.5, 6.0, ""),
    ("wc_lvl_78_plz", -3.5, 0.0, "wc lvl?"),
    ("noob_pker_42", 6.5, 6.0, ""),
    ("CowhideKing", 3.5, 0.0, "selling lobbies 250ea"),
    ("FishLvl64", 6.5, 0.5, "r u a bot?"),
    ("xX_SlayerGod_Xx", 8.0, 3.0, "lag"),
];
const PKERS: &[Spot] = &[
    ("Gravetide", -8.0, 3.0, "sit"),
    ("MarshPker", -6.5, 0.0, "eat up noob"),
    ("Str_Pure_99", -6.0, 4.5, ""),
    ("L00t_4_Me", -3.5, 0.0, "1 item pk only pls"),
    ("3x_pure_pk_x3", 3.5, 0.0, "spec!!"),
    ("RaiderSlayer", 6.0, 4.5, ""),
    ("MageBanker", 6.5, 0.0, "safer!!"),
    ("StarmetalMiner", 8.0, 3.0, "gl"),
];
const DRAGON: &[Spot] = &[
    ("RaiderSlayer", -6.0, 1.0, "anti dragon shield??"),
    ("Str_Pure_99", -4.0, -1.0, ""),
    ("AshfordKing99", -2.5, 2.5, "kill it kill it"),
    ("TrimmingStars", 2.5, -1.0, "gl"),
    ("GoblinBane", 4.0, 2.0, "i'm only lvl 9 lol"),
];

const TEAMS: &[Spot] = &[
    ("Moorlord_Aldric", -9.0, 2.0, "def the flag!!"),
    ("xX_SlayerGod_Xx", -7.0, -0.5, "crimson ftw"),
    ("Str_Pure_99", -5.0, -0.5, ""),
    ("aldric_fan99", 5.0, -0.5, "tickets??"),
    ("wc_lvl_78_plz", 7.0, -0.5, "wc lvl?"),
    ("RaiderSlayer", 9.0, 2.0, "get the flag!!"),
];

/// `DRIFTMOOR_DEMO_AT=x,y`: a banner scene's tile for the player.
fn banner_at() -> Option<TilePos> {
    let v = std::env::var("DRIFTMOOR_DEMO_AT").ok()?;
    let (x, y) = v.split_once(',')?;
    Some(TilePos::new(x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// Seconds the scene runs before its clock starts (the world settles, bots spread out).
const WARMUP: f64 = 1.5;

/// Interface spots the hand clicks (centres, in window pixels; see ui/layout.rs). The
/// demo plays in the fixed frame at its design size, so a few spots are plain numbers.
fn spec_orb() -> Vec2 {
    crate::ui::frame::layout().orb(3)
}
fn globe() -> Vec2 {
    crate::ui::frame::layout().globe()
}
const MAP_WHOLE_BUTTON: Vec2 = vec2(592.0, 18.0);
fn tab_centre(i: usize) -> Vec2 {
    let l = crate::ui::frame::layout();
    let w = crate::ui::frame::SIDE_W / 7.0;
    vec2(
        l.side_x() + (i as f32 + 0.5) * w,
        l.top_tabs_y() + crate::ui::frame::TAB_H / 2.0,
    )
}
/// Centre of prayer button `i` (in the order the Prayer tab lists them).
fn prayer_button(i: usize) -> Vec2 {
    let l = crate::ui::frame::layout();
    let cw = crate::ui::frame::PANEL_INNER_W / 3.0;
    vec2(
        l.panel_inner_x() + (i % 3) as f32 * cw + cw / 2.0 - 2.0,
        l.panel_y() + 36.0 + (i / 3) as f32 * 100.0 + 48.0,
    )
}

// ------------------------------------------------------------------------- dice

/// Small deterministic random numbers (SplitMix64), so every take of a scene is the
/// same and each scene moves differently.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    fn sign(&mut self) -> f32 {
        if self.chance(0.5) { 1.0 } else { -1.0 }
    }
    fn int(&mut self, a: i32, b: i32) -> i32 {
        a + (self.f() * (b - a + 1) as f32) as i32
    }
}

fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

// ------------------------------------------------------------------------- hand

/// One middle-drag: turns `yaw` (and tilts `pitch`) over `dur` seconds with an uneven
/// ease, carries on `overshoot` past the mark, then settles back over `settle`.
struct Turn {
    t0: f32,
    dur: f32,
    yaw: f32,
    pitch: f32,
    overshoot: f32,
    settle: f32,
    /// Ease shape: how hard the drag starts and stops.
    a: f32,
    b: f32,
}

impl Turn {
    fn end(&self) -> f32 {
        self.t0 + self.dur + self.settle
    }
    /// How far the drag has turned (yaw, pitch) at time `t`.
    fn at(&self, t: f32) -> (f32, f32) {
        let k = ((t - self.t0) / self.dur).clamp(0.0, 1.0);
        let e = {
            let (p, q) = (k.powf(self.a), (1.0 - k).powf(self.b));
            if p + q > 0.0 { p / (p + q) } else { k }
        };
        let peak = 1.0 + self.overshoot;
        let f = if t < self.t0 + self.dur {
            e * peak
        } else {
            let s = ((t - self.t0 - self.dur) / self.settle.max(0.01)).clamp(0.0, 1.0);
            peak + (1.0 - peak) * (s * s * (3.0 - 2.0 * s))
        };
        (self.yaw * f, self.pitch * e)
    }
}

/// The cursor travelling to a point.
struct Glide {
    from: Vec2,
    to: Vec2,
    t0: f32,
    t1: f32,
    /// Sideways bow of the path (pixels).
    bow: f32,
}

/// What a person does with the mouse: turns, zooms, moves the cursor and clicks.
struct Hand {
    rng: Rng,
    /// Off: the camera stays put (screenshots), the cursor still clicks.
    still: bool,
    show_cursor: bool,
    turn: Option<Turn>,
    /// The part of the current turn already applied to the camera.
    applied: (f32, f32),
    /// Sum of all turns so far, to drift back toward the scene's heading.
    yaw_total: f32,
    next_gesture: f32,
    /// Wheel notches still to come: (time, +1 in / -1 out).
    notches: VecDeque<(f32, f32)>,
    /// Camera distance the hand keeps within.
    dist: (f32, f32),
    /// How far the hand wanders from the scene's heading (radians).
    yaw_room: f32,
    /// Restlessness: shorter pauses when higher (1 = normal).
    pace: f32,
    cursor: Vec2,
    glide: Option<Glide>,
    /// Click crosses: (time, where, red = an action, yellow = walk).
    marks: Vec<(f32, Vec2, bool)>,
    /// Middle button held (the cursor shows a pressed arrow).
    pressed_until: f32,
}

impl Hand {
    fn new(seed: u64, still: bool, show_cursor: bool) -> Self {
        Self {
            rng: Rng::new(seed),
            still,
            show_cursor,
            turn: None,
            applied: (0.0, 0.0),
            yaw_total: 0.0,
            next_gesture: 0.6,
            notches: VecDeque::new(),
            dist: (8.0, 24.0),
            yaw_room: 1.6,
            pace: 1.0,
            cursor: vec2(420.0, 260.0),
            glide: None,
            marks: Vec::new(),
            pressed_until: -1.0,
        }
    }

    fn view() -> Rect {
        let v = crate::ui::frame::view_rect();
        Rect::new(v.x + 8.0, v.y + 30.0, v.w - 16.0, v.h - 40.0)
    }

    /// Starts a drag that turns by `yaw` (radians) and tilts by `pitch`.
    fn drag(&mut self, t: f32, yaw: f32, pitch: f32) {
        let r = &mut self.rng;
        let size = yaw.abs() + pitch.abs() * 2.0;
        let dur = 0.18 + size * r.range(0.35, 0.85) + r.range(0.0, 0.15);
        let overshoot = if r.chance(0.7) {
            r.range(0.04, 0.16)
        } else {
            0.0
        };
        self.turn = Some(Turn {
            t0: t,
            dur,
            yaw,
            pitch,
            overshoot,
            settle: r.range(0.12, 0.38),
            a: r.range(1.4, 2.8),
            b: r.range(1.4, 3.2),
        });
        self.applied = (0.0, 0.0);
    }

    /// Queues `n` wheel notches (positive = in) starting at `t`.
    fn wheel(&mut self, t: f32, n: i32) {
        let mut at = self.notches.back().map(|n| n.0).unwrap_or(t).max(t);
        for _ in 0..n.abs() {
            at += self.rng.range(0.05, 0.14);
            self.notches.push_back((at, n.signum() as f32));
        }
    }

    /// Picks the next thing to do with the camera.
    fn gesture(&mut self, t: f32, g: &GameState) {
        let roll = self.rng.f();
        let busy_until;
        if roll < 0.55 {
            // A turn, back toward the scene's heading when wandered far.
            let mut dir = self.rng.sign();
            if self.yaw_total.abs() > self.yaw_room * 0.6 {
                dir = -self.yaw_total.signum();
            }
            let amount = dir * self.rng.range(0.2, 1.0);
            let pitch = if self.rng.chance(0.35) {
                self.rng.range(-0.13, 0.13)
            } else {
                0.0
            };
            self.drag(t, amount, pitch);
            busy_until = self.turn.as_ref().map(|tr| tr.end()).unwrap_or(t);
        } else if roll < 0.85 {
            // A few notches; now and then in, back out a bit, then in again.
            let d = g.cam_dist_target;
            let mid = (self.dist.0 + self.dist.1) / 2.0;
            let dir = if d < self.dist.0 * 1.15 {
                -1
            } else if d > self.dist.1 * 0.87 {
                1
            } else if self.rng.chance(0.5) {
                1
            } else if d > mid {
                1
            } else {
                -1
            };
            let n = self.rng.int(1, 4);
            self.wheel(t, dir * n);
            if self.rng.chance(0.3) {
                let back =
                    self.notches.back().map(|n| n.0).unwrap_or(t) + self.rng.range(0.25, 0.7);
                let n = self.rng.int(1, 2);
                self.wheel(back, -dir * n);
                let again =
                    self.notches.back().map(|n| n.0).unwrap_or(t) + self.rng.range(0.2, 0.6);
                let n = self.rng.int(1, 3);
                self.wheel(again, dir * n);
            }
            busy_until = self.notches.back().map(|n| n.0).unwrap_or(t);
        } else {
            // A small tilt with a nudge of turn.
            let pitch = self.rng.sign() * self.rng.range(0.05, 0.14);
            let yaw = self.rng.range(-0.12, 0.12);
            self.drag(t, yaw, pitch);
            busy_until = self.turn.as_ref().map(|tr| tr.end()).unwrap_or(t);
        }
        self.next_gesture = busy_until + self.rng.range(0.45, 2.3) / self.pace;
    }

    /// Moves the camera and the cursor for this frame.
    fn update(&mut self, t: f32, g: &mut GameState) {
        while self.notches.front().is_some_and(|n| n.0 <= t) {
            let (_, dir) = self.notches.pop_front().unwrap();
            let next =
                crate::render::camera::zoom_target(g.cam_dist_target, dir, &Default::default());
            if next >= self.dist.0 && next <= self.dist.1 {
                g.cam_dist_target = next;
            }
        }
        if !self.still
            && self.turn.is_none()
            && self.notches.is_empty()
            && t >= self.next_gesture
            && t > 0.0
        {
            self.gesture(t, g);
        }
        if let Some(turn) = &self.turn {
            let (y, p) = turn.at(t);
            let (dy, dp) = (y - self.applied.0, p - self.applied.1);
            self.applied = (y, p);
            g.cam_yaw += dy;
            let before = g.cam_pitch;
            g.cam_pitch = crate::render::camera::clamp_pitch(g.cam_pitch + dp).clamp(0.42, 1.2);
            // The cursor goes where the drag takes it (see camera::drag_rotate).
            let px = -dy / crate::render::camera::DRAG_YAW_PER_PX;
            let py = -(g.cam_pitch - before) / crate::render::camera::DRAG_PITCH_PER_PX;
            let v = Self::view();
            self.cursor = (self.cursor + vec2(px, py)).clamp(v.point(), v.point() + v.size());
            self.pressed_until = t + 0.05;
            if t >= turn.end() {
                self.yaw_total += turn.yaw;
                self.turn = None;
            }
        }
        if let Some(gl) = &self.glide {
            let k = ((t - gl.t0) / (gl.t1 - gl.t0)).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - k).powi(3);
            let side = (gl.to - gl.from).perp().normalize_or_zero()
                * gl.bow
                * (std::f32::consts::PI * e).sin();
            self.cursor = gl.from.lerp(gl.to, e) + side;
            if k >= 1.0 {
                self.glide = None;
            }
        }
        self.marks.retain(|m| t - m.0 < 0.5);
    }

    /// Sends the cursor to `to`; returns when it gets there (and clicks).
    fn click(&mut self, t: f32, to: Vec2, red: bool) -> f32 {
        let from = self.cursor;
        let d = from.distance(to);
        let t1 = t + 0.12 + d / self.rng.range(900.0, 1500.0) + self.rng.range(0.0, 0.12);
        self.glide = Some(Glide {
            from,
            to,
            t0: t,
            t1,
            bow: self.rng.range(-0.08, 0.08) * d,
        });
        self.marks.push((t1, to, red));
        t1
    }

    fn draw(&self, t: f32) {
        if !self.show_cursor {
            return;
        }
        // Click crosses, as the classics draw them: yellow to walk, red to act.
        for &(at, p, red) in &self.marks {
            let age = t - at;
            if (0.0..crate::ui::CROSS_LIFE).contains(&age) {
                crate::ui::click_cross(p, age, red);
            }
        }
        // The arrow.
        let p = self.cursor.round();
        let pressed =
            t < self.pressed_until || self.marks.iter().any(|m| (0.0..0.1).contains(&(t - m.0)));
        let fill = if pressed {
            Color::new(0.85, 0.85, 0.85, 1.0)
        } else {
            WHITE
        };
        let pt = |x: f32, y: f32| p + vec2(x, y);
        let outline = [
            pt(0.0, 0.0),
            pt(0.0, 15.0),
            pt(4.0, 11.5),
            pt(7.0, 17.5),
            pt(9.5, 16.5),
            pt(6.5, 10.5),
            pt(11.0, 10.5),
        ];
        draw_triangle(outline[0], outline[1], outline[6], fill);
        draw_triangle(outline[2], outline[3], outline[4], fill);
        draw_triangle(outline[2], outline[4], outline[5], fill);
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            draw_line(a.x, a.y, b.x, b.y, 1.0, BLACK);
        }
    }
}

// ------------------------------------------------------------------------- demo

type Later = Box<dyn FnOnce(&mut GameState)>;

pub struct Demo {
    scene: String,
    secs: f32,
    shots: Vec<f32>,
    out: std::path::PathBuf,
    /// When the scene was staged (game time).
    staged_at: Option<f64>,
    started: bool,
    /// Scene-specific memory: the object or NPC being worked on.
    target: Option<usize>,
    /// `DRIFTMOOR_DEMO_ZOOM`: scales the starting camera distance (0.7 = closer).
    zoom: f32,
    seed: u64,
    hand: Hand,
    /// Things that happen when a click lands.
    later: Vec<(f32, Later)>,
    /// The camera of the last frame, to find where things are on screen.
    view_proj: Option<Mat4>,
    /// Scene time of the next click the script wants to make.
    next_click: f32,
    /// Scene step counter, for scripts that go through stages.
    step: u32,
    says: Vec<(f32, String)>,
    banner: Option<String>,
    name: String,
    /// `DRIFTMOOR_DEMO_BARE`: world only, across the whole frame.
    bare: bool,
    fovy: f32,
    title: Option<String>,
    title_scale: f32,
    sub: Option<String>,
    sub_scale: f32,
    title_lift: f32,
    /// `DRIFTMOOR_DEMO_CROP`: the band of rows the shots keep.
    crop: Option<(u32, u32)>,
    /// Staged crowd: bot index, its tile, what it says. Held in place every frame.
    crowd: Vec<(usize, TilePos, &'static str)>,
    crowd_spots: Vec<Spot>,
    /// Where the staged crowd looks (None: at the camera).
    crowd_look: Option<Vec3>,
}

impl Demo {
    pub fn from_env() -> Option<Self> {
        let scene = std::env::var("DRIFTMOOR_DEMO").ok()?;
        if !SCENES.contains(&scene.as_str()) {
            eprintln!(
                "DRIFTMOOR_DEMO: unknown scene {scene:?}; one of {}",
                SCENES.join(", ")
            );
            std::process::exit(2);
        }
        let env = |k: &str| std::env::var(k).ok();
        let secs = env("DRIFTMOOR_DEMO_SECS")
            .and_then(|v| v.parse().ok())
            .unwrap_or(8.0);
        let shots = env("DRIFTMOOR_DEMO_SHOTS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        let out = std::path::PathBuf::from(
            std::env::var_os("DRIFTMOOR_DEMO_OUT").unwrap_or_else(|| ".".into()),
        );
        std::fs::create_dir_all(&out).ok()?;
        // The demo character lives with the shots, never with the player's saves.
        let data = out.join("demo-data");
        let _ = std::fs::remove_dir_all(&data);
        // SAFETY: called once at startup, before the game starts any threads of its own.
        unsafe { std::env::set_var("DRIFTMOOR_DATA_DIR", &data) };
        let zoom = env("DRIFTMOOR_DEMO_ZOOM")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let seed = hash_str(&scene)
            ^ env("DRIFTMOOR_DEMO_SEED")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
                .wrapping_mul(0x9E37_79B9);
        let still = env("DRIFTMOOR_DEMO_STILL").is_some_and(|v| v != "0");
        let show_cursor = env("DRIFTMOOR_DEMO_CURSOR").is_none_or(|v| v != "0");
        let num = |k: &str| env(k).and_then(|v| v.trim().parse::<f32>().ok());
        let bare = env("DRIFTMOOR_DEMO_BARE").is_some_and(|v| v != "0");
        if bare {
            crate::ui::frame::set_full_view(true);
        }
        let says = env("DRIFTMOOR_DEMO_SAY")
            .unwrap_or_default()
            .split(';')
            .filter_map(|s| {
                let (t, text) = s.split_once(':')?;
                Some((t.trim().parse().ok()?, text.to_string()))
            })
            .collect();
        Some(Self {
            scene,
            secs,
            shots,
            out,
            staged_at: None,
            started: false,
            target: None,
            zoom,
            seed,
            hand: Hand::new(seed, still, show_cursor),
            later: Vec::new(),
            view_proj: None,
            next_click: 0.3,
            step: 0,
            says,
            banner: env("DRIFTMOOR_DEMO_BANNER"),
            name: env("DRIFTMOOR_DEMO_NAME").unwrap_or_else(|| "Demo".to_string()),
            bare,
            fovy: num("DRIFTMOOR_DEMO_FOV").unwrap_or(0.78),
            title: env("DRIFTMOOR_DEMO_TITLE").filter(|t| !t.is_empty()),
            title_scale: num("DRIFTMOOR_DEMO_TITLE_SCALE")
                .unwrap_or(6.0)
                .round()
                .max(1.0),
            sub: env("DRIFTMOOR_DEMO_SUB").filter(|t| !t.is_empty()),
            sub_scale: num("DRIFTMOOR_DEMO_SUB_SCALE")
                .unwrap_or(2.0)
                .round()
                .max(1.0),
            title_lift: num("DRIFTMOOR_DEMO_TITLE_LIFT").unwrap_or(0.0),
            crop: env("DRIFTMOOR_DEMO_CROP").and_then(|v| {
                let (y, h) = v.split_once(',')?;
                Some((y.trim().parse().ok()?, h.trim().parse().ok()?))
            }),
            crowd: Vec::new(),
            crowd_look: None,
            crowd_spots: Vec::new(),
        })
    }

    /// Vertical field of view for the camera.
    pub fn fovy(&self) -> f32 {
        self.fovy
    }

    /// Where an idle bot looks in a bare (banner) frame: about at the camera, each a
    /// little off, as if the crowd turned round for a photo.
    pub fn bot_look(&self, id: usize, at: Vec3, cam: &Camera3D) -> Option<Vec3> {
        if !self.bare {
            return None;
        }
        if let Some(l) = self.crowd_look {
            return Some(l);
        }
        let to_cam = vec3(cam.position.x - at.x, 0.0, cam.position.z - at.z).normalize_or_zero();
        let side = vec3(-to_cam.z, 0.0, to_cam.x);
        let wobble = ((hash_str(&id.to_string()) % 1000) as f32 / 1000.0 - 0.5) * 1.6;
        Some(at + to_cam * 4.0 + side * wobble * 4.0)
    }

    /// In a bare frame the player, when idle, faces the camera.
    pub fn player_look(&self, at: Vec3, cam_yaw: f32) -> Option<Vec3> {
        self.bare
            .then(|| at + vec3(cam_yaw.cos(), 0.0, cam_yaw.sin()) * 4.0)
    }

    /// The name the demo character logs in with.
    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// Seconds on the scene's clock (negative during the warm-up).
    fn clock(&self) -> f32 {
        self.staged_at
            .map(|s| (get_time() - s - WARMUP) as f32)
            .unwrap_or(-1.0)
    }

    /// Called at the start of every in-game frame.
    pub fn before_frame(&mut self, g: &mut GameState) {
        if self.staged_at.is_none() {
            crate::rng::seed(self.seed);
            self.stage(g);
            self.staged_at = Some(get_time());
        }
        let t = self.clock();
        if t >= 0.0 && !self.started {
            self.started = true;
            println!("DEMO-START");
            use std::io::Write;
            let _ = std::io::stdout().flush();
            if let Some(b) = self.banner.take() {
                g.help.announce(&b);
            }
        }
        // Nobody dies in a demo, and the guide never pops up.
        let max_hp = g.skills.get_level(Skill::Hitpoints);
        g.player_hp = g.player_hp.max(max_hp * 2 / 3);
        g.help.guide_page = None;
        g.run_energy = crate::rules::energy::MAX;
        g.prayer_points = g
            .prayer_points
            .max(30.0_f32.min(g.skills.get_level(Skill::Prayer) as f32));
        while let Some(i) = self.says.iter().position(|s| s.0 <= t) {
            let (_, text) = self.says.remove(i);
            let ticks = (8 + text.len() / 6).min(14) as u8;
            g.player_overhead = Some((text.clone(), ticks));
            g.chat_log.push(crate::types::ChatMessage {
                sender: Some(g.profile.clone()),
                text,
                is_trade: false,
                is_game: false,
                ..Default::default()
            });
        }
        while let Some(i) = self.later.iter().position(|l| l.0 <= t) {
            let (_, f) = self.later.remove(i);
            f(g);
        }
        self.hold_crowd(g);
        self.hand.update(t, g);
        self.script(g, t.max(0.0));
    }

    /// Keeps the staged crowd where it was put, saying its lines.
    fn hold_crowd(&self, g: &mut GameState) {
        for &(i, p, line) in &self.crowd {
            let Some(b) = g.bots.get_mut(i) else { continue };
            b.pos = p;
            b.prev_pos = p;
            b.path.clear();
            b.target_npc_id = None;
            b.target_obj_id = None;
            b.chat_cooldown = 1000;
            b.overhead_text = (!line.is_empty()).then(|| (line.to_string(), 10));
        }
    }

    /// The title as the player's own overhead text, only huge: yellow over the head
    /// with its black shadow, and the cyan line under it.
    fn draw_title(&self, player: Vec3) {
        let Some(title) = &self.title else { return };
        let Some(m) = self.view_proj else { return };
        let clip = m * vec4(player.x, player.y + 1.85, player.z, 1.0);
        if clip.w <= 0.01 {
            return;
        }
        let ndc = clip.truncate() / clip.w;
        let v = crate::ui::frame::view_rect();
        let head = vec2(
            v.x + (ndc.x + 1.0) * 0.5 * v.w,
            v.y + (1.0 - ndc.y) * 0.5 * v.h,
        );
        // The overhead text's own yellow (macroquad YELLOW, as in draw_hitsplats_and_name).
        let mut y = head.y - 14.0 - self.title_lift;
        if let Some(sub) = &self.sub {
            let cyan = Color::from_rgba(0, 255, 255, 255);
            pixel_text(sub, head.x, y, self.sub_scale, cyan);
            y -= 12.0 * self.sub_scale + 2.0 * self.title_scale;
        }
        pixel_text(title, head.x, y, self.title_scale, YELLOW);
    }

    /// Called after the frame is drawn: draws the cursor, saves shots and ends the demo.
    pub fn after_frame(&mut self, cam: &Camera3D, player: Vec3) {
        self.view_proj = Some(cam.matrix());
        let t = self.clock();
        self.draw_title(player);
        if let Some((y, h)) = self.crop {
            draw_edge(y as f32, h as f32);
        }
        self.hand.draw(t);
        if let Some(i) = self.shots.iter().position(|&s| t >= s) {
            let at = self.shots.remove(i);
            let file = self.out.join(format!("{}-{at}.png", self.scene));
            let shot = get_screen_data();
            match self.crop {
                Some((y, h)) => crop_rows(&shot, y, h).export_png(&file.to_string_lossy()),
                None => shot.export_png(&file.to_string_lossy()),
            }
        }
        if t >= self.secs && self.shots.is_empty() {
            println!("DEMO-END");
            std::process::exit(0);
        }
    }

    // --------------------------------------------------------------- helpers

    /// Where a tile is on screen (last frame's camera), if in the game view.
    fn on_screen(&self, tile: TilePos, height: f32) -> Option<Vec2> {
        let m = self.view_proj?;
        let clip = m * vec4(tile.x as f32 + 0.5, height, tile.y as f32 + 0.5, 1.0);
        if clip.w <= 0.01 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        let v = crate::ui::frame::view_rect();
        let p = vec2(
            v.x + (ndc.x + 1.0) * 0.5 * v.w,
            v.y + (1.0 - ndc.y) * 0.5 * v.h,
        );
        Hand::view().contains(p).then_some(p)
    }

    /// Clicks a screen spot; `f` happens when the click lands.
    fn click_at(
        &mut self,
        t: f32,
        at: Vec2,
        red: bool,
        f: impl FnOnce(&mut GameState) + 'static,
    ) -> f32 {
        let jitter = vec2(
            self.hand.rng.range(-3.0, 3.0),
            self.hand.rng.range(-3.0, 3.0),
        );
        let when = self.hand.click(t, at + jitter, red);
        self.later.push((when, Box::new(f)));
        when
    }

    /// Clicks to walk toward `goal`: a tile a few steps along the way that is on screen.
    fn walk_toward(&mut self, t: f32, g: &GameState, goal: TilePos, near: i32, far: i32) -> bool {
        let path: Vec<TilePos> = g
            .world
            .find_path(g.player_pos, goal, false)
            .into_iter()
            .collect();
        if path.is_empty() {
            return false;
        }
        let ahead = self.hand.rng.int(near, far) as usize;
        let mut i = ahead.min(path.len() - 1);
        loop {
            if let Some(p) = self.on_screen(path[i], 0.0) {
                let tile = path[i];
                self.click_at(t, p, false, move |g| {
                    g.apply_command(Command::WalkHere(tile))
                });
                // The camera follows a moment later, turning partly toward the walk.
                let dir = vec2(
                    (tile.x - g.player_pos.x) as f32,
                    (tile.y - g.player_pos.y) as f32,
                );
                if !self.hand.still
                    && self.hand.turn.is_none()
                    && dir.length() > 2.0
                    && self.hand.rng.chance(0.55)
                {
                    let behind = (-dir.y).atan2(-dir.x);
                    let diff = (behind - g.cam_yaw + std::f32::consts::PI)
                        .rem_euclid(std::f32::consts::TAU)
                        - std::f32::consts::PI;
                    self.hand.next_gesture = self.hand.next_gesture.max(t + 2.0);
                    let lag = self.hand.rng.range(0.5, 1.1);
                    let part = self.hand.rng.range(0.25, 0.55);
                    let when = t + lag;
                    // Queue the turn as a gesture that starts after the lag.
                    self.hand.drag(when, diff * part, 0.0);
                }
                return true;
            }
            if i == 0 {
                return false;
            }
            i -= 1;
        }
    }

    /// Clicks a monster (red cross) to attack it.
    fn click_npc(&mut self, t: f32, g: &GameState, id: usize) -> bool {
        let Some(n) = g.npcs.iter().find(|n| n.id == id) else {
            return false;
        };
        let h = 0.9 * npc_scale(n.kind);
        let Some(p) = self.on_screen(n.pos, h) else {
            return false;
        };
        self.click_at(t, p, true, move |g| g.apply_command(Command::AttackNpc(id)));
        true
    }

    /// The nearest walkable tile to `p` (searching outwards).
    fn walkable_near(g: &GameState, p: TilePos) -> TilePos {
        (0..12)
            .flat_map(|r| {
                (-r..=r)
                    .flat_map(move |dy| (-r..=r).map(move |dx| TilePos::new(p.x + dx, p.y + dy)))
            })
            .find(|t| g.world.is_tile_walkable(*t))
            .unwrap_or(p)
    }

    /// The object of a kind nearest to `near`, and a walkable tile beside it.
    fn object_near(
        g: &GameState,
        near: TilePos,
        want: impl Fn(ObjectKind) -> bool,
    ) -> Option<(usize, TilePos)> {
        g.world
            .objects
            .iter()
            .filter(|o| want(o.kind) && o.depleted_ticks == 0)
            .min_by_key(|o| o.pos.manhattan_distance(near))
            .map(|o| (o.id, o.pos))
    }

    fn label_pos(g: &GameState, name: &str) -> TilePos {
        g.world
            .labels
            .iter()
            .find(|l| l.name == name)
            .map(|l| l.pos)
            .unwrap_or_else(|| g.world.anchor("Millbrook start"))
    }

    fn npc_of(g: &GameState, kind: NpcKind) -> Option<(usize, TilePos)> {
        g.npcs
            .iter()
            .find(|n| n.kind == kind && n.is_alive())
            .map(|n| (n.id, n.pos))
    }

    /// Points the camera from the side of the line from `from` to `to`.
    fn face(g: &mut GameState, from: TilePos, to: TilePos, offset: f32) {
        let d = (to.x - from.x, to.y - from.y);
        if d != (0, 0) {
            g.cam_yaw = (d.0 as f32).atan2(-(d.1 as f32)) + offset;
        }
    }

    fn set_levels(g: &mut GameState, levels: &[(Skill, u32)]) {
        for &(skill, lvl) in levels {
            let need = crate::types::SkillSet::xp_for_level(lvl);
            let have = g.skills.get_xp(skill);
            if need > have {
                g.skills.add_xp(skill, need - have + 140);
            }
        }
        g.announce_level_ups();
        g.chat_log.retain(|m| !m.text.starts_with("Level up!"));
        g.player_firework_ticks = 0;
        g.player_hp = g.skills.get_level(Skill::Hitpoints);
        g.prayer_points = g.skills.get_level(Skill::Prayer) as f32;
    }

    fn bot_chatter(g: &mut GameState, lines: &[(usize, &str)]) {
        let names: Vec<&'static str> = g.bots.iter().map(|b| b.name).collect();
        for &(i, text) in lines {
            if let Some(name) = names.get(i) {
                g.chat_log.push(crate::types::ChatMessage {
                    sender: Some(name.to_string()),
                    text: text.to_string(),
                    is_trade: false,
                    is_game: false,
                    ..Default::default()
                });
            }
        }
    }

    /// A seasoned character with a mix of levels, gear and a quest under way.
    fn character(g: &mut GameState) {
        Self::set_levels(
            g,
            &[
                (Skill::Attack, 42),
                (Skill::Strength, 45),
                (Skill::Defence, 38),
                (Skill::Hitpoints, 44),
                (Skill::Ranged, 30),
                (Skill::Magic, 33),
                (Skill::Prayer, 31),
                (Skill::Woodcutting, 47),
                (Skill::Fishing, 41),
                (Skill::Mining, 39),
                (Skill::Cooking, 36),
                (Skill::Smithing, 29),
                (Skill::Firemaking, 34),
                (Skill::Crafting, 22),
                (Skill::Fletching, 25),
                (Skill::Agility, 21),
                (Skill::Thieving, 19),
            ],
        );
        for (slot, id) in [
            (EquipSlot::Weapon, ItemId::SteelScimitar),
            (EquipSlot::Head, ItemId::IronFullHelm),
            (EquipSlot::Body, ItemId::IronPlatebody),
            (EquipSlot::Legs, ItemId::IronPlatelegs),
            (EquipSlot::Shield, ItemId::WoodenShield),
        ] {
            g.equipment.worn.insert(
                slot,
                ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                },
            );
        }
        for (id, n) in [
            (ItemId::Shrimps, 4),
            (ItemId::Coins, 18_450),
            (ItemId::Egg, 1),
            (ItemId::BucketOfMilk, 1),
        ] {
            g.inventory.add_or_overflow(id, n);
        }
        g.quests.harvest_feast = QuestStatus::InProgress;
        g.quests.wool_for_the_weaver = QuestStatus::Completed;
        g.quests.the_sealed_letter = QuestStatus::Completed;
        g.running = true;
        g.help.guide_page = None;
        g.help.guide_seen = true;
        g.chat_log.clear();
        g.log_game("Welcome to Driftmoor.");
        // A little of the bots' usual public chatter (their own lines, see bots.rs).
        Self::bot_chatter(
            g,
            &[
                (1, "selling cowhides 100gp ea!"),
                (4, "anyone got food?"),
                (2, "selling willow logs 35gp ea"),
                (5, "buying wyrm bones 10k"),
            ],
        );
    }

    /// A maxed-out account: 99s nearly everywhere, the best gear, every quest done.
    fn maxed(g: &mut GameState) {
        let levels: Vec<(Skill, u32)> = Skill::ALL
            .iter()
            .map(|&s| {
                let lvl = match s {
                    Skill::Agility => 91,
                    Skill::Runebinding => 88,
                    Skill::Construction => 86,
                    Skill::Hunter => 93,
                    Skill::Slayer => 96,
                    Skill::Thieving => 94,
                    _ => 99,
                };
                (s, lvl)
            })
            .collect();
        Self::set_levels(g, &levels);
        for (slot, id) in [
            (EquipSlot::Weapon, ItemId::VoidlashWhip),
            (EquipSlot::Head, ItemId::StarmetalFullHelmG),
            (EquipSlot::Body, ItemId::WarlordChestplate),
            (EquipSlot::Legs, ItemId::WarlordTassets),
            (EquipSlot::Shield, ItemId::StarmetalKiteshield),
            (EquipSlot::Cape, ItemId::EmberCape),
        ] {
            g.equipment.worn.insert(
                slot,
                ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                },
            );
        }
        g.inventory = crate::items::Inventory::default();
        for (id, n) in [
            (ItemId::Coins, 4_812_330),
            (ItemId::VenomfangDagger, 1),
            (ItemId::Kebab, 5),
            (ItemId::FireRune, 2000),
            (ItemId::AirRune, 1500),
            (ItemId::MindRune, 800),
            (ItemId::DeathRune, 400),
        ] {
            g.inventory.add_or_overflow(id, n);
        }
        g.quests.harvest_feast = QuestStatus::Completed;
        g.quests.wool_for_the_weaver = QuestStatus::Completed;
        g.quests.the_sealed_letter = QuestStatus::Completed;
        g.quests.goblin_truce = QuestStatus::Completed;
        g.quests.wyrmbane = QuestStatus::InProgress;
        g.running = true;
        g.help.guide_page = None;
        g.help.guide_seen = true;
        g.chat_log.clear();
        g.log_game("Welcome to Driftmoor.");
    }

    /// Brings `n` bots to tiles around `at`, some with something to say.
    fn gather_bots(g: &mut GameState, at: TilePos, n: usize, lines: &[&str]) {
        let spots = [
            (3, 2),
            (-3, 3),
            (5, -2),
            (-4, -3),
            (1, 5),
            (6, 4),
            (-6, 1),
            (2, -5),
            (-2, 6),
            (7, -1),
        ];
        for i in 0..n.min(g.bots.len()).min(spots.len()) {
            let p = Self::walkable_near(g, TilePos::new(at.x + spots[i].0, at.y + spots[i].1));
            let b = &mut g.bots[i];
            b.pos = p;
            b.prev_pos = p;
            b.path.clear();
            b.overhead_text = lines
                .get(i)
                .map(|l| (l.to_string(), 12))
                .filter(|l| !l.0.is_empty());
        }
    }

    // --------------------------------------------------------------- staging

    fn stage(&mut self, g: &mut GameState) {
        let endgame = matches!(
            self.scene.as_str(),
            "boss"
                | "map"
                | "pits"
                | "crypts"
                | "keep"
                | "blight"
                | "clash"
                | "market"
                | "skills"
                | "pkers"
                | "dragon"
                | "teams"
        );
        if endgame {
            Self::maxed(g);
        } else {
            Self::character(g);
        }
        g.ui.active_tab = SidebarTab::Inventory;
        g.cam_pitch = 0.72;
        let zoom = self.zoom;
        let set_dist = |g: &mut GameState, d: f32| {
            g.cam_dist = d * zoom;
            g.cam_dist_target = d * zoom;
        };
        if std::env::var("DRIFTMOOR_DEMO_MUSIC").is_ok_and(|v| v == "0") && !g.settings.music_muted
        {
            g.apply_command(Command::ToggleMuteMusic);
        }
        let hand = &mut self.hand;
        match self.scene.as_str() {
            "town" => {
                // Millbrook's courtyard, with the town's bots about.
                let at = Self::walkable_near(g, TilePos::new(848, 619));
                g.teleport_player(at);
                Self::gather_bots(
                    g,
                    at,
                    10,
                    &[
                        "selling cowhides 100gp ea!",
                        "",
                        "str lvls?",
                        "",
                        "bank sale!",
                        "",
                        "almost next lvl!",
                        "",
                        "free armour trimming!!",
                        "wc lvls?",
                    ],
                );
                g.ui.active_tab = SidebarTab::Skills;
                set_dist(g, 14.0);
                g.cam_pitch = 0.78;
                g.cam_yaw = 3.75;
                g.running = false;
                hand.dist = (10.0, 22.0);
                hand.yaw_room = 1.2;
            }
            "explore" => {
                // Out of Millbrook toward the river and the bridge.
                let from = Self::walkable_near(g, TilePos::new(846, 614));
                g.teleport_player(from);
                g.ui.active_tab = SidebarTab::Inventory;
                set_dist(g, 15.0);
                g.cam_pitch = 0.68;
                g.cam_yaw = 2.4;
                g.running = false;
                hand.dist = (9.0, 26.0);
                hand.pace = 1.3;
            }
            "chop" | "fish" | "mine" => {
                let (near, want): (TilePos, fn(ObjectKind) -> bool) = match self.scene.as_str() {
                    "chop" => (
                        std::env::var("DRIFTMOOR_DEMO_AT")
                            .ok()
                            .and_then(|v| {
                                let (x, y) = v.split_once(',')?;
                                Some(TilePos::new(x.parse().ok()?, y.parse().ok()?))
                            })
                            .unwrap_or(TilePos::new(745, 598)),
                        |k| {
                            matches!(
                                k,
                                ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree
                            )
                        },
                    ),
                    "fish" => (TilePos::new(866, 612), |k| k == ObjectKind::FishingSpotNet),
                    _ => (Self::label_pos(g, "Rimwick mine"), |k| {
                        matches!(
                            k,
                            ObjectKind::CopperRock | ObjectKind::TinRock | ObjectKind::IronRock
                        )
                    }),
                };
                if let Some((id, pos)) = Self::object_near(g, near, want) {
                    let stand = [(-1, 0), (0, 1), (1, 0), (0, -1)]
                        .iter()
                        .map(|(dx, dy)| TilePos::new(pos.x + dx, pos.y + dy))
                        .find(|p| g.world.is_tile_walkable(*p))
                        .unwrap_or(pos);
                    // Start a couple of steps away so the clip opens with the walk up.
                    let start = Self::walkable_near(
                        g,
                        TilePos::new(
                            stand.x + (stand.x - pos.x) * 3,
                            stand.y + (stand.y - pos.y) * 3,
                        ),
                    );
                    g.teleport_player(start);
                    self.target = Some(id);
                    Self::face(g, stand, pos, 0.6);
                }
                let tool = match self.scene.as_str() {
                    "chop" => ItemId::BronzeAxe,
                    "fish" => ItemId::SmallFishingNet,
                    _ => ItemId::BronzePickaxe,
                };
                g.inventory.add_or_overflow(tool, 1);
                g.ui.active_tab = SidebarTab::Skills;
                set_dist(g, 9.0);
                g.cam_pitch = if self.scene == "chop" { 0.48 } else { 0.62 };
                hand.dist = (6.5, 14.0);
                hand.yaw_room = 0.9;
            }
            "combat" => {
                let fields = Self::label_pos(g, "Goblin fields");
                let near = g
                    .npcs
                    .iter()
                    .filter(|n| n.kind == NpcKind::Goblin && n.is_alive())
                    .min_by_key(|n| n.pos.manhattan_distance(fields))
                    .map(|n| (n.id, n.pos));
                if let Some((id, pos)) = near {
                    let start = Self::walkable_near(g, TilePos::new(pos.x - 3, pos.y + 1));
                    g.teleport_player(start);
                    self.target = Some(id);
                    g.cam_yaw = side_on_yaw((start.x - pos.x) as f32, (start.y - pos.y) as f32);
                }
                g.ui.active_tab = SidebarTab::Combat;
                set_dist(g, 9.5);
                g.cam_pitch = 0.66;
                hand.dist = (6.5, 14.0);
                hand.yaw_room = 1.0;
            }
            "quest" => {
                let at = Self::walkable_near(g, g.world.anchor("Millbrook start"));
                g.teleport_player(at);
                Self::gather_bots(g, at, 4, &[]);
                g.ui.active_tab = SidebarTab::Quests;
                g.quests.wool_for_the_weaver = QuestStatus::InProgress;
                g.quests.goblin_truce = QuestStatus::Completed;
                g.inventory.add_or_overflow(ItemId::Wool, 4);
                set_dist(g, 14.0);
                g.cam_yaw = 0.9;
                hand.still = true;
                hand.show_cursor = false;
            }
            "boss" => {
                g.equipment.worn.insert(
                    EquipSlot::Shield,
                    ItemStack {
                        id: ItemId::AntiDragonShield,
                        amount: 1,
                        noted: false,
                    },
                );
                g.equipment.worn.insert(
                    EquipSlot::Body,
                    ItemStack {
                        id: ItemId::StarmetalPlatebodyG,
                        amount: 1,
                        noted: false,
                    },
                );
                g.equipment.worn.insert(
                    EquipSlot::Legs,
                    ItemStack {
                        id: ItemId::StarmetalPlatelegsG,
                        amount: 1,
                        noted: false,
                    },
                );
                let want = std::env::var("DRIFTMOOR_DEMO_BOSS").unwrap_or_else(|_| "Vyrnax".into());
                if let Some(n) = g
                    .npcs
                    .iter()
                    .find(|n| n.kind.stats().name.eq_ignore_ascii_case(&want))
                {
                    let (id, pos) = (n.id, n.pos);
                    let start = Self::walkable_near(g, TilePos::new(pos.x - 7, pos.y + 1));
                    g.teleport_player(start);
                    self.target = Some(id);
                    g.cam_yaw = side_on_yaw((start.x - pos.x) as f32, (start.y - pos.y) as f32);
                }
                g.ui.active_tab = SidebarTab::Magic;
                set_dist(g, 13.0);
                g.cam_pitch = 0.55;
                hand.dist = (9.0, 18.0);
                hand.yaw_room = 0.8;
            }
            "map" => {
                let at = Self::walkable_near(g, Self::label_pos(g, "Millbrook"));
                g.teleport_player(at);
                set_dist(g, 16.0);
                hand.still = true;
            }
            "pits" => {
                // Straight into a later wave of the Ember Pits.
                g.teleport_player(crate::pvm::EMBER_PIT_ARENA);
                let wave = std::env::var("DRIFTMOOR_DEMO_WAVE")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(4u8)
                    .clamp(1, 5);
                g.pvm.ember_pit_wave = wave;
                g.spawn_ember_wave();
                // This wave is half done already, so Magmaw turns up within the clip.
                let ids = g.pvm.ember_wave_npcs.clone();
                for n in g
                    .npcs
                    .iter_mut()
                    .filter(|n| ids.contains(&n.id) && n.kind != NpcKind::Magmaw)
                {
                    n.current_hp = (n.kind.stats().max_hp / 4).max(1);
                }
                g.log_game("Wave 1 of 5: Survive the Ember Pits! Magmaw waits at the end.");
                for w in 2..=wave {
                    g.log_game(if w == 5 {
                        "Final wave: Magmaw rises from the lava!".to_string()
                    } else {
                        format!("Wave {w} of 5.")
                    });
                }
                g.active_prayers.insert(Prayer::WardMagic);
                g.active_prayers.insert(Prayer::TitansMight);
                g.ui.active_tab = SidebarTab::Prayer;
                set_dist(g, 15.0);
                g.cam_pitch = 0.8;
                g.cam_yaw = 1.2;
                hand.dist = (10.0, 22.0);
                hand.pace = 1.2;
            }
            "crypts" => {
                // Five brothers down; the last one stands between you and the chest.
                g.pvm.crypt_kills = [true, true, true, true, true, false];
                for (i, kind) in [
                    NpcKind::Morvane,
                    NpcKind::Ulrich,
                    NpcKind::Kessa,
                    NpcKind::Brannoc,
                    NpcKind::Sylas,
                ]
                .into_iter()
                .enumerate()
                {
                    if let Some(n) = g.npcs.iter_mut().find(|n| n.kind == kind) {
                        n.current_hp = 0;
                        n.respawn_timer = 400 + i as u32;
                    }
                }
                let (id, pos) =
                    Self::npc_of(g, NpcKind::Ezrin).unwrap_or((0, TilePos::new(1124, 560)));
                // He's nearly done for already.
                if let Some(n) = g.npcs.iter_mut().find(|n| n.id == id) {
                    n.current_hp = 6;
                }
                let start = Self::walkable_near(g, TilePos::new(pos.x - 4, pos.y + 2));
                g.teleport_player(start);
                self.target = Some(id);
                g.log_game("You feel the crypt's curse weaken. (5/6 brothers)");
                g.active_prayers.insert(Prayer::WardMagic);
                g.ui.active_tab = SidebarTab::Equipment;
                set_dist(g, 12.0);
                g.cam_pitch = 0.78;
                g.cam_yaw = side_on_yaw((start.x - pos.x) as f32, (start.y - pos.y) as f32);
                hand.dist = (8.0, 18.0);
            }
            "keep" => {
                // Ten killcount, at the Keep door; Warlord Grukk waits inside.
                g.keep.keep_kc = 10;
                for k in 7..=10 {
                    g.log_game(format!("Keep killcount: {k}/10"));
                }
                if let Some((_, door)) =
                    Self::object_near(g, crate::keep::KEEP_EXIT, |k| k == ObjectKind::KeepDoor)
                {
                    let start = Self::walkable_near(g, TilePos::new(door.x - 3, door.y + 1));
                    g.teleport_player(start);
                    Self::face(g, start, door, 0.9);
                }
                g.equipment.worn.insert(
                    EquipSlot::Weapon,
                    ItemStack {
                        id: ItemId::VenomfangDagger,
                        amount: 1,
                        noted: false,
                    },
                );
                g.inventory.add_or_overflow(ItemId::VoidlashWhip, 1);
                g.ui.active_tab = SidebarTab::Inventory;
                set_dist(g, 12.0);
                g.cam_pitch = 0.82;
                hand.dist = (8.5, 17.0);
                hand.pace = 0.8;
            }
            "blight" => {
                // Deep in the Blightlands by an obelisk, with the PKers closing in.
                let obelisk = g
                    .world
                    .objects
                    .iter()
                    .filter(|o| o.kind == ObjectKind::Transport(TransportKind::Obelisk))
                    .min_by_key(|o| o.pos.manhattan_distance(TilePos::new(790, 330)))
                    .map(|o| o.pos)
                    .unwrap_or(TilePos::new(790, 330));
                let at = Self::walkable_near(g, TilePos::new(obelisk.x + 3, obelisk.y + 2));
                g.teleport_player(at);
                let spots = [(4, -3), (-3, 4), (6, 2), (-5, -2), (2, 6)];
                let mut k = 0;
                for b in g
                    .bots
                    .iter_mut()
                    .filter(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
                {
                    if let Some(s) = spots.get(k) {
                        let p = TilePos::new(at.x + s.0, at.y + s.1);
                        b.pos = p;
                        b.prev_pos = p;
                        b.path.clear();
                    }
                    k += 1;
                }
                for i in 0..g.bots.len() {
                    let p = g.bots[i].pos;
                    if g.world.is_blightlands(p) && !g.world.is_tile_walkable(p) {
                        let q = Self::walkable_near(g, p);
                        g.bots[i].pos = q;
                        g.bots[i].prev_pos = q;
                    }
                }
                g.active_prayers.insert(Prayer::WardMelee);
                g.inventory.add_or_overflow(ItemId::Kebab, 6);
                g.ui.active_tab = SidebarTab::Inventory;
                set_dist(g, 13.0);
                g.cam_pitch = 0.76;
                Self::face(g, at, obelisk, 2.2);
                hand.dist = (9.0, 20.0);
                hand.pace = 1.3;
            }
            "clash" => {
                // A Banner Clash match: you're Azure, near the Crimson standard.
                let (_, msg) = g.cw.start_match(CwTeam::Azure);
                g.log_game(msg);
                g.cw.azure_score = 1;
                g.cw.crimson_score = 2;
                g.cw.ticks_remaining = 171;
                let base = banner_clash::CRIMSON_BASE_POS;
                let at = Self::walkable_near(g, TilePos::new(base.x - 5, base.y - 2));
                g.teleport_player(at);
                let azure = (60, 110, 225);
                let crimson = (200, 45, 40);
                let spots = [
                    (-2, 2),
                    (-6, 0),
                    (1, -3),
                    (-3, -5),
                    (-8, -4),
                    (2, 2),
                    (-1, -1),
                    (-7, 3),
                    (-10, -2),
                    (-4, 4),
                ];
                for (i, s) in spots.iter().enumerate() {
                    let p = Self::walkable_near(g, TilePos::new(at.x + s.0, at.y + s.1));
                    if let Some(b) = g.bots.get_mut(i) {
                        b.pos = p;
                        b.prev_pos = p;
                        b.path.clear();
                        b.shirt_color = if i % 2 == 0 { crimson } else { azure };
                        b.overhead_text = None;
                    }
                }
                g.bots[2].overhead_text = Some(("get the flag!!".to_string(), 10));
                g.ui.active_tab = SidebarTab::Combat;
                set_dist(g, 14.0);
                g.cam_pitch = 0.82;
                Self::face(g, at, base, 1.9);
                hand.dist = (10.0, 22.0);
                hand.pace = 1.2;
            }
            "market" => {
                // The Trading Post, with six offers on the go.
                let post = Self::label_pos(g, "Trading Post");
                let booth = Self::object_near(g, post, |k| k == ObjectKind::MarketBooth)
                    .map(|o| o.1)
                    .unwrap_or(post);
                let at = Self::walkable_near(g, TilePos::new(booth.x, booth.y + 1));
                g.teleport_player(at);
                Self::gather_bots(
                    g,
                    at,
                    8,
                    &[
                        "",
                        "selling full starmetal 180k!!",
                        "",
                        "buying wyrm bones 10k",
                        "",
                        "",
                        "price check whip?",
                        "",
                    ],
                );
                // Six offers part-way through (as if placed a while ago).
                for (slot, (item, is_buy, total, filled)) in [
                    (ItemId::DragonBones, false, 340, 212),
                    (ItemId::WillowLogs, false, 1200, 1200),
                    (ItemId::StarmetalKiteshield, false, 1, 0),
                    (ItemId::Kebab, true, 500, 167),
                    (ItemId::StarmetalPlatebody, true, 1, 1),
                    (ItemId::DeathRune, true, 2000, 840),
                ]
                .into_iter()
                .enumerate()
                {
                    let price_each = crate::economy::TradingPost::market_guide_price(item);
                    g.market.offers.push(crate::economy::MarketOffer {
                        slot,
                        item,
                        is_buy,
                        price_each,
                        quantity_total: total,
                        quantity_filled: filled,
                        coins_or_items_ready: if is_buy { filled } else { filled * price_each },
                        coins_back: 0,
                    });
                }
                g.ui.market_open = true;
                g.window_anchor = Some(g.player_pos);
                g.log_game("Placed Trading Post Sell offer: 340x Dragon bones.");
                Self::bot_chatter(
                    g,
                    &[
                        (1, "selling full starmetal 180k!!"),
                        (3, "buying wyrm bones 10k"),
                    ],
                );
                set_dist(g, 14.0);
                hand.still = true;
            }
            "skills" => {
                // A maxed account at the Ashford bank, among the bank-standers.
                let bank = g.world.anchor("Ashford west bank");
                let at = Self::walkable_near(g, TilePos::new(bank.x, bank.y + 1));
                g.teleport_player(at);
                Self::gather_bots(
                    g,
                    at,
                    8,
                    &[
                        "",
                        "gz on 99!!",
                        "",
                        "",
                        "selling starmetal sabre 25.5k!!",
                        "",
                        "",
                        "nice total",
                    ],
                );
                Self::bot_chatter(
                    g,
                    &[
                        (1, "gz on 99!!"),
                        (4, "selling starmetal sabre 25.5k!!"),
                        (7, "nice total"),
                    ],
                );
                g.ui.active_tab = SidebarTab::Inventory;
                set_dist(g, 11.0);
                g.cam_pitch = 0.7;
                g.cam_yaw = 2.2;
                hand.dist = (8.0, 16.0);
                hand.pace = 0.7;
            }
            "lineup" => {
                // Banner: Millbrook's regulars lined up across the courtyard.
                // On the east bank looking back over the river at the town.
                let at = Self::walkable_near(g, banner_at().unwrap_or(TilePos::new(877, 592)));
                g.teleport_player(at);
                g.cam_yaw = 0.0;
                g.cam_pitch = 0.6;
                set_dist(g, 14.0);
                self.stage_crowd(g, at, LINEUP);
            }
            "pkers" => {
                // Banner: just over the ditch where the road heads north, PKers waiting.
                let at = Self::walkable_near(
                    g,
                    banner_at().unwrap_or(TilePos::new(746, crate::world::BLIGHT_DITCH_Y - 1)),
                );
                g.teleport_player(at);
                g.cam_yaw = std::f32::consts::FRAC_PI_2;
                g.cam_pitch = 0.6;
                set_dist(g, 14.0);
                self.stage_crowd(g, at, PKERS);
            }
            "dragon" => {
                // Banner: everyone turned up for Vyrnax.
                let wyrm = g
                    .npcs
                    .iter()
                    .find(|n| n.kind == NpcKind::Vyrnax)
                    .map(|n| (n.id, n.pos));
                let (id, pos) = wyrm.unwrap_or((0, g.player_pos));
                let at = Self::walkable_near(
                    g,
                    banner_at().unwrap_or(TilePos::new(pos.x - 6, pos.y + 1)),
                );
                g.teleport_player(at);
                self.target = Some(id);
                g.equipment.worn.insert(
                    EquipSlot::Shield,
                    ItemStack {
                        id: ItemId::AntiDragonShield,
                        amount: 1,
                        noted: false,
                    },
                );
                g.cam_yaw = side_on_yaw((at.x - pos.x) as f32, (at.y - pos.y) as f32);
                g.cam_pitch = 0.5;
                set_dist(g, 15.0);
                self.crowd_look = Some(vec3(pos.x as f32 + 0.5, 0.0, pos.y as f32 + 0.5));
                self.stage_crowd(g, at, DRAGON);
            }
            "teams" => {
                // Banner: Banner Clash, Crimson on one side and Azure on the other.
                let (_, msg) = g.cw.start_match(CwTeam::Azure);
                g.log_game(msg);
                let (a, c) = (banner_clash::AZURE_BASE_POS, banner_clash::CRIMSON_BASE_POS);
                let mid = TilePos::new((a.x + c.x) / 2, (a.y + c.y) / 2);
                let at = Self::walkable_near(g, banner_at().unwrap_or(mid));
                g.teleport_player(at);
                // Look across the field: Crimson's standard on the left, Azure's on the right.
                let (dx, dy) = ((c.x - a.x) as f32, (c.y - a.y) as f32);
                g.cam_yaw = (-dx).atan2(dy);
                g.cam_pitch = 0.6;
                set_dist(g, 19.0);
                self.stage_crowd(g, at, TEAMS);
                let (azure, crimson) = ((60, 110, 225), (200, 45, 40));
                for &(i, _, _) in &self.crowd {
                    let left = TEAMS
                        .iter()
                        .find(|t| t.0 == g.bots[i].name)
                        .is_some_and(|t| t.1 < 0.0);
                    g.bots[i].shirt_color = if left { crimson } else { azure };
                }
            }
            _ => {}
        }
        // Banner framing overrides.
        let num = |k: &str| {
            std::env::var(k)
                .ok()
                .and_then(|v| v.trim().parse::<f32>().ok())
        };
        if let Some(y) = num("DRIFTMOOR_DEMO_YAW") {
            g.cam_yaw = y;
        }
        if let Some(p) = num("DRIFTMOOR_DEMO_PITCH") {
            g.cam_pitch = p;
        }
        if let Some(d) = num("DRIFTMOOR_DEMO_DIST") {
            set_dist(g, d);
        }
        if !self.crowd.is_empty() {
            // The crowd was placed for the default heading: place it again for this one.
            let spots: Vec<_> = self.crowd_spots.clone();
            self.crowd.clear();
            self.stage_crowd(g, g.player_pos, &spots);
            self.clear_foreground(g);
            self.hand.still = true;
            self.hand.show_cursor = false;
        }
    }

    /// Sends anyone not in the crowd who stands in front of or among the crowd off to
    /// the back, so nobody walks into the picture or muddles whose name is whose.
    fn clear_foreground(&self, g: &mut GameState) {
        let at = g.player_pos;
        let (fx, fy) = (-g.cam_yaw.cos(), -g.cam_yaw.sin());
        let back_of = |p: TilePos| (p.x - at.x) as f32 * fx + (p.y - at.y) as f32 * fy;
        let push = |g: &GameState, p: TilePos| {
            let b = back_of(p);
            Self::walkable_near(
                g,
                TilePos::new(
                    p.x + (fx * (16.0 - b)).round() as i32,
                    p.y + (fy * (16.0 - b)).round() as i32,
                ),
            )
        };
        for i in 0..g.npcs.len() {
            let n = &g.npcs[i];
            if Some(n.id) == self.target
                || n.pos.chebyshev_distance(at) > 18
                || back_of(n.pos) > 7.0
            {
                continue;
            }
            let p = push(g, n.pos);
            let n = &mut g.npcs[i];
            (n.pos, n.prev_pos) = (p, p);
        }
        for i in 0..g.bots.len() {
            let b = &g.bots[i];
            if self.crowd.iter().any(|c| c.0 == i)
                || b.pos.chebyshev_distance(at) > 18
                || back_of(b.pos) > 7.0
            {
                continue;
            }
            let p = push(g, b.pos);
            let b = &mut g.bots[i];
            (b.pos, b.prev_pos) = (p, p);
            b.path.clear();
        }
    }

    /// Puts named bots round the player, given in camera terms: `across` tiles to the
    /// right of the screen and `back` tiles away from the camera, each with a line.
    fn stage_crowd(&mut self, g: &mut GameState, at: TilePos, spots: &[Spot]) {
        self.crowd_spots = spots.to_vec();
        let (fx, fy) = (-g.cam_yaw.cos(), -g.cam_yaw.sin());
        let (rx, ry) = (-fy, fx);
        for &(name, across, back, line) in spots {
            let Some(i) = g.bots.iter().position(|b| b.name == name) else {
                continue;
            };
            let want = TilePos::new(
                at.x + (rx * across + fx * back).round() as i32,
                at.y + (ry * across + fy * back).round() as i32,
            );
            let mut p = Self::walkable_near(g, want);
            // Never two on one tile, nor on the player.
            let mut k = 1;
            while p == at || self.crowd.iter().any(|c| c.1 == p) {
                p = Self::walkable_near(
                    g,
                    TilePos::new(want.x + k % 3 - 1, want.y + k / 3 % 3 - 1),
                );
                k += 1;
                if k > 20 {
                    break;
                }
            }
            self.crowd.push((i, p, line));
        }
        self.hold_crowd(g);
    }

    // --------------------------------------------------------------- scripts

    /// The scene's timeline: what the player does at time `t` (the hand turns the
    /// camera by itself; see `Hand`).
    fn script(&mut self, g: &mut GameState, t: f32) {
        let idle = |g: &GameState| g.pending_interaction.is_none() && g.player_path.is_empty();
        match self.scene.as_str() {
            "town" => {
                // Wander about the courtyard, clicking here and there.
                if t >= self.next_click {
                    let r = &mut self.hand.rng;
                    let goal = TilePos::new(847 + r.int(-4, 4), 615 + r.int(-4, 3));
                    let goal = Self::walkable_near(g, goal);
                    if self.walk_toward(t, g, goal, 2, 6) {
                        self.next_click = t + self.hand.rng.range(2.2, 4.0);
                    } else {
                        self.next_click = t + 0.3;
                    }
                }
            }
            "explore" => {
                // Toward the bridge and over the river, clicking ahead every so often.
                if t >= self.next_click {
                    let goal = if g.player_pos.x < 862 {
                        TilePos::new(866, 610)
                    } else {
                        TilePos::new(892, 604)
                    };
                    let goal = Self::walkable_near(g, goal);
                    self.next_click = t + if self.walk_toward(t, g, goal, 5, 10) {
                        self.hand.rng.range(1.6, 3.2)
                    } else {
                        0.4
                    };
                }
            }
            "chop" | "fish" | "mine" => {
                if let Some(id) = self.target {
                    if (idle(g) && t >= self.next_click) || self.step == 0 {
                        let depleted = g
                            .world
                            .objects
                            .iter()
                            .find(|o| o.id == id)
                            .map(|o| o.depleted_ticks > 0)
                            .unwrap_or(true);
                        let id = if depleted {
                            let kind = g.world.objects.iter().find(|o| o.id == id).map(|o| o.kind);
                            Self::object_near(g, g.player_pos, |k| Some(k) == kind)
                                .map(|o| o.0)
                                .unwrap_or(id)
                        } else {
                            id
                        };
                        self.target = Some(id);
                        let pos = g.world.objects.iter().find(|o| o.id == id).map(|o| o.pos);
                        let h = if self.scene == "chop" { 1.4 } else { 0.3 };
                        if let Some(p) = pos.and_then(|p| self.on_screen(p, h)) {
                            self.click_at(t, p, true, move |g| {
                                g.apply_command(Command::InteractObject(id))
                            });
                            self.step += 1;
                            self.next_click = t + 1.5;
                        }
                    }
                }
                // Keep the inventory from filling up mid-clip.
                if g.inventory.slots.iter().all(|s| s.is_some()) {
                    if let Some(i) = g.inventory.slots.iter().rposition(|s| {
                        s.is_some_and(|s| {
                            matches!(
                                s.id,
                                ItemId::Logs
                                    | ItemId::OakLogs
                                    | ItemId::WillowLogs
                                    | ItemId::RawShrimps
                                    | ItemId::CopperOre
                                    | ItemId::TinOre
                                    | ItemId::IronOre
                            )
                        })
                    }) {
                        g.inventory.slots[i] = None;
                    }
                }
            }
            "combat" => {
                let Some(id) = self.target else { return };
                let alive = g.npcs.iter().any(|n| n.id == id && n.is_alive());
                if !alive {
                    // On to the next goblin.
                    self.target = g
                        .npcs
                        .iter()
                        .filter(|n| n.kind == NpcKind::Goblin && n.is_alive() && n.id != id)
                        .min_by_key(|n| n.pos.manhattan_distance(g.player_pos))
                        .map(|n| n.id);
                    self.next_click = t + self.hand.rng.range(0.4, 0.9);
                } else if idle(g) && t >= self.next_click && self.click_npc(t, g, id) {
                    self.next_click = t + 1.2;
                }
            }
            "quest" => {
                g.ui.quest_journal = if t < 0.8 {
                    None
                } else if t < self.secs * 0.55 {
                    Some(QuestId::HarvestFeast)
                } else {
                    Some(QuestId::WoolForTheWeaver)
                };
            }
            "boss" => {
                let Some(id) = self.target else { return };
                if let Some(n) = g.npcs.iter_mut().find(|n| n.id == id) {
                    n.target_player = true;
                    // It stops a few steps off (its body is huge), and the fight stays
                    // at spell range so both stay in view.
                    if n.pos.chebyshev_distance(g.player_pos) <= 4 {
                        n.frozen_ticks = n.frozen_ticks.max(3);
                    }
                    // The dragon fights all the way through the clip.
                    let max = n.kind.stats().max_hp;
                    n.current_hp = n.current_hp.max(max / 3);
                }
                if self.step == 0 && t > 0.2 {
                    // Pick the spell, then the dragon.
                    self.click_at(t, vec2(770.0, 300.0), true, |_| {});
                    self.step = 1;
                    self.next_click = t + 0.8;
                } else if self.step == 1 && t >= self.next_click && self.click_npc(t, g, id) {
                    self.step = 2;
                }
                if self.step == 2 && g.attack_cooldown == 0 && self.later.is_empty() {
                    g.apply_command(Command::CastOn(
                        driftmoor_core::spells::CombatSpell::FlameBolt,
                        id,
                    ));
                }
            }
            "map" => self.script_map(t),
            "pits" => {
                // Fight whatever the wave throws at you; Magmaw lives to the end.
                let wave: Vec<usize> = g.pvm.ember_wave_npcs.clone();
                for n in g.npcs.iter_mut().filter(|n| wave.contains(&n.id)) {
                    n.target_player = true;
                    if n.kind == NpcKind::Magmaw {
                        let max = n.kind.stats().max_hp;
                        n.current_hp = n.current_hp.max(max / 4);
                    }
                }
                let target_alive = self
                    .target
                    .is_some_and(|id| g.npcs.iter().any(|n| n.id == id && n.is_alive()));
                if !target_alive && t >= self.next_click {
                    let next = g
                        .npcs
                        .iter()
                        .filter(|n| wave.contains(&n.id) && n.is_alive())
                        .min_by_key(|n| n.pos.chebyshev_distance(g.player_pos))
                        .map(|n| n.id);
                    if let Some(id) = next {
                        if self.click_npc(t, g, id) {
                            self.target = Some(id);
                            self.next_click = t + 0.6;
                        }
                    }
                } else if target_alive && idle(g) && t >= self.next_click {
                    if let Some(id) = self.target {
                        if self.click_npc(t, g, id) {
                            self.next_click = t + 1.5;
                        }
                    }
                }
                if self.step == 0 && t > 3.0 {
                    // A whip spec on whatever is in front of you.
                    self.click_at(t, spec_orb(), true, |g| {
                        g.apply_command(Command::ToggleSpecialAttack)
                    });
                    self.step = 1;
                }
            }
            "crypts" => {
                let Some(id) = self.target else { return };
                let alive = g.npcs.iter().any(|n| n.id == id && n.is_alive());
                if alive {
                    if idle(g) && t >= self.next_click && self.click_npc(t, g, id) {
                        self.next_click = t + 1.5;
                    }
                    if self.step == 0 && t > 2.2 {
                        self.click_at(t, spec_orb(), true, |g| {
                            g.apply_command(Command::ToggleSpecialAttack)
                        });
                        self.step = 1;
                    }
                } else if self.step < 2 {
                    self.step = 2;
                    self.next_click = t + self.hand.rng.range(0.8, 1.3);
                } else if self.step == 2 && t >= self.next_click {
                    // Over to the chest.
                    if let Some((chest, cpos)) =
                        Self::object_near(g, g.player_pos, |k| k == ObjectKind::CryptChest)
                    {
                        if let Some(p) = self.on_screen(cpos, 0.6) {
                            self.click_at(t, p, true, move |g| {
                                g.apply_command(Command::InteractObject(chest))
                            });
                            self.step = 3;
                        } else if self.walk_toward(t, g, cpos, 5, 10) {
                            self.next_click = t + 1.5;
                        }
                    }
                }
            }
            "keep" => self.script_keep(g, t),
            "blight" => {
                // The PKers come to you; hit back the nearest, spec when you can.
                let pkers: Vec<(usize, TilePos)> = g
                    .bots
                    .iter()
                    .filter(|b| {
                        matches!(b.role, crate::bots::BotRole::BlightPker) && b.current_hp > 0
                    })
                    .map(|b| (b.id, b.pos))
                    .collect();
                if let Some(&(id, pos)) = pkers
                    .iter()
                    .min_by_key(|b| b.1.chebyshev_distance(g.player_pos))
                {
                    let fighting = g.pending_interaction.is_some();
                    if !fighting
                        && t >= self.next_click
                        && t > 1.2
                        && pos.chebyshev_distance(g.player_pos) <= 6
                    {
                        if let Some(p) = self.on_screen(pos, 1.0) {
                            self.click_at(t, p, true, move |g| {
                                g.apply_command(Command::AttackBot(id))
                            });
                            self.next_click = t + 2.0;
                        }
                    }
                }
                if (self.step == 0 && t > 3.5)
                    || (self.step == 1 && t > 7.0 && g.spec.spec_energy >= 50)
                {
                    self.click_at(t, spec_orb(), true, |g| {
                        g.apply_command(Command::ToggleSpecialAttack)
                    });
                    self.step += 1;
                }
            }
            "clash" => self.script_clash(g, t),
            "market" => {
                // Look over the offers.
                if t >= self.next_click {
                    let spots = [
                        vec2(150.0, 140.0),
                        vec2(345.0, 140.0),
                        vec2(540.0, 140.0),
                        vec2(150.0, 290.0),
                        vec2(345.0, 290.0),
                        vec2(540.0, 290.0),
                    ];
                    let i = self.hand.rng.int(0, 5) as usize;
                    let to = spots[i]
                        + vec2(
                            self.hand.rng.range(-40.0, 40.0),
                            self.hand.rng.range(-30.0, 30.0),
                        );
                    let from = self.hand.cursor;
                    let t1 = t + 0.3 + from.distance(to) / 1200.0;
                    self.hand.glide = Some(Glide {
                        from,
                        to,
                        t0: t,
                        t1,
                        bow: self.hand.rng.range(-20.0, 20.0),
                    });
                    self.next_click = t1 + self.hand.rng.range(0.6, 1.6);
                }
            }
            "skills" => {
                if self.step == 0 && t > 0.7 {
                    self.click_at(t, tab_centre(1), true, |g| {
                        g.ui.active_tab = SidebarTab::Skills
                    });
                    self.step = 1;
                    self.next_click = t + 1.6;
                } else if self.step >= 1 && t >= self.next_click && self.step < 5 {
                    // Drift over a few of the 99s.
                    let col = self.hand.rng.int(0, 2) as f32;
                    let row = self.hand.rng.int(0, 7) as f32;
                    let to = vec2(760.0 + col * 80.0, 290.0 + row * 39.0);
                    let from = self.hand.cursor;
                    let t1 = t + 0.25 + from.distance(to) / 1100.0;
                    self.hand.glide = Some(Glide {
                        from,
                        to,
                        t0: t,
                        t1,
                        bow: self.hand.rng.range(-15.0, 15.0),
                    });
                    self.next_click = t1 + self.hand.rng.range(0.7, 1.5);
                    self.step += 1;
                }
            }
            _ => {}
        }
    }

    /// The globe, then the wheel out notch by notch, then the whole continent.
    fn script_map(&mut self, t: f32) {
        match self.step {
            0 if t > 0.4 => {
                self.click_at(t, globe(), true, |g| {
                    g.ui.world_map = Some(crate::ui::WorldMapView {
                        zoom: 1.0,
                        center: vec2(g.player_pos.x as f32, g.player_pos.y as f32),
                        ..crate::ui::WorldMapView::whole()
                    });
                });
                self.step = 1;
                self.next_click = t + 1.6;
            }
            1 if t >= self.next_click => {
                // Over the map, a couple of wheel notches out.
                let to = vec2(330.0, 250.0);
                let from = self.hand.cursor;
                self.hand.glide = Some(Glide {
                    from,
                    to,
                    t0: t,
                    t1: t + 0.35,
                    bow: 18.0,
                });
                let mut at = t + 0.55;
                for _ in 0..2 {
                    self.later.push((
                        at,
                        Box::new(|g: &mut GameState| {
                            if let Some(m) = &mut g.ui.world_map {
                                m.zoom = (m.zoom / 1.5).max(crate::ui::WorldMapView::fit_zoom());
                            }
                        }),
                    ));
                    at += self.hand.rng.range(0.25, 0.45);
                }
                self.step = 2;
                self.next_click = at + 0.8;
            }
            2 if t >= self.next_click => {
                // And the whole thing at once.
                self.click_at(t, MAP_WHOLE_BUTTON, true, |g| {
                    if let Some(m) = &mut g.ui.world_map {
                        *m = crate::ui::WorldMapView::whole();
                    }
                });
                self.step = 3;
                self.next_click = t + 1.5;
            }
            3 if t >= self.next_click => {
                // Point at a few places.
                let to = vec2(
                    self.hand.rng.range(120.0, 560.0),
                    self.hand.rng.range(70.0, 420.0),
                );
                let from = self.hand.cursor;
                let t1 = t + 0.4 + from.distance(to) / 1000.0;
                self.hand.glide = Some(Glide {
                    from,
                    to,
                    t0: t,
                    t1,
                    bow: self.hand.rng.range(-30.0, 30.0),
                });
                self.next_click = t1 + self.hand.rng.range(0.5, 1.2);
            }
            _ => {}
        }
    }

    /// Through the Keep door, prayers up, and the dagger on Warlord Grukk.
    fn script_keep(&mut self, g: &mut GameState, t: f32) {
        let grukk = Self::npc_of(g, NpcKind::WarlordGrukk);
        if let Some((id, _)) = grukk {
            if let Some(n) = g.npcs.iter_mut().find(|n| n.id == id) {
                let max = n.kind.stats().max_hp;
                n.current_hp = n.current_hp.max(max / 3);
            }
        }
        match self.step {
            0 if t > 1.4 => {
                if let Some((door_id, door)) =
                    Self::object_near(g, g.player_pos, |k| k == ObjectKind::KeepDoor)
                {
                    if let Some(p) = self.on_screen(door, 1.0) {
                        self.click_at(t, p, true, move |g| {
                            g.apply_command(Command::InteractObject(door_id))
                        });
                        self.step = 1;
                        self.next_click = t + 2.2;
                    } else {
                        self.step = 1;
                        self.next_click = t + 0.2;
                        g.apply_command(Command::InteractObject(door_id));
                    }
                }
            }
            1 if t >= self.next_click && crate::keep::in_throne_room(g.player_pos) => {
                self.click_at(t, tab_centre(5), true, |g| {
                    g.ui.active_tab = SidebarTab::Prayer
                });
                self.step = 2;
                self.next_click = t + 0.7;
            }
            2 if t >= self.next_click => {
                self.click_at(t, prayer_button(8), true, |g| {
                    g.apply_command(Command::TogglePrayer(Prayer::WardMelee))
                });
                self.step = 3;
                self.next_click = t + 0.5;
            }
            3 if t >= self.next_click => {
                self.click_at(t, prayer_button(4), true, |g| {
                    g.apply_command(Command::TogglePrayer(Prayer::TitansMight))
                });
                self.step = 4;
                self.next_click = t + 0.6;
            }
            4 if t >= self.next_click => {
                if let Some((id, _)) = grukk {
                    if self.click_npc(t, g, id) {
                        self.target = Some(id);
                        self.step = 5;
                        self.next_click = t + 1.6;
                    }
                }
            }
            5.. if t >= self.next_click => {
                // Spec whenever there's 25% to spend; keep hitting him.
                if g.spec.spec_energy >= 25 && !g.spec.spec_armed {
                    self.click_at(t, spec_orb(), true, |g| {
                        g.apply_command(Command::ToggleSpecialAttack)
                    });
                    self.next_click = t + self.hand.rng.range(1.6, 2.6);
                } else if let Some(id) = self.target.filter(|_| g.pending_interaction.is_none()) {
                    self.click_npc(t, g, id);
                    self.next_click = t + 1.0;
                }
            }
            _ => {}
        }
    }

    /// Hit a Crimson player, grab their standard, and run it home.
    fn script_clash(&mut self, g: &mut GameState, t: f32) {
        // Everyone stays in the arena and mills about their side.
        for i in 0..g.bots.len().min(10) {
            let b = &g.bots[i];
            let leaving = b.path.back().is_some_and(|p| !banner_clash::in_arena(*p))
                || !banner_clash::in_arena(b.pos);
            if leaving || (b.path.is_empty() && crate::rng::gen_range(0, 90) == 0) {
                let home = if i % 2 == 0 {
                    banner_clash::CRIMSON_BASE_POS
                } else {
                    g.player_pos
                };
                let to = TilePos::new(
                    home.x + crate::rng::gen_range(-4, 5),
                    home.y + crate::rng::gen_range(-4, 5),
                );
                let to = Self::walkable_near(g, to);
                let from = g.bots[i].pos;
                let path = if banner_clash::in_arena(to) {
                    g.world.find_path(from, to, false)
                } else {
                    Default::default()
                };
                g.bots[i].path = path;
            }
        }
        match self.step {
            0 if t > 0.6 => {
                // The nearest Crimson player.
                let foe = g
                    .bots
                    .iter()
                    .take(10)
                    .step_by(2)
                    .min_by_key(|b| b.pos.chebyshev_distance(g.player_pos))
                    .map(|b| (b.id, b.pos));
                if let Some((id, pos)) = foe {
                    if let Some(p) = self.on_screen(pos, 1.0) {
                        self.click_at(t, p, true, move |g| g.apply_command(Command::AttackBot(id)));
                    }
                }
                self.step = 1;
                self.next_click = t + 4.0;
            }
            1 if t >= self.next_click => {
                let flag = g.cw.crimson_flag_pos;
                if let Some(p) = self.on_screen(flag, 0.0) {
                    self.click_at(t, p, false, move |g| {
                        g.apply_command(Command::WalkHere(flag))
                    });
                    self.step = 2;
                } else if self.walk_toward(t, g, flag, 5, 10) {
                    self.next_click = t + 1.2;
                }
            }
            2 if g.cw.player_has_enemy_flag => {
                self.step = 3;
                self.next_click = t + 0.5;
            }
            3 if t >= self.next_click => {
                let home = banner_clash::AZURE_BASE_POS;
                self.next_click = t + if self.walk_toward(t, g, home, 5, 10) {
                    self.hand.rng.range(1.0, 1.8)
                } else {
                    0.3
                };
            }
            _ => {}
        }
    }
}

/// How big a monster is drawn (as in main.rs), to click its middle.
fn npc_scale(kind: NpcKind) -> f32 {
    match kind {
        NpcKind::Magmaw => 2.1,
        NpcKind::WarlordGrukk => 1.85,
        NpcKind::Vyrnax => 1.65,
        NpcKind::LesserDemon => 1.35,
        NpcKind::Creature(cr) => cr.def().scale,
        _ => 1.0,
    }
}

/// Camera heading that shows a fight from the side (a little to the player's front),
/// given the offset from the foe to the player in tiles.
fn side_on_yaw(dx: f32, dy: f32) -> f32 {
    dy.atan2(dx) + std::f32::consts::FRAC_PI_2 + 0.35
}

/// ProggyClean's pixel grid: at this font size one font pixel is one screen pixel.
const GRID: f32 = 16.0;

/// Text in the game's font (ProggyClean, a pixel font on a 16 px grid) with each font
/// pixel drawn as a `scale` x `scale` block, so it stays hard-edged at any size.
/// Centred on `cx`, baseline at `base`, with the overhead text's black shadow one font
/// pixel down and right.
fn pixel_text(text: &str, cx: f32, base: f32, scale: f32, col: Color) {
    let (w, h, on) = font_bits(text);
    // Centre on the inked columns.
    let inked = |x: usize| (0..h).any(|y| on[y * w + x]);
    let (l, r) = (
        (0..w).find(|&x| inked(x)).unwrap_or(0),
        (0..w).rev().find(|&x| inked(x)).unwrap_or(0),
    );
    let x0 = (cx - (l + r + 1) as f32 * scale / 2.0).round();
    let y0 = (base - GRID * scale).round();
    for (d, c) in [(scale, BLACK), (0.0, col)] {
        for y in 0..h {
            // Runs of inked pixels in this row, one rectangle each.
            let mut x = 0;
            while x < w {
                if on[y * w + x] {
                    let start = x;
                    while x < w && on[y * w + x] {
                        x += 1;
                    }
                    let (rx, ry) = (x0 + start as f32 * scale + d, y0 + y as f32 * scale + d);
                    draw_rectangle(rx, ry, (x - start) as f32 * scale, scale, c);
                } else {
                    x += 1;
                }
            }
        }
    }
}

/// The font's own 1-bit pixels for `text` (row by row, top first; the baseline is
/// `GRID` rows down). The game's text renderer smooths glyph edges, so the line is drawn 8x
/// over into a texture, read back, and sampled once per font pixel, in the middle of
/// each cell (the phase whose samples fall least on soft edges).
fn font_bits(text: &str) -> (usize, usize, Vec<bool>) {
    const K: usize = 8;
    let px = GRID * K as f32;
    let dims = measure_text(text, None, px as u16, 1.0); // raw font: demo pixel captions
    let (cw, ch) = (dims.width.ceil() as usize / K + 3, GRID as usize + 6);
    let (w, h) = (cw * K, ch * K);
    let rt = render_target(w as u32, h as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w as f32, h as f32));
    cam.render_target = Some(rt.clone());
    set_camera(&cam);
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    draw_text(text, K as f32, px, px, WHITE); // raw font: demo pixel captions
    set_default_camera();
    let img = rt.texture.get_texture_data();
    // Read back bottom row first.
    let alpha = |x: usize, y: usize| img.bytes[((h - 1 - y) * w + x) * 4 + 3];
    let soft = |ox: usize, oy: usize| {
        (0..ch)
            .flat_map(|cy| (0..cw).map(move |cx| (cx, cy)))
            .filter(|&(cx, cy)| (24..232).contains(&alpha(cx * K + ox, cy * K + oy)))
            .count()
    };
    let edge_x = (0..K).max_by_key(|&o| soft(o, K / 2)).unwrap_or(0);
    let edge_y = (0..K).max_by_key(|&o| soft(K / 2, o)).unwrap_or(0);
    let (ox, oy) = ((edge_x + K / 2) % K, (edge_y + K / 2) % K);
    let on = (0..ch)
        .flat_map(|cy| (0..cw).map(move |cx| (cx, cy)))
        .map(|(cx, cy)| alpha(cx * K + ox, cy * K + oy) >= 128)
        .collect();
    (cw, ch, on)
}

/// The game frame's edge round the banner band: walnut outside, a brass line inside.
fn draw_edge(y: f32, h: f32) {
    let w = crate::ui::frame::layout().screen.w;
    draw_rectangle_lines(0.0, y, w, h, 2.0, crate::ui::frame::WALNUT_DARK);
    draw_rectangle_lines(
        1.0,
        y + 1.0,
        w - 2.0,
        h - 2.0,
        2.0,
        crate::ui::frame::BRASS_DARK,
    );
}

/// Rows `y..y+h` of a screenshot (which comes bottom row first).
fn crop_rows(shot: &Image, y: u32, h: u32) -> Image {
    let (w, full) = (shot.width as u32, shot.height as u32);
    let h = h.min(full.saturating_sub(y));
    let mut out = Image::gen_image_color(w as u16, h as u16, BLACK);
    for row in 0..h {
        // get_screen_data is upside down: its first row is the bottom of the screen.
        let src = (full - 1 - (y + row)) as usize;
        let s = src * w as usize * 4;
        let d = (h - 1 - row) as usize * w as usize * 4;
        out.bytes[d..d + w as usize * 4].copy_from_slice(&shot.bytes[s..s + w as usize * 4]);
    }
    out
}
