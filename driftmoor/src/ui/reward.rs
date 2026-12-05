//! The reward panel: what a chest gave, shown in a framed window with the chest's lid
//! swinging open and rare items picked out in gold.
//! https://oldschool.runescape.wiki/w/Chest_(Barrows)

use super::*;

/// A reward to show until it is closed.
#[derive(Debug, Clone)]
pub struct Reward {
    pub title: String,
    pub subtitle: String,
    pub items: Vec<ItemStack>,
    pub rares: Vec<ItemId>,
    /// Seconds since it opened (drives the lid and the rares' shine).
    pub age: f32,
}

const COLS: usize = 5;
const CELL: f32 = 52.0;
const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);

/// Draws the panel; true when it is closed this frame.
pub(super) fn draw(reward: &mut Reward, models: &ItemModels, input: &Input) -> bool {
    reward.age += get_frame_time();
    let rows = reward.items.len().div_ceil(COLS).max(1);
    let w = COLS as f32 * CELL + 24.0;
    let h = 28.0 + 64.0 + rows as f32 * CELL + 40.0;
    let (x, y, close) = modal(&reward.title, w, h, input.mouse, input.left_clicked);
    // The chest: a walnut box whose lid lifts over the first half second.
    let (cx, cy) = (x + 34.0, y + 38.0);
    let walnut = Color::new(0.36, 0.22, 0.12, 1.0);
    let band = Color::new(0.7, 0.55, 0.25, 1.0);
    draw_rectangle(cx - 20.0, cy - 6.0, 40.0, 22.0, walnut);
    draw_rectangle(cx - 20.0, cy + 2.0, 40.0, 3.0, band);
    let open = (reward.age / 0.5).min(1.0);
    let lid_h = 10.0 * (1.0 - open) + 2.0;
    draw_rectangle(
        cx - 20.0,
        cy - 6.0 - lid_h - open * 8.0,
        40.0,
        lid_h,
        walnut,
    );
    if open >= 1.0 {
        draw_rectangle(
            cx - 16.0,
            cy - 6.0,
            32.0,
            4.0,
            Color::new(1.0, 0.85, 0.35, 0.8),
        );
    }
    text(&reward.subtitle, x + 66.0, y + 36.0, 16.0, INK);
    if !reward.rares.is_empty() {
        text("Something rare!", x + 66.0, y + 54.0, 16.0, GOLD);
    }
    let gy = y + 68.0;
    let shine = 0.55 + 0.45 * (reward.age * 4.0).sin().abs();
    let mut close_now = close;
    for (i, stack) in reward.items.iter().enumerate() {
        let cx = x + 12.0 + (i % COLS) as f32 * CELL;
        let cy = gy + (i / COLS) as f32 * CELL;
        draw_rectangle(
            cx,
            cy,
            CELL - 4.0,
            CELL - 4.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
        if reward.rares.contains(&stack.id) {
            let g = Color::new(GOLD.r, GOLD.g, GOLD.b, shine);
            draw_rectangle_lines(cx - 1.0, cy - 1.0, CELL - 2.0, CELL - 2.0, 3.0, g);
        }
        item_cell(models, *stack, cx + 2.0, cy + 2.0, CELL - 8.0);
        if Rect::new(cx, cy, CELL - 4.0, CELL - 4.0).contains(input.mouse) {
            draw_rectangle(
                cx,
                cy,
                CELL - 4.0,
                CELL - 4.0,
                Color::new(1.0, 1.0, 1.0, 0.08),
            );
        }
    }
    let r = Rect::new(x + w / 2.0 - 50.0, y + h - 28.0 - 34.0, 100.0, 28.0);
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centered("Close", r.x + r.w / 2.0, r.y + 19.0, 16.0, INK);
    if input.left_clicked && hover {
        close_now = true;
    }
    close_now
}
