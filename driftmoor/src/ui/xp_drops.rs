//! XP drops: "+25 Woodcutting" floats up the right edge of the game view and fades
//! whenever a skill gains experience, whatever granted it.

use crate::ui::frame::{HIGHLIGHT, INK, VIEW_W, VIEW_X, VIEW_Y};
use crate::types::{Skill, SkillSet};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Seconds a drop stays on screen.
const LIFE: f32 = 1.8;
/// Pixels a drop rises over its life.
const RISE: f32 = 90.0;

#[derive(Default)]
pub struct XpDrops {
    /// The XP each skill had when last checked (unknown skills are learned silently).
    known: HashMap<Skill, u32>,
    /// (skill, gained XP, seconds shown so far)
    drops: Vec<(Skill, u32, f32)>,
}

impl XpDrops {
    /// Forget the known XP (after loading a save), so the loaded totals make no drops.
    pub fn reset(&mut self, skills: &SkillSet) {
        self.drops.clear();
        self.known = Skill::ALL.iter().map(|&s| (s, skills.get_xp(s))).collect();
    }

    /// Adds a drop for every skill whose XP went up since the last check.
    pub fn check(&mut self, skills: &SkillSet) {
        for skill in Skill::ALL {
            let xp = skills.get_xp(skill);
            let before = *self.known.entry(skill).or_insert(xp);
            if xp > before {
                // Gains in the same frame stack on one line per skill.
                match self.drops.iter_mut().find(|d| d.0 == skill && d.2 < 0.15) {
                    Some(d) => d.1 += xp - before,
                    None => self.drops.push((skill, xp - before, 0.0)),
                }
            }
            self.known.insert(skill, xp);
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.drops.len()
    }

    /// Advances and draws the drops, right-aligned on the game view under the quest tracker.
    pub fn draw(&mut self, dt: f32) {
        for d in &mut self.drops {
            d.2 += dt;
        }
        self.drops.retain(|d| d.2 < LIFE);
        let right = VIEW_X + VIEW_W - 10.0;
        for (i, (skill, xp, t)) in self.drops.iter().enumerate() {
            let k = t / LIFE;
            let alpha = ((1.0 - k) / 0.3).min(1.0);
            // Newer drops start lower so simultaneous ones don't overlap.
            let y = (VIEW_Y + 300.0 - k * RISE + (self.drops.len() - 1 - i) as f32 * -24.0).round();
            let label = format!("+{xp} {} XP", skill.name());
            let size = 18.0;
            let w = measure_text(&label, None, size as u16, 1.0).width;
            let x = (right - w).round();
            draw_rectangle(x - 6.0, y - 15.0, w + 12.0, 21.0, Color::new(0.08, 0.06, 0.04, 0.55 * alpha));
            draw_rectangle_lines(x - 6.0, y - 15.0, w + 12.0, 21.0, 1.0, Color::new(HIGHLIGHT.r, HIGHLIGHT.g, HIGHLIGHT.b, 0.6 * alpha));
            draw_text(&label, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.8 * alpha));
            let (head, rest) = label.split_at(label.find(' ').unwrap_or(0));
            draw_text(head, x, y, size, Color::new(HIGHLIGHT.r, HIGHLIGHT.g, HIGHLIGHT.b, alpha));
            let hw = measure_text(head, None, size as u16, 1.0).width;
            draw_text(rest, x + hw, y, size, Color::new(INK.r, INK.g, INK.b, alpha));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gains_make_drops_and_loads_do_not() {
        let mut skills = SkillSet::default();
        let mut drops = XpDrops::default();
        drops.reset(&skills);
        drops.check(&skills);
        assert_eq!(drops.count(), 0);
        skills.add_xp(Skill::Woodcutting, 25);
        skills.add_xp(Skill::Attack, 12);
        drops.check(&skills);
        assert_eq!(drops.count(), 2);
        // A loaded save with lots of XP makes no drops.
        skills.add_xp(Skill::Mining, 50_000);
        drops.reset(&skills);
        drops.check(&skills);
        assert_eq!(drops.count(), 0);
    }
}
