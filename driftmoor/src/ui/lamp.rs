//! The lamp's skill picker: one button per skill, centred in the game view.

use super::*;
use crate::types::Skill;

const COLS: usize = 4;
const CELL_W: f32 = 112.0;
const CELL_H: f32 = 30.0;
const GAP: f32 = 4.0;

pub(super) fn draw_lamp(input: &Input, action: &mut Option<Command>) {
    let rows = Skill::ALL.len().div_ceil(COLS);
    let w = COLS as f32 * (CELL_W + GAP) + 12.0;
    let h = 28.0 + 30.0 + rows as f32 * (CELL_H + GAP) + 8.0;
    let (x, y, close) = modal("Rub the lamp", w, h, input.mouse, input.left_clicked);
    text(
        "Choose the skill to gain experience in.",
        x + 8.0,
        y + 20.0,
        16.0,
        INK,
    );
    for (i, skill) in Skill::ALL.iter().enumerate() {
        let r = Rect::new(
            x + 8.0 + (i % COLS) as f32 * (CELL_W + GAP),
            y + 30.0 + (i / COLS) as f32 * (CELL_H + GAP),
            CELL_W,
            CELL_H,
        );
        let hover = r.contains(input.mouse);
        frame::button(r.x, r.y, r.w, r.h, false, hover);
        centered(skill.name(), r.x + r.w / 2.0, r.y + 20.0, 16.0, INK);
        if input.left_clicked && hover {
            *action = Some(Command::RubLamp(*skill));
        }
    }
    if close {
        *action = Some(Command::CloseLamp);
    }
}
