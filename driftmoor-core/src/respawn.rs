//! Respawn points. Millbrook is where everyone wakes after dying until they attune to a
//! waystone in another town: a one-time fee unlocks it, and switching between unlocked
//! waystones is free (OSRS charges once for the Edgeville and Ferox Enclave respawns).
//! https://oldschool.runescape.wiki/w/Spawning#Respawn_point

use crate::items::Inventory;
use crate::legacy::legacy;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};

/// A town's waystone: where it stands (near `anchor`) and what attuning first costs.
pub struct Waystone {
    pub town: &'static str,
    pub anchor: TilePos,
    pub fee: u32,
}

pub const WAYSTONES: [Waystone; 4] = [
    Waystone {
        town: "Millbrook",
        anchor: legacy(25, 107),
        fee: 0,
    },
    Waystone {
        town: "Fenwick",
        anchor: legacy(20, 136),
        fee: 5_000,
    },
    Waystone {
        town: "Ashford",
        anchor: legacy(84, 65),
        fee: 10_000,
    },
    Waystone {
        town: "Edgemere",
        anchor: legacy(33, 33),
        fee: 20_000,
    },
];

/// The waystone the player wakes at, and the ones they have paid for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RespawnState {
    pub point: u8,
    pub unlocked: Vec<u8>,
}

impl RespawnState {
    pub fn town(&self) -> &'static str {
        WAYSTONES[self.point as usize % WAYSTONES.len()].town
    }

    /// Attune to waystone `i`, paying its fee from `inv` the first time. The message says
    /// what happened.
    pub fn attune(&mut self, i: u8, inv: &mut Inventory) -> String {
        let Some(w) = WAYSTONES.get(i as usize) else {
            return "Nothing happens.".to_string();
        };
        if self.point == i {
            return format!("You already wake in {} when you die.", w.town);
        }
        let paid = w.fee == 0 || self.unlocked.contains(&i);
        if !paid {
            if !inv.remove_amount(ItemId::Coins, w.fee) {
                return format!(
                    "Attuning to the {} waystone costs {} coins, once.",
                    w.town,
                    crate::text::commas(w.fee as u64)
                );
            }
            self.unlocked.push(i);
        }
        self.point = i;
        format!(
            "The waystone hums. You will now wake in {} when you die.",
            w.town
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waystone_costs_once_and_switching_back_is_free() {
        let mut inv = Inventory::default();
        let mut r = RespawnState::default();
        assert_eq!(r.town(), "Millbrook");
        assert!(r.attune(1, &mut inv).contains("costs 5,000 coins"));
        assert_eq!(r.point, 0);
        inv.add(ItemId::Coins, 6_000);
        r.attune(1, &mut inv);
        assert_eq!((r.town(), inv.count(ItemId::Coins)), ("Fenwick", 1_000));
        r.attune(0, &mut inv);
        r.attune(1, &mut inv);
        assert_eq!((r.town(), inv.count(ItemId::Coins)), ("Fenwick", 1_000));
    }
}
