//! The character creator: a turning preview of the character on the left, one row per
//! choice on the right. The login screen shows it once a new character is named, and
//! the tailor opens it in game as a window (OSRS: https://oldschool.runescape.wiki/w/Makeover).

use crate::assets::anim::{self, Act, Animator};
use crate::render::palette;
use crate::render::text::{centred_shadow, shadow_text};
use crate::sim::command::Command;
use crate::ui::frame::{self, BRASS, BRASS_DARK, HIGHLIGHT, INK, SLATE_DARK};
use driftmoor_core::appearance::{Appearance, Part};
use macroquad::prelude::*;

/// Turntable speed, radians a second.
const SPIN: f32 = 0.55;
const ROW_H: f32 = 34.0;

/// The creator's state: the look being made and the preview's turn.
pub struct Creator {
    pub look: Appearance,
    yaw: f32,
    /// Where a drag on the preview started (it turns the figure by hand).
    drag: Option<f32>,
    shuffles: u64,
    preview: Option<RenderTarget>,
}

impl Creator {
    pub fn new(look: Appearance) -> Self {
        Creator {
            look,
            yaw: 0.35,
            drag: None,
            shuffles: 0,
            preview: None,
        }
    }

    /// For the tour: hold the turntable still at `yaw`.
    pub fn hold(&mut self, yaw: f32) {
        self.yaw = yaw;
        self.drag = Some(f32::NAN);
    }

    /// Picks a whole new look. `salt` makes each character's run of shuffles their own.
    pub fn shuffle(&mut self, salt: u64) {
        self.shuffles += 1;
        self.look = Appearance::from_seed(salt.wrapping_mul(31).wrapping_add(self.shuffles));
    }

    /// Draws the preview into `preview` and the rows into `rows`, and handles their clicks.
    pub fn draw(&mut self, preview: Rect, rows: Rect, mouse: Vec2, clicked: bool) {
        self.turn(preview, mouse);
        self.draw_preview(preview);
        for (i, part) in Part::ALL.into_iter().enumerate() {
            let y = rows.y + i as f32 * ROW_H;
            if let Some(step) = row(rows.x, y, rows.w, part, &self.look, mouse, clicked) {
                self.look.cycle(part, step);
            }
        }
    }

    /// The preview turns slowly on its own, or follows a drag.
    fn turn(&mut self, r: Rect, mouse: Vec2) {
        if self.drag.is_some_and(f32::is_nan) {
            return;
        }
        if is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse) {
            self.drag = Some(mouse.x);
        }
        match self.drag {
            Some(x0) if is_mouse_button_down(MouseButton::Left) => {
                self.yaw -= (mouse.x - x0) * 0.02;
                self.drag = Some(mouse.x);
            }
            _ => {
                self.drag = None;
                self.yaw += get_frame_time().min(0.1) * SPIN;
            }
        }
    }

    fn draw_preview(&mut self, r: Rect) {
        let (w, h) = (r.w.max(1.0) as u32, r.h.max(1.0) as u32);
        if self
            .preview
            .as_ref()
            .is_none_or(|rt| rt.texture.width() as u32 != w || rt.texture.height() as u32 != h)
        {
            let rt = render_target_ex(
                w,
                h,
                RenderTargetParams {
                    sample_count: 1,
                    depth: true,
                },
            );
            rt.texture.set_filter(FilterMode::Nearest);
            self.preview = Some(rt);
        }
        let Some(rt) = self.preview.clone() else {
            return;
        };
        set_camera(&Camera3D {
            position: vec3(3.9, 1.6, 0.0),
            target: vec3(0.0, 0.84, 0.0),
            up: Vec3::Y,
            fovy: 0.5,
            aspect: Some(r.w / r.h),
            render_target: Some(rt.clone()),
            ..Default::default()
        });
        clear_background(Color::from_rgba(38, 33, 29, 255));
        // A worn wooden turntable to stand on.
        draw_cylinder(
            vec3(0.0, -0.06, 0.0),
            0.62,
            0.62,
            0.06,
            None,
            Color::from_rgba(92, 66, 42, 255),
        );
        draw_cylinder(
            vec3(0.0, -0.12, 0.0),
            0.68,
            0.68,
            0.06,
            None,
            Color::from_rgba(64, 46, 30, 255),
        );
        let mut idle = Animator::new(self.yaw, 0);
        idle.t = get_time() as f32;
        let pose = anim::pose(Act::None, idle.t, &idle, false);
        let look = crate::assets::appearance::look_for(&self.look, []);
        anim::draw_humanoid(Vec3::ZERO, self.yaw, &look, &pose);
        set_default_camera();
        draw_texture_ex(
            &rt.texture,
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(r.w, r.h)),
                flip_y: true,
                ..Default::default()
            },
        );
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, BRASS_DARK);
    }
}

/// The colour a row shows as a swatch (None for the shape rows, which show a name).
fn swatch(part: Part, a: &Appearance) -> Option<Color> {
    let a = a.normalised();
    match part {
        Part::Skin => Some(palette::SKIN[a.skin as usize]),
        Part::Hair => Some(palette::HAIR[a.hair as usize]),
        Part::Top => Some(palette::TOPS[a.top as usize]),
        Part::Bottoms => Some(palette::BOTTOMS[a.bottoms as usize]),
        Part::Shoes => Some(palette::SHOES[a.shoes as usize]),
        Part::Build | Part::HairStyle | Part::Beard => None,
    }
}

/// One row: its name, a back arrow, the choice, a forward arrow. Returns the step clicked.
fn row(
    x: f32,
    y: f32,
    w: f32,
    part: Part,
    a: &Appearance,
    mouse: Vec2,
    clicked: bool,
) -> Option<i32> {
    shadow_text(part.label(), x, y + 21.0, 16.0, INK);
    let arrow = 26.0;
    let right = x + w - arrow;
    let left = x + w - 150.0;
    let mut step = None;
    for (bx, label, s) in [(left, "<", -1), (right, ">", 1)] {
        let r = Rect::new(bx, y + 4.0, arrow, 24.0);
        let hover = r.contains(mouse);
        frame::button(r.x, r.y, r.w, r.h, false, hover);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, BRASS_DARK);
        centred_shadow(
            label,
            r.x + r.w / 2.0,
            r.y + 18.0,
            18.0,
            if hover { HIGHLIGHT } else { INK },
        );
        if hover && clicked {
            step = Some(s);
        }
    }
    let mid = Rect::new(
        left + arrow + 4.0,
        y + 4.0,
        right - left - arrow - 8.0,
        24.0,
    );
    draw_rectangle(mid.x, mid.y, mid.w, mid.h, SLATE_DARK);
    match swatch(part, a) {
        Some(c) => {
            draw_rectangle(mid.x + 3.0, mid.y + 3.0, mid.w - 6.0, mid.h - 6.0, c);
            draw_rectangle_lines(
                mid.x + 3.0,
                mid.y + 3.0,
                mid.w - 6.0,
                mid.h - 6.0,
                1.0,
                BLACK,
            );
        }
        None => centred_shadow(
            &a.choice_name(part),
            mid.x + mid.w / 2.0,
            mid.y + 18.0,
            16.0,
            HIGHLIGHT,
        ),
    }
    draw_rectangle_lines(mid.x, mid.y, mid.w, mid.h, 1.0, BRASS);
    step
}

/// The creator's height for its eight rows.
pub fn rows_height() -> f32 {
    Part::ALL.len() as f32 * ROW_H
}

/// The tailor's window in game: the creator plus Done. Returns what was chosen.
pub(super) fn draw_window(c: &mut Creator, mouse: Vec2, clicked: bool) -> Option<Command> {
    let (w, h) = (470.0, rows_height() + 96.0);
    let (x, y, close) = super::modal(
        crate::combat::NpcKind::Tailor.stats().name,
        w,
        h,
        mouse,
        clicked,
    );
    shadow_text(
        "Pick a new look. Changing it is free.",
        x + 10.0,
        y + 20.0,
        15.0,
        INK,
    );
    let preview = Rect::new(x + 10.0, y + 30.0, 170.0, rows_height() + 4.0);
    let rows = Rect::new(x + 194.0, y + 30.0, w - 204.0, rows_height());
    c.draw(preview, rows, mouse, clicked);
    let done = Rect::new(x + w - 130.0, y + h - 62.0, 120.0, 28.0);
    let shuffle = Rect::new(x + 194.0, y + h - 62.0, 120.0, 28.0);
    let mut out = None;
    for (r, label) in [(done, "Done"), (shuffle, "Shuffle")] {
        let hover = r.contains(mouse);
        frame::button(r.x, r.y, r.w, r.h, false, hover);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, BRASS_DARK);
        centred_shadow(
            label,
            r.x + r.w / 2.0,
            r.y + 19.0,
            17.0,
            if hover { HIGHLIGHT } else { INK },
        );
        if hover && clicked {
            if label == "Done" {
                out = Some(Command::SetAppearance(c.look));
            } else {
                c.shuffle(get_time().to_bits());
            }
        }
    }
    if close {
        out = Some(Command::CloseMakeover);
    }
    out
}
