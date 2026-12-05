//! The skills tab: every level with a progress bar, the total level in the last cell,
//! the XP to the next level in a tooltip, and a click opens the skill's guide.

use super::*;

/// The skills tab: every level, and the XP to the next one on hover.
/// https://oldschool.runescape.wiki/w/Skills_tab
pub(super) fn draw(ui: &mut UiState, v: &HudView, input: &Input) {
    let HudView {
        skills,
        current_hp,
        prayer_points,
        ..
    } = *v;
    let Input { mouse, .. } = *input;
    let px = PANEL_INNER_X;
    let py = PANEL_Y + 6.0;
    let pw = PANEL_INNER_W;
    let (cw, ch) = (pw / 3.0, 38.0);
    for (i, &skill) in Skill::ALL.iter().enumerate() {
        let x = px + (i % 3) as f32 * cw;
        let y = py + (i / 3) as f32 * (ch + 2.0);
        let r = Rect::new(x, y, cw - 2.0, ch);
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if r.contains(mouse) {
                SLATE_LIGHT
            } else {
                SLATE_DARK
            },
        );
        let lvl = skills.get_level(skill);
        let cur = if skill == Skill::Hitpoints {
            current_hp
        } else if skill == Skill::Prayer {
            prayer_points.ceil() as u32
        } else {
            skills.boosted_level(skill)
        };
        // A boosted level is green, a drained one red.
        let pools = matches!(skill, Skill::Hitpoints | Skill::Prayer);
        let cur_color = if pools {
            INK
        } else if cur > lvl {
            Color::new(0.35, 0.9, 0.35, 1.0)
        } else if cur < lvl {
            Color::new(1.0, 0.4, 0.3, 1.0)
        } else {
            INK
        };
        // The whole name, in a smaller size when it would not fit.
        let name = skill.name();
        let mut size = 13u16;
        while size > 9 && measure_text(name, None, size, 1.0).width > r.w - 8.0 {
            size -= 1;
        }
        text(name, x + 4.0, y + 14.0, size as f32, HIGHLIGHT);
        let cur_text = format!("{cur}");
        text(&cur_text, x + 4.0, y + 32.0, 17.0, cur_color);
        let w = measure_text(&cur_text, None, 17, 1.0).width;
        text(&format!("/{lvl}"), x + 4.0 + w, y + 32.0, 17.0, INK);
        // Progress to the next level along the bottom edge; full and gold at 99.
        let p = skills.level_progress(skill);
        let bar = if lvl >= 99 {
            Color::new(1.0, 0.8, 0.25, 1.0)
        } else {
            Color::new(0.35, 0.75, 0.35, 1.0)
        };
        draw_rectangle(
            r.x + 2.0,
            r.y + r.h - 4.0,
            r.w - 4.0,
            3.0,
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        draw_rectangle(r.x + 2.0, r.y + r.h - 4.0, (r.w - 4.0) * p, 3.0, bar);
        if r.contains(mouse) {
            let xp = skills.get_xp(skill);
            ui.hover_text = format!("View {} guide", skill.name());
            if input.left_clicked {
                ui.skill_guide = Some(skill);
            }
            let tip = if lvl < 99 {
                let next = SkillSet::xp_for_level(lvl + 1);
                format!(
                    "{}\nXP: {}\nNext level at: {}\nRemaining XP: {}",
                    skill.name(),
                    commas(xp as u64),
                    commas(next as u64),
                    commas((next - xp) as u64)
                )
            } else {
                format!("{}\nXP: {}", skill.name(), commas(xp as u64))
            };
            // The Slayer skill also names the current task.
            ui.hovered_item = Some(match v.slayer {
                Some(task) if skill == Skill::Slayer => format!("{tip}\n{task}"),
                _ => tip,
            });
        }
    }
    // Total level fills the last cell; hovering it shows the total XP.
    let i = Skill::ALL.len();
    let (x, y) = (px + (i % 3) as f32 * cw, py + (i / 3) as f32 * (ch + 2.0));
    let r = Rect::new(x, y, cw - 2.0, ch);
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if r.contains(mouse) {
            SLATE_LIGHT
        } else {
            SLATE_DARK
        },
    );
    text("Total level:", x + 4.0, y + 14.0, 13.0, HIGHLIGHT);
    text(
        &skills.total_level().to_string(),
        x + 4.0,
        y + 32.0,
        17.0,
        INK,
    );
    if r.contains(mouse) {
        ui.hover_text = "Total level".to_string();
        ui.hovered_item = Some(format!("Total XP: {}", commas(skills.total_xp())));
    }
}
