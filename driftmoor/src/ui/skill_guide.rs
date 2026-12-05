//! The skill guide: what each level of a skill unlocks, opened by clicking the skill.
//! https://oldschool.runescape.wiki/w/Skill_guide

use super::*;
use driftmoor_core::rules::unlocks::unlocks;

const INK_DARK: Color = Color::new(0.18, 0.11, 0.05, 1.0);
const LOCKED: Color = Color::new(0.55, 0.10, 0.04, 1.0);
const ROW_H: f32 = 20.0;
const PER_COLUMN: usize = 16;

/// Every unlock of `skill` in level order: those the player has reached in dark ink,
/// the rest in red. Returns true when the close button is clicked.
pub(super) fn draw(skill: Skill, skills: &SkillSet, mouse: Vec2, clicked: bool) -> bool {
    let rows = unlocks(skill);
    let level = skills.get_level(skill);
    let columns = rows.len().div_ceil(PER_COLUMN).max(1);
    let col_w = 300.0;
    let w = (col_w * columns as f32 + 40.0).min(VIEW_W - 20.0);
    let col_w = (w - 40.0) / columns as f32;
    let shown = rows.len().min(PER_COLUMN).max(1);
    let h = 76.0 + shown as f32 * ROW_H + 16.0;
    let x = VIEW_X + (VIEW_W - w) / 2.0;
    let y = VIEW_Y + (VIEW_H - h) / 2.0;
    wood(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    brass_border(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    draw_rectangle(
        x + 2.0,
        y + 2.0,
        w - 4.0,
        h - 4.0,
        Color::new(0.87, 0.80, 0.62, 1.0),
    );
    let title = format!("{} guide", skill.name());
    let tw = measure_text(&title, None, 24, 1.0).width;
    draw_text(&title, (x + (w - tw) / 2.0).round(), y + 28.0, 24.0, LOCKED);
    let sub = format!("Your level: {level}");
    let sw = measure_text(&sub, None, 14, 1.0).width;
    draw_text(&sub, (x + (w - sw) / 2.0).round(), y + 46.0, 14.0, INK_DARK);
    draw_line(
        x + 20.0,
        y + 54.0,
        x + w - 20.0,
        y + 54.0,
        1.0,
        Color::new(0.45, 0.32, 0.16, 0.8),
    );
    if rows.is_empty() {
        draw_text("Nothing to unlock yet.", x + 24.0, y + 76.0, 16.0, INK_DARK);
    }
    for (i, (lvl, what)) in rows.iter().enumerate() {
        let cx = x + 20.0 + (i / PER_COLUMN) as f32 * col_w;
        let ty = (y + 76.0 + (i % PER_COLUMN) as f32 * ROW_H).round();
        let col = if *lvl <= level { INK_DARK } else { LOCKED };
        draw_text(&lvl.to_string(), cx.round(), ty, 16.0, col);
        // Long names are cut to the column.
        let mut name = what.clone();
        while name.len() > 4 && measure_text(&name, None, 16, 1.0).width > col_w - 44.0 {
            name.pop();
        }
        if name.len() < what.len() {
            name.push_str("..");
        }
        draw_text(&name, (cx + 32.0).round(), ty, 16.0, col);
    }

    let close = Rect::new(x + w - 28.0, y + 6.0, 22.0, 20.0);
    frame::button(
        close.x,
        close.y,
        close.w,
        close.h,
        false,
        close.contains(mouse),
    );
    let cw = measure_text("x", None, 18, 1.0).width;
    draw_text(
        "x",
        close.x + (close.w - cw) / 2.0,
        close.y + 15.0,
        18.0,
        INK,
    );
    clicked && close.contains(mouse)
}
