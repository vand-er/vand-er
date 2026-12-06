//! Respawn points. Millbrook is where everyone wakes after dying until they ask the
//! steward of another town to change it: as in OSRS, a respawn point is set by talking to
//! an NPC (Sir Tiffy, Krystilia, Ferox...), some charge a one-time fee, and switching back
//! to one already paid for is free.
//! https://oldschool.runescape.wiki/w/Spawning#Respawn_point

use crate::items::Inventory;
use crate::types::{ItemId, TilePos};
use crate::world::World;
use serde::{Deserialize, Serialize};

/// A town's respawn point: where you wake (near the named anchor `anchor`, where its
/// steward stands) and what choosing it first costs.
pub struct RespawnPoint {
    pub town: &'static str,
    /// The named anchor (see `anchors`) the point stands at: "<town> respawn".
    pub anchor: &'static str,
    pub fee: u32,
}

impl RespawnPoint {
    /// Where the point is in `world`.
    pub fn at(&self, world: &World) -> TilePos {
        world.anchor(self.anchor)
    }
}

pub const RESPAWN_POINTS: [RespawnPoint; 4] = [
    RespawnPoint {
        town: "Millbrook",
        anchor: "Millbrook respawn",
        fee: 0,
    },
    RespawnPoint {
        town: "Fenwick",
        anchor: "Fenwick respawn",
        fee: 5_000,
    },
    RespawnPoint {
        town: "Ashford",
        anchor: "Ashford respawn",
        fee: 10_000,
    },
    RespawnPoint {
        town: "Edgemere",
        anchor: "Edgemere respawn",
        fee: 20_000,
    },
];

/// The respawn point the player wakes at, and the ones they have paid for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RespawnState {
    pub point: u8,
    pub unlocked: Vec<u8>,
}

impl RespawnState {
    pub fn town(&self) -> &'static str {
        RESPAWN_POINTS[self.point as usize % RESPAWN_POINTS.len()].town
    }

    /// Ask the steward of point `i` to make it the respawn point, paying its fee from `inv`
    /// the first time. The reply is the steward's line.
    pub fn choose(&mut self, i: u8, inv: &mut Inventory) -> String {
        let Some(w) = RESPAWN_POINTS.get(i as usize) else {
            return "I can't help you with that.".to_string();
        };
        if self.point == i {
            return format!("You already wake here in {} if you fall.", w.town);
        }
        let paid = w.fee == 0 || self.unlocked.contains(&i);
        if !paid {
            if !inv.remove_amount(ItemId::Coins, w.fee) {
                return format!(
                    "Pay me {} coins, once, and you'll wake here in {} if you fall.",
                    crate::text::commas(w.fee as u64),
                    w.town
                );
            }
            self.unlocked.push(i);
        }
        self.point = i;
        format!("It's done. You'll wake here in {} if you fall.", w.town)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_respawn_point_costs_once_and_switching_back_is_free() {
        let mut inv = Inventory::default();
        let mut r = RespawnState::default();
        assert_eq!(r.town(), "Millbrook");
        assert!(r.choose(1, &mut inv).contains("5,000 coins, once"));
        assert_eq!(r.point, 0);
        inv.add(ItemId::Coins, 6_000);
        r.choose(1, &mut inv);
        assert_eq!((r.town(), inv.count(ItemId::Coins)), ("Fenwick", 1_000));
        r.choose(0, &mut inv);
        r.choose(1, &mut inv);
        assert_eq!((r.town(), inv.count(ItemId::Coins)), ("Fenwick", 1_000));
    }

    #[test]
    fn each_respawn_point_is_its_towns_named_respawn_anchor() {
        let w = crate::world::World::new();
        for p in &RESPAWN_POINTS {
            assert_eq!(p.anchor, format!("{} respawn", p.town));
            assert_eq!(p.at(&w), w.anchor(&format!("{} respawn", p.town)));
        }
    }
}
