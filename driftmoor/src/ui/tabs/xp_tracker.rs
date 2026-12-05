//! The XP tracker: XP gained per skill this session, XP an hour, actions and time to the
//! next level. https://github.com/runelite/runelite/wiki/XP-Tracker

use super::loot::small_button;
use super::*;
use driftmoor_core::text::commas;
use driftmoor_core::trackers::{actions_left, clock, secs_to_level, xp_left};

/// The skills trained this session, the most recent first.
pub(super) fn draw(_ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let (px, py, pw) = (PANEL_INNER_X, PANEL_Y + 6.0, PANEL_INNER_W);
    text("XP Tracker", px, py + 16.0, 19.0, HIGHLIGHT);
    let drops = if v.settings.xp_drops {
        "Drops: on"
    } else {
        "Drops: off"
    };
    if small_button(drops, Rect::new(px + pw - 150.0, py, 86.0, 22.0), input) {
        *action = Some(Command::ToggleXpDrops);
    }
    if small_button("Reset", Rect::new(px + pw - 60.0, py, 58.0, 22.0), input) {
        *action = Some(Command::ResetXpTracker);
    }
    let tracked = v.xp_tracker.recent();
    let total: u32 = tracked.iter().map(|(_, t)| t.gained()).sum();
    text(
        &format!("Gained: {} XP", commas(total as u64)),
        px,
        py + 40.0,
        15.0,
        Color::new(1.0, 0.82, 0.3, 1.0),
    );
    if tracked.is_empty() {
        text("Train a skill to start.", px, py + 64.0, 15.0, INK);
        return;
    }
    for (i, (skill, t)) in tracked.iter().take(5).enumerate() {
        let y = py + 50.0 + i as f32 * 56.0;
        draw_rectangle(px, y, pw, 53.0, Color::new(0.0, 0.0, 0.0, 0.18));
        text(skill.name(), px + 4.0, y + 15.0, 15.0, INK);
        let gained = format!("+{}", commas(t.gained() as u64));
        let w = measure_text(&gained, None, 15, 1.0).width;
        text(&gained, px + pw - w - 4.0, y + 15.0, 15.0, HIGHLIGHT);
        let rate = t.xp_per_hour(v.tick);
        let left = xp_left(v.skills, *skill);
        let mut line = format!("{}/hr", commas(rate as u64));
        if let Some(n) = left.and_then(|l| actions_left(l, t.last_gain)) {
            line.push_str(&format!("   {} actions left", commas(n as u64)));
        }
        text(&line, px + 4.0, y + 31.0, 13.0, INK);
        // Progress through the level, and the time to the next one at this rate.
        let p = v.skills.level_progress(*skill);
        draw_rectangle(
            px + 4.0,
            y + 37.0,
            pw - 8.0,
            12.0,
            Color::new(0.3, 0.08, 0.06, 1.0),
        );
        draw_rectangle(
            px + 4.0,
            y + 37.0,
            (pw - 8.0) * p,
            12.0,
            Color::new(0.2, 0.55, 0.2, 1.0),
        );
        let ttl = match left.and_then(|l| secs_to_level(l, rate)) {
            Some(s) => format!("{} to level", clock(s)),
            None if left.is_none() => "Level 99".to_string(),
            None => String::new(),
        };
        centered(&ttl, px + pw / 2.0, y + 47.0, 12.0, INK);
    }
}
