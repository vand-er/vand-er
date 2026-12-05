//! The quest list; clicking a quest opens its journal.

use super::*;

/// The quest list; clicking a quest opens its journal.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input) {
    let HudView { quests, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text(
        &format!("Quest Points: {}", quests.total_qp()),
        px,
        py + 16.0,
        19.0,
        HIGHLIGHT,
    );
    for (i, q) in QuestId::ALL.iter().enumerate() {
        let y = py + 46.0 + i as f32 * 30.0;
        let (col, state) = match quests.status(*q) {
            QuestStatus::NotStarted => (Color::new(1.0, 0.35, 0.3, 1.0), "not started"),
            QuestStatus::InProgress => (Color::new(1.0, 0.9, 0.3, 1.0), "in progress"),
            QuestStatus::Completed => (Color::new(0.4, 1.0, 0.45, 1.0), "complete"),
        };
        let row = Rect::new(px, y - 16.0, pw, 26.0);
        if ui.quest_journal == Some(*q) {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
        }
        text(q.name(), px + 4.0, y, 17.0, col);
        if row.contains(mouse) {
            ui.hover_text = format!("Read journal: {} ({})", q.name(), state);
            if left_clicked {
                ui.quest_journal = if ui.quest_journal == Some(*q) {
                    None
                } else {
                    Some(*q)
                };
            }
        }
    }
}
