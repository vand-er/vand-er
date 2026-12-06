//! Bots training on their town's skilling loops (spec #284, ticket #344).
//!
//! A bot that trains a skill finds its town's loops in the loop sheet data
//! (`data::loop_sheets::TOWN_SHEETS`): the loops whose round trip gains that skill's XP,
//! in the town whose loop points lie nearest the bot's home. Then it runs them the way an
//! OSRS player runs a loop: gather at the nearest source until the pack is full, process at
//! the nearest station, bank at the nearest store, and back to the nearest source. Nothing
//! names a town or a position: a town gets loop bots by adding a row to the table.
//!
//! The same `LoopRun` decides where the in-game bots (`bots::SimBot`) go and where the
//! loop sheet test bot (Seam 2, `driftmoor/src/loop_sheet_tests.rs`) goes, so that test
//! runs the bot logic, not a scripted route.
//!
//! OSRS: fishing spots move to a nearby tile every 250-530 ticks
//! (https://oldschool.runescape.wiki/w/Fishing_spots), and rocks and trees deplete, so a
//! point is the thing of its kind standing nearest its anchor, not only the anchor's tile.
//! Players bank with Deposit-All per item and keep their tools
//! (https://oldschool.runescape.wiki/w/Bank).

use crate::data::loop_sheets::{Gain, Holds, Loop, LoopPoint, Role, TownSheet};
use crate::types::{Skill, TilePos};
use crate::world::World;

/// How far (in tiles, either axis) a town's loop points may be from a bot's home for the
/// bot to count it as its town.
pub const HOME_REACH: i32 = 100;

/// How far from its anchor a point's object may stand: a fishing spot that moved (they roam
/// `world::SPOT_ROAM` around their home), or the next rock or tree of a cluster while the
/// anchored one is depleted.
pub const POINT_SPREAD: i32 = 8;
const _: () = assert!(POINT_SPREAD >= crate::world::SPOT_ROAM);

/// Where a bot goes next: a loop point and the thing it uses there.
#[derive(Debug, Clone, Copy)]
pub struct Target {
    pub point: &'static LoopPoint,
    /// Where the object (or the anchor of an NPC point) stands.
    pub pos: TilePos,
    /// The object to use, for an object point.
    pub object: Option<usize>,
}

/// A bot's training on its town's loops: which loops, and which part of the round trip
/// it is on.
#[derive(Debug, Clone)]
pub struct LoopRun {
    /// The town whose loops these are.
    pub town: &'static str,
    /// What the bot is doing now: gathering, processing or banking.
    pub phase: Role,
    loops: Vec<&'static Loop>,
    /// What this trip gathers, once the bot picked a source: only loops with a source of
    /// the same kind give its station and store.
    source: Option<Holds>,
}

impl LoopRun {
    /// The loops a bot training `skill` from `home` runs: those of the town (in `sheets`)
    /// whose points lie nearest `home`, within `HOME_REACH`, among loops that gain `skill`
    /// XP. None when no town near `home` has one. Anchors come from `world`.
    pub fn for_bot(
        sheets: &'static [TownSheet],
        world: &World,
        skill: Skill,
        home: TilePos,
    ) -> Option<Self> {
        let trains = |l: &&Loop| l.trip.gains.contains(&Gain::Xp(skill));
        let reach = |s: &TownSheet| {
            (s.loops.iter().filter(trains))
                .flat_map(|l| l.points)
                .filter_map(|p| world.find_anchor(p.anchor))
                .map(|p| p.chebyshev_distance(home))
                .min()
        };
        let (sheet, dist) = (sheets.iter())
            .filter_map(|s| reach(s).map(|d| (s, d)))
            .min_by_key(|&(_, d)| d)?;
        (dist <= HOME_REACH).then(|| Self::on_loops(sheet.town, sheet.loops.iter().filter(trains)))
    }

    /// A run over the given loops of `town` (Seam 2 gives a bot one loop at a time).
    pub fn on_loops(town: &'static str, loops: impl IntoIterator<Item = &'static Loop>) -> Self {
        let loops: Vec<&'static Loop> = loops.into_iter().collect();
        let mut run = Self {
            town,
            phase: Role::Source,
            loops,
            source: None,
        };
        run.phase = run.first_phase();
        run
    }

    /// The loops this trip may use.
    fn active(&self) -> impl Iterator<Item = &'static Loop> + '_ {
        self.loops.iter().copied().filter(|l| match self.source {
            None => true,
            Some(h) => (l.points.iter()).any(|p| p.role == Role::Source && p.holds == h),
        })
    }

    fn has(&self, role: Role) -> bool {
        self.active()
            .any(|l| l.points.iter().any(|p| p.role == role))
    }

    /// Where a round trip starts: at a source, or the first role the loops have.
    fn first_phase(&self) -> Role {
        ORDER
            .into_iter()
            .find(|&r| self.has(r))
            .unwrap_or(Role::Source)
    }

    /// The nearest point of the current phase, by the bot's walk from `from` (points it
    /// can't walk to are skipped), and the thing it uses there. None when there is none,
    /// or nothing of its kind stands near its anchor right now (a depleted rock).
    pub fn target(&self, world: &World, from: TilePos) -> Option<Target> {
        let phase = self.phase;
        let mut seen: Vec<&str> = Vec::new();
        let mut best: Option<(usize, Target)> = None;
        for p in self.active().flat_map(|l| l.points) {
            if p.role != phase || seen.contains(&p.anchor) {
                continue;
            }
            seen.push(p.anchor);
            let Some(t) = resolve(world, p, from) else {
                continue;
            };
            let walk = if from.chebyshev_distance(t.pos) <= 1 {
                0
            } else {
                match world.find_path(from, t.pos, true).len() {
                    0 => continue,
                    n => n,
                }
            };
            if best.as_ref().is_none_or(|(w, _)| walk < *w) {
                best = Some((walk, t));
            }
        }
        best.map(|(_, t)| t)
    }

    /// The bot is done with `target` (its phase's work): on to the next part of the trip.
    /// True when that finishes a round trip (the bot heads back to a source); a loop with
    /// no store finishes at its station, and the bot carries or drops what it made.
    pub fn done_with(&mut self, target: &Target) -> bool {
        if self.phase == Role::Source {
            self.source = Some(target.point.holds);
        }
        let next = ORDER
            .into_iter()
            .skip_while(|&r| r != self.phase)
            .skip(1)
            .find(|&r| self.has(r));
        match next {
            Some(r) => {
                self.phase = r;
                false
            }
            None => {
                self.source = None;
                self.phase = self.first_phase();
                true
            }
        }
    }

    /// Whether the trip has a store still to come (else what the bot made is its own).
    pub fn banks(&self) -> bool {
        self.phase != Role::Store && self.has(Role::Store)
    }
}

/// The order of a round trip.
const ORDER: [Role; 3] = [Role::Source, Role::Station, Role::Store];

/// The thing a point stands for right now: the object of its kind on its anchor, else the
/// nearest usable one within `POINT_SPREAD` of the anchor (nearest `from` breaking ties).
fn resolve(world: &World, p: &'static LoopPoint, from: TilePos) -> Option<Target> {
    let at = world.find_anchor(p.anchor)?;
    match p.holds {
        Holds::Object(kind) => (world.objects.iter())
            .filter(|o| o.kind == kind && o.depleted_ticks == 0)
            .filter(|o| o.pos.chebyshev_distance(at) <= POINT_SPREAD)
            .min_by_key(|o| (o.pos.chebyshev_distance(at), o.pos.chebyshev_distance(from)))
            .map(|o| Target {
                point: p,
                pos: o.pos,
                object: Some(o.id),
            }),
        Holds::Npc(_) => Some(Target {
            point: p,
            pos: at,
            object: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::loop_sheets::{
        LoopPoint, MILLBROOK_CASTLE_RANGE, MILLBROOK_MARSH_FISHING_SPOT, TOWN_SHEETS, Trip, leg,
    };
    use crate::types::ItemId;
    use crate::world::ObjectKind;

    fn world() -> &'static World {
        World::template()
    }

    /// Where the Millbrook marsh fishers stand (`SimBot::spawn_mmo_population`).
    fn marsh_fisher_home() -> TilePos {
        world().anchor("Marsh ShrimpCatcher's spot")
    }

    #[test]
    fn a_fisher_by_the_marsh_trains_on_millbrooks_loop() {
        let w = world();
        let mut run = LoopRun::for_bot(TOWN_SHEETS, w, Skill::Fishing, marsh_fisher_home())
            .expect("a fisher by the marsh should find Millbrook's loop");
        assert_eq!(run.town, "Millbrook");
        assert_eq!(run.phase, Role::Source);
        let spot = run.target(w, marsh_fisher_home()).expect("a fishing spot");
        assert_eq!(spot.point.anchor, MILLBROOK_MARSH_FISHING_SPOT);
        assert!(
            spot.pos
                .chebyshev_distance(w.anchor(MILLBROOK_MARSH_FISHING_SPOT))
                <= POINT_SPREAD
        );
        assert!(!run.done_with(&spot), "the trip goes on to the range");
        assert_eq!(run.phase, Role::Station);
        let range = run.target(w, spot.pos).expect("a range");
        assert_eq!(range.pos, w.anchor(MILLBROOK_CASTLE_RANGE));
        assert!(
            run.done_with(&range),
            "no store: the range ends the round trip"
        );
        assert_eq!(run.phase, Role::Source);
    }

    #[test]
    fn a_bot_far_from_every_loop_of_its_skill_has_none() {
        let w = world();
        // Ashford is far from Millbrook's marsh; nobody has a woodcutting loop yet.
        assert!(
            LoopRun::for_bot(TOWN_SHEETS, w, Skill::Fishing, w.anchor("Ashford square")).is_none()
        );
        assert!(
            LoopRun::for_bot(TOWN_SHEETS, w, Skill::Woodcutting, marsh_fisher_home()).is_none()
        );
    }

    const MILLBROOK_BANK: &str = "Millbrook bank";
    const FISH_POINT: LoopPoint = LoopPoint {
        anchor: MILLBROOK_MARSH_FISHING_SPOT,
        role: Role::Source,
        holds: Holds::Object(ObjectKind::FishingSpotNet),
    };
    const TRIP: Trip = Trip {
        kit: &[ItemId::SmallFishingNet],
        tick_limit: 2_000,
        gains: &[Gain::Xp(Skill::Fishing)],
    };

    /// Two loops from one source: one cooks on the castle range, the other banks the
    /// raw fish. A bot picks the nearer of the two stations' kinds of work in order.
    static TWO_LOOPS: [Loop; 2] = [
        Loop {
            name: "fish to range",
            points: &[
                FISH_POINT,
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
            trip: TRIP,
            chatter: &[],
        },
        Loop {
            name: "fish to bank",
            points: &[
                FISH_POINT,
                LoopPoint {
                    anchor: MILLBROOK_BANK,
                    role: Role::Store,
                    holds: Holds::Object(ObjectKind::BankBooth),
                },
            ],
            legs: &[leg(MILLBROOK_MARSH_FISHING_SPOT, MILLBROOK_BANK, 70)],
            trip: TRIP,
            chatter: &[],
        },
    ];

    #[test]
    fn a_trip_goes_source_station_store_and_banks_at_the_store() {
        let w = world();
        let mut run = LoopRun::on_loops("Millbrook", TWO_LOOPS.iter());
        let spot = run.target(w, marsh_fisher_home()).unwrap();
        assert!(run.banks());
        assert!(!run.done_with(&spot));
        let range = run.target(w, spot.pos).unwrap();
        assert_eq!(range.point.role, Role::Station);
        assert!(!run.done_with(&range), "a store is still to come");
        assert_eq!(run.phase, Role::Store);
        let bank = run.target(w, range.pos).unwrap();
        assert_eq!(bank.point.anchor, MILLBROOK_BANK);
        assert_eq!(w.objects[bank.object.unwrap()].kind, ObjectKind::BankBooth);
        assert!(run.done_with(&bank), "banking ends the round trip");
    }

    /// Of two points with the same role, the bot walks to the nearer one.
    #[test]
    fn the_nearest_point_of_the_phase_is_picked() {
        static RANGES: [Loop; 1] = [Loop {
            name: "fish to either range",
            points: &[
                FISH_POINT,
                LoopPoint {
                    anchor: MILLBROOK_CASTLE_RANGE,
                    role: Role::Station,
                    holds: Holds::Object(ObjectKind::CookingRange),
                },
                LoopPoint {
                    anchor: MILLBROOK_BANK,
                    role: Role::Station,
                    holds: Holds::Object(ObjectKind::BankBooth),
                },
            ],
            legs: &[leg(
                MILLBROOK_MARSH_FISHING_SPOT,
                MILLBROOK_CASTLE_RANGE,
                57,
            )],
            trip: TRIP,
            chatter: &[],
        }];
        let w = world();
        let mut run = LoopRun::on_loops("Millbrook", RANGES.iter());
        let spot = run.target(w, marsh_fisher_home()).unwrap();
        run.done_with(&spot);
        let range = w.anchor(MILLBROOK_CASTLE_RANGE);
        let bank = w.anchor(MILLBROOK_BANK);
        let near = |p: TilePos| run.target(w, p).unwrap().point.anchor;
        assert_eq!(
            near(TilePos::new(range.x, range.y + 1)),
            MILLBROOK_CASTLE_RANGE
        );
        assert_eq!(near(TilePos::new(bank.x, bank.y + 1)), MILLBROOK_BANK);
    }
}
