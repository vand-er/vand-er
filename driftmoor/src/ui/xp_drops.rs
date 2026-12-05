//! XP drops: each tick's gains rise up the right edge of the game view as the badges of
//! the skills that gained and the XP between them, into a box with the total XP, and fade
//! as they reach it. https://oldschool.runescape.wiki/w/Minimap (XP drops)

use crate::types::{Skill, SkillSet};
use crate::ui::frame::{BRASS, HIGHLIGHT, INK, VIEW_W, VIEW_X, VIEW_Y};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Seconds a drop takes to rise into the counter.
const LIFE: f32 = 1.8;
/// Where drops start, and the counter box they rise into (its top edge).
const START_Y: f32 = VIEW_Y + 330.0;
const COUNTER_Y: f32 = VIEW_Y + 190.0;
const COUNTER_H: f32 = 22.0;
/// A drop's line height; drops from later ticks start a line lower.
const LINE: f32 = 22.0;

/// One tick's gains: the skills that gained, in skill order, and the XP between them.
struct Drop {
    skills: Vec<Skill>,
    xp: u32,
    age: f32,
}

#[derive(Default)]
pub struct XpDrops {
    /// The XP each skill had when last checked (unknown skills are learned silently).
    known: HashMap<Skill, u32>,
    drops: Vec<Drop>,
}

impl XpDrops {
    /// Forget the known XP (after loading a save), so the loaded totals make no drops.
    pub fn reset(&mut self, skills: &SkillSet) {
        self.drops.clear();
        self.known = Skill::ALL.iter().map(|&s| (s, skills.get_xp(s))).collect();
    }

    /// Adds one drop for everything gained since the last check (checked every frame, so
    /// one tick's gains make one drop).
    pub fn check(&mut self, skills: &SkillSet) {
        let mut gained = Vec::new();
        let mut xp_total = 0;
        for skill in Skill::ALL {
            let xp = skills.get_xp(skill);
            let before = *self.known.entry(skill).or_insert(xp);
            if xp > before {
                gained.push(skill);
                xp_total += xp - before;
            }
            self.known.insert(skill, xp);
        }
        if !gained.is_empty() {
            self.drops.push(Drop {
                skills: gained,
                xp: xp_total,
                age: 0.0,
            });
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.drops.len()
    }

    /// The (skills, XP) of each drop showing, oldest first.
    #[cfg(test)]
    pub fn shown(&self) -> Vec<(Vec<Skill>, u32)> {
        self.drops
            .iter()
            .map(|d| (d.skills.clone(), d.xp))
            .collect()
    }

    /// Advances and draws the drops and the total XP box, right-aligned on the game view
    /// under the quest tracker.
    pub fn draw(&mut self, dt: f32, skills: &SkillSet) {
        for d in &mut self.drops {
            d.age += dt;
        }
        self.drops.retain(|d| d.age < LIFE);
        let right = VIEW_X + VIEW_W - 10.0;
        // The counter: total XP in a small box.
        let total = format!("XP {}", driftmoor_core::text::commas(skills.total_xp()));
        let w = measure_text(&total, None, 16, 1.0).width;
        let (bx, bw) = (right - w - 8.0, w + 12.0);
        draw_rectangle(
            bx,
            COUNTER_Y,
            bw,
            COUNTER_H,
            Color::new(0.06, 0.05, 0.04, 0.7),
        );
        draw_rectangle_lines(bx, COUNTER_Y, bw, COUNTER_H, 1.0, BRASS);
        shadowed(
            &total,
            (right - w - 2.0).round(),
            COUNTER_Y + 16.0,
            16.0,
            INK,
        );
        let n = self.drops.len();
        for (i, d) in self.drops.iter().enumerate() {
            let k = d.age / LIFE;
            // Newer drops start lower so they never overlap the ones above them.
            let from = START_Y + (n - 1 - i) as f32 * LINE;
            let to = COUNTER_Y + COUNTER_H + 14.0;
            let y = (from + (to - from) * k).round();
            // Fades over the last stretch into the box.
            let alpha = ((1.0 - k) / 0.25).min(1.0);
            let label = format!("+{}", driftmoor_core::text::commas(d.xp as u64));
            let lw = measure_text(&label, None, 18, 1.0).width;
            let mut x = (right - lw).round();
            shadowed(&label, x, y, 18.0, fade(HIGHLIGHT, alpha));
            // The badges sit left of the number, in skill order.
            for &skill in d.skills.iter().rev() {
                x -= BADGE + 3.0;
                skill_badge(skill, x, y - 14.0, alpha);
            }
        }
    }
}

/// A skill badge's size in pixels.
pub const BADGE: f32 = 18.0;

/// A small square badge for a skill: its colour and a two-letter code.
pub fn skill_badge(skill: Skill, x: f32, y: f32, alpha: f32) {
    let (code, (r, g, b)) = badge_look(skill);
    let (x, y) = (x.round(), y.round());
    draw_rectangle(x, y, BADGE, BADGE, Color::new(0.0, 0.0, 0.0, 0.75 * alpha));
    draw_rectangle(
        x + 1.0,
        y + 1.0,
        BADGE - 2.0,
        BADGE - 2.0,
        Color::from_rgba(r, g, b, (255.0 * alpha) as u8),
    );
    let w = measure_text(code, None, 13, 1.0).width;
    let tx = (x + (BADGE - w) / 2.0).round();
    draw_text(
        code,
        tx + 1.0,
        y + 14.0,
        13.0,
        Color::new(0.0, 0.0, 0.0, 0.6 * alpha),
    );
    draw_text(code, tx, y + 13.0, 13.0, Color::new(1.0, 1.0, 1.0, alpha));
}

/// Each skill's badge code and colour.
fn badge_look(skill: Skill) -> (&'static str, (u8, u8, u8)) {
    match skill {
        Skill::Attack => ("At", (150, 40, 30)),
        Skill::Hitpoints => ("Hp", (190, 50, 60)),
        Skill::Mining => ("Mi", (110, 95, 80)),
        Skill::Strength => ("St", (40, 120, 55)),
        Skill::Agility => ("Ag", (50, 70, 150)),
        Skill::Smithing => ("Sm", (90, 90, 100)),
        Skill::Defence => ("De", (70, 100, 170)),
        Skill::Herblore => ("He", (60, 140, 60)),
        Skill::Fishing => ("Fi", (60, 120, 170)),
        Skill::Ranged => ("Ra", (100, 130, 40)),
        Skill::Thieving => ("Th", (100, 60, 120)),
        Skill::Cooking => ("Co", (140, 70, 120)),
        Skill::Prayer => ("Pr", (170, 160, 120)),
        Skill::Crafting => ("Cr", (150, 110, 60)),
        Skill::Firemaking => ("Fm", (210, 110, 30)),
        Skill::Magic => ("Ma", (60, 70, 190)),
        Skill::Fletching => ("Fl", (40, 120, 120)),
        Skill::Woodcutting => ("Wc", (110, 80, 40)),
        Skill::Runebinding => ("Rb", (130, 120, 70)),
        Skill::Slayer => ("Sl", (80, 30, 30)),
        Skill::Farming => ("Fa", (80, 130, 40)),
        Skill::Construction => ("Cn", (150, 130, 100)),
        Skill::Hunter => ("Hu", (120, 110, 60)),
    }
}

fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

fn shadowed(t: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(
        t,
        x + 1.0,
        y + 1.0,
        size,
        Color::new(0.0, 0.0, 0.0, 0.8 * col.a),
    );
    draw_text(t, x, y, size, col);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_has_its_own_badge() {
        let looks: Vec<_> = Skill::ALL.iter().map(|&s| badge_look(s)).collect();
        for (i, a) in looks.iter().enumerate() {
            assert!(
                looks[i + 1..].iter().all(|b| b.0 != a.0),
                "{} is used twice",
                a.0
            );
        }
    }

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
        // One tick's gains are one drop: both badges and the summed XP.
        assert_eq!(
            drops.shown(),
            vec![(vec![Skill::Attack, Skill::Woodcutting], 37)]
        );
        // A loaded save with lots of XP makes no drops.
        skills.add_xp(Skill::Mining, 50_000);
        drops.reset(&skills);
        drops.check(&skills);
        assert_eq!(drops.count(), 0);
    }
}
