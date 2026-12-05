//! The hiscores of you and the bots.

use super::*;

/// The hiscores of you and the bots.
pub(super) fn draw(_ui: &mut UiState, v: &HudView) {
    let HudView {
        bots,
        skills,
        player_name,
        ..
    } = *v;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    text("Leaderboard", px, py + 16.0, 19.0, HIGHLIGHT);
    text(
        "#   Name               Total  Cmb",
        px,
        py + 38.0,
        13.0,
        BRASS,
    );
    let rows = crate::trade::build_leaderboard(player_name, skills, bots);
    let me = rows
        .iter()
        .find(|r| r.is_player)
        .map(|r| r.rank)
        .unwrap_or(0);
    for (i, row) in rows.iter().take(14).enumerate() {
        let y = py + 58.0 + i as f32 * 19.0;
        let col = if row.is_player { HIGHLIGHT } else { INK };
        text(
            &format!(
                "{:<3} {:<18} {:>5}  {:>3}",
                row.rank, row.name, row.total_level, row.combat_level
            ),
            px,
            y,
            13.0,
            col,
        );
    }
    if me > 14 {
        text(
            &format!("You are ranked #{}", me),
            px,
            PANEL_Y + PANEL_H - 10.0,
            15.0,
            HIGHLIGHT,
        );
    }
}
