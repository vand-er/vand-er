use crate::legacy::legacy;
use crate::bots::SimBot;
use crate::items::Inventory;
use crate::types::{ItemId, TilePos};
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CwTeam {
    Azure,
    Crimson,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerClashMatch {
    pub active: bool,
    pub player_team: CwTeam,
    pub azure_score: u32,
    pub crimson_score: u32,
    pub ticks_remaining: u32,
    pub player_has_enemy_flag: bool,
    pub azure_flag_pos: TilePos,
    pub crimson_flag_pos: TilePos,
}

pub const AZURE_BASE_POS: TilePos = legacy(10, 10);
pub const CRIMSON_BASE_POS: TilePos = legacy(26, 22);
/// Where players go when a match ends.
pub const LOBBY_POS: TilePos = legacy(31, 106);

pub fn in_arena(pos: TilePos) -> bool {
    let (a, b) = (legacy(8, 8), legacy(28, 24));
    (a.x..=b.x).contains(&pos.x) && (a.y..=b.y).contains(&pos.y)
}

impl Default for BannerClashMatch {
    fn default() -> Self {
        Self {
            active: false,
            player_team: CwTeam::Azure,
            azure_score: 0,
            crimson_score: 0,
            ticks_remaining: 0,
            player_has_enemy_flag: false,
            azure_flag_pos: AZURE_BASE_POS,
            crimson_flag_pos: CRIMSON_BASE_POS,
        }
    }
}

impl BannerClashMatch {
    pub fn start_match(&mut self, team: CwTeam) -> (TilePos, String) {
        self.active = true;
        self.player_team = team;
        self.azure_score = 0;
        self.crimson_score = 0;
        self.ticks_remaining = 300; // 3-minute fast-paced Banner Clash round
        self.player_has_enemy_flag = false;
        self.azure_flag_pos = AZURE_BASE_POS;
        self.crimson_flag_pos = CRIMSON_BASE_POS;

        let spawn = match team {
            CwTeam::Azure => AZURE_BASE_POS,
            CwTeam::Crimson => CRIMSON_BASE_POS,
        };
        (
            spawn,
            format!(
                "Banner Clash Match Started! You joined Team {:?}. Capture the enemy standard!",
                team
            ),
        )
    }

    pub fn tick(
        &mut self,
        player_pos: TilePos,
        bots: &mut [SimBot],
        inv: &mut Inventory,
    ) -> Option<String> {
        if !self.active {
            return None;
        }

        if self.ticks_remaining == 0 {
            self.active = false;
            self.player_has_enemy_flag = false;
            let won = match self.player_team {
                CwTeam::Azure => self.azure_score > self.crimson_score,
                CwTeam::Crimson => self.crimson_score > self.azure_score,
            };
            let tied = self.azure_score == self.crimson_score;
            let tickets = if won {
                3
            } else if tied {
                2
            } else {
                1
            };
            inv.add_or_overflow(ItemId::ClashTicket, tickets);
            return Some(format!(
                "Banner Clash Over! Final Score - Azure: {} | Crimson: {}. You earned {} Banner Clash tickets!",
                self.azure_score, self.crimson_score, tickets
            ));
        }
        self.ticks_remaining -= 1;

        // Check if player picks up or scores enemy standard
        match self.player_team {
            CwTeam::Azure => {
                if !self.player_has_enemy_flag
                    && player_pos.chebyshev_distance(self.crimson_flag_pos) <= 1
                {
                    self.player_has_enemy_flag = true;
                    return Some(
                        "You picked up the Crimson Standard! Run it back to Azure Base (10, 10)!"
                            .to_string(),
                    );
                }
                if self.player_has_enemy_flag && player_pos.chebyshev_distance(AZURE_BASE_POS) <= 1
                {
                    self.player_has_enemy_flag = false;
                    self.azure_score += 1;
                    self.crimson_flag_pos = CRIMSON_BASE_POS;
                    return Some(format!(
                        "Azure scores! Score is now Azure {} - {} Crimson.",
                        self.azure_score, self.crimson_score
                    ));
                }
            }
            CwTeam::Crimson => {
                if !self.player_has_enemy_flag
                    && player_pos.chebyshev_distance(self.azure_flag_pos) <= 1
                {
                    self.player_has_enemy_flag = true;
                    return Some(
                        "You picked up the Azure Standard! Run it back to Crimson Base (26, 22)!"
                            .to_string(),
                    );
                }
                if self.player_has_enemy_flag
                    && player_pos.chebyshev_distance(CRIMSON_BASE_POS) <= 1
                {
                    self.player_has_enemy_flag = false;
                    self.crimson_score += 1;
                    self.azure_flag_pos = AZURE_BASE_POS;
                    return Some(format!(
                        "Crimson scores! Score is now Azure {} - {} Crimson.",
                        self.azure_score, self.crimson_score
                    ));
                }
            }
        }

        // Simulate MMO bot skirmishes & occasional bot captures in the arena
        if gen_range(0, 75) == 0 && !bots.is_empty() {
            let bidx = gen_range(0, bots.len());
            if bidx % 2 == 0 {
                self.azure_score += 1;
                return Some(format!(
                    "{} captured the Crimson Standard for Azure!",
                    bots[bidx].name
                ));
            } else {
                self.crimson_score += 1;
                return Some(format!(
                    "{} captured the Azure Standard for Crimson!",
                    bots[bidx].name
                ));
            }
        }

        None
    }
}

/// Team colours, for the standards and the score box.
pub const AZURE_COLOR: macroquad::prelude::Color = macroquad::prelude::Color::new(0.25, 0.5, 0.95, 1.0);
pub const CRIMSON_COLOR: macroquad::prelude::Color = macroquad::prelude::Color::new(0.85, 0.18, 0.15, 1.0);

impl BannerClashMatch {
    /// The score box in the corner of the game view while a match is on (it sits
    /// where the Blightlands level box goes; the arena is never in the Blightlands).
    pub fn draw_hud(&self) {
        use crate::frame::{INK, VIEW_H, VIEW_W, VIEW_X, VIEW_Y};
        use macroquad::prelude::*;
        if !self.active {
            return;
        }
        let text = |t: &str, x: f32, y: f32, col: Color| {
            draw_text(t, x.round() + 1.0, y.round() + 1.0, 16.0, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text(t, x.round(), y.round(), 16.0, col);
        };
        let rows = if self.player_has_enemy_flag { 3.0 } else { 2.0 };
        let (w, h) = (170.0, 10.0 + rows * 16.0);
        let (x, y) = (VIEW_X + VIEW_W - w - 10.0, VIEW_Y + VIEW_H - h - 10.0);
        draw_rectangle(x, y, w, h, Color::new(0.04, 0.04, 0.08, 0.75));
        let secs = self.ticks_remaining * 6 / 10;
        text(&format!("Banner Clash  {}:{:02}", secs / 60, secs % 60), x + 8.0, y + 17.0, INK);
        let azure = format!("Azure {}", self.azure_score);
        text(&azure, x + 8.0, y + 33.0, AZURE_COLOR);
        let aw = measure_text(&azure, None, 16, 1.0).width;
        text("-", x + 14.0 + aw, y + 33.0, INK);
        text(&format!("{} Crimson", self.crimson_score), x + 28.0 + aw, y + 33.0, CRIMSON_COLOR);
        if self.player_has_enemy_flag {
            text("You have their standard!", x + 8.0, y + 49.0, crate::frame::HIGHLIGHT);
        }
    }
}
