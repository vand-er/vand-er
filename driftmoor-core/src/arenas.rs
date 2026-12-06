//! Boss arenas: closed, themed places to fight in instead of patches on open ground.
//!
//! In OSRS the big fights happen in enclosed spaces with their own mood: the TzHaar Fight
//! Cave is a ring of rock and lava that you only leave by the way you came in
//! (https://oldschool.runescape.wiki/w/TzHaar_Fight_Cave). Driftmoor's arenas follow that
//! rule with their own looks:
//!
//! - **Vyrnax's lair**: a thick ring of crags around scorched ash, with lava seeping in
//!   along the walls, rock spires and old bones. One way in, from the Cinder Maze.
//! - **The Crypts**: a walled burial hall with a sarcophagus for each of the six brothers,
//!   pillars, braziers in the corners and the chest at the head of the hall. One door,
//!   on the graveyard road.
//! - **The Ember Pits**: a crater of rock with a lava-rimmed floor; the entrance sits in a
//!   notch in its north rim.
//!
//! Each arena is one row in `ARENAS`. `build` cuts the rows into the world after the
//! regions are laid out; `arena_at` tells the renderer which mood (sky and fog) to use.

use crate::types::TilePos;
use crate::world::{ObjectKind, Terrain};
use crate::worldgen::{Builder, hash};

/// How an arena feels: the renderer picks the sky and fog colour from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// A dragon's lair: an ember-brown sky over ash and lava.
    Volcanic,
    /// A burial hall: near-dark.
    Tomb,
    /// A lava crater: a smoky orange-brown sky.
    Crater,
}

/// Scenery that dresses an arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prop {
    /// A stone coffin with a carved lid.
    Sarcophagus,
    /// An iron fire basket on a stone foot.
    Brazier,
    /// A square stone pillar.
    Pillar,
    /// A jagged spire of dark rock.
    Spire,
    /// Old bones and a skull on the ground (you can walk over them).
    Bones,
}

impl Prop {
    pub fn name(self) -> &'static str {
        match self {
            Prop::Sarcophagus => "Sarcophagus",
            Prop::Brazier => "Brazier",
            Prop::Pillar => "Pillar",
            Prop::Spire => "Rock spire",
            Prop::Bones => "Old bones",
        }
    }

    /// The left-click action, or "" for scenery you can only examine.
    pub fn action(self) -> &'static str {
        match self {
            Prop::Sarcophagus | Prop::Bones => "Search",
            Prop::Brazier | Prop::Pillar | Prop::Spire => "",
        }
    }

    /// What searching it tells you.
    pub fn search_line(self) -> &'static str {
        match self {
            Prop::Sarcophagus => {
                "The lid is far too heavy to shift. Something inside shifts instead."
            }
            Prop::Bones => "Picked clean, and some time ago. Nothing worth taking.",
            _ => "There's nothing to find.",
        }
    }

    /// The examine text (after the name).
    pub fn examine(self) -> &'static str {
        match self {
            Prop::Sarcophagus => " Carved with a name someone has chiselled away.",
            Prop::Brazier => " Coals that never seem to burn down.",
            Prop::Pillar => " It holds up the dark.",
            Prop::Spire => " Rock that cooled mid-drip.",
            Prop::Bones => " Whoever it was came here before you.",
        }
    }

    pub fn blocks_movement(self) -> bool {
        self != Prop::Bones
    }

    pub fn blocks_sight(self) -> bool {
        matches!(self, Prop::Pillar | Prop::Spire)
    }
}

/// One arena: where it is, what walls it, and what is in it.
pub struct Arena {
    pub name: &'static str,
    pub mood: Mood,
    /// The corners of the whole arena, walls included (inclusive).
    pub min: TilePos,
    pub max: TilePos,
    /// An oval (a crater) rather than a rectangle (a hall or a walled cave).
    pub oval: bool,
    /// What the walls are made of, and how thick they are.
    pub wall: Terrain,
    pub thick: i32,
    /// The ground inside, or `None` to keep what is there.
    pub floor: Option<Terrain>,
    /// Rectangles (inclusive corners) left open through the wall: the ways in.
    pub gates: &'static [(TilePos, TilePos)],
    /// Percent of the floor along the walls that turns to lava pools.
    pub lava: u32,
    /// Whether the inside face of the wall juts in here and there (caves, not halls).
    pub ragged: bool,
    /// Tiles that stay open floor: where bosses and waves stand.
    pub keep_clear: &'static [TilePos],
    pub props: &'static [(Prop, TilePos)],
}

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

// Arenas are laid out in world coordinates, like their walls. The spots below are where
// the named anchors put the bosses and waves; a test checks they still agree.

/// Vyrnax's spawn (anchor "Vyrnax lair Vyrnax"), the middle of her lair.
const VYRNAX: TilePos = t(680, 108);
/// The six brothers' spawns in the Crypts (anchors "Crypts <brother>").
const BROTHERS: [TilePos; 6] = [
    t(1120, 559),
    t(1124, 559),
    t(1128, 559),
    t(1120, 564),
    t(1124, 564),
    t(1128, 564),
];
/// Where the Ember Pits waves stand (anchor "Ember Pits arena").
const PIT: TilePos = t(558, 678);

pub const ARENAS: &[Arena] = &[
    Arena {
        name: "Vyrnax's lair",
        mood: Mood::Volcanic,
        // The wilderness pass rings this with one tile of rock; the arena thickens it to
        // three, so the walls stand as crags. The way in is from the Cinder Maze (east).
        min: t(668, 96),
        max: t(694, 120),
        oval: false,
        wall: Terrain::Rock,
        thick: 3,
        floor: None,
        gates: &[(t(691, 107), t(694, 112))],
        lava: 30,
        ragged: true,
        keep_clear: &[VYRNAX, t(VYRNAX.x + 3, VYRNAX.y + 3)],
        props: &[
            (Prop::Spire, t(673, 101)),
            (Prop::Spire, t(689, 100)),
            (Prop::Spire, t(672, 115)),
            (Prop::Spire, t(687, 116)),
            (Prop::Spire, t(675, 109)),
            (Prop::Bones, t(677, 112)),
            (Prop::Bones, t(684, 104)),
            (Prop::Bones, t(676, 104)),
            (Prop::Bones, t(686, 113)),
            (Prop::Bones, t(682, 114)),
        ],
    },
    Arena {
        name: "the Crypts",
        mood: Mood::Tomb,
        // The old stone yard (legacy 101..115, 119..130) walled into a hall. The door is
        // on the west, where the graveyard road comes in.
        min: t(1115, 554),
        max: t(1133, 569),
        oval: false,
        wall: Terrain::CastleWall,
        thick: 1,
        floor: Some(Terrain::CaveFloor),
        gates: &[(t(1115, 560), t(1115, 562))],
        lava: 0,
        ragged: false,
        keep_clear: &BROTHERS,
        props: &[
            (Prop::Sarcophagus, t(1120, 555)),
            (Prop::Sarcophagus, t(1124, 555)),
            (Prop::Sarcophagus, t(1128, 555)),
            (Prop::Sarcophagus, t(1120, 568)),
            (Prop::Sarcophagus, t(1124, 568)),
            (Prop::Sarcophagus, t(1128, 568)),
            (Prop::Pillar, t(1118, 557)),
            (Prop::Pillar, t(1130, 557)),
            (Prop::Pillar, t(1118, 566)),
            (Prop::Pillar, t(1130, 566)),
            (Prop::Brazier, t(1116, 555)),
            (Prop::Brazier, t(1132, 555)),
            (Prop::Brazier, t(1116, 568)),
            (Prop::Brazier, t(1132, 568)),
            (Prop::Bones, t(1122, 566)),
            (Prop::Bones, t(1131, 561)),
        ],
    },
    Arena {
        name: "the Ember Pits",
        mood: Mood::Crater,
        // A crater around the wave spot; the entrance sits in a notch in the north rim.
        min: t(PIT.x - 12, PIT.y - 9),
        max: t(PIT.x + 12, PIT.y + 9),
        oval: true,
        wall: Terrain::Rock,
        thick: 4,
        floor: Some(Terrain::CaveFloor),
        gates: &[(t(PIT.x - 1, PIT.y - 9), t(PIT.x + 1, PIT.y - 5))],
        lava: 35,
        ragged: true,
        keep_clear: &[
            PIT,
            t(PIT.x + 3, PIT.y),
            t(PIT.x - 3, PIT.y),
            t(PIT.x, PIT.y + 3),
            t(PIT.x, PIT.y - 3),
        ],
        props: &[
            (Prop::Spire, t(PIT.x - 6, PIT.y + 2)),
            (Prop::Spire, t(PIT.x + 6, PIT.y - 2)),
            (Prop::Bones, t(PIT.x - 4, PIT.y - 2)),
            (Prop::Bones, t(PIT.x + 4, PIT.y + 3)),
        ],
    },
];

impl Arena {
    /// Whether `p` is anywhere in the arena, walls included.
    pub fn contains(&self, p: TilePos) -> bool {
        self.reach(p) <= 1.0
    }

    /// Whether `p` is in one of the open gaps through the wall.
    pub fn in_gate(&self, p: TilePos) -> bool {
        self.gates
            .iter()
            .any(|(a, c)| (a.x..=c.x).contains(&p.x) && (a.y..=c.y).contains(&p.y))
    }

    /// Whether `p` is in the wall (gates included: they are gaps in it).
    pub fn in_wall(&self, p: TilePos) -> bool {
        self.contains(p) && self.inner_reach(p) > 1.0
    }

    /// Whether `p` is on the arena's floor, inside the walls.
    pub fn in_floor(&self, p: TilePos) -> bool {
        self.contains(p) && !self.in_wall(p)
    }

    /// The middle of the arena.
    pub fn centre(&self) -> TilePos {
        t((self.min.x + self.max.x) / 2, (self.min.y + self.max.y) / 2)
    }

    /// 0 at the middle, 1 at the outer edge (an oval's radius, or a rectangle's border).
    fn reach(&self, p: TilePos) -> f32 {
        self.reach_by(p, 0)
    }

    /// The same measured against the inside face of the wall.
    fn inner_reach(&self, p: TilePos) -> f32 {
        self.reach_by(p, self.thick)
    }

    fn reach_by(&self, p: TilePos, inset: i32) -> f32 {
        let (cx, cy) = (
            (self.min.x + self.max.x) as f32 / 2.0,
            (self.min.y + self.max.y) as f32 / 2.0,
        );
        let rx = (self.max.x - self.min.x) as f32 / 2.0 - inset as f32;
        let ry = (self.max.y - self.min.y) as f32 / 2.0 - inset as f32;
        let (dx, dy) = ((p.x as f32 - cx) / rx, (p.y as f32 - cy) / ry);
        if self.oval {
            (dx * dx + dy * dy).sqrt()
        } else {
            dx.abs().max(dy.abs())
        }
    }

    /// Whether lava or a jutting rock may go on floor tile `p`: away from the gates,
    /// the props and the spots kept clear.
    fn may_clutter(&self, p: TilePos) -> bool {
        let near = |q: TilePos, r: i32| p.chebyshev_distance(q) <= r;
        !self.gates.iter().any(|(a, c)| {
            near(*a, 2) || near(*c, 2) || near(t((a.x + c.x) / 2, (a.y + c.y) / 2), 2)
        }) && !self.keep_clear.iter().any(|&k| near(k, 2))
            && !self.props.iter().any(|&(_, q)| near(q, 1))
    }

    /// Whether floor tile `p` touches the wall (not a gate).
    fn against_wall(&self, p: TilePos) -> bool {
        [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
            let n = t(p.x + dx, p.y + dy);
            self.in_wall(n) && !self.in_gate(n)
        })
    }

    /// Every tile of the arena, walls included.
    fn tiles(&self) -> impl Iterator<Item = TilePos> + '_ {
        (self.min.y..=self.max.y)
            .flat_map(move |y| (self.min.x..=self.max.x).map(move |x| t(x, y)))
            .filter(move |&p| self.contains(p))
    }
}

/// The arena `p` is in (walls included), if any.
pub fn arena_at(p: TilePos) -> Option<&'static Arena> {
    ARENAS.iter().find(|a| a.contains(p))
}

/// Cut every arena into the world: walls (with their gates), floor, lava along the walls,
/// the props. Runs after the regions, so it has the last word inside its bounds; the
/// arena is reserved afterwards so the scattered trees stay out.
pub fn build(b: &mut Builder) {
    for (i, a) in ARENAS.iter().enumerate() {
        build_one(b, a, i as i32);
    }
}

fn build_one(b: &mut Builder, a: &Arena, seed: i32) {
    let walk_floor = |b: &Builder, p: TilePos| b.get(p).is_some_and(|t| t.is_walkable());
    // Walls and floor. Anything standing where a wall goes is cleared away.
    for p in a.tiles().collect::<Vec<_>>() {
        if a.in_wall(p) && !a.in_gate(p) {
            b.remove_object(p);
            b.set_raw(p, a.wall);
        } else {
            if !walk_floor(b, p) {
                b.remove_object(p);
            }
            match a.floor {
                Some(f) => b.set_raw(p, f),
                None if !walk_floor(b, p) => b.set_raw(p, Terrain::BlightAsh),
                None => {}
            }
        }
        b.reserve(p);
    }
    // Monsters the regions scattered here would be shut in with the boss.
    b.spawns.retain(|&(_, p)| !a.contains(p));
    // Trees have no place on an arena floor or in its gates.
    for p in a.tiles().collect::<Vec<_>>() {
        if !(a.in_wall(p) && !a.in_gate(p))
            && b.objects.iter().any(|o| {
                o.pos == p
                    && matches!(
                        o.kind,
                        ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree
                    )
            })
        {
            b.remove_object(p);
        }
    }
    for &(prop, p) in a.props {
        b.remove_object(p);
        b.object(p, ObjectKind::ArenaProp(prop));
    }
    // The wall's inside face juts in here and there; lava seeps in along it. Each bit
    // goes in only if the whole floor can still be reached from the middle.
    let edge: Vec<TilePos> = a
        .tiles()
        .filter(|&p| a.in_floor(p) && !a.in_gate(p) && a.against_wall(p) && a.may_clutter(p))
        .collect();
    // What stands in the arena and can't be walked through (props, the chest...).
    let blocked: Vec<TilePos> = (b.objects.iter())
        .filter(|o| a.contains(o.pos) && o.kind.blocks_movement())
        .map(|o| o.pos)
        .collect();
    for p in edge {
        let roll = hash(p.x * 13 + seed * 101, p.y * 7 - seed * 31) % 100;
        let clutter = if a.ragged && roll < 18 {
            a.wall
        } else if roll >= 100 - a.lava {
            Terrain::Lava
        } else {
            continue;
        };
        let Some(was) = b.get(p) else { continue };
        if b.occupied(p) {
            continue;
        }
        b.set_raw(p, clutter);
        if !floor_connected(b, a, &blocked) {
            b.set_raw(p, was);
        }
    }
}

/// Whether every open tile of the arena can be walked to from its first kept spot.
fn floor_connected(b: &Builder, a: &Arena, blocked: &[TilePos]) -> bool {
    let open = |p: TilePos| {
        a.contains(p) && b.get(p).is_some_and(|t| t.is_walkable()) && !blocked.contains(&p)
    };
    let total = a.tiles().filter(|&p| open(p)).count();
    let mut seen = vec![a.keep_clear[0]];
    let mut i = 0;
    while i < seen.len() {
        let p = seen[i];
        i += 1;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = t(p.x + dx, p.y + dy);
            if open(n) && !seen.contains(&n) {
                seen.push(n);
            }
        }
    }
    seen.len() == total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shapes_have_walls_floors_and_gates_where_expected() {
        let lair = &ARENAS[0];
        assert!(lair.in_wall(t(668, 96)) && lair.in_wall(t(670, 108)));
        assert!(lair.in_floor(t(671, 108)) && lair.in_floor(VYRNAX));
        assert!(lair.in_gate(t(694, 110)) && !lair.in_gate(t(694, 106)));
        assert!(!lair.contains(t(695, 108)));
        let pits = &ARENAS[2];
        assert!(pits.in_floor(PIT) && pits.in_floor(t(PIT.x, PIT.y + 3)));
        assert!(pits.in_wall(t(PIT.x + 11, PIT.y)), "the rim is thick");
        assert!(
            !pits.contains(t(PIT.x + 12, PIT.y + 9)),
            "an oval leaves out its corners"
        );
        assert!(pits.in_gate(crate::pvm::ember_pit_entrance()));
    }

    #[test]
    fn the_kept_spots_are_where_the_anchors_put_the_bosses() {
        let a = crate::anchors::anchor;
        assert_eq!(a("Vyrnax lair Vyrnax"), VYRNAX);
        let brothers = ["Morvane", "Ulrich", "Kessa", "Brannoc", "Sylas", "Ezrin"];
        for (name, at) in brothers.iter().zip(BROTHERS) {
            assert_eq!(a(&format!("Crypts {name}")), at, "{name}");
        }
        assert_eq!(crate::pvm::ember_pit_arena(), PIT);
    }

    #[test]
    fn arena_at_finds_each_arena_and_nothing_outside() {
        assert_eq!(arena_at(VYRNAX).map(|a| a.mood), Some(Mood::Volcanic));
        assert_eq!(arena_at(BROTHERS[4]).map(|a| a.mood), Some(Mood::Tomb));
        assert_eq!(arena_at(PIT).map(|a| a.mood), Some(Mood::Crater));
        assert!(arena_at(t(600, 600)).is_none());
    }

    #[test]
    fn props_and_kept_spots_sit_on_the_floor() {
        for a in ARENAS {
            for &(prop, p) in a.props {
                assert!(
                    a.in_floor(p) && !a.in_gate(p),
                    "{} {:?} at {p:?}",
                    a.name,
                    prop
                );
                assert!(
                    !a.keep_clear.contains(&p),
                    "{}: a prop on a kept spot",
                    a.name
                );
            }
            for &k in a.keep_clear {
                assert!(
                    a.in_floor(k),
                    "{}: kept spot {k:?} is not on the floor",
                    a.name
                );
            }
        }
    }
}
