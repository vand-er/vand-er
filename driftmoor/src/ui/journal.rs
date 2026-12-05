//! The quest journal page.

use super::*;

const PARCHMENT_INK: Color = Color::new(0.18, 0.11, 0.05, 1.0);
const RED: Color = Color::new(0.50, 0.10, 0.04, 1.0);
const DONE: Color = Color::new(0.35, 0.30, 0.22, 0.75);
const FUTURE: Color = Color::new(0.18, 0.11, 0.05, 0.38);
const STEP_SIZE: f32 = 16.0;
const LINE_H: f32 = 19.0;

/// Text on whole pixels, so the small parchment text stays crisp.
fn sharp(t: &str, tx: f32, ty: f32, sz: f32, c: Color) {
    draw_text(t, tx.round(), ty.round(), sz, c);
}

/// The journal page of one quest, on parchment in the game view: every step in order,
/// done ones ticked and struck through, the current one highlighted with a hint, and
/// the ones still to come dimmed. Returns true when it should close.
pub(super) fn draw_quest_journal(
    q: QuestId,
    quests: &QuestLog,
    inv: &Inventory,
    combat: u32,
    mouse: Vec2,
    clicked: bool,
) -> bool {
    let steps = q.steps();
    let current = quests.current_step(q, inv);
    let status = quests.status(q);
    let w = 470.0;
    let body_w = w - 64.0;
    let wrapped: Vec<Vec<String>> = steps
        .iter()
        .map(|s| crate::ui::help::wrap(s, STEP_SIZE, body_w))
        .collect();
    let hint = step_hint(q, quests, inv, status, body_w);
    let steps_h: f32 = wrapped.iter().map(|l| l.len() as f32 * LINE_H + 8.0).sum();
    let hint_h = hint.len() as f32 * 16.0;
    // What to bring, ticked off from the pack (until the quest is done).
    let items: &[(crate::types::ItemId, u32)] = if status == QuestStatus::Completed {
        &[]
    } else {
        crate::ui::help::quest_items(q)
    };
    let items_h = if items.is_empty() {
        0.0
    } else {
        22.0 + items.len() as f32 * 17.0
    };
    let recommended = q
        .recommended_combat()
        .filter(|_| status != QuestStatus::Completed);
    let footer_h = if status == QuestStatus::Completed {
        46.0
    } else if recommended.is_some() {
        34.0
    } else {
        12.0
    };
    let h = (78.0 + steps_h + hint_h + items_h + footer_h).max(200.0);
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
    draw_header(q, x, y, w);

    let close = Rect::new(x + w - 28.0, y + 6.0, 22.0, 20.0);
    frame::button(
        close.x,
        close.y,
        close.w,
        close.h,
        false,
        close.contains(mouse),
    );
    centered("x", close.x + close.w / 2.0, close.y + 15.0, 18.0, INK);

    let mut ty = draw_steps(&wrapped, current, &hint, x, y);
    if !items.is_empty() {
        sharp("Items needed:", x + 32.0, ty + 14.0, 15.0, PARCHMENT_INK);
        for (i, &(id, need)) in items.iter().enumerate() {
            let have = inv.count(id).min(need);
            let col = if have >= need { DONE_GREEN } else { RED };
            let line = format!("{} ({have}/{need})", id.def().name);
            sharp(&line, x + 44.0, ty + 31.0 + i as f32 * 17.0, 15.0, col);
        }
        ty += items_h;
    }
    // The recommended combat level, in red while the player is below it.
    if let Some(lvl) = recommended {
        let msg = format!("Recommended combat level: {lvl}");
        let col = if combat < lvl { RED } else { PARCHMENT_INK };
        sharp(&msg, x + 32.0, ty + 12.0, 15.0, col);
    }
    if status == QuestStatus::Completed {
        let msg = "QUEST COMPLETE!";
        let mw = measure_text(msg, None, 22, 1.0).width;
        sharp(msg, x + (w - mw) / 2.0, ty + 14.0, 22.0, RED);
    }
    clicked && close.contains(mouse)
}

/// A ticked-off line in the item checklist.
const DONE_GREEN: Color = Color::new(0.1, 0.45, 0.1, 1.0);

/// Under the current step: how to start the quest, or what to do next.
fn step_hint(
    q: QuestId,
    quests: &QuestLog,
    inv: &Inventory,
    status: QuestStatus,
    body_w: f32,
) -> Vec<String> {
    match status {
        QuestStatus::NotStarted => {
            crate::ui::help::wrap(&format!("Start: {}.", q.start_hint()), 14.0, body_w)
        }
        QuestStatus::InProgress => crate::ui::help::next_step(quests, q, inv)
            .map(|h| crate::ui::help::wrap(&h, 14.0, body_w))
            .unwrap_or_default(),
        QuestStatus::Completed => Vec::new(),
    }
}

/// The quest's name, its points and where it starts, over a rule.
fn draw_header(q: QuestId, x: f32, y: f32, w: f32) {
    let title_w = measure_text(q.name(), None, 24, 1.0).width;
    sharp(q.name(), x + (w - title_w) / 2.0, y + 28.0, 24.0, RED);
    let sub = format!(
        "Quest Points: {}   -   {}",
        q.quest_points(),
        q.start_hint()
    );
    let sub_w = measure_text(&sub, None, 14, 1.0).width;
    sharp(&sub, x + (w - sub_w) / 2.0, y + 46.0, 14.0, PARCHMENT_INK);
    draw_line(
        x + 20.0,
        y + 54.0,
        x + w - 20.0,
        y + 54.0,
        1.0,
        Color::new(0.45, 0.32, 0.16, 0.8),
    );
}

/// Every step: done ones ticked and struck through, the current one marked with its hint
/// below, the rest dimmed. Returns the height reached.
fn draw_steps(wrapped: &[Vec<String>], current: usize, hint: &[String], x: f32, y: f32) -> f32 {
    let (size, line_h) = (STEP_SIZE, LINE_H);
    let tx = x + 40.0;
    let mut ty = y + 76.0;
    for (i, lines) in wrapped.iter().enumerate() {
        let done = i < current;
        let is_current = i == current;
        let col = if done {
            DONE
        } else if is_current {
            RED
        } else {
            FUTURE
        };
        if done {
            // A tick in the margin.
            let (cx, cy) = (x + 22.0, ty - 5.0);
            draw_line(
                cx - 5.0,
                cy,
                cx - 1.0,
                cy + 4.0,
                2.0,
                Color::new(0.15, 0.45, 0.12, 1.0),
            );
            draw_line(
                cx - 1.0,
                cy + 4.0,
                cx + 7.0,
                cy - 6.0,
                2.0,
                Color::new(0.15, 0.45, 0.12, 1.0),
            );
        } else if is_current {
            draw_triangle(
                vec2(x + 17.0, ty - 11.0),
                vec2(x + 17.0, ty - 1.0),
                vec2(x + 26.0, ty - 6.0),
                RED,
            );
        }
        for line in lines {
            sharp(line, tx, ty, size, col);
            if is_current {
                // Faux bold for the step you are on.
                sharp(line, tx + 0.6, ty, size, col);
            }
            if done {
                let lw = measure_text(line, None, size as u16, 1.0).width;
                draw_line(tx, ty - 5.0, tx + lw, ty - 5.0, 1.2, DONE);
            }
            ty += line_h;
        }
        if is_current {
            for l in hint {
                sharp(
                    l,
                    tx + 8.0,
                    ty - 2.0,
                    14.0,
                    Color::new(0.12, 0.22, 0.42, 1.0),
                );
                ty += 16.0;
            }
        }
        ty += 8.0;
    }
    ty
}
