//! The prayer book.

use super::*;

/// The prayer book.
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let HudView {
        skills,
        prayer_points,
        active_prayers,
        ..
    } = *v;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    text(
        &format!(
            "Prayer {}/{}",
            prayer_points.ceil() as u32,
            skills.get_level(Skill::Prayer)
        ),
        px,
        py + 16.0,
        19.0,
        HIGHLIGHT,
    );
    let prayers = [
        Prayer::HardyHide,
        Prayer::SurgeOfMight,
        Prayer::KeenMind,
        Prayer::StoneHide,
        Prayer::TitansMight,
        Prayer::QuickenedMind,
        Prayer::WardMagic,
        Prayer::WardMissiles,
        Prayer::WardMelee,
    ];
    let (cw, ch) = (pw / 3.0, 96.0);
    for (i, p) in prayers.iter().enumerate() {
        let x = px + (i % 3) as f32 * cw;
        let y = py + 30.0 + (i / 3) as f32 * (ch + 4.0);
        let unlocked = skills.get_level(Skill::Prayer) >= p.required_level();
        let hover = Rect::new(x, y, cw - 4.0, ch).contains(mouse);
        let r = frame::button(x, y, cw - 4.0, ch, active_prayers.contains(p), hover);
        draw_tab_icon(TabIcon::Prayer, x + cw / 2.0 - 2.0, y + 26.0);
        let tint = if unlocked {
            INK
        } else {
            Color::new(0.55, 0.5, 0.45, 1.0)
        };
        for (k, word) in p.name().split_whitespace().enumerate() {
            centered(
                word,
                x + cw / 2.0 - 2.0,
                y + 54.0 + k as f32 * 12.0,
                12.0,
                tint,
            );
        }
        centered(
            &format!("Lv {}", p.required_level()),
            x + cw / 2.0 - 2.0,
            y + ch - 4.0,
            12.0,
            HIGHLIGHT,
        );
        if hover {
            ui.hover_text = format!("{} (level {})", p.name(), p.required_level());
        }
        if left_clicked && unlocked && r.contains(mouse) {
            *action = Some(Command::TogglePrayer(*p));
        }
    }
}
