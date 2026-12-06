//! Orrin's rewards window: Tasks, Unlock and Buy tabs, paid in Slayer points.
//! https://oldschool.runescape.wiki/w/Slayer_Rewards

use super::*;
use driftmoor_core::slayer_rewards::{BLOCK_COST, BUY, CANCEL_COST, MAX_BLOCKS, Unlock, task_name};

/// The tabs, in order (`UiState::slayer_rewards` holds the open one).
const TABS: [&str; 3] = ["Tasks", "Unlock", "Buy"];
const W: f32 = 520.0;
const H: f32 = 330.0;
const ROW_H: f32 = 40.0;
const POINTS: Color = Color::new(0.5, 1.0, 0.5, 1.0);

pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let Some(tab) = ui.slayer_rewards else {
        return;
    };
    let (x, y, close) = modal("Slayer Rewards", W, H, input.mouse, input.left_clicked);
    if close {
        *action = Some(Command::CloseSlayerRewards);
        return;
    }
    for (i, name) in TABS.iter().enumerate() {
        let r = Rect::new(x + 8.0 + i as f32 * 92.0, y + 8.0, 88.0, 26.0);
        let hover = r.contains(input.mouse);
        frame::button(r.x, r.y, r.w, r.h, tab as usize == i, hover);
        centered(name, r.x + r.w / 2.0, r.y + 18.0, 16.0, INK);
        if hover && input.left_clicked {
            ui.slayer_rewards = Some(i as u8);
        }
    }
    let points = format!("Slayer points: {}", commas(v.pvm.slayer_points as u64));
    text(
        &points,
        x + W - 12.0 - measure(&points, 16.0),
        y + 26.0,
        16.0,
        POINTS,
    );
    let body = Rect::new(x + 8.0, y + 42.0, W - 16.0, H - 28.0 - 50.0);
    draw_rectangle(body.x, body.y, body.w, body.h, SLATE_DARK);
    draw_rectangle_lines(body.x, body.y, body.w, body.h, 1.5, BRASS_DARK);
    let clicked = match tab {
        0 => tasks_tab(ui, v, input, body),
        1 => unlock_tab(ui, v, input, body),
        _ => buy_tab(ui, v, input, body),
    };
    if clicked.is_some() {
        *action = clicked;
    }
}

/// A small button at the row's right edge; true when clicked.
fn row_button(label: &str, r: Rect, enabled: bool, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover && enabled);
    let col = if enabled {
        HIGHLIGHT
    } else {
        Color::new(0.55, 0.52, 0.46, 1.0)
    };
    centered(label, r.x + r.w / 2.0, r.y + 18.0, 15.0, col);
    hover && input.left_clicked && enabled
}

/// The right-hand button of row `i` in the body.
fn button_rect(body: Rect, i: usize) -> Rect {
    Rect::new(
        body.right() - 136.0,
        body.y + 8.0 + i as f32 * ROW_H,
        128.0,
        26.0,
    )
}

fn tasks_tab(ui: &mut UiState, v: &HudView, input: &Input, body: Rect) -> Option<Command> {
    let pvm = v.pvm;
    let (tx, mut out) = (body.x + 10.0, None);
    let task = match &pvm.slayer_task {
        Some(t) => format!("Task: {} {}s left", t.remaining, t.target_name),
        None => "No task. Ask Orrin for one.".to_string(),
    };
    text(&task, tx, body.y + 26.0, 16.0, INK);
    let streak = format!("Streak: {}", pvm.slayer_streak);
    text(
        &streak,
        tx + 300.0 - measure(&streak, 14.0),
        body.y + 26.0,
        14.0,
        INK,
    );
    let has_task = pvm.slayer_task.is_some();
    let rows = [
        (
            format!("Cancel task ({CANCEL_COST})"),
            "Drop it; the streak is kept.",
            Command::SlayerCancelTask,
            pvm.slayer_points >= CANCEL_COST,
        ),
        (
            format!("Block task ({BLOCK_COST})"),
            "Drop it, and never get it again.",
            Command::SlayerBlockTask,
            pvm.slayer_points >= BLOCK_COST && pvm.rewards.blocked.len() < MAX_BLOCKS,
        ),
    ];
    for (i, (label, about, cmd, can)) in rows.into_iter().enumerate() {
        let r = button_rect(body, i + 1);
        text(about, tx, r.y + 18.0, 14.0, INK);
        if row_button(&label, r, can && has_task, input) {
            out = Some(cmd);
        }
    }
    let by = body.y + 140.0;
    let head = format!("Blocked ({}/{MAX_BLOCKS})", pvm.rewards.blocked.len());
    text(&head, tx, by, 16.0, HIGHLIGHT);
    for slot in 0..MAX_BLOCKS {
        let ry = by + 8.0 + slot as f32 * 25.0;
        let Some(&kind) = pvm.rewards.blocked.get(slot) else {
            text(
                "Empty slot",
                tx + 8.0,
                ry + 17.0,
                14.0,
                Color::new(0.6, 0.57, 0.5, 1.0),
            );
            continue;
        };
        text(task_name(kind), tx + 8.0, ry + 17.0, 14.0, INK);
        let r = Rect::new(body.right() - 136.0, ry, 128.0, 22.0);
        if r.contains(input.mouse) {
            ui.hover_text = format!("Unblock {} (no refund)", task_name(kind));
        }
        if row_button("Unblock", r, true, input) {
            out = Some(Command::SlayerUnblock(slot));
        }
    }
    out
}

fn unlock_tab(ui: &mut UiState, v: &HudView, input: &Input, body: Rect) -> Option<Command> {
    let rewards = &v.pvm.rewards;
    let mut out = None;
    for (i, &u) in Unlock::ALL.iter().enumerate() {
        let def = u.def();
        let r = Rect::new(
            body.right() - 136.0,
            body.y + 10.0 + i as f32 * 60.0,
            128.0,
            26.0,
        );
        let owned = rewards.unlocked.contains(&u);
        text(
            &format!("{} ({} points)", def.name, def.cost),
            body.x + 10.0,
            r.y + 18.0,
            16.0,
            HIGHLIGHT,
        );
        text(def.about, body.x + 10.0, r.y + 44.0, 14.0, INK);
        let (label, enabled) = match (owned, def.toggle) {
            (false, _) => ("Unlock".to_string(), v.pvm.slayer_points >= def.cost),
            (true, true) if rewards.active(u) => ("On: switch off".to_string(), true),
            (true, true) => ("Off: switch on".to_string(), true),
            (true, false) => ("Unlocked".to_string(), false),
        };
        if r.contains(input.mouse) {
            ui.hover_text = format!("{} {}", label, def.name);
        }
        if row_button(&label, r, enabled, input) {
            out = Some(Command::SlayerUnlock(u));
        }
    }
    out
}

fn buy_tab(ui: &mut UiState, v: &HudView, input: &Input, body: Rect) -> Option<Command> {
    let mut out = None;
    for (i, b) in BUY.iter().enumerate() {
        let r = button_rect(body, i);
        let name = b.item.def().name;
        let stack = ItemStack {
            id: b.item,
            amount: b.amount,
            noted: false,
        };
        item_cell(v.models, stack, body.x + 8.0, r.y - 4.0, 34.0);
        let line = match b.amount {
            1 => name.to_string(),
            n => format!("{n} x {name}"),
        };
        text(&line, body.x + 52.0, r.y + 18.0, 16.0, INK);
        text(
            &format!("{} points", b.cost),
            body.x + 240.0,
            r.y + 18.0,
            15.0,
            POINTS,
        );
        if r.contains(input.mouse) {
            ui.hover_text = format!("Buy {line} for {} Slayer points", b.cost);
            ui.hovered_item = Some(name.to_string());
        }
        if row_button("Buy", r, v.pvm.slayer_points >= b.cost, input) {
            out = Some(Command::SlayerBuy(i));
        }
    }
    out
}
