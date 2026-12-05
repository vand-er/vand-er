//! Text drawn over the game view.

use super::*;

/// Text over the game view: what the mouse is over, the region, the Blightlands level.
pub(super) fn draw_overlays(ui: &mut UiState, v: &HudView) {
    let HudView {
        world,
        player_pos,
        region_name,
        ..
    } = *v;
    draw_hover_text(ui);
    hard_text(region_name, VIEW_X + 6.0, VIEW_Y + 40.0, 16.0, HIGHLIGHT);
    let mut y = VIEW_Y + 50.0;
    if let Some(foe) = v.opponent.filter(|_| v.settings.opponent_info) {
        draw_opponent(foe, y);
        y += 52.0;
    }
    if let Some(slayer) = v.slayer {
        // The task count, as an infobox under the opponent box.
        let w = measure_text(slayer, None, 15, 1.0).width + 16.0;
        draw_rectangle(VIEW_X + 6.0, y, w, 24.0, Color::new(0.05, 0.05, 0.1, 0.75));
        draw_rectangle_lines(VIEW_X + 6.0, y, w, 24.0, 1.0, BLACK);
        text(slayer, VIEW_X + 14.0, y + 17.0, 15.0, INK);
        y += 30.0;
    }
    draw_timers(v.timers, y);
    if driftmoor_core::rules::multi::is_multi(player_pos) {
        // Any number of monsters can fight here: two overlapping shields mark it.
        let (x, y) = (VIEW_X + VIEW_W - 140.0, VIEW_Y + VIEW_H - 86.0);
        draw_rectangle(x, y, 130.0, 30.0, Color::new(0.05, 0.05, 0.1, 0.75));
        for (dx, c) in [(0.0, Color::new(0.75, 0.6, 0.3, 1.0)), (8.0, INK)] {
            draw_rectangle(x + 8.0 + dx, y + 6.0 + dx * 0.5, 12.0, 14.0, c);
            draw_rectangle_lines(x + 8.0 + dx, y + 6.0 + dx * 0.5, 12.0, 14.0, 1.5, BLACK);
        }
        text("Multicombat", x + 36.0, y + 20.0, 16.0, INK);
    }
    if world.is_blightlands(player_pos) {
        let lvl = world.blight_level(player_pos);
        let label = format!("Blightlands level {}", lvl);
        // The box fits its text: skull, gap, label and a margin.
        let w = 34.0 + measure_text(&label, None, 16, 1.0).width + 10.0;
        let x = VIEW_X + VIEW_W - w - 10.0;
        draw_rectangle(
            x,
            VIEW_Y + VIEW_H - 46.0,
            w,
            36.0,
            Color::new(0.1, 0.02, 0.02, 0.75),
        );
        // A skull drawn from shapes.
        draw_circle(x + 18.0, VIEW_Y + VIEW_H - 30.0, 9.0, INK);
        draw_rectangle(x + 12.0, VIEW_Y + VIEW_H - 25.0, 12.0, 7.0, INK);
        draw_circle(x + 14.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        draw_circle(x + 21.5, VIEW_Y + VIEW_H - 31.0, 2.3, BLACK);
        text(
            &label,
            x + 34.0,
            VIEW_Y + VIEW_H - 23.0,
            16.0,
            Color::new(1.0, 0.4, 0.3, 1.0),
        );
    }
}

/// A Hitpoints bar with "cur / max" on it.
fn hp_bar(x: f32, y: f32, w: f32, h: f32, hp: u32, max: u32) {
    let frac = if max == 0 {
        0.0
    } else {
        (hp as f32 / max as f32).clamp(0.0, 1.0)
    };
    draw_rectangle(x, y, w, h, Color::new(0.55, 0.05, 0.05, 1.0));
    draw_rectangle(x, y, w * frac, h, Color::new(0.1, 0.6, 0.15, 1.0));
    draw_rectangle_lines(x, y, w, h, 1.0, BLACK);
    let label = format!("{hp} / {max}");
    let tw = measure_text(&label, None, 15, 1.0).width;
    let (tx, ty) = ((x + (w - tw) / 2.0).round(), (y + h / 2.0 + 5.0).round());
    text(&label, tx + 1.0, ty + 1.0, 15.0, BLACK);
    text(&label, tx, ty, 15.0, INK);
}

/// The opponent box: name and level over a Hitpoints bar, under the hover text. A boss
/// also gets a wide bar across the top of the view.
fn draw_opponent(foe: &crate::sim::opponent::Opponent, y: f32) {
    let title = format!("{} (level-{})", foe.name, foe.level);
    let w = (measure_text(&title, None, 15, 1.0).width + 16.0).max(150.0);
    let x = VIEW_X + 6.0;
    draw_rectangle(x, y, w, 46.0, Color::new(0.05, 0.05, 0.1, 0.75));
    draw_rectangle_lines(x, y, w, 46.0, 1.0, BLACK);
    text(&title, x + 8.0, y + 17.0, 15.0, HIGHLIGHT);
    hp_bar(x + 8.0, y + 23.0, w - 16.0, 16.0, foe.hp, foe.max_hp);
    if foe.boss {
        let bw = VIEW_W * 0.5;
        let bx = VIEW_X + (VIEW_W - bw) / 2.0;
        centered(&foe.name, bx + bw / 2.0, VIEW_Y + 18.0, 17.0, HIGHLIGHT);
        hp_bar(bx, VIEW_Y + 24.0, bw, 18.0, foe.hp, foe.max_hp);
    }
}

/// Timer infoboxes in a row: the effect's initial, its value and a countdown.
fn draw_timers(timers: &[crate::sim::opponent::Timer], y: f32) {
    for (i, t) in timers.iter().enumerate() {
        let (x, w, h) = (VIEW_X + 6.0 + i as f32 * 50.0, 46.0, 46.0);
        let col = if t.poison {
            Color::new(0.1, 0.35, 0.1, 0.85)
        } else {
            Color::new(0.05, 0.05, 0.1, 0.75)
        };
        draw_rectangle(x, y, w, h, col);
        draw_rectangle_lines(x, y, w, h, 1.0, BLACK);
        let short: String = if t.name.len() <= 6 {
            t.name.to_string()
        } else {
            t.name.chars().take(3).collect()
        };
        centered(&short, x + w / 2.0, y + 13.0, 12.0, HIGHLIGHT);
        centered(&t.value, x + w / 2.0, y + 29.0, 17.0, INK);
        let clock = format!("{}:{:02}", t.secs / 60, t.secs % 60);
        centered(&clock, x + w / 2.0, y + 42.0, 12.0, INK);
    }
}

/// Text with an opaque one-pixel shadow, readable over any ground.
fn hard_text(t: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(t, x + 1.0, y + 1.0, size, BLACK);
    draw_text(t, x, y, size, col);
}

/// The mouseover text, top left: a white action, the target in its menu colour with its
/// level, and "/ N more options" (OSRS: Choose Option). Text set by the interface instead
/// is drawn plain white.
fn draw_hover_text(ui: &UiState) {
    let (x, y, size) = (VIEW_X + 6.0, VIEW_Y + 20.0, 20.0);
    let world = ui
        .hover_option
        .as_ref()
        .filter(|(opt, _)| ui.hover_text == format!("{}{}", opt.label, opt.target_text()));
    let Some((opt, more)) = world else {
        hard_text(&ui.hover_text, x, y, size, WHITE);
        return;
    };
    let w = |t: &str| measure_text(t, None, size as u16, 1.0).width;
    let mut cx = x;
    hard_text(&opt.label, cx, y, size, WHITE);
    cx += w(&opt.label);
    hard_text(&opt.target_name, cx, y, size, opt.target_color);
    cx += w(&opt.target_name);
    if let Some((theirs, mine)) = opt.target_level {
        let lvl = format!(" (level-{theirs})");
        hard_text(&lvl, cx, y, size, level_color(theirs, mine));
        cx += w(&lvl);
    }
    if *more > 0 {
        let more = format!(" / {more} more option{}", if *more == 1 { "" } else { "s" });
        hard_text(&more, cx, y, size, WHITE);
    }
}
