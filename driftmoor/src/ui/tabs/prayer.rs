//! The prayer book: a glyph per prayer, faded until unlocked, glowing while on.

use super::*;
use crate::assets::glyphs::Glyph;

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
    let (px, py) = panel_origin();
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
    // One glyph per prayer, in its tier's colour. Locked prayers are faded, active ones
    // glow; the name and level are in the tooltip.
    // https://oldschool.runescape.wiki/w/Prayer
    let level = skills.get_level(Skill::Prayer);
    let (cw, ch) = (pw / 3.0, 66.0);
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let x = px + (i % 3) as f32 * cw;
        let y = py + 30.0 + (i / 3) as f32 * (ch + 4.0);
        let r = Rect::new(x, y, cw - 4.0, ch);
        let unlocked = level >= p.required_level();
        let hover = r.contains(mouse);
        let lit = if setup {
            v.settings.quick_prayers.contains(p)
        } else {
            active_prayers.contains(p)
        };
        if hover {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.06));
        }
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        if lit {
            // A soft pale glow behind an active prayer.
            for (rad, a) in [(31.0, 0.12), (27.0, 0.18), (23.0, 0.3)] {
                draw_circle(cx, cy, rad, Color::new(1.0, 0.96, 0.78, a));
            }
        }
        let alpha = if unlocked { 1.0 } else { 0.35 };
        v.models.draw_glyph(
            Glyph::Prayer(*p),
            cx - 24.0,
            cy - 24.0,
            48.0,
            Color::new(1.0, 1.0, 1.0, alpha),
        );
        if hover {
            ui.hover_text = if unlocked {
                let verb = match (setup, lit) {
                    (true, true) => "Unpick",
                    (true, false) => "Pick",
                    (false, true) => "Deactivate",
                    (false, false) => "Activate",
                };
                format!("{verb} {}", p.name())
            } else {
                format!("{} (needs Prayer level {})", p.name(), p.required_level())
            };
            ui.hovered_item = Some(p.tooltip());
        }
        if left_clicked && unlocked && hover {
            *action = Some(if setup {
                Command::PickQuickPrayer(*p)
            } else {
                Command::TogglePrayer(*p)
            });
        }
    }
}
