//! What a trip costs on each transport network.
//!
//! - Charter ships charge by distance, 200 to 5,200 coins.
//!   https://oldschool.runescape.wiki/w/Charter_ship
//! - Gliders are free, once Star-Crossed Letters is done (OSRS gates them behind a quest).
//!   https://oldschool.runescape.wiki/w/Gnome_glider (the treetop gliders here)
//! - Balloons burn one log, its kind and Firemaking level set by the destination.
//!   https://oldschool.runescape.wiki/w/Balloon_transport_system
//! - Canoes are shaped on the spot with an axe: the Woodcutting level picks the canoe,
//!   and the canoe sets how many stops it can go. https://oldschool.runescape.wiki/w/Canoe
//! - Everything else charges the network's flat fare (often nothing).
//!
//! And where each stop leads (`destinations`):
//!
//! - Most networks go from any stop to any other.
//! - Each town lever goes only to the lever in the deep Blightlands keep, and that one goes
//!   back to any town lever. https://oldschool.runescape.wiki/w/Lever
//! - An obelisk sends you to a random other obelisk; you don't pick (`is_random`).
//!   https://oldschool.runescape.wiki/w/Wilderness_Obelisk

use crate::quests::QuestId;
use crate::types::ItemId;
use crate::worldgen::Station;

/// The quest that opens a transport network to the player, if any.
pub fn unlock(network: &str) -> Option<QuestId> {
    match network {
        "Treetop gliders" => Some(QuestId::StarCrossedLetters),
        _ => None,
    }
}

/// The lever in the deep Blightlands keep: the hub every town lever leads to.
pub const KEEP_LEVER: &str = "Deep Blightlands lever";

/// Whether a network picks the stop for you at random (the obelisks).
pub fn is_random(network: &str) -> bool {
    network == "Obelisks"
}

/// The stations `from` can take the player to, in station order.
pub fn destinations(stations: &[Station], from: usize) -> Vec<usize> {
    let Some(src) = stations.get(from) else {
        return Vec::new();
    };
    (0..stations.len())
        .filter(|&i| i != from && stations[i].network == src.network)
        .filter(|&i| match src.network {
            // Town levers and the keep lever only link to each other.
            "Levers" => (src.name == KEEP_LEVER) != (stations[i].name == KEEP_LEVER),
            _ => true,
        })
        .collect()
}

/// A canoe the player can shape: Woodcutting level, XP, and how many stops it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Canoe {
    pub name: &'static str,
    pub level: u32,
    pub xp: u32,
    /// Stops along the river it can travel (`u32::MAX` for any).
    pub reach: u32,
}

/// The four canoes, smallest first (levels 12/27/42/57, 30/60/90/150 XP, 1/2/3/any stops).
pub const CANOES: [Canoe; 4] = [
    Canoe {
        name: "hollow log",
        level: 12,
        xp: 30,
        reach: 1,
    },
    Canoe {
        name: "bark canoe",
        level: 27,
        xp: 60,
        reach: 2,
    },
    Canoe {
        name: "sturdy canoe",
        level: 42,
        xp: 90,
        reach: 3,
    },
    Canoe {
        name: "river longboat",
        level: 57,
        xp: 150,
        reach: u32::MAX,
    },
];

/// What one trip costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fare {
    Free,
    Coins(u32),
    /// Burn one log of this kind; needs this Firemaking level.
    Log {
        log: ItemId,
        firemaking: u32,
    },
    /// Shape a canoe that goes this many stops (with an axe and the Woodcutting level).
    Canoe {
        stops: u32,
    },
}

/// The fare from `from` to `to`, two stations of one network in `stations`.
pub fn fare(stations: &[Station], from: usize, to: usize) -> Fare {
    let (src, dst) = (&stations[from], &stations[to]);
    match src.network {
        "Charter ships" => {
            // 2 coins a tile, rounded to the nearest 100, inside OSRS's 200-5,200 range.
            let d = src.pos.chebyshev_distance(dst.pos) as u32;
            Fare::Coins(((d * 2 + 50) / 100 * 100).clamp(200, 5200))
        }
        "Treetop gliders" => Fare::Free,
        "Balloons" => {
            let (log, firemaking) = balloon_log(dst.name);
            Fare::Log { log, firemaking }
        }
        "Canoes" => {
            // Stops count along the river, in the order the landings are listed.
            let order: Vec<usize> = (0..stations.len())
                .filter(|&i| stations[i].network == src.network)
                .collect();
            let at = |i| order.iter().position(|&o| o == i).unwrap_or(0) as i64;
            Fare::Canoe {
                stops: (at(from) - at(to)).unsigned_abs() as u32,
            }
        }
        _ if src.cost > 0 => Fare::Coins(src.cost),
        _ => Fare::Free,
    }
}

/// The log and Firemaking level a balloon flight to `dest` needs. Driftmoor has no yew or
/// magic logs, so the two far flights burn willow at the higher levels.
fn balloon_log(dest: &str) -> (ItemId, u32) {
    match dest {
        "Holy Isle" | "Druidmere" => (ItemId::Logs, 20),
        "Crafters' Guild" => (ItemId::OakLogs, 30),
        "Ashford" => (ItemId::WillowLogs, 40),
        "Castle of War" => (ItemId::WillowLogs, 50),
        _ => (ItemId::WillowLogs, 60),
    }
}

/// The smallest canoe that goes `stops` stops, if any.
pub fn canoe_for(stops: u32) -> Canoe {
    *CANOES
        .iter()
        .find(|c| c.reach >= stops)
        .unwrap_or(&CANOES[3])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TilePos;

    fn st(x: i32, name: &'static str, network: &'static str, cost: u32) -> Station {
        let pos = TilePos::new(x, 0);
        Station {
            object_id: x as usize,
            pos,
            arrive: pos,
            name,
            network,
            cost,
            requires: unlock(network),
        }
    }

    #[test]
    fn town_levers_only_reach_the_keep() {
        let s = [
            st(0, "Edgemere lever", "Levers", 0),
            st(1, "Ardenmoor lever", "Levers", 0),
            st(2, KEEP_LEVER, "Levers", 0),
            st(3, "Obelisk (level 13)", "Obelisks", 0),
            st(4, "Obelisk (level 19)", "Obelisks", 0),
            st(5, "Obelisk (level 27)", "Obelisks", 0),
        ];
        assert_eq!(destinations(&s, 0), vec![2]);
        assert_eq!(destinations(&s, 1), vec![2]);
        assert_eq!(destinations(&s, 2), vec![0, 1]);
        // Obelisks can land on any other obelisk, chosen at random.
        assert_eq!(destinations(&s, 4), vec![3, 5]);
        assert!(is_random("Obelisks") && !is_random("Levers"));
    }

    #[test]
    fn fares_by_network() {
        let s = [
            st(0, "Saltmouth", "Charter ships", 200),
            st(100, "Brimharbour", "Charter ships", 200),
            st(2000, "Corsair Isle", "Charter ships", 200),
            st(10, "A", "Canoes", 0),
            st(20, "B", "Canoes", 0),
            st(30, "C", "Canoes", 0),
            st(40, "D", "Canoes", 0),
            st(50, "Ashford", "Balloons", 100),
            st(60, "Druidmere", "Balloons", 100),
            st(70, "Stonereach Dig", "Treetop gliders", 50),
            st(80, "Frostpeak", "Minecarts", 20),
            st(90, "Ruins", "Minecarts", 20),
        ];
        assert_eq!(
            fare(&s, 0, 1),
            Fare::Coins(200),
            "short charter is the minimum"
        );
        assert_eq!(fare(&s, 0, 2), Fare::Coins(4000));
        assert_eq!(fare(&s, 3, 6), Fare::Canoe { stops: 3 });
        assert_eq!(fare(&s, 5, 4), Fare::Canoe { stops: 1 });
        assert_eq!(
            fare(&s, 8, 7),
            Fare::Log {
                log: ItemId::WillowLogs,
                firemaking: 40
            }
        );
        assert_eq!(
            fare(&s, 7, 8),
            Fare::Log {
                log: ItemId::Logs,
                firemaking: 20
            }
        );
        assert_eq!(fare(&s, 9, 9), Fare::Free, "gliders are free");
        assert_eq!(
            fare(&s, 10, 11),
            Fare::Coins(20),
            "other networks keep their flat fare"
        );
    }

    #[test]
    fn the_smallest_canoe_that_reaches() {
        assert_eq!(canoe_for(1).level, 12);
        assert_eq!(canoe_for(2).level, 27);
        assert_eq!(canoe_for(3).level, 42);
        assert_eq!(canoe_for(7).level, 57);
    }
}
