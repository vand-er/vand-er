//! Loop sheets as data (spec #284, ADR 2 and ADR 3): for each town, its counterpart, the
//! skilling loops the counterpart has, each loop's points as named anchors with what stands
//! there, the walking distance of every leg in OSRS tiles, and the bot chatter heard near it.
//!
//! Two tests read this table and nothing else (both in the game crate, because they build a
//! whole game): `loop_sheets::world` (Seam 1: the generated world holds every point, and every
//! leg walks as far as the sheet says) and `loop_sheets::bots` (Seam 2: a bot runs each loop
//! once within its tick limit and gains what the sheet expects). A town agent adds its town as
//! a row here; the research notes behind each row are in `driftmoor/docs/towns/`.
//!
//! Sheets may name the OSRS counterpart (they are design notes); chatter lines are in-game
//! text and stay original (`driftmoor/docs/bot-chatter.md`).

use crate::combat::NpcKind;
use crate::legacy::legacy;
use crate::types::{ItemId, Skill, TilePos};
use crate::world::ObjectKind;

/// How far a leg's walk may differ from the sheet: "within a couple of tiles" (spec #284).
pub const LEG_TOLERANCE: u32 = 2;
/// The most any leg may ever be off, whatever tolerance its row asks for.
pub const MAX_LEG_TOLERANCE: u32 = 10;

/// A town and the skilling loops of its counterpart.
#[derive(Debug, Clone, Copy)]
pub struct TownSheet {
    pub town: &'static str,
    /// The OSRS town it stands in for (design notes only, never shown in game).
    pub counterpart: &'static str,
    pub loops: &'static [Loop],
}

/// One skilling loop: the points it is trained between and the walks between them.
#[derive(Debug, Clone, Copy)]
pub struct Loop {
    /// Short name for test messages, e.g. "fishing to range".
    pub name: &'static str,
    /// The points in the order one round trip visits them; the trip ends back at the first.
    pub points: &'static [LoopPoint],
    /// The walks the sheet measures, each between two of the points.
    pub legs: &'static [Leg],
    /// What a bot running the loop once carries, and what it must gain.
    pub trip: Trip,
    /// Lines bots near this loop say to each other (bot chatter voice).
    pub chatter: &'static [&'static str],
}

/// What a loop point is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Where the raw materials come from: a resource node, a monster, a shop or a patch.
    Source,
    /// Where they are processed: a range, furnace, anvil...
    Station,
    /// Where the products go: a bank booth or deposit box.
    Store,
}

/// What stands at a loop point's anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// A world object: a resource node, a station, a booth or a farming patch.
    Object(ObjectKind),
    /// An NPC: a monster that drops the materials, or a shopkeeper.
    Npc(NpcKind),
}

/// A point of a loop: a named anchor and what must stand there.
#[derive(Debug, Clone, Copy)]
pub struct LoopPoint {
    pub anchor: &'static str,
    pub role: Role,
    pub holds: Holds,
}

/// A walk between two points of a loop (by anchor name), as long as the counterpart's.
#[derive(Debug, Clone, Copy)]
pub struct Leg {
    pub from: &'static str,
    pub to: &'static str,
    /// The walk in OSRS tiles, from a tile beside `from` to a tile beside `to`.
    pub tiles: u32,
    /// How far the generated world's walk may differ (at most `MAX_LEG_TOLERANCE`).
    pub tolerance: u32,
}

/// A leg with the usual tolerance.
pub const fn leg(from: &'static str, to: &'static str, tiles: u32) -> Leg {
    Leg {
        from,
        to,
        tiles,
        tolerance: LEG_TOLERANCE,
    }
}

/// One round trip of a loop by a bot: what it starts with and what it must end up with.
#[derive(Debug, Clone, Copy)]
pub struct Trip {
    /// Tools carried the whole way (never banked or dropped).
    pub kit: &'static [ItemId],
    /// The trip must finish within this many ticks.
    pub tick_limit: u32,
    /// What the trip must gain.
    pub gains: &'static [Gain],
}

/// Something a round trip must gain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gain {
    Xp(Skill),
    Item(ItemId),
}

pub const MILLBROOK_MARSH_FISHING_SPOT: &str = "Millbrook marsh fishing spot";
pub const MILLBROOK_CASTLE_RANGE: &str = "Millbrook castle range";

/// Every town's loop sheet.
pub const TOWN_SHEETS: &[TownSheet] = &[TownSheet {
    town: "Millbrook",
    counterpart: "Lumbridge",
    loops: &[Loop {
        // The day-one loop: net shrimps in the marsh, cook them on the castle range.
        // The distance is today's world (the tracer row, #285); the Millbrook loop sheet
        // (#297) replaces it with Lumbridge's, and the pilot rebuild moves the town to match.
        name: "fishing to range",
        points: &[
            LoopPoint {
                anchor: MILLBROOK_MARSH_FISHING_SPOT,
                role: Role::Source,
                holds: Holds::Object(ObjectKind::FishingSpotNet),
            },
            LoopPoint {
                anchor: MILLBROOK_CASTLE_RANGE,
                role: Role::Station,
                holds: Holds::Object(ObjectKind::CookingRange),
            },
        ],
        legs: &[leg(
            MILLBROOK_MARSH_FISHING_SPOT,
            MILLBROOK_CASTLE_RANGE,
            57,
        )],
        trip: Trip {
            kit: &[ItemId::SmallFishingNet],
            tick_limit: 900,
            gains: &[
                Gain::Xp(Skill::Fishing),
                Gain::Xp(Skill::Cooking),
                Gain::Item(ItemId::Shrimps),
            ],
        },
        chatter: &[
            "no logs? just use the castle range",
            "full inv of shrimp, off to cook",
            "burnt half my shrimp lol",
            "kitchen's straight up the road from the marsh",
        ],
    }],
}];

/// Where a named anchor is. A stand-in until the named anchors registry (#286) lands; then
/// this becomes a call into it and the names above stay as they are.
pub fn anchor(name: &str) -> Option<TilePos> {
    match name {
        MILLBROOK_MARSH_FISHING_SPOT => Some(legacy(26, 149)),
        MILLBROOK_CASTLE_RANGE => Some(legacy(20, 113)),
        _ => None,
    }
}

impl Loop {
    /// The point at an anchor of this loop.
    pub fn point(&self, anchor: &str) -> Option<&LoopPoint> {
        self.points.iter().find(|p| p.anchor == anchor)
    }
}

/// Mistakes in the table itself, as readable lines (empty when the table is sound).
pub fn table_problems(sheets: &[TownSheet]) -> Vec<String> {
    let mut bad = Vec::new();
    for s in sheets {
        for l in s.loops {
            let at = format!("{} ({}) {}", s.town, s.counterpart, l.name);
            if l.points.len() < 2 {
                bad.push(format!("{at}: a loop needs at least two points"));
            }
            if l.legs.is_empty() {
                bad.push(format!("{at}: no legs"));
            }
            for p in l.points {
                if anchor(p.anchor).is_none() {
                    bad.push(format!("{at}: no anchor named '{}'", p.anchor));
                }
            }
            for g in l.legs {
                for end in [g.from, g.to] {
                    if l.point(end).is_none() {
                        bad.push(format!("{at}: leg end '{end}' is not one of its points"));
                    }
                }
                if g.tolerance > MAX_LEG_TOLERANCE {
                    bad.push(format!(
                        "{at}: leg '{}' -> '{}' allows {} tiles off, never more than {}",
                        g.from, g.to, g.tolerance, MAX_LEG_TOLERANCE
                    ));
                }
            }
            if l.trip.gains.is_empty() {
                bad.push(format!("{at}: the trip gains nothing"));
            }
            for line in l.chatter {
                if line.len() > 60 {
                    bad.push(format!(
                        "{at}: chatter line too long for bot chatter: {line}"
                    ));
                }
            }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sound() {
        let bad = table_problems(TOWN_SHEETS);
        assert!(bad.is_empty(), "loop sheet table:\n{}", bad.join("\n"));
    }

    #[test]
    fn a_leg_to_a_point_not_in_its_loop_is_caught() {
        const BROKEN: &[Loop] = &[Loop {
            legs: &[leg(MILLBROOK_MARSH_FISHING_SPOT, "Nowhere", 5)],
            ..TOWN_SHEETS[0].loops[0]
        }];
        let broken = [TownSheet {
            loops: BROKEN,
            ..TOWN_SHEETS[0]
        }];
        let bad = table_problems(&broken);
        assert!(
            bad.iter()
                .any(|b| b.contains("'Nowhere' is not one of its points")),
            "{bad:?}"
        );
    }
}
