use crate::anchors::anchor;
use crate::bots::SimBot;
use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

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

/// Azure's base, where its standard stands.
pub fn azure_base() -> TilePos {
    anchor("Banner Clash Azure base")
}

/// Crimson's base, where its standard stands.
pub fn crimson_base() -> TilePos {
    anchor("Banner Clash Crimson base")
}

/// Where players go when a match ends.
pub fn lobby() -> TilePos {
    anchor("Millbrook Banner Clash lobby")
}

/// The field's corners (inclusive), looked up once: the Blightlands check asks per tile.
static ARENA: LazyLock<(TilePos, TilePos)> = LazyLock::new(|| {
    (
        anchor("Banner Clash arena north-west corner"),
        anchor("Banner Clash arena south-east corner"),
    )
});

pub fn in_arena(pos: TilePos) -> bool {
    let (a, b) = *ARENA;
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
            azure_flag_pos: azure_base(),
            crimson_flag_pos: crimson_base(),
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
        self.azure_flag_pos = azure_base();
        self.crimson_flag_pos = crimson_base();

        let spawn = match team {
            CwTeam::Azure => azure_base(),
            CwTeam::Crimson => crimson_base(),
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
                if self.player_has_enemy_flag && player_pos.chebyshev_distance(azure_base()) <= 1 {
                    self.player_has_enemy_flag = false;
                    self.azure_score += 1;
                    self.crimson_flag_pos = crimson_base();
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
                if self.player_has_enemy_flag && player_pos.chebyshev_distance(crimson_base()) <= 1
                {
                    self.player_has_enemy_flag = false;
                    self.crimson_score += 1;
                    self.azure_flag_pos = azure_base();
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
