//! Signposts at road junctions: a post with an arm for each road, naming the place that
//! road leads to.
//!
//! In OSRS a signpost stands where roads meet, and reading it tells you what lies to the
//! north, east, south and west. Ours are placed by world generation, not by hand: it looks
//! for places where three or more dirt roads meet, follows each road away from the
//! junction until it reaches a named place, and puts the post on the verge beside it.
//! A road that runs out before reaching anywhere gets no arm.
//! https://oldschool.runescape.wiki/w/Signpost
//!
//! Everything here reads terrain and place names only, so the same world always gets the
//! same signposts, and nothing about them is saved.

use crate::stalls::Side;
use crate::types::{SURFACE_H, TilePos};
use crate::world::Terrain;
use crate::worldgen::RegionName;
use std::collections::VecDeque;

/// One arm of a signpost: the place its road reaches, and how far along the road that is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arm {
    pub to: &'static str,
    /// Tiles walked along the road from the junction to the edge of the place.
    pub tiles: u32,
}

/// A signpost: where it stands, the road junction it serves, and its arms in the order
/// north, east, south, west.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signpost {
    pub pos: TilePos,
    pub junction: TilePos,
    pub arms: [Option<Arm>; 4],
}

/// The compass order of `Signpost::arms`.
pub const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

fn side_index(s: Side) -> usize {
    match s {
        Side::North => 0,
        Side::East => 1,
        Side::South => 2,
        Side::West => 3,
    }
}

fn side_word(s: Side) -> &'static str {
    match s {
        Side::North => "North",
        Side::East => "East",
        Side::South => "South",
        Side::West => "West",
    }
}

impl Signpost {
    /// The arms that name somewhere, with their direction.
    pub fn named_arms(&self) -> impl Iterator<Item = (Side, Arm)> + '_ {
        SIDES
            .iter()
            .zip(self.arms.iter())
            .filter_map(|(&s, a)| a.map(|a| (s, a)))
    }

    /// What the player reads: each arm in turn, north first (`North: Fenwick. East: ...`).
    pub fn reading(&self) -> String {
        let parts: Vec<String> = self
            .named_arms()
            .map(|(s, a)| format!("{}: {}.", side_word(s), a.to))
            .collect();
        parts.join(" ")
    }
}

/// How far from a junction we look for the roads leaving it (a square ring this many
/// tiles out).
const RING: i32 = 5;
/// The longest road we follow from a junction looking for a named place.
const MAX_ROAD: u32 = 450;
/// Junctions closer than this (on either axis) share one signpost.
const SPACING: i32 = 24;

/// A road tile: dirt roads and the bridges that carry them.
pub fn is_road(t: Terrain) -> bool {
    matches!(t, Terrain::DirtPath | Terrain::Bridge)
}

/// Ground a road can be followed over towards a place: roads and paved streets.
fn is_way(t: Terrain) -> bool {
    is_road(t) || t == Terrain::StoneFloor
}

/// Words in a place name that mean a hole in the ground or a room in a town: somewhere
/// you go into, not somewhere a road takes you, so no arm names it.
const NOT_DESTINATIONS: [&str; 6] = ["sewer", "dungeon", "cave", "lair", "jail", "slayer"];

/// Whether a road can be signposted to the place called `name`.
pub fn is_destination(name: &str) -> bool {
    let lower = name.to_lowercase();
    !NOT_DESTINATIONS.iter().any(|w| lower.contains(w))
}

/// The tiles of the square ring `r` tiles out from `c`, in order round it.
fn ring(c: TilePos, r: i32) -> Vec<TilePos> {
    let mut out = Vec::with_capacity((8 * r) as usize);
    for x in -r..r {
        out.push(TilePos::new(c.x + x, c.y - r));
    }
    for y in -r..r {
        out.push(TilePos::new(c.x + r, c.y + y));
    }
    for x in (-r + 1..=r).rev() {
        out.push(TilePos::new(c.x + x, c.y + r));
    }
    for y in (-r + 1..=r).rev() {
        out.push(TilePos::new(c.x - r, c.y + y));
    }
    out
}

/// The roads leaving `c`: each is the run of road tiles where it crosses the ring round
/// `c`. None if `c` isn't a junction of narrow roads (a dirt yard is not a junction).
fn branches(
    c: TilePos,
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
) -> Option<Vec<Vec<TilePos>>> {
    let road = |p: TilePos| terrain(p).is_some_and(is_road);
    if !road(c) {
        return None;
    }
    let tiles = ring(c, RING);
    let on: Vec<bool> = tiles.iter().map(|&p| road(p)).collect();
    // Start just after a gap, so no run wraps round the end of the list.
    let start = on.iter().position(|&r| !r)?;
    let mut runs: Vec<Vec<TilePos>> = Vec::new();
    let mut cur: Vec<TilePos> = Vec::new();
    for k in 0..tiles.len() {
        let i = (start + k) % tiles.len();
        if on[i] {
            cur.push(tiles[i]);
        } else if !cur.is_empty() {
            runs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    // Roads are a few tiles wide; a wider run is open dirt, not a road.
    if runs.len() < 3 || runs.iter().any(|r| r.len() > 6) {
        return None;
    }
    // Mostly dirt inside the ring: a yard or a camp.
    let mut dirt = 0;
    for dy in -RING..=RING {
        for dx in -RING..=RING {
            dirt += road(TilePos::new(c.x + dx, c.y + dy)) as i32;
        }
    }
    let area = (2 * RING + 1) * (2 * RING + 1);
    (dirt * 2 <= area).then_some(runs)
}

/// The side a road leaving `c` through `run` heads towards, best first.
fn headings(c: TilePos, run: &[TilePos]) -> [Side; 4] {
    let n = run.len() as f32;
    let dx = run.iter().map(|p| (p.x - c.x) as f32).sum::<f32>() / n;
    let dy = run.iter().map(|p| (p.y - c.y) as f32).sum::<f32>() / n;
    let ew = if dx >= 0.0 { Side::East } else { Side::West };
    let ns = if dy >= 0.0 { Side::South } else { Side::North };
    let opp = |s: Side| match s {
        Side::North => Side::South,
        Side::South => Side::North,
        Side::East => Side::West,
        Side::West => Side::East,
    };
    if dx.abs() >= dy.abs() {
        [ew, ns, opp(ns), opp(ew)]
    } else {
        [ns, ew, opp(ew), opp(ns)]
    }
}

/// Follow the road from `run` away from the junction at `c` (never back through it) to
/// the first named place that doesn't already hold the junction.
fn follow(
    c: TilePos,
    run: &[TilePos],
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
    places: &[RegionName],
) -> Option<Arm> {
    let home: Vec<&RegionName> = places.iter().filter(|r| r.contains(c)).collect();
    let near_junction = |p: TilePos| (p.x - c.x).abs() < RING && (p.y - c.y).abs() < RING;
    let mut seen = std::collections::HashSet::new();
    let mut queue: VecDeque<(TilePos, u32)> = VecDeque::new();
    for &p in run {
        seen.insert(p);
        queue.push_back((p, RING as u32));
    }
    while let Some((p, d)) = queue.pop_front() {
        let found = places
            .iter()
            .filter(|r| {
                r.contains(p) && !home.iter().any(|h| h.name == r.name) && is_destination(r.name)
            })
            .min_by_key(|r| (r.reach, p.manhattan_distance(r.pos)));
        if let Some(r) = found {
            return Some(Arm {
                to: r.name,
                tiles: d,
            });
        }
        if d >= MAX_ROAD {
            continue;
        }
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let q = TilePos::new(p.x + dx, p.y + dy);
            if q.y >= SURFACE_H || near_junction(q) || seen.contains(&q) {
                continue;
            }
            if terrain(q).is_some_and(is_way) {
                seen.insert(q);
                queue.push_back((q, d + 1));
            }
        }
    }
    None
}

/// The arms for the junction at `c`: each road gets the compass side nearest its heading
/// (the next nearest if two roads want the same side, the shorter road winning).
pub fn arms_at(
    c: TilePos,
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
    places: &[RegionName],
) -> Option<[Option<Arm>; 4]> {
    let runs = branches(c, terrain)?;
    let mut found: Vec<([Side; 4], Arm)> = runs
        .iter()
        .filter_map(|run| follow(c, run, terrain, places).map(|a| (headings(c, run), a)))
        .collect();
    found.sort_by_key(|(_, a)| a.tiles);
    let mut arms: [Option<Arm>; 4] = [None; 4];
    for (prefs, arm) in found {
        // Two roads to the same place: one arm is enough.
        if arms.iter().flatten().any(|a| a.to == arm.to) {
            continue;
        }
        // Only the two sides nearest the road's heading: an arm never points backwards.
        if let Some(s) = prefs[..2].iter().find(|&&s| arms[side_index(s)].is_none()) {
            arms[side_index(*s)] = Some(arm);
        }
    }
    (arms.iter().flatten().count() >= 2).then_some(arms)
}

/// Every junction on the surface, one tile per junction (the middle of the tiles that
/// see three or more roads), at most one per `SPACING` square, scanned north to south.
pub fn junctions(terrain: &impl Fn(TilePos) -> Option<Terrain>, width: i32) -> Vec<TilePos> {
    let mut hits: Vec<TilePos> = Vec::new();
    for y in RING..SURFACE_H - RING {
        for x in RING..width - RING {
            let p = TilePos::new(x, y);
            if terrain(p).is_some_and(is_road) && branches(p, terrain).is_some() {
                hits.push(p);
            }
        }
    }
    // Group touching hits and take the one nearest each group's middle.
    let mut used = vec![false; hits.len()];
    let mut out: Vec<TilePos> = Vec::new();
    for i in 0..hits.len() {
        if used[i] {
            continue;
        }
        let mut group = vec![i];
        used[i] = true;
        let mut k = 0;
        while k < group.len() {
            let a = hits[group[k]];
            for j in 0..hits.len() {
                let b = hits[j];
                if !used[j] && (a.x - b.x).abs() <= 2 && (a.y - b.y).abs() <= 2 {
                    used[j] = true;
                    group.push(j);
                }
            }
            k += 1;
        }
        let n = group.len() as i32;
        let mx = group.iter().map(|&g| hits[g].x).sum::<i32>() / n;
        let my = group.iter().map(|&g| hits[g].y).sum::<i32>() / n;
        let mid = TilePos::new(mx, my);
        let best = group
            .iter()
            .map(|&g| hits[g])
            .min_by_key(|p| (p.manhattan_distance(mid), p.y, p.x))
            .unwrap_or(mid);
        let crowded = out
            .iter()
            .any(|o| (o.x - best.x).abs() < SPACING && (o.y - best.y).abs() < SPACING);
        if !crowded {
            out.push(best);
        }
    }
    out
}

/// Where the post for the junction at `c` goes: the free verge tile nearest the junction
/// that touches a road. `free` says whether a tile may take the post.
pub fn post_spot(
    c: TilePos,
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
    free: impl Fn(TilePos) -> bool,
) -> Option<TilePos> {
    let road = |p: TilePos| terrain(p).is_some_and(is_road);
    (1..=RING)
        .flat_map(|r| {
            let mut ring = ring(c, r);
            ring.sort_by_key(|p| (p.manhattan_distance(c), p.y, p.x));
            ring
        })
        .find(|&p| {
            free(p)
                && !road(p)
                && [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .iter()
                    .any(|&(dx, dy)| road(TilePos::new(p.x + dx, p.y + dy)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 120;
    const H: i32 = 120;

    /// A grass map with dirt roads painted on it.
    struct Map(Vec<Terrain>);

    impl Map {
        fn new() -> Self {
            Map(vec![Terrain::Grass; (W * H) as usize])
        }
        fn road(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
            for y in y0.min(y1)..=y0.max(y1) {
                for x in x0.min(x1)..=x0.max(x1) {
                    self.0[(y * W + x) as usize] = Terrain::DirtPath;
                }
            }
        }
        fn get(&self) -> impl Fn(TilePos) -> Option<Terrain> + '_ {
            |p| {
                (p.x >= 0 && p.y >= 0 && p.x < W && p.y < H)
                    .then(|| self.0[(p.y * W + p.x) as usize])
            }
        }
    }

    fn place(name: &'static str, x: i32, y: i32) -> RegionName {
        RegionName {
            pos: TilePos::new(x, y),
            reach: 8,
            name,
            realm: None,
        }
    }

    /// A crossroads at (60, 60): roads 3 wide to a town at each end.
    fn crossroads() -> (Map, Vec<RegionName>) {
        let mut m = Map::new();
        m.road(59, 5, 61, 115);
        m.road(5, 59, 115, 61);
        let places = vec![
            place("Northby", 60, 8),
            place("Eastwick", 112, 60),
            place("Southam", 60, 112),
            place("Westford", 8, 60),
        ];
        (m, places)
    }

    #[test]
    fn a_crossroads_names_each_road_by_its_compass_side() {
        let (m, places) = crossroads();
        let t = m.get();
        let arms = arms_at(TilePos::new(60, 60), &t, &places).expect("a junction");
        let names: Vec<_> = arms.iter().map(|a| a.map(|a| a.to)).collect();
        assert_eq!(
            names,
            [
                Some("Northby"),
                Some("Eastwick"),
                Some("Southam"),
                Some("Westford")
            ]
        );
        let sign = Signpost {
            pos: TilePos::new(58, 58),
            junction: TilePos::new(60, 60),
            arms,
        };
        assert_eq!(
            sign.reading(),
            "North: Northby. East: Eastwick. South: Southam. West: Westford."
        );
    }

    #[test]
    fn a_plain_road_or_bend_is_no_junction_but_a_fork_is() {
        let mut m = Map::new();
        m.road(10, 59, 110, 61);
        assert!(
            branches(TilePos::new(60, 60), &m.get()).is_none(),
            "straight road"
        );
        let mut m = Map::new();
        m.road(10, 59, 61, 61);
        m.road(59, 59, 61, 110);
        assert!(branches(TilePos::new(60, 60), &m.get()).is_none(), "bend");
        m.road(59, 10, 61, 61);
        assert_eq!(
            branches(TilePos::new(60, 60), &m.get()).map(|b| b.len()),
            Some(3)
        );
        let found = junctions(&m.get(), W);
        assert_eq!(found.len(), 1, "one signpost per junction: {found:?}");
        assert!(found[0].manhattan_distance(TilePos::new(60, 60)) <= 2);
    }

    #[test]
    fn a_dirt_yard_is_no_junction() {
        let mut m = Map::new();
        m.road(50, 50, 70, 70);
        m.road(59, 10, 61, 110);
        assert!(branches(TilePos::new(60, 60), &m.get()).is_none());
    }

    #[test]
    fn a_dead_end_gets_no_arm_and_two_roads_to_one_town_get_one() {
        let (mut m, mut places) = crossroads();
        // The west road now stops in open country.
        for x in 5..40 {
            for y in 59..=61 {
                m.0[(y * W + x) as usize] = Terrain::Grass;
            }
        }
        places.retain(|p| p.name != "Westford");
        let arms = arms_at(TilePos::new(60, 60), &m.get(), &places).unwrap();
        assert!(arms[3].is_none());
        // The south road bends round to Eastwick too: still one Eastwick arm.
        places.retain(|p| p.name != "Southam");
        m.road(59, 110, 112, 112);
        let arms = arms_at(TilePos::new(60, 60), &m.get(), &places).unwrap();
        let east = arms.iter().flatten().filter(|a| a.to == "Eastwick").count();
        assert_eq!(east, 1);
    }

    #[test]
    fn caves_and_sewers_are_not_signposted() {
        assert!(!is_destination("Ardenmoor Sewers"));
        assert!(!is_destination("Fossil Isle sea caves"));
        assert!(!is_destination("Red Wyrm Cavern"));
        assert!(is_destination("Seer's Rest"));
        assert!(is_destination("Coalcart Mine"));
        let (m, mut places) = crossroads();
        places.push(place("Eastwick Sewers", 90, 60));
        let arms = arms_at(TilePos::new(60, 60), &m.get(), &places).unwrap();
        assert_eq!(arms[1].map(|a| a.to), Some("Eastwick"));
    }

    #[test]
    fn the_post_stands_on_the_verge_beside_the_road() {
        let (m, _) = crossroads();
        let t = m.get();
        let p = post_spot(TilePos::new(60, 60), &t, |_| true).unwrap();
        assert!(!is_road(t(p).unwrap()));
        assert!(p.manhattan_distance(TilePos::new(60, 60)) <= 4);
    }
}
