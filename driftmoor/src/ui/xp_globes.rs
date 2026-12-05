//! XP globes: a ring per recently trained skill along the top of the game view, filled
//! with the progress to the next level. A globe stays for ten seconds after its last gain;
//! hovering one shows the XP left.

use crate::types::{Skill, SkillSet};
use crate::ui::frame::{HIGHLIGHT, INK, VIEW_W, VIEW_X, VIEW_Y};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Seconds a globe stays after the skill's last gain.
pub const LIFE: f32 = 10.0;
/// The most globes shown at once; the oldest goes first.
const MAX: usize = 8;
const R: f32 = 19.0;

#[derive(Default)]
pub struct XpGlobes {
    known: HashMap<Skill, u32>,
    /// (skill, seconds left), oldest first.
    globes: Vec<(Skill, f32)>,
}

impl XpGlobes {
    /// Forget the known XP (after a load), so loaded totals light no globes.
    pub fn reset(&mut self, skills: &SkillSet) {
        self.globes.clear();
        self.known = Skill::ALL.iter().map(|&s| (s, skills.get_xp(s))).collect();
    }

    /// Lights (or refreshes) a globe for every skill that gained XP since the last check.
    pub fn check(&mut self, skills: &SkillSet) {
        for skill in Skill::ALL {
            let xp = skills.get_xp(skill);
            let before = *self.known.entry(skill).or_insert(xp);
            if xp > before {
                self.globes.retain(|g| g.0 != skill);
                self.globes.push((skill, LIFE));
                if self.globes.len() > MAX {
                    self.globes.remove(0);
                }
            }
            self.known.insert(skill, xp);
        }
    }

    /// Counts the globes down by `dt` seconds and drops the ones that ran out.
    pub fn age(&mut self, dt: f32) {
        for g in &mut self.globes {
            g.1 -= dt;
        }
        self.globes.retain(|g| g.1 > 0.0);
    }

    /// The skills with a globe showing, oldest first.
    #[cfg(test)]
    pub fn skills(&self) -> Vec<Skill> {
        self.globes.iter().map(|g| g.0).collect()
    }

    /// Draws the globes in a row centred along the top of the game view, with a tooltip
    /// for the one under the mouse.
    pub fn draw(&self, skills: &SkillSet, mouse: Vec2) {
        let n = self.globes.len() as f32;
        let gap = R * 2.0 + 8.0;
        let x0 = VIEW_X + VIEW_W / 2.0 - (n - 1.0) * gap / 2.0;
        let y = VIEW_Y + 30.0;
        let mut tip = None;
        for (i, &(skill, left)) in self.globes.iter().enumerate() {
            let c = vec2(x0 + i as f32 * gap, y);
            // Fades over its last second.
            let a = left.min(1.0);
            let lvl = skills.get_level(skill);
            let p = skills.level_progress(skill);
            draw_circle(c.x, c.y, R, Color::new(0.08, 0.06, 0.04, 0.75 * a));
            draw_circle_lines(c.x, c.y, R, 3.0, Color::new(0.0, 0.0, 0.0, 0.6 * a));
            let ring = if lvl >= 99 {
                Color::new(1.0, 0.8, 0.25, a)
            } else {
                Color::new(0.4, 0.8, 0.35, a)
            };
            if p > 0.0 {
                draw_arc(c.x, c.y, 40, R - 3.0, -90.0, 3.0, 360.0 * p, ring);
            }
            let num = lvl.to_string();
            let w = measure_text(&num, None, 17, 1.0).width;
            draw_text(
                &num,
                c.x - w / 2.0,
                c.y + 1.0,
                17.0,
                Color::new(INK.r, INK.g, INK.b, a),
            );
            let abbr: String = skill.name().chars().take(3).collect();
            let w = measure_text(&abbr, None, 11, 1.0).width;
            let gold = Color::new(HIGHLIGHT.r, HIGHLIGHT.g, HIGHLIGHT.b, a);
            draw_text(&abbr, c.x - w / 2.0, c.y + 12.0, 11.0, gold);
            if (mouse - c).length() < R {
                tip = Some((skill, c));
            }
        }
        if let Some((skill, c)) = tip {
            let xp = skills.get_xp(skill);
            let lvl = skills.get_level(skill);
            let mut lines = vec![
                format!("{}: level {lvl}", skill.name()),
                format!("XP: {xp}"),
            ];
            if lvl < 99 {
                let next = SkillSet::xp_for_level(lvl + 1);
                lines.push(format!("XP left: {}", next.saturating_sub(xp)));
            }
            let w = lines
                .iter()
                .map(|l| measure_text(l, None, 15, 1.0).width)
                .fold(0.0, f32::max);
            let (x, y) = (c.x - w / 2.0 - 6.0, c.y + R + 6.0);
            let h = lines.len() as f32 * 17.0 + 6.0;
            draw_rectangle(x, y, w + 12.0, h, Color::new(0.08, 0.06, 0.04, 0.9));
            draw_rectangle_lines(x, y, w + 12.0, h, 1.0, HIGHLIGHT);
            for (k, l) in lines.iter().enumerate() {
                draw_text(l, x + 6.0, y + 16.0 + k as f32 * 17.0, 15.0, INK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_lights_a_globe_for_ten_seconds() {
        let mut skills = SkillSet::default();
        let mut g = XpGlobes::default();
        g.reset(&skills);
        skills.add_xp(Skill::Mining, 30);
        g.check(&skills);
        assert_eq!(g.skills(), vec![Skill::Mining]);
        g.age(6.0);
        // A second gain refreshes the globe and moves it to the end.
        skills.add_xp(Skill::Fishing, 10);
        g.check(&skills);
        g.age(3.0);
        skills.add_xp(Skill::Mining, 30);
        g.check(&skills);
        assert_eq!(g.skills(), vec![Skill::Fishing, Skill::Mining]);
        g.age(8.0);
        assert_eq!(g.skills(), vec![Skill::Mining]);
        g.age(2.5);
        assert!(g.skills().is_empty());
        // A load lights nothing.
        skills.add_xp(Skill::Attack, 90_000);
        g.reset(&skills);
        g.check(&skills);
        assert!(g.skills().is_empty());
    }
}
