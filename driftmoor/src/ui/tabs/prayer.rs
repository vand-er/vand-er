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
    let setup = ui.quick_prayer_setup;
    if setup {
        // Choosing quick-prayers: the lit ones are what the Prayer orb turns on.
        text("Quick-prayers", px, py + 16.0, 19.0, HIGHLIGHT);
        let done = Rect::new(px + pw - 64.0, py, 60.0, 24.0);
        frame::button(done.x, done.y, done.w, done.h, false, done.contains(mouse));
        centered("Done", done.x + done.w / 2.0, done.y + 17.0, 15.0, INK);
        if left_clicked && done.contains(mouse) {
            ui.quick_prayer_setup = false;
            return;
        }
    } else {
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
    }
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
        let lit = if setup {
            v.settings.quick_prayers.contains(p)
        } else {
            active_prayers.contains(p)
        };
        let r = frame::button(x, y, cw - 4.0, ch, lit, hover);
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
            ui.hovered_item = Some(p.tooltip());
        }
        if left_clicked && unlocked && r.contains(mouse) {
            *action = Some(if setup {
                Command::PickQuickPrayer(*p)
            } else {
                Command::TogglePrayer(*p)
            });
        }
    }
}
