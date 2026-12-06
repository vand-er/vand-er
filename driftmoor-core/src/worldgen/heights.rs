//! Ground heights from the finished terrain: gentle rolling hills on open land that settle
//! flat around water, buildings, floors and walls, so rivers sit at the lowest level and
//! towns stand on level ground; and mountains where the rock is, with foothills at their feet
//! and roads that climb through the passes. Water lies a little below its banks, which
//! slope down to it, over a bed below that. Bridges over it carry decks that climb from their
//! banks on short ramps to a raised span; piers lie low on their posts. Pure and deterministic:
//! the same tiles always give the same heights, so they are rebuilt with the world instead of being saved.
//!
//! OSRS mountains are raised height-map ground with steep rock faces, and paths climb their
//! slopes to the passes and plateaus.
//! https://oldschool.runescape.wiki/w/White_Wolf_Mountain
//!
//! OSRS water sits a little below its banks, and its shores run on diagonals (tile
//! overlays are cut along the diagonal), not in square steps.
//!
//! OSRS bridges are raised decks with rails over the water below: the client draws the
//! walkable bridge as a plane above the tile beneath it (RuneLite `Tile.getBridge`).
//! https://static.runelite.net/api/runelite-api/net/runelite/api/Tile.html
//!
//! OSRS buildings stand on ground its mappers level by hand (the heightmap is edited per
//! map square; the wiki documents no rule), so here every building's footprint is level.

use super::hash;
use crate::buildings::Building;
use crate::heightfield::{Deck, Heightfield};
use crate::types::{MAP_HEIGHT, MAP_WIDTH, SURFACE_H};
use crate::world::Terrain;

/// The tallest a rolling hill gets, in tiles.
pub const HILL: f32 = 2.0;
/// Half-width, in tiles, of the window a tile's share of hill (`roll`) is averaged over.
const ROLL_R: i32 = 2;
/// Tiles over which the ground rises from level (beside water or a building) to full hills.
const RAMP: f32 = 5.0;
/// The highest a mountain rises above the land under it, in tiles.
pub const PEAK: f32 = 4.0;
/// How high the first ring of rock corners inside a mountain's edge stands: the crag.
const CRAG: f32 = 1.5;
/// Tiles into the rock at which a mountain reaches its full height.
const MOUNT_DEPTH: f32 = 5.0;
/// The share of the nearby mountain mass that open land at its feet rises by.
const FOOT: f32 = 0.45;
/// Half-width, in corners, of the window foothills average the mountain over.
const FOOT_R: i32 = 4;
/// Tiles over which a mountain settles to the level of water, floors or walls beside it.
const MOUNT_RAMP: f32 = 1.5;
/// How far the water lies below the level ground around it (its banks and bridge decks).
pub const WATER_SINK: f32 = 0.3;
/// How far a corner drops below its level, by how many of the tiles that meet at it are
/// wet (out of 4): a bank corner with one wet tile stays up, a straight shore (2) dips just
/// under the water, a corner with 3 wet tiles lies deeper and open water (4) is the bed.
/// So the waterline crosses each shore tile where the ground meets the water's level: a
/// diagonal shore cuts the corners of its tiles in one straight line, not a staircase.
const BANK_DROP: [f32; 5] = [0.0, 0.0, 0.35, 0.5, 0.7];
/// How far the corners of a pool with no wet neighbour on any side (a lone water tile)
/// drop, so its water still shows.
const POOL_DROP: f32 = 0.4;
/// How far a bridge's span stands above its banks.
pub const BRIDGE_RISE: f32 = 0.4;
/// Tiles over which a bridge climbs from its bank to its full rise: its end ramps.
const BRIDGE_RAMP: f32 = 2.0;
/// How far a pier stands above its shore, on its posts.
pub const PIER_RISE: f32 = 0.1;
/// Salt for the height noise, so it does not repeat the decoration noise.
const SALT: i32 = 0x48_45;
/// How deep the Blightlands ditch is dug below the ground beside it: its floor wanders
/// between these depths along its length.
pub const DITCH_DEPTH: (f32, f32) = (0.45, 0.65);
/// How much of its height the ground along the ditch's lip keeps, so the bank above the
/// trench is never a step too tall to walk down.
const DITCH_LIP_KEEP: f32 = 0.35;
/// How far the lip of the ditch crumbles in, at most.
const DITCH_LIP_CRUMBLE: f32 = 0.18;
/// How much of its height the ground keeps in each ring of tiles beyond the lip.
const DITCH_EASE: [f32; 3] = [0.55, 0.75, 0.9];

/// Ground that is always level: open water, floors, walls, bridges and molten rock. The
/// land around it ramps up from it.
fn level(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::Water
            | Terrain::StoneFloor
            | Terrain::WoodFloor
            | Terrain::HouseWall
            | Terrain::CastleWall
            | Terrain::Bridge
            | Terrain::BlightDitch
            | Terrain::Lava
            | Terrain::CaveFloor
            | Terrain::CaveWall
    )
}

/// Ground that carries a road: where one meets the ditch, the ditch is filled in.
fn road(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::DirtPath | Terrain::StoneFloor | Terrain::WoodFloor | Terrain::Bridge
    )
}

/// Whether tile (x, y) is the Blightlands ditch where a road crosses it: the trench is
/// filled in there with a level causeway of earth, so the road runs on over it.
pub fn ditch_crossing(terrain: impl Fn(i32, i32) -> Terrain, x: i32, y: i32) -> bool {
    terrain(x, y) == Terrain::BlightDitch && (road(terrain(x, y - 1)) || road(terrain(x, y + 1)))
}

/// Whether the ditch's north wall reaches two tiles out at column `x` instead of one: in
/// runs a few tiles long, so the trench's edge on the Blightlands side wanders instead of
/// following a ruled line.
fn wide_wall(x: i32) -> bool {
    value_noise(x as f32, 0.5, 4.0, SALT + 47) > 0.55
}

/// Whether tile (x, y) lies in the dug trench of the ditch: an open (not crossed) ditch
/// tile, which is the trench's floor, or a tile beside one to the north or south, whose
/// ground slopes down into it as the trench's wall. Along stretches of the north side
/// (`wide_wall`) the wall is two tiles deep, so its edge wanders; a road is never part of
/// a wall.
pub fn in_ditch(terrain: impl Fn(i32, i32) -> Terrain, x: i32, y: i32) -> bool {
    let open = |y: i32| terrain(x, y) == Terrain::BlightDitch && !ditch_crossing(&terrain, x, y);
    open(y)
        || open(y - 1)
        || open(y + 1)
        || (open(y + 2)
            && wide_wall(x)
            && !road(terrain(x, y))
            && terrain(x, y + 1) != Terrain::BlightDitch)
}

/// How corner (cx, cy) is shaped by the ditch, as (the share of its height it keeps, how
/// far it drops): the corners of an open ditch tile are dug to the trench's floor, which
/// wanders in depth along its length; corners inside a two-tile wall drop halfway; the
/// corners along the far side of its walls (the lip) settle low and, off the roads,
/// crumble in a little, and the ring beyond eases down to them, so the walls are never too
/// steep to walk; a crossing keeps its corners up. Elsewhere (1, 0).
/// https://oldschool.runescape.wiki/w/Wilderness_Ditch
fn ditch_shape(terrain: impl Fn(i32, i32) -> Terrain, cx: i32, cy: i32) -> (f32, f32) {
    let ditch = |x: i32, y: i32| terrain(x, y) == Terrain::BlightDitch;
    // Most corners are nowhere near the ditch.
    if !(cy - 6..=cy + 6).any(|y| (cx - 5..=cx + 4).any(|x| ditch(x, y))) {
        return (1.0, 0.0);
    }
    let tiles = [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)];
    let open = |x: i32, y: i32| ditch(x, y) && !ditch_crossing(&terrain, x, y);
    if tiles
        .iter()
        .any(|&(x, y)| ditch(x, y) && ditch_crossing(&terrain, x, y))
    {
        return (1.0, 0.0);
    }
    let (x, y) = (cx as f32, cy as f32);
    let (lo, hi) = DITCH_DEPTH;
    if tiles.iter().any(|&(x, y)| open(x, y)) {
        let n = 0.75 * value_noise(x, y, 5.0, SALT + 41)
            + 0.25 * ((hash(cx + SALT, cy * 7) & 0xff) as f32 / 255.0);
        return (0.0, lo + (hi - lo) * n);
    }
    let wall = |&(x, y): &(i32, i32)| in_ditch(&terrain, x, y);
    if tiles.iter().all(wall) {
        return (DITCH_LIP_KEEP * 0.5, (lo + hi) * 0.25);
    }
    let beside =
        |&(tx, ty): &(i32, i32)| (-1..=1).any(|dy| (-1..=1).any(|dx| open(tx + dx, ty + dy)));
    if tiles.iter().any(|t| wall(t) || beside(t)) {
        // A road keeps its edge; open ground crumbles.
        let crumble = if tiles.iter().any(|&(x, y)| road(terrain(x, y))) {
            0.0
        } else {
            value_noise(x, y, 3.0, SALT + 43)
        };
        return (DITCH_LIP_KEEP, DITCH_LIP_CRUMBLE * crumble * crumble);
    }
    // Further out the ground eases down towards the lip over a few rings of tiles.
    let near_wall = |r: i32| {
        tiles
            .iter()
            .any(|&(tx, ty)| (-r..=r).any(|dy| (-r..=r).any(|dx| wall(&(tx + dx, ty + dy)))))
    };
    match (1..=DITCH_EASE.len() as i32).find(|&r| near_wall(r)) {
        Some(r) => (DITCH_EASE[r as usize - 1], 0.0),
        None => (1.0, 0.0),
    }
}

/// How much of a full hill a tile of this ground carries: beaches and marsh stay low.
fn roll(t: Terrain) -> f32 {
    match t {
        Terrain::Sand => 0.45,
        Terrain::Swamp => 0.25,
        t if level(t) => 0.0,
        _ => 1.0,
    }
}

/// Value noise in 0..1 on a lattice `cell` tiles wide, smoothly interpolated.
pub fn value_noise(x: f32, y: f32, cell: f32, salt: i32) -> f32 {
    let (gx, gy) = (x / cell, y / cell);
    let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
    let (fx, fy) = (gx - ix as f32, gy - iy as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let v = |dx: i32, dy: i32| {
        (hash(ix + dx + salt, (iy + dy) ^ salt.wrapping_mul(31)) & 0xffff) as f32 / 65535.0
    };
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx;
    let bottom = v(0, 1) + (v(1, 1) - v(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// The raw hill shape at a corner, 0..1: broad swells with smaller bumps on them.
fn hills(cx: i32, cy: i32) -> f32 {
    let (x, y) = (cx as f32, cy as f32);
    let n = 0.68 * value_noise(x, y, 23.0, SALT) + 0.32 * value_noise(x, y, 8.0, SALT + 7);
    // Flatten the low ground a little so valleys read as valleys and tops as tops.
    let n = ((n - 0.25) / 0.75).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

/// Two-pass chamfer distance over a `w` x `h` grid of tiles: `d` holds 0 at the sources and
/// a cap elsewhere, and ends as each tile's distance (in tiles, capped) to the nearest
/// source; `v` carries the nearest source's value along with it.
fn chamfer(d: &mut [f32], v: &mut [f32], w: i32, h: i32) {
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let diag = std::f32::consts::SQRT_2;
    let mut pass = |x: i32, y: i32, nbrs: &[(i32, i32, f32)]| {
        let i = idx(x, y);
        for &(dx, dy, c) in nbrs {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && nx < w && ny < h {
                let j = idx(nx, ny);
                if d[j] + c < d[i] {
                    d[i] = d[j] + c;
                    v[i] = v[j];
                }
            }
        }
    };
    let fwd = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, diag), (1, -1, diag)];
    let back = [(1, 0, 1.0), (0, 1, 1.0), (1, 1, diag), (-1, 1, diag)];
    for y in 0..h {
        for x in 0..w {
            pass(x, y, &fwd);
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            pass(x, y, &back);
        }
    }
}

/// Whether every tile that meets at corner (cx, cy) is rock (`terrain` answers for any
/// tile; off-map tiles count as rock). Only such corners are raised into a mountain, so
/// the open ground beside a mountain stays walkable and a lone rock stays flat.
pub fn mountain_corner(terrain: impl Fn(i32, i32) -> Terrain, cx: i32, cy: i32) -> bool {
    [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)]
        .into_iter()
        .all(|(x, y)| terrain(x, y) == Terrain::Rock)
}

/// Whether the rock tile (x, y) is part of a mountain (one of its corners is raised), as
/// opposed to a lone outcrop, headstone or pillar that is drawn as a block.
pub fn in_mountain(terrain: impl Fn(i32, i32) -> Terrain, x: i32, y: i32, surface_h: i32) -> bool {
    y < surface_h
        && terrain(x, y) == Terrain::Rock
        && [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)]
            .into_iter()
            .any(|(cx, cy)| cy < surface_h && mountain_corner(&terrain, cx, cy))
}

/// How high a mountain corner `depth` tiles into the rock rises above the land under it:
/// a crag at the edge, climbing to craggy peaks up to `PEAK` deep inside.
fn mountain(depth: f32, cx: i32, cy: i32) -> f32 {
    let t = ((depth - 1.0) / (MOUNT_DEPTH - 1.0)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let (x, y) = (cx as f32, cy as f32);
    let crest = 0.55 + 0.45 * value_noise(x, y, 6.0, SALT + 13);
    let jag = (hash(cx * 3 + SALT, cy * 5 - SALT) & 0xff) as f32 / 255.0 - 0.5;
    (CRAG + (PEAK - CRAG) * t * crest + 0.35 * jag).clamp(CRAG * 0.8, PEAK)
}

/// A lone peak standing out of the land, like a snowy mountain on its own in the downs:
/// every corner within the ellipse `rx` x `ry` tiles round (`x`, `y`) rises, in a rounded
/// dome with a flat-ish summit, by up to `height` tiles, whatever lies on it. Roads and open
/// ground on it climb with it, and rock on it stands out as crags on its flanks. Level
/// ground (water, floors) on a peak does not rise, so a peak keeps clear of them.
/// https://oldschool.runescape.wiki/w/Ice_Mountain
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub x: f32,
    pub y: f32,
    pub rx: f32,
    pub ry: f32,
    pub height: f32,
}

impl Peak {
    /// How far corner (cx, cy) is raised by this peak: `height` at the middle, settling
    /// smoothly to 0 at its rim, which wavers so the foot is not a drawn ellipse.
    pub fn lift(&self, cx: i32, cy: i32) -> f32 {
        let (dx, dy) = (
            (cx as f32 - self.x) / self.rx,
            (cy as f32 - self.y) / self.ry,
        );
        let waver = 1.0 + 0.22 * (value_noise(cx as f32, cy as f32, 6.0, SALT + 29) - 0.5);
        let d = (dx * dx + dy * dy).sqrt() * waver;
        if d >= 1.0 {
            return 0.0;
        }
        self.height * (1.0 - ramp(d, 1.0))
    }
}

/// A smooth 0..1 ramp over `len` tiles.
fn ramp(near: f32, len: f32) -> f32 {
    let t = (near / len).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The decks over the bridge tiles that `over` marks (the bridge tiles over water), given
/// the walkable `land` their ends may meet and the `bank` level of each tile.
///
/// Each 4-connected stretch of deck is a bridge if it meets land in two or more places
/// apart (its ends), else a pier. A bridge climbs from each end over `BRIDGE_RAMP` tiles to
/// `BRIDGE_RISE` above its banks and stays there across the span; a pier rises
/// `PIER_RISE` within its first tile and runs out level. A corner touching land stays at
/// the bank, so every deck meets the ground flush.
fn bridge_decks(
    w: i32,
    h: i32,
    over: impl Fn(i32, i32) -> bool,
    land: impl Fn(i32, i32) -> bool,
    bank: impl Fn(i32, i32) -> f32,
) -> std::collections::BTreeMap<(i32, i32), Deck> {
    const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut out = std::collections::BTreeMap::new();
    let mut seen = vec![false; (w * h) as usize];
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let inside = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h;
    for y0 in 0..h {
        for x0 in 0..w {
            if seen[idx(x0, y0)] || !over(x0, y0) {
                continue;
            }
            // The stretch of deck.
            seen[idx(x0, y0)] = true;
            let mut part = vec![(x0, y0)];
            let mut k = 0;
            while k < part.len() {
                let (x, y) = part[k];
                k += 1;
                for (dx, dy) in SIDES {
                    let (nx, ny) = (x + dx, y + dy);
                    if inside(nx, ny) && !seen[idx(nx, ny)] && over(nx, ny) {
                        seen[idx(nx, ny)] = true;
                        part.push((nx, ny));
                    }
                }
            }
            // Where it meets land, and how many steps along it each tile lies from land.
            let contacts: Vec<(i32, i32)> = part
                .iter()
                .copied()
                .filter(|&(x, y)| SIDES.iter().any(|&(dx, dy)| land(x + dx, y + dy)))
                .collect();
            let mut step: std::collections::HashMap<(i32, i32), u32> =
                contacts.iter().map(|&p| (p, 0)).collect();
            let mut queue: std::collections::VecDeque<(i32, i32)> =
                contacts.iter().copied().collect();
            while let Some((x, y)) = queue.pop_front() {
                let d = step[&(x, y)];
                for (dx, dy) in SIDES {
                    let n = (x + dx, y + dy);
                    if inside(n.0, n.1) && over(n.0, n.1) && !step.contains_key(&n) {
                        step.insert(n, d + 1);
                        queue.push_back(n);
                    }
                }
            }
            // The places it meets land: groups of contacts touching each other.
            let mut group = vec![usize::MAX; contacts.len()];
            let mut groups = 0;
            for start in 0..contacts.len() {
                if group[start] != usize::MAX {
                    continue;
                }
                group[start] = groups;
                let mut stack = vec![start];
                while let Some(a) = stack.pop() {
                    for b in 0..contacts.len() {
                        let (p, q) = (contacts[a], contacts[b]);
                        if group[b] == usize::MAX
                            && (p.0 - q.0).abs() <= 1
                            && (p.1 - q.1).abs() <= 1
                        {
                            group[b] = groups;
                            stack.push(b);
                        }
                    }
                }
                groups += 1;
            }
            let bridge = groups >= 2;
            let extent = |ps: &[(i32, i32)]| {
                let xs = ps.iter().map(|p| p.0);
                let ys = ps.iter().map(|p| p.1);
                (
                    xs.clone().max().unwrap_or(0) - xs.min().unwrap_or(0),
                    ys.clone().max().unwrap_or(0) - ys.min().unwrap_or(0),
                )
            };
            let mean = |ps: &[(i32, i32)]| {
                let n = ps.len().max(1) as f32;
                let sx: i32 = ps.iter().map(|p| p.0).sum();
                let sy: i32 = ps.iter().map(|p| p.1).sum();
                (sx as f32 / n, sy as f32 / n)
            };
            // A bridge runs between its ends; a pier runs from its shore out to its tip.
            let along_x = if bridge {
                let (ex, ey) = extent(&contacts);
                ex >= ey
            } else if contacts.is_empty() {
                let (ex, ey) = extent(&part);
                ex >= ey
            } else {
                let ((px, py), (cx, cy)) = (mean(&part), mean(&contacts));
                (px - cx).abs() >= (py - cy).abs()
            };
            let (rise, ramp) = if bridge {
                (BRIDGE_RISE, BRIDGE_RAMP)
            } else {
                (PIER_RISE, 1.0)
            };
            for &(x, y) in &part {
                let corners = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)].map(|(cx, cy)| {
                    let around = [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)];
                    let deck_tiles = around.iter().filter(|&&(x, y)| inside(x, y) && over(x, y));
                    let steps = if around.iter().any(|&(x, y)| land(x, y)) {
                        0.0
                    } else {
                        deck_tiles
                            .clone()
                            .filter_map(|p| step.get(p))
                            .min()
                            .map_or(ramp, |&d| d as f32 + 1.0)
                    };
                    let base = deck_tiles
                        .map(|&(x, y)| bank(x, y))
                        .fold(f32::MAX, f32::min);
                    base + rise * (steps / ramp).min(1.0)
                });
                out.insert(
                    (x, y),
                    Deck {
                        corners,
                        along_x,
                        bridge,
                    },
                );
            }
        }
    }
    out
}

/// The heights for a finished map of `MAP_WIDTH` x `MAP_HEIGHT` tiles with its lone
/// `peaks` and its `buildings`, each of which stands on level ground. The dungeons below
/// the surface stay flat.
pub fn build(tiles: &[Terrain], peaks: &[Peak], buildings: &[Building]) -> Heightfield {
    let built = footprints(tiles, MAP_WIDTH, MAP_HEIGHT, buildings);
    build_shaped(tiles, MAP_WIDTH, MAP_HEIGHT, SURFACE_H, peaks, &built)
}

/// `build` for any `w` x `h` map whose rows from `surface_h` down are level, with no peaks
/// and no buildings.
pub fn build_sized(tiles: &[Terrain], w: i32, h: i32, surface_h: i32) -> Heightfield {
    build_shaped(tiles, w, h, surface_h, &[], &[])
}

/// Which tiles of a `w` x `h` map a building stands on: every tile inside one of
/// `buildings` (inside a round tower's ring), except water and rock, which keep their own
/// shape (a pond in a courtyard, the crag a ruined tower is half buried in).
pub fn footprints(tiles: &[Terrain], w: i32, h: i32, buildings: &[Building]) -> Vec<bool> {
    let mut built = vec![false; tiles.len()];
    for b in buildings {
        for y in b.min.y.max(0)..=b.max.y.min(h - 1) {
            for x in b.min.x.max(0)..=b.max.x.min(w - 1) {
                let i = (y * w + x) as usize;
                built[i] |= !matches!(tiles[i], Terrain::Water | Terrain::Rock)
                    && b.covers(crate::types::TilePos::new(x, y));
            }
        }
    }
    built
}

/// `build_sized` with lone `peaks` raising the ground under them, and the tiles marked
/// `built` (any length; missing tiles are not built) under buildings.
///
/// Each corner is the sum of three parts. Rolling hills on open land. Mountains on corners
/// ringed by rock, from a crag at the rock's edge up to `PEAK` deep inside it. Foothills: a
/// share of the mountain mass within a few tiles, so the land and the roads climb towards a
/// mountain and through its passes at a walking grade instead of running flat between rock
/// walls. Level ground (water, floors, walls, bridges) is flat at the height of its lowest
/// foothill, which is 0 away from the mountains, and the land around it settles to that
/// height: hills and foothills over a few tiles, rock faces over a tile or two. A peak
/// lifts the soft part, so everything on it climbs.
///
/// A building's footprint is level ground too, whatever it was built on (grass, a path,
/// snow), so it lies flat at one height and its walls meet the ground at every corner; the
/// land around it settles to it like any floor. Beside water its corners stay up: it
/// stands on its bank as on a quay, and the shore drops away beyond its walls.
pub fn build_shaped(
    tiles: &[Terrain],
    w: i32,
    h: i32,
    surface_h: i32,
    peaks: &[Peak],
    built: &[bool],
) -> Heightfield {
    debug_assert_eq!(tiles.len(), (w * h) as usize);
    let built = |i: usize| built.get(i).copied().unwrap_or(false);
    let flat = |i: usize| level(tiles[i]) || built(i);
    let (cw, ch) = (w + 1, h + 1);
    let tile = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= w || y >= h {
            Terrain::Rock
        } else {
            tiles[(y * w + x) as usize]
        }
    };
    let corner_tiles = |cx: i32, cy: i32| {
        [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)]
            .into_iter()
            .filter(move |&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
            .map(move |(x, y)| (y * w + x) as usize)
    };

    // How deep each rock tile lies inside its rock: 1 at the edge.
    let cap = MOUNT_DEPTH + 1.0;
    let mut depth: Vec<f32> = tiles
        .iter()
        .map(|&t| if t == Terrain::Rock { cap } else { 0.0 })
        .collect();
    chamfer(&mut depth, &mut vec![0.0; tiles.len()], w, h);

    // The mountain part of each corner.
    let mut mount = vec![0.0f32; (cw * ch) as usize];
    for cy in 0..surface_h.min(ch) {
        for cx in 0..cw {
            if mountain_corner(tile, cx, cy) {
                let d = corner_tiles(cx, cy).map(|i| depth[i]).fold(cap, f32::min);
                mount[(cy * cw + cx) as usize] = mountain(d, cx, cy);
            }
        }
    }

    // Foothills: the mountain averaged over a window, by a summed-area table.
    let mut sat = vec![0.0f64; ((cw + 1) * (ch + 1)) as usize];
    for cy in 0..ch {
        let mut row = 0.0f64;
        for cx in 0..cw {
            row += mount[(cy * cw + cx) as usize] as f64;
            sat[((cy + 1) * (cw + 1) + cx + 1) as usize] =
                sat[(cy * (cw + 1) + cx + 1) as usize] + row;
        }
    }
    let foot = |cx: i32, cy: i32| -> f32 {
        let (x0, y0) = ((cx - FOOT_R).max(0), (cy - FOOT_R).max(0));
        let (x1, y1) = ((cx + FOOT_R + 1).min(cw), (cy + FOOT_R + 1).min(ch));
        let s = |x: i32, y: i32| sat[(y * (cw + 1) + x) as usize];
        let sum = s(x1, y1) - s(x0, y1) - s(x1, y0) + s(x0, y0);
        let side = (2 * FOOT_R + 1) as f64;
        (FOOT as f64 * sum / (side * side)) as f32
    };

    // Each stretch of level ground lies flat at its lowest foothill (0 in the lowlands).
    let mut plateau = vec![0.0f32; tiles.len()];
    let mut seen = vec![false; tiles.len()];
    let mut stack = Vec::new();
    let mut members = Vec::new();
    for start in 0..tiles.len() {
        if seen[start] || !flat(start) {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        members.clear();
        let mut low = f32::MAX;
        while let Some(i) = stack.pop() {
            members.push(i);
            let (x, y) = ((i as i32) % w, (i as i32) / w);
            for (cx, cy) in [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)] {
                low = low.min(foot(cx, cy));
            }
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if nx >= 0 && ny >= 0 && nx < w && ny < h {
                    let j = (ny * w + nx) as usize;
                    if !seen[j] && flat(j) {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        for &i in &members {
            plateau[i] = low;
        }
    }

    // How far each tile is from level ground, and the height of that ground.
    let mut near_level: Vec<f32> = (0..tiles.len())
        .map(|i| if flat(i) { 0.0 } else { RAMP + 1.0 })
        .collect();
    chamfer(&mut near_level, &mut plateau, w, h);

    // Water on the surface, and the bridge tiles over it: both are wet (their corners drop
    // to the bed), and the bridges carry decks above their banks. A bridge tile is over the
    // water if water lies beside it, or if it is the middle of a wide bridge or pier,
    // between two such tiles.
    let surface_tile = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h.min(surface_h);
    let water_at = |x: i32, y: i32| surface_tile(x, y) && tile(x, y) == Terrain::Water;
    let by_water = |x: i32, y: i32| (-1..=1).any(|dy| (-1..=1).any(|dx| water_at(x + dx, y + dy)));
    let bridge_at = |x: i32, y: i32| surface_tile(x, y) && tile(x, y) == Terrain::Bridge;
    let beside = |x: i32, y: i32| bridge_at(x, y) && by_water(x, y);
    let mut over: Vec<bool> = (0..tiles.len())
        .map(|i| {
            let (x, y) = ((i as i32) % w, (i as i32) / w);
            beside(x, y)
                || (bridge_at(x, y)
                    && ((beside(x - 1, y) && beside(x + 1, y))
                        || (beside(x, y - 1) && beside(x, y + 1))))
        })
        .collect();
    // So is a patch of bridge ringed by deck, not joined to any land (the inside of a
    // pier's broad end).
    let mut seen = vec![false; tiles.len()];
    for start in 0..tiles.len() {
        let (x, y) = ((start as i32) % w, (start as i32) / w);
        if seen[start] || over[start] || !bridge_at(x, y) {
            continue;
        }
        seen[start] = true;
        let (mut patch, mut k, mut ashore) = (vec![start], 0, false);
        while k < patch.len() {
            let (x, y) = ((patch[k] as i32) % w, (patch[k] as i32) / w);
            k += 1;
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !surface_tile(nx, ny) {
                    continue;
                }
                let j = (ny * w + nx) as usize;
                if bridge_at(nx, ny) {
                    if !over[j] && !seen[j] {
                        seen[j] = true;
                        patch.push(j);
                    }
                } else {
                    ashore |= tiles[j].is_walkable();
                }
            }
        }
        if !ashore {
            for i in patch {
                over[i] = true;
            }
        }
    }
    let over_at = |x: i32, y: i32| surface_tile(x, y) && over[(y * w + x) as usize];
    let wet: Vec<bool> = (0..tiles.len())
        .map(|i| {
            let (x, y) = ((i as i32) % w, (i as i32) / w);
            water_at(x, y) || over[i]
        })
        .collect();
    // The level of the water over each tile at or beside it: its banks' level less the sink.
    // The middle of a wide bridge takes the water's level from two tiles away.
    let water_level = |x: i32, y: i32| -> Option<f32> {
        if !surface_tile(x, y) {
            return None;
        }
        let reach = |r: i32| {
            let mut level = None::<f32>;
            for dy in -r..=r {
                for dx in -r..=r {
                    if water_at(x + dx, y + dy) {
                        let l = plateau[((y + dy) * w + x + dx) as usize] - WATER_SINK;
                        level = Some(level.map_or(l, |m| m.max(l)));
                    }
                }
            }
            level
        };
        reach(1).or_else(|| if over_at(x, y) { reach(2) } else { None })
    };
    let land = |x: i32, y: i32| surface_tile(x, y) && !over_at(x, y) && tile(x, y).is_walkable();
    let decks = bridge_decks(w, h, over_at, land, |x, y| plateau[(y * w + x) as usize]);
    let deck = |x: i32, y: i32| decks.get(&(x, y)).copied();
    // How many of the (up to 4) tiles at a corner are wet, scaled to 4 at the map's rim.
    let wet_share = |cx: i32, cy: i32| -> usize {
        let (mut n, mut n_wet) = (0, 0);
        for i in corner_tiles(cx, cy) {
            n += 1;
            n_wet += wet[i] as usize;
        }
        if n == 0 {
            0
        } else {
            ((n_wet * 4 + n / 2) / n).min(4)
        }
    };
    // A wet tile none of whose corners is shared with more wet ground: a lone pool.
    let pool = |i: usize| {
        let (x, y) = ((i as i32) % w, (i as i32) / w);
        [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)]
            .into_iter()
            .all(|(cx, cy)| wet_share(cx, cy) <= 1)
    };
    // How far a corner drops into the water: by its share of wet tiles (deeper for a lone
    // pool), except where a bridge meets dry land, which stays up to carry the deck's end.
    let bank_drop = |cx: i32, cy: i32| -> f32 {
        let (mut bridge, mut dry, mut lone) = (false, false, false);
        for i in corner_tiles(cx, cy) {
            if wet[i] {
                bridge |= tiles[i] == Terrain::Bridge;
                lone |= pool(i);
            } else {
                dry = true;
            }
        }
        if bridge && dry {
            return 0.0;
        }
        let d = BANK_DROP[wet_share(cx, cy)];
        if lone { d.max(POOL_DROP) } else { d }
    };

    // How much hill each tile carries, averaged over the open ground within `ROLL_R` tiles,
    // so the hills settle gradually where sand or marsh meets grass instead of in a step.
    let mut roll_sat = vec![[0.0f64; 2]; ((w + 1) * (h + 1)) as usize];
    for y in 0..h {
        let mut row = [0.0f64; 2];
        for x in 0..w {
            let i = (y * w + x) as usize;
            if !flat(i) {
                row[0] += roll(tiles[i]) as f64;
                row[1] += 1.0;
            }
            let above = roll_sat[(y * (w + 1) + x + 1) as usize];
            roll_sat[((y + 1) * (w + 1) + x + 1) as usize] = [above[0] + row[0], above[1] + row[1]];
        }
    }
    let rolled: Vec<f32> = (0..tiles.len())
        .map(|i| {
            let (x, y) = ((i as i32) % w, (i as i32) / w);
            if flat(i) {
                return 0.0;
            }
            let (x0, y0) = ((x - ROLL_R).max(0), (y - ROLL_R).max(0));
            let (x1, y1) = ((x + ROLL_R + 1).min(w), (y + ROLL_R + 1).min(h));
            let s = |x: i32, y: i32| roll_sat[(y * (w + 1) + x) as usize];
            let (a, b, c, d) = (s(x1, y1), s(x0, y1), s(x1, y0), s(x0, y0));
            let sum = a[0] - b[0] - c[0] + d[0];
            let n = a[1] - b[1] - c[1] + d[1];
            (sum / n.max(1.0)) as f32
        })
        .collect();

    let ground = Heightfield::from_fn(w, h, |cx, cy| {
        if cy >= surface_h {
            return 0.0;
        }
        // The four tiles that meet at this corner (off-map ones are skipped).
        let (mut near, mut base, mut carry, mut n) = (f32::MAX, f32::MAX, 0.0, 0.0);
        for i in corner_tiles(cx, cy) {
            if near_level[i] < near || (near_level[i] == near && plateau[i] < base) {
                near = near_level[i];
                base = plateau[i];
            }
            carry += rolled[i];
            n += 1.0;
        }
        if n == 0.0 {
            return 0.0;
        }
        if near <= 0.0 {
            return base;
        }
        let lift: f32 = peaks.iter().map(|p| p.lift(cx, cy)).sum();
        let soft = HILL * (carry / n) * hills(cx, cy) + foot(cx, cy) + lift;
        let rock = mount[(cy * cw + cx) as usize];
        base + ramp(near, RAMP) * (soft - base) + ramp(near, MOUNT_RAMP) * rock
    });
    let surface = |x: i32, y: i32| {
        if surface_tile(x, y) {
            tile(x, y)
        } else {
            Terrain::Rock
        }
    };
    // Rows with ditch in them, so the corners far from it skip the ditch's shaping.
    let ditch_row: Vec<bool> = (0..h)
        .map(|y| (0..w).any(|x| tile(x, y) == Terrain::BlightDitch))
        .collect();
    let near_ditch = |cy: i32| (cy - 7..=cy + 7).any(|y| y >= 0 && y < h && ditch_row[y as usize]);
    Heightfield::from_fn(w, h, |cx, cy| {
        // A building's corners stay at its level: no bank or trench cuts under its walls.
        if corner_tiles(cx, cy).any(built) {
            return ground.corner(cx, cy);
        }
        let (keep, drop) = if near_ditch(cy) {
            ditch_shape(surface, cx, cy)
        } else {
            (1.0, 0.0)
        };
        ground.corner(cx, cy) * keep - drop - bank_drop(cx, cy)
    })
    .with_surfaces(water_level, deck)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 40 x 30 meadow with a pond, a house and a dungeon band below row 24.
    fn map() -> Vec<Terrain> {
        let (w, h) = (40, 30);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if (3..7).contains(&x) && (3..7).contains(&y) {
                    t[i] = Terrain::Water;
                } else if (30..34).contains(&x) && (4..8).contains(&y) {
                    t[i] = Terrain::WoodFloor;
                } else if y >= 24 {
                    t[i] = Terrain::CaveFloor;
                }
            }
        }
        t
    }

    #[test]
    fn heights_are_deterministic() {
        let tiles = map();
        let a = build_sized(&tiles, 40, 30, 24);
        let b = build_sized(&tiles, 40, 30, 24);
        assert_eq!(a, b);
    }

    /// The spread (highest less lowest) of the corners of tiles `x0..x1` x `y0..y1`.
    fn spread(f: &Heightfield, (x0, x1): (i32, i32), (y0, y1): (i32, i32)) -> f32 {
        let cs: Vec<f32> = (y0..=y1)
            .flat_map(|cy| (x0..=x1).map(move |cx| (cx, cy)))
            .map(|(cx, cy)| f.corner(cx, cy))
            .collect();
        cs.iter().fold(f32::MIN, |a, &b| a.max(b)) - cs.iter().fold(f32::MAX, |a, &b| a.min(b))
    }

    #[test]
    fn a_building_on_a_hillside_stands_level_and_the_hill_settles_to_it() {
        // An 80 x 60 meadow, and a house built straight onto its grass.
        let (w, h) = (80, 60);
        let tiles = vec![Terrain::Grass; (w * h) as usize];
        let house = Building::new(
            crate::types::TilePos::new(40, 30),
            crate::types::TilePos::new(46, 35),
            crate::roofs::RoofStyle::Gable,
            Vec::new(),
        );
        let bare = build_sized(&tiles, w, h, h + 1);
        assert!(
            spread(&bare, (40, 47), (30, 36)) > 0.1,
            "the meadow is a slope"
        );
        let built = footprints(&tiles, w, h, std::slice::from_ref(&house));
        let f = build_shaped(&tiles, w, h, h + 1, &[], &built);
        assert_eq!(spread(&f, (40, 47), (30, 36)), 0.0, "the house is level");
        // The hill settles to it at a walking grade, and further off it is untouched.
        for y in 0..h {
            for x in 0..w {
                let c = f.tile_corners(x, y);
                for k in 0..4 {
                    assert!((c[k] - c[(k + 1) % 4]).abs() < 0.8, "step at {x},{y}");
                }
            }
        }
        assert_eq!(f.corner(5, 5), bare.corner(5, 5));
    }

    #[test]
    fn a_building_on_the_shore_keeps_its_corners_on_the_bank() {
        // A river down the west side, and a house on its east bank.
        let (w, h) = (30, 20);
        let mut tiles = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                if x < 8 {
                    tiles[(y * w + x) as usize] = Terrain::Water;
                } else if (8..14).contains(&x) && (6..12).contains(&y) {
                    tiles[(y * w + x) as usize] = Terrain::WoodFloor;
                }
            }
        }
        let house = Building::new(
            crate::types::TilePos::new(8, 6),
            crate::types::TilePos::new(13, 11),
            crate::roofs::RoofStyle::Gable,
            Vec::new(),
        );
        let bare = build_sized(&tiles, w, h, h + 1);
        assert!(bare.corner(8, 8) < -0.3, "the bank dips under a bare floor");
        let built = footprints(&tiles, w, h, std::slice::from_ref(&house));
        let f = build_shaped(&tiles, w, h, h + 1, &[], &built);
        assert_eq!(spread(&f, (8, 14), (6, 12)), 0.0, "the house is level");
        // The water beside it still lies below its level, over a sunken bed.
        assert_eq!(f.water_level(7, 8), Some(-WATER_SINK));
        assert!(f.corner(7, 8) < -WATER_SINK);
        assert_eq!(f.corner(3, 3), bare.corner(3, 3));
    }

    #[test]
    fn water_and_floors_are_level_and_open_land_rolls() {
        let tiles = map();
        let f = build_sized(&tiles, 40, 30, 24);
        for (x, y) in [(3, 3), (7, 7), (30, 4), (34, 8), (10, 26)] {
            assert_eq!(f.corner(x, y), 0.0, "corner {x},{y} is level");
        }
        // The pond's bed lies under its water, which lies below the banks.
        assert_eq!(f.corner(5, 5), -BANK_DROP[4]);
        assert_eq!(f.water_level(4, 4), Some(-WATER_SINK));
        assert_eq!(f.water_level(2, 2), Some(-WATER_SINK), "over the bank");
        assert_eq!(f.water_level(10, 10), None);
        // A lone water tile still holds water: its corners sink below the level.
        let mut tiles = tiles;
        tiles[15 * 40 + 36] = Terrain::Water;
        let f = build_sized(&tiles, 40, 30, 24);
        let c = f.tile_corners(36, 15);
        assert!(c.iter().all(|&v| v < -WATER_SINK), "{c:?}");
        let mut open = Vec::new();
        for cy in 12..22 {
            for cx in 12..26 {
                let h = f.corner(cx, cy);
                assert!((0.0..=HILL).contains(&h));
                open.push(h);
            }
        }
        let (lo, hi) = open
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &h| (lo.min(h), hi.max(h)));
        assert!(hi - lo > 0.2, "open land is not flat: {lo}..{hi}");
        // The ground climbs gently: no step between neighbouring corners is a cliff.
        for cy in 0..30 {
            for cx in 0..40 {
                let d = (f.corner(cx + 1, cy) - f.corner(cx, cy)).abs();
                assert!(d < 0.6, "step of {d} at {cx},{cy}");
            }
        }
    }

    /// A 60 x 50 meadow crossed by a north-south ridge of rock (x 20..32) with a 3-wide
    /// road through a pass at y 22..25, a walled yard sunk into the rock at x 24..28,
    /// y 6..10, and a lone rock at (8, 30).
    fn ridge_map() -> (Vec<Terrain>, i32, i32) {
        let (w, h) = (60, 50);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if (20..32).contains(&x) {
                    t[i] = Terrain::Rock;
                }
                if (22..25).contains(&y) {
                    t[i] = Terrain::DirtPath;
                }
                if (24..28).contains(&x) && (6..10).contains(&y) {
                    t[i] = Terrain::StoneFloor;
                }
            }
        }
        t[(30 * w + 8) as usize] = Terrain::Rock;
        (t, w, h)
    }

    #[test]
    fn rock_rises_into_a_mountain_and_a_lone_rock_stays_flat() {
        let (tiles, w, h) = ridge_map();
        let f = build_sized(&tiles, w, h, h + 1);
        // Deep inside the ridge the peaks stand well above the meadow.
        let deep: Vec<f32> = (30..45).map(|cy| f.corner(26, cy)).collect();
        assert!(deep.iter().all(|&d| d > CRAG), "{deep:?}");
        assert!(deep.iter().any(|&d| d > CRAG + 1.0), "{deep:?}");
        assert!(f.max() <= HILL + PEAK + FOOT * PEAK);
        // The edge of the rock is a steep crag, steeper than any hill.
        let edge = (f.corner(21, 40) - f.corner(20, 40)).abs();
        assert!(edge > 0.8, "crag of {edge}");
        // A lone rock is not raised: its corners are the ground's.
        let lone = tile_is_raised(&tiles, w, 8, 30);
        assert!(!lone);
        assert!(tile_is_raised(&tiles, w, 26, 40));
    }

    fn tile_is_raised(tiles: &[Terrain], w: i32, x: i32, y: i32) -> bool {
        let h = tiles.len() as i32 / w;
        let at = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w || y >= h {
                Terrain::Rock
            } else {
                tiles[(y * w + x) as usize]
            }
        };
        in_mountain(at, x, y, h)
    }

    #[test]
    fn walkable_ground_keeps_a_walking_grade_and_the_pass_road_climbs() {
        let (tiles, w, h) = ridge_map();
        let f = build_sized(&tiles, w, h, h + 1);
        for y in 0..h {
            for x in 0..w {
                if tiles[(y * w + x) as usize] == Terrain::Rock {
                    continue;
                }
                let c = f.tile_corners(x, y);
                for k in 0..4 {
                    let d = (c[k] - c[(k + 1) % 4]).abs();
                    assert!(d < 0.6, "walkable tile {x},{y} has a step of {d}");
                }
            }
        }
        // The road through the pass rises towards the middle of the ridge and comes down
        // again on the far side.
        let road = |cx: i32| f.corner(cx, 23);
        let outside = road(4).max(road(55));
        assert!(road(26) > outside + 0.5, "pass {} vs {}", road(26), outside);
        // The rock beside the road still towers over it.
        assert!(f.corner(26, 30) > road(26) + 1.0);
    }

    #[test]
    fn level_ground_inside_a_mountain_lies_flat_on_a_shelf() {
        let (tiles, w, h) = ridge_map();
        let f = build_sized(&tiles, w, h, h + 1);
        let floor: Vec<f32> = (24..=28)
            .flat_map(|cx| (6..=10).map(move |cy| (cx, cy)))
            .map(|(cx, cy)| f.corner(cx, cy))
            .collect();
        assert!(floor.iter().all(|&v| v == floor[0]), "{floor:?}");
        assert!(
            floor[0] > 0.3,
            "the yard is lifted onto a shelf: {}",
            floor[0]
        );
    }

    /// A 30 x 30 meadow whose north-west half is a lake with a staircase shore (tile (x, y)
    /// is water where x + y < 30) and a river 3 wide along x 20..23 south of y 18, with a
    /// bridge across it on row 24.
    fn shore_map() -> (Vec<Terrain>, i32, i32) {
        let (w, h) = (30, 30);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if x + y < 30 || ((20..23).contains(&x) && y >= 18) {
                    t[i] = Terrain::Water;
                }
                if y == 24 && (20..23).contains(&x) {
                    t[i] = Terrain::Bridge;
                }
            }
        }
        (t, w, h)
    }

    #[test]
    fn a_diagonal_shore_meets_the_water_in_a_straight_line() {
        let (tiles, w, h) = shore_map();
        let f = build_sized(&tiles, w, h, h + 1);
        let level = -WATER_SINK;
        // Where the ground crosses the water's level along each tile edge, away from the
        // map's rim and the river.
        let mut line = Vec::new();
        for cy in 8..17 {
            for cx in 8..19 {
                for (nx, ny) in [(cx + 1, cy), (cx, cy + 1)] {
                    let (a, b) = (f.corner(cx, cy), f.corner(nx, ny));
                    if (a < level) != (b < level) {
                        let t = (level - a) / (b - a);
                        let x = cx as f32 + t * (nx - cx) as f32;
                        let z = cy as f32 + t * (ny - cy) as f32;
                        line.push(x + z);
                    }
                }
            }
        }
        assert!(line.len() >= 8, "{line:?}");
        // Every crossing lies on one line x + z = c: a straight diagonal, not a staircase.
        let c = line[0];
        assert!(line.iter().all(|&v| (v - c).abs() < 1e-4), "{line:?}");
        assert!(
            (29.0..31.0).contains(&c),
            "the shore follows the tiles: {c}"
        );
        // The first dry tile slopes in under the water at its corner by the lake but is
        // dry where one stands on it, and the bed lies well under the water.
        let bank = f.tile_corners(20, 10);
        assert!(
            bank[0] < level && bank[1..].iter().all(|&v| v > level),
            "{bank:?}"
        );
        assert!(f.height_at(20.5, 10.5) > level);
        assert!(f.corner(5, 5) < level - 0.3);
    }

    #[test]
    fn a_bridge_deck_stands_above_the_water_and_meets_its_banks() {
        let (tiles, w, h) = shore_map();
        let f = build_sized(&tiles, w, h, h + 1);
        for x in 20..23 {
            let d = f.deck(x, 24).unwrap_or_else(|| panic!("deck at {x}"));
            assert!(d.bridge && d.along_x, "{d:?}");
        }
        assert_eq!(f.deck(10, 24), None);
        // Its ends meet the banks flush and its middle climbs above them.
        assert_eq!(f.surface_at(20.0, 24.5), 0.0);
        assert_eq!(f.surface_at(23.0, 24.5), 0.0);
        assert!(f.surface_at(21.5, 24.5) > 0.15);
        // The river under it is below the deck, and its banks meet the deck's ends flush.
        assert_eq!(f.water_level(21, 22), Some(-WATER_SINK));
        assert_eq!(f.surface_at(21.5, 22.5), -WATER_SINK);
        for cy in [24, 25] {
            assert_eq!(f.corner(20, cy), 0.0);
            assert_eq!(f.corner(23, cy), 0.0);
        }
        // The bank tiles beside the river stay above the water.
        for y in 18..30 {
            for x in [19, 23] {
                let c = f.tile_corners(x, y);
                assert!(c.iter().all(|&v| v >= -BANK_DROP[2]), "{x},{y}: {c:?}");
            }
        }
    }

    /// A 40 x 30 meadow with a river 8 wide on x 10..18, crossed by a bridge 2 wide on rows
    /// 10 and 11, and a lake south of row 15 east of x 24, with a pier 3 wide on x 30..33
    /// reaching from its north shore down to row 24.
    fn bridge_map() -> (Vec<Terrain>, i32, i32) {
        let (w, h) = (40, 30);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if (10..18).contains(&x) || (x >= 24 && y >= 15) {
                    t[i] = Terrain::Water;
                }
                if ((10..18).contains(&x) && (10..12).contains(&y))
                    || ((30..33).contains(&x) && (15..25).contains(&y))
                {
                    t[i] = Terrain::Bridge;
                }
            }
        }
        (t, w, h)
    }

    #[test]
    fn a_bridge_climbs_on_ramps_to_a_raised_span_and_a_pier_lies_low() {
        let (tiles, w, h) = bridge_map();
        let f = build_sized(&tiles, w, h, h + 1);
        let water = -WATER_SINK;
        // The bridge: every tile a deck, spanning east-west.
        for y in 10..12 {
            for x in 10..18 {
                let d = f.deck(x, y).unwrap_or_else(|| panic!("deck at {x},{y}"));
                assert!(d.bridge && d.along_x, "{x},{y}: {d:?}");
            }
        }
        // Along it: flush with each bank, up a ramp of `BRIDGE_RAMP` tiles, level across the
        // middle at `BRIDGE_RISE`, and never a step too steep to walk.
        for z in [10.5, 11.5] {
            let line: Vec<f32> = (0..=16)
                .map(|k| f.surface_at(10.0 + k as f32 * 0.5, z))
                .collect();
            assert_eq!(line[0], 0.0, "{line:?}");
            assert_eq!(line[16], 0.0, "{line:?}");
            assert!(
                (f.surface_at(14.0, z) - BRIDGE_RISE).abs() < 1e-5,
                "{line:?}"
            );
            assert!(
                (f.surface_at(12.0, z) - BRIDGE_RISE).abs() < 1e-5,
                "{line:?}"
            );
            for k in 0..8 {
                assert!(
                    line[k + 1] >= line[k] && line[16 - k - 1] >= line[16 - k],
                    "{line:?}"
                );
            }
            assert!(
                line.windows(2).all(|p| (p[1] - p[0]).abs() <= 0.11),
                "{line:?}"
            );
            // High over the water, which still runs under it.
            assert!(line[2..15].iter().all(|&v| v > water + 0.3), "{line:?}");
        }
        assert_eq!(f.water_level(14, 10), Some(water));
        // Its ends sit on the banks' ground.
        assert_eq!(f.corner(10, 10), 0.0);
        assert_eq!(f.corner(18, 12), 0.0);

        // The pier: low and level on its posts, running north-south from its shore, its
        // middle column a deck over the water too.
        for y in 15..25 {
            for x in 30..33 {
                let d = f.deck(x, y).unwrap_or_else(|| panic!("pier at {x},{y}"));
                assert!(!d.bridge && !d.along_x, "{x},{y}: {d:?}");
            }
        }
        assert_eq!(f.surface_at(31.5, 15.0), 0.0);
        assert!((f.surface_at(31.5, 20.5) - PIER_RISE).abs() < 1e-5);
        assert!((f.surface_at(31.5, 24.9) - PIER_RISE).abs() < 1e-5);
        assert_eq!(f.water_level(31, 20), Some(water));
        assert!(f.corner(31, 20) < water, "the bed lies under the pier");
    }

    /// The height of Frostpeak, the one lone peak on the map.
    const FROSTPEAK: f32 = 5.5;

    #[test]
    fn a_lone_peak_rises_in_a_dome_that_can_be_walked_up() {
        let (w, h) = (60, 60);
        let tiles = vec![Terrain::Grass; (w * h) as usize];
        let peak = Peak {
            x: 30.5,
            y: 30.5,
            rx: 15.0,
            ry: 14.0,
            height: 5.5,
        };
        let flat = build_sized(&tiles, w, h, h + 1);
        let f = build_shaped(&tiles, w, h, h + 1, &[peak], &[]);
        let rise = |x: i32, y: i32| f.corner(x, y) - flat.corner(x, y);
        // Full height in the middle, nothing beyond the rim, and it falls all the way.
        assert!((rise(30, 30) - 5.5).abs() < 0.2, "{}", rise(30, 30));
        for (x, y) in [(30, 10), (30, 50), (8, 30), (52, 30), (5, 5)] {
            assert_eq!(rise(x, y), 0.0, "{x},{y} lies beyond the rim");
        }
        let mut last = f32::MAX;
        for d in 0..18 {
            let r = rise(30 + d, 30);
            assert!(r <= last + 1e-4, "falls steadily outwards at {d}");
            last = r;
        }
        // A walker can climb it from any side: no step steeper than the walking grade.
        for y in 0..h {
            for x in 0..w {
                let c = f.corner(x, y);
                assert!((f.corner(x + 1, y) - c).abs() < 0.8, "{x},{y}");
                assert!((f.corner(x, y + 1) - c).abs() < 0.8, "{x},{y}");
            }
        }
    }

    #[test]
    fn frostpeak_is_a_snowy_summit_with_crags_and_grass_below() {
        let world = crate::world::World::new();
        let summit = crate::types::TilePos::new(678, 401);
        let ground = |x: i32, y: i32| world.height_at(x as f32 + 0.5, y as f32 + 0.5);
        let terrain = |x: i32, y: i32| world.get_terrain(crate::types::TilePos::new(x, y));
        // No house on the top any more; an altar in a ring of standing stones.
        for y in summit.y - 12..=summit.y + 12 {
            for x in summit.x - 12..=summit.x + 12 {
                assert!(
                    !matches!(terrain(x, y), Terrain::HouseWall | Terrain::WoodFloor),
                    "{x},{y}"
                );
            }
        }
        assert_eq!(
            world.object_at(summit).map(|o| o.kind),
            Some(crate::world::ObjectKind::Altar)
        );
        // The summit stands well above the land round it, under snow.
        let top = ground(summit.x, summit.y);
        assert!(top > 4.5, "summit at {top}");
        assert_eq!(terrain(summit.x + 1, summit.y + 1), Terrain::Snow);
        // Walking down the path, the ground falls; the foot is grass, not snow.
        assert!(ground(676, 410) < top - 1.5);
        let (mut snow, mut grass) = (0, 0);
        for (x, y) in [(678, 384), (660, 401), (698, 401), (678, 420), (664, 389)] {
            snow += (terrain(x, y) == Terrain::Snow) as i32;
            grass += (terrain(x, y) == Terrain::Grass) as i32;
        }
        assert_eq!(snow, 0);
        assert!(grass >= 3);
        // Grey crags stand on its flanks, below the snowy top.
        let crags = (summit.y - 13..=summit.y + 13)
            .flat_map(|y| (summit.x - 15..=summit.x + 15).map(move |x| (x, y)))
            .filter(|&(x, y)| in_mountain(&terrain, x, y, SURFACE_H))
            .count();
        assert!(crags > 30, "{crags} crag tiles");
    }

    /// A 60 x 20 meadow cut by a ditch along row 8, with a road crossing it at x 30..32.
    fn ditch_map() -> (Vec<Terrain>, i32, i32) {
        let (w, h) = (60, 20);
        let mut t = vec![Terrain::Grass; (w * h) as usize];
        for x in 5..55 {
            t[(8 * w + x) as usize] = Terrain::BlightDitch;
        }
        for y in 0..h {
            if y != 8 {
                for x in 30..32 {
                    t[(y * w + x) as usize] = Terrain::DirtPath;
                }
            }
        }
        (t, w, h)
    }

    #[test]
    fn the_ditch_is_a_trench_with_a_level_causeway_where_the_road_crosses() {
        let (tiles, w, h) = ditch_map();
        let f = build_sized(&tiles, w, h, h + 1);
        let terrain = |x: i32, y: i32| tiles[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
        let (lo, hi) = DITCH_DEPTH;
        let mut floor = Vec::new();
        for x in 5..55 {
            let c = f.tile_corners(x, 8);
            if (30..32).contains(&x) {
                assert!(ditch_crossing(terrain, x, 8));
                assert_eq!(c, [0.0; 4], "the causeway at {x} is level");
            } else if !(29..=32).contains(&x) {
                assert!(!ditch_crossing(terrain, x, 8) && in_ditch(terrain, x, 8));
                for v in c {
                    assert!(v <= -lo + 1e-4 && v >= -hi - 1e-4, "floor at {x}: {c:?}");
                }
                floor.push(c[0]);
            }
        }
        // The floor wanders in depth instead of running ruler-flat.
        let (a, b) = floor
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(b - a > 0.05, "floor {a}..{b}");
        // The trench's walls are the tiles either side; the ground beyond is untouched.
        assert!(in_ditch(terrain, 10, 7) && in_ditch(terrain, 10, 9));
        assert!(!in_ditch(terrain, 10, 10) && !in_ditch(terrain, 31, 7));
        // On the north side the wall reaches out a second tile in stretches, so the
        // trench's edge wanders.
        let wide = (5..55).filter(|&x| in_ditch(terrain, x, 6)).count();
        assert!(
            (5..=35).contains(&wide),
            "{wide} of 50 columns have a wide wall"
        );
        assert!((0..60).all(|x| !in_ditch(terrain, x, 5)));
        // Every tile, trench and causeway included, can still be walked: no step is a cliff.
        for y in 0..h {
            for x in 0..w {
                let c = f.tile_corners(x, y);
                for k in 0..4 {
                    let d = (c[k] - c[(k + 1) % 4]).abs();
                    assert!(d < 0.8, "tile {x},{y} has a step of {d}");
                }
            }
        }
    }

    #[test]
    fn the_real_world_has_hills_mountains_and_flat_water() {
        let world = crate::world::World::new();
        let f = &world.heights;
        assert!(f.max() > CRAG + 1.0 && f.max() <= HILL + PEAK + FOOT * PEAK + FROSTPEAK);
        let (mut water, mut low_water) = (0, 0);
        for y in (0..SURFACE_H).step_by(7) {
            for x in (0..MAP_WIDTH).step_by(7) {
                let pos = crate::types::TilePos::new(x, y);
                if world.get_terrain(pos) == Terrain::Water {
                    water += 1;
                    // The water is flat over the tile and covers at least part of it.
                    let level = f.water_level(x, y).expect("water has a level");
                    let c = f.tile_corners(x, y);
                    assert!(c.iter().any(|&h| h < level), "water at {x},{y}: {c:?}");
                    low_water += (level == -WATER_SINK) as i32;
                }
            }
        }
        assert!(water > 100);
        assert!(
            low_water * 10 >= water * 9,
            "{low_water} of {water} at sea level"
        );
        // The white wolf range stands tall; the road through its pass is walkable.
        let pass = super::super::at(2851, 3492);
        let range = |dy: i32| f.height_at(pass.x as f32 + 0.5, (pass.y + dy) as f32 + 0.5);
        assert!(
            range(-40) > CRAG && range(40) > CRAG,
            "{} {}",
            range(-40),
            range(40)
        );
        // Nowhere a player can walk is a cliff.
        for y in 0..SURFACE_H {
            for x in 0..MAP_WIDTH {
                if !world
                    .get_terrain(crate::types::TilePos::new(x, y))
                    .is_walkable()
                {
                    continue;
                }
                let c = f.tile_corners(x, y);
                for k in 0..4 {
                    let d = (c[k] - c[(k + 1) % 4]).abs();
                    assert!(d < 0.8, "walkable tile {x},{y} has a step of {d}");
                }
            }
        }
        // The Blightlands ditch is a trench, filled in where the roads cross it.
        let dy = crate::world::BLIGHT_DITCH_Y;
        let terrain = |x: i32, y: i32| world.get_terrain(crate::types::TilePos::new(x, y));
        let xs = crate::world::BLIGHT_WEST..=crate::world::BLIGHT_EAST;
        let crossings = xs
            .clone()
            .filter(|&x| ditch_crossing(terrain, x, dy))
            .count();
        assert!(crossings >= 4, "{crossings} crossing tiles");
        let sunk = xs
            .clone()
            .filter(|&x| f.height_at(x as f32 + 0.5, dy as f32 + 0.5) < -DITCH_DEPTH.0 + 0.01)
            .count();
        assert!(sunk + crossings + 8 >= xs.count(), "{sunk} sunk tiles");
        // Bridges stand raised above their rivers on ramps; piers lie low off the shores.
        let (mut bridges, mut piers) = (0, 0);
        for y in 0..SURFACE_H {
            for x in 0..MAP_WIDTH {
                let Some(d) = f.deck(x, y) else { continue };
                let rise = if d.bridge { BRIDGE_RISE } else { PIER_RISE };
                assert!(
                    d.corners
                        .iter()
                        .all(|&c| (-0.01..=rise + 0.01).contains(&c)),
                    "deck at {x},{y}: {d:?}"
                );
                if let Some(level) = f.water_level(x, y) {
                    assert!(d.center() > level, "deck at {x},{y} under water");
                }
                if d.bridge && d.center() > BRIDGE_RISE - 0.01 {
                    bridges += 1;
                } else if !d.bridge {
                    piers += 1;
                }
            }
        }
        assert!(
            bridges >= 12 && piers >= 500,
            "{bridges} raised, {piers} pier"
        );
        // Every building stands level, and its walls meet the ground at every corner.
        let tol = 0.01;
        for b in world.buildings.iter() {
            let tile = |x: i32, y: i32| crate::types::TilePos::new(x, y);
            let on = |x: i32, y: i32| {
                b.covers(tile(x, y)) && !matches!(terrain(x, y), Terrain::Water | Terrain::Rock)
            };
            let mut corners = Vec::new();
            for y in b.min.y..=b.max.y {
                for x in b.min.x..=b.max.x {
                    if on(x, y) {
                        corners.extend([(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)]);
                    }
                    if !b.covers(tile(x, y)) {
                        continue;
                    }
                    let edges = world.edges_at(tile(x, y));
                    for side in crate::walls::Side::ALL {
                        if edges & side.bit() != 0 && !b.covers(side.beyond(tile(x, y))) {
                            corners.extend(match side {
                                crate::walls::Side::N => [(x, y), (x + 1, y)],
                                crate::walls::Side::E => [(x + 1, y), (x + 1, y + 1)],
                                crate::walls::Side::S => [(x, y + 1), (x + 1, y + 1)],
                                crate::walls::Side::W => [(x, y), (x, y + 1)],
                            });
                        }
                    }
                }
            }
            let Some(&(cx, cy)) = corners.first() else {
                continue;
            };
            let level = f.corner(cx, cy);
            for (cx, cy) in corners {
                let d = f.corner(cx, cy) - level;
                assert!(
                    d.abs() <= tol,
                    "building {:?}..{:?}: corner {cx},{cy} is {d:+.2} off its level",
                    b.min,
                    b.max
                );
            }
        }
        // A tile's centre is what actors and objects stand on.
        let p = (600.5, 620.5);
        assert_eq!(world.height_at(p.0, p.1), f.height_at(p.0, p.1));
    }
}
