//! Moves the whole-tile walls (`Terrain::HouseWall`, `CastleWall`, `Fence`) that older
//! builders lay (legacy towns, town walls, round towers, inner walls, rings) onto tile
//! edges, as `Builder::building` does: each thin wall tile becomes floor (or ground) on
//! the side it belongs to, and a wall stands on its edge toward the other side. Buildings
//! get their border tiles back; nothing that was shut off is opened.
//! https://oldschool.runescape.wiki/w/Pathfinding
//!
//! Runs once, at the end of world generation (after `roofs::tile_houses` has found the
//! tile-walled houses, so they keep their roofs). Left as tile walls: thick masonry (any
//! wall tile in a 2x2 block of walls, rock or cave wall, such as tower corners and the
//! rooms of upper floors), and a castle keep's rim (`RoofStyle::Keep`, raised and
//! crenellated by `render::keeps`).
//!
//! Which side a wall tile joins: the inside of the building whose roof covers it, else the
//! smaller of the areas beside it (a house, pen or walled town is smaller than the land
//! outside). A doorway (a short gap in a straight run of wall) keeps the two sides apart
//! while the areas are measured. Where both sides are the same area (a free-standing
//! wall, or a ring with a wide breach), the wall goes on the side away from the middle
//! of the wall it is part of.

use super::Builder;
use crate::roofs::RoofStyle;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map, tile_index};
use crate::walls::{Material, Side};
use crate::world::Terrain;

/// The widest doorway, in tiles, that keeps a room apart from what it opens onto.
const DOORWAY: i32 = 5;
const NONE: u32 = u32::MAX;

/// A tile wall that may move onto edges.
fn movable(t: Terrain) -> bool {
    matches!(t, Terrain::HouseWall | Terrain::CastleWall | Terrain::Fence)
}

/// Terrain that stands solid (walls, rock).
fn solid(t: Terrain) -> bool {
    movable(t) || matches!(t, Terrain::CaveWall | Terrain::Rock)
}

fn material(t: Terrain) -> Material {
    match t {
        Terrain::HouseWall => Material::Timber,
        Terrain::Fence => Material::Fence,
        _ => Material::Stone,
    }
}

const CARDINAL: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const AROUND: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (-1, -1),
    (1, -1),
    (1, 1),
    (-1, 1),
];

struct Grid<'a> {
    tiles: &'a [Terrain],
    /// Wall tiles that move onto edges.
    moving: Vec<bool>,
}

impl Grid<'_> {
    fn idx(p: TilePos) -> Option<usize> {
        in_map(p.x, p.y).then(|| tile_index(p.x, p.y))
    }
    fn moving(&self, p: TilePos) -> bool {
        Self::idx(p).is_some_and(|i| self.moving[i])
    }
    /// Not a wall of any kind (open ground, floor, water...).
    fn open(&self, p: TilePos) -> bool {
        Self::idx(p).is_some_and(|i| !solid(self.tiles[i]))
    }
}

/// Is the open tile `p` in a doorway: a short gap in a straight run of moving wall along
/// `(dx, dy)`, open on both sides across the run?
fn doorway(g: &Grid, p: TilePos, (dx, dy): (i32, i32)) -> bool {
    let at = |k: i32| TilePos::new(p.x + dx * k, p.y + dy * k);
    let across = |q: TilePos| {
        [(dy, dx), (-dy, -dx)]
            .iter()
            .filter(|&&(ax, ay)| g.open(TilePos::new(q.x + ax, q.y + ay)))
            .count()
    };
    if across(p) < 2 {
        return false;
    }
    // The nearest wall each way, with only open tiles between.
    let reach = |sign: i32| {
        (1..=DOORWAY)
            .find_map(|k| {
                let q = at(sign * k);
                if g.moving(q) {
                    Some(Some(k))
                } else if !g.open(q) {
                    Some(None)
                } else {
                    None
                }
            })
            .flatten()
    };
    let (Some(a), Some(b)) = (reach(-1), reach(1)) else {
        return false;
    };
    if a + b - 1 > DOORWAY {
        return false;
    }
    // Both jambs are pieces of a run along the axis (not the middle of a wall across it),
    // and the run carries on past at least one of them.
    across(at(-a)) >= 1 && across(at(b)) >= 1 && (g.moving(at(-a - 1)) || g.moving(at(b + 1)))
}

pub(super) fn convert(b: &mut Builder) {
    let n = (MAP_WIDTH * MAP_HEIGHT) as usize;
    let pos = |i: usize| TilePos::new(i as i32 % MAP_WIDTH, i as i32 / MAP_WIDTH);
    let keeps: Vec<crate::roofs::Roof> = (b.roofs().into_iter())
        .filter(|r| r.style == RoofStyle::Keep)
        .collect();
    let houses: Vec<crate::roofs::Roof> = (b.roofs().into_iter())
        .filter(|r| r.style != RoofStyle::Keep)
        .collect();
    let solid_at =
        |tiles: &[Terrain], p: TilePos| in_map(p.x, p.y) && solid(tiles[tile_index(p.x, p.y)]);
    // Which wall tiles move: thin ones, off a keep's rim.
    let mut moving = vec![false; n];
    for (i, m) in moving.iter_mut().enumerate() {
        if !movable(b.tiles[i]) {
            continue;
        }
        let p = pos(i);
        let thick = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
            .iter()
            .any(|&(ox, oy)| {
                [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .iter()
                    .all(|&(dx, dy)| solid_at(&b.tiles, TilePos::new(p.x + ox + dx, p.y + oy + dy)))
            });
        *m = !thick && !keeps.iter().any(|k| k.on_rim(p));
    }
    let g = Grid {
        tiles: &b.tiles,
        moving,
    };
    // Doorways, near moving walls only.
    let mut gap = vec![false; n];
    for i in 0..n {
        if !g.moving[i] {
            continue;
        }
        let p = pos(i);
        for (dx, dy) in CARDINAL {
            for k in 1..=DOORWAY {
                let q = TilePos::new(p.x + dx * k, p.y + dy * k);
                if !g.open(q) {
                    break;
                }
                let j = tile_index(q.x, q.y);
                if !gap[j] && doorway(&g, q, (dx.abs(), dy.abs())) {
                    gap[j] = true;
                }
            }
        }
    }
    // The open areas, kept apart by walls and doorways, and their sizes.
    let mut label = vec![NONE; n];
    let mut size: Vec<u32> = Vec::new();
    let mut queue = Vec::new();
    for start in 0..n {
        if label[start] != NONE || gap[start] || solid(g.tiles[start]) {
            continue;
        }
        let id = size.len() as u32;
        label[start] = id;
        queue.clear();
        queue.push(start);
        let mut k = 0;
        while k < queue.len() {
            let p = pos(queue[k]);
            k += 1;
            for (dx, dy) in CARDINAL {
                let q = TilePos::new(p.x + dx, p.y + dy);
                if let Some(j) = Grid::idx(q)
                    && label[j] == NONE
                    && !gap[j]
                    && !solid(g.tiles[j])
                {
                    label[j] = id;
                    queue.push(j);
                }
            }
        }
        size.push(queue.len() as u32);
    }
    // Each run of moving wall (8-connected, one material) and its middle.
    let mut comp = vec![NONE; n];
    let mut middle: Vec<(f32, f32)> = Vec::new();
    for start in 0..n {
        if !g.moving[start] || comp[start] != NONE {
            continue;
        }
        let id = middle.len() as u32;
        let t = g.tiles[start];
        comp[start] = id;
        queue.clear();
        queue.push(start);
        let (mut sx, mut sy) = (0.0f64, 0.0f64);
        let mut k = 0;
        while k < queue.len() {
            let p = pos(queue[k]);
            k += 1;
            sx += p.x as f64;
            sy += p.y as f64;
            for (dx, dy) in AROUND {
                let q = TilePos::new(p.x + dx, p.y + dy);
                if let Some(j) = Grid::idx(q)
                    && g.moving[j]
                    && comp[j] == NONE
                    && g.tiles[j] == t
                {
                    comp[j] = id;
                    queue.push(j);
                }
            }
        }
        let c = queue.len() as f64;
        middle.push(((sx / c) as f32, (sy / c) as f32));
    }
    // The side each moving tile joins: an open area (`host`), and the tile it takes its
    // ground from.
    let mut host = vec![NONE; n];
    let mut ground: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        if !g.moving[i] {
            continue;
        }
        let p = pos(i);
        let open = |dx: i32, dy: i32| g.open(TilePos::new(p.x + dx, p.y + dy));
        let thin = (open(0, -1) && open(0, 1)) || (open(-1, 0) && open(1, 0));
        let around: &[(i32, i32)] = if thin { &CARDINAL } else { &AROUND };
        // Not across a wall already on an edge (a building put up against it).
        let mut options: Vec<usize> = around
            .iter()
            .map(|&(dx, dy)| TilePos::new(p.x + dx, p.y + dy))
            .filter(|&q| !crate::walls::shut(&b.walls, p, q, crate::walls::WALLS))
            .filter_map(Grid::idx)
            .filter(|&j| label[j] != NONE)
            .collect();
        let roof = (houses.iter())
            .filter(|r| r.covers(p))
            .min_by_key(|r| (r.max.x - r.min.x) * (r.max.y - r.min.y));
        if let Some(r) = roof {
            let under: Vec<usize> = (options.iter().copied())
                .filter(|&j| r.covers(pos(j)))
                .collect();
            if !under.is_empty() {
                options = under;
            }
        }
        // Prefer walkable ground over water, then the smaller area.
        if let Some(&j) = options
            .iter()
            .min_by_key(|&&j| (!g.tiles[j].is_walkable(), size[label[j] as usize]))
        {
            host[i] = label[j];
            ground.push((i, j));
        }
    }
    // A wall tile with no open area beside it joins the one its neighbour in the run joined.
    for _ in 0..4 {
        let mut more = Vec::new();
        for i in 0..n {
            if !g.moving[i] || host[i] != NONE {
                continue;
            }
            let p = pos(i);
            if let Some(j) = CARDINAL
                .iter()
                .filter_map(|&(dx, dy)| Grid::idx(TilePos::new(p.x + dx, p.y + dy)))
                .find(|&j| g.moving[j] && host[j] != NONE)
            {
                more.push((i, j, host[j]));
            }
        }
        if more.is_empty() {
            break;
        }
        for (i, j, h) in more {
            host[i] = h;
            ground.push((i, j));
        }
    }
    // Walls on the edges between each moved tile and what it does not join.
    let mut walls: Vec<(TilePos, Side, Material)> = Vec::new();
    for i in 0..n {
        if !g.moving[i] || host[i] == NONE {
            continue;
        }
        let p = pos(i);
        let h = host[i];
        let mat = material(g.tiles[i]);
        let (cx, cy) = middle[comp[i] as usize];
        let mut walled = [false; 4];
        let mut same = [false; 4];
        for (s, side) in Side::ALL.into_iter().enumerate() {
            let q = side.beyond(p);
            let Some(j) = Grid::idx(q) else { continue };
            walled[s] = if g.moving[j] {
                host[j] != NONE && host[j] != h
            } else if label[j] != NONE {
                same[s] = label[j] == h;
                label[j] != h
            } else {
                false
            };
        }
        // Away from the middle of its run, along a side's step.
        let outward = |side: Side| {
            let (dx, dy) = side.delta();
            dx as f32 * (p.x as f32 - cx) + dy as f32 * (p.y as f32 - cy)
        };
        // Both sides of a thin wall in the same area: the wall goes on the outer side.
        let mut thin_axis = false;
        for (a, bb) in [(0usize, 2usize), (3, 1)] {
            let (sa, sb) = (Side::ALL[a], Side::ALL[bb]);
            if same[a] && same[bb] {
                thin_axis = true;
                if outward(sb) > outward(sa) {
                    walled[bb] = true;
                } else {
                    walled[a] = true;
                }
            } else if g.open(sa.beyond(p)) && g.open(sb.beyond(p)) {
                thin_axis = true;
            }
        }
        // A corner or junction: its open faces that look outward are walled.
        if !thin_axis {
            for (s, side) in Side::ALL.into_iter().enumerate() {
                if same[s] && outward(side) > 0.0 {
                    walled[s] = true;
                }
            }
        }
        for (s, side) in Side::ALL.into_iter().enumerate() {
            if walled[s] {
                walls.push((p, side, mat));
            }
        }
    }
    // Each moved tile takes the ground of the tile it joined.
    for (i, j) in ground {
        if !solid(b.tiles[j]) {
            b.tiles[i] = b.tiles[j];
        }
    }
    // A tile that took its ground from a moved neighbour gets that neighbour's new ground.
    for _ in 0..4 {
        let mut changed = false;
        for i in 0..n {
            if host[i] != NONE && solid(b.tiles[i]) {
                let p = pos(i);
                if let Some(t) = CARDINAL
                    .iter()
                    .filter_map(|&(dx, dy)| Grid::idx(TilePos::new(p.x + dx, p.y + dy)))
                    .find(|&j| host[j] == host[i] && !solid(b.tiles[j]))
                    .map(|j| b.tiles[j])
                {
                    b.tiles[i] = t;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    for (p, side, mat) in walls {
        b.wall_edge(p, side, mat);
    }
    // A bank counter that ran up to a wall tile runs on over the floor it left, so the
    // staff's side stays closed. https://oldschool.runescape.wiki/w/Bank_booth
    let booth = |b: &Builder, p: TilePos| {
        (b.objects.iter()).any(|o| o.pos == p && o.kind == crate::world::ObjectKind::BankBooth)
    };
    let booths: Vec<TilePos> = (b.objects.iter())
        .filter(|o| o.kind == crate::world::ObjectKind::BankBooth)
        .map(|o| o.pos)
        .collect();
    for at in booths {
        for (dx, dy) in CARDINAL {
            let end = TilePos::new(at.x + dx, at.y + dy);
            let back = TilePos::new(at.x - dx, at.y - dy);
            if Grid::idx(end).is_some_and(|i| host[i] != NONE)
                && !b.wall_between(at, end)
                && booth(b, back)
                && b.object(end, crate::world::ObjectKind::BankBooth).is_some()
            {
                // With a banker behind it (on the staff's side of the counter): behind the
                // new booth, or else behind the old end, which may have been wall before.
                let banker = crate::combat::NpcKind::Banker;
                for (px, py) in [(dy, dx), (-dy, -dx)] {
                    let staff_side = (b.spawns.iter()).any(|&(k, q)| {
                        k == banker
                            && q.chebyshev_distance(at) <= 1
                            && (q.x - at.x) * px + (q.y - at.y) * py > 0
                    });
                    if !staff_side {
                        continue;
                    }
                    let behind = TilePos::new(end.x + px, end.y + py);
                    let old_end = TilePos::new(at.x + px, at.y + py);
                    let spot = [behind, old_end].into_iter().find(|&q| {
                        b.walkable(q)
                            && !b.wall_between(end, q)
                            && !b.spawns.iter().any(|s| s.1 == q)
                    });
                    if let Some(q) = spot {
                        b.npc(banker, q);
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Areas joined by walking (closed doors open).
    fn areas(b: &Builder) -> Vec<u32> {
        let (tiles, walls) = (&b.tiles, &b.walls);
        let mut solid = vec![false; tiles.len()];
        for o in &b.objects {
            if o.kind.blocks_movement() {
                solid[tile_index(o.pos.x, o.pos.y)] = true;
            }
        }
        let open = |i: usize| tiles[i].is_walkable() && !solid[i];
        let n = tiles.len();
        let mut label = vec![NONE; n];
        let mut next = 0;
        let mut q = Vec::new();
        for s in 0..n {
            if label[s] != NONE || !open(s) {
                continue;
            }
            label[s] = next;
            q.clear();
            q.push(s);
            while let Some(i) = q.pop() {
                let p = TilePos::new(i as i32 % MAP_WIDTH, i as i32 / MAP_WIDTH);
                for side in Side::ALL {
                    let r = side.beyond(p);
                    if !in_map(r.x, r.y) {
                        continue;
                    }
                    let j = tile_index(r.x, r.y);
                    if label[j] == NONE
                        && open(j)
                        && !crate::walls::shut(walls, p, r, crate::walls::WALLS)
                    {
                        label[j] = next;
                        q.push(j);
                    }
                }
            }
            next += 1;
        }
        label
    }

    #[test]
    fn a_tile_walled_house_gets_its_border_back_and_a_fence_one_edge() {
        let t = TilePos::new;
        let mut b = Builder::new();
        for y in 0..40 {
            for x in 0..40 {
                b.set_raw(t(x, y), Terrain::Grass);
            }
        }
        // A house from (5, 5) to (12, 10) with a doorway in the south wall, and a
        // free-standing fence along y = 20.
        for x in 5..=12 {
            for y in 6..=9 {
                b.set_raw(t(x, y), Terrain::WoodFloor);
            }
        }
        b.ring(t(5, 5), t(12, 10), Terrain::HouseWall, &|p| p == t(8, 10));
        for x in 20..=30 {
            b.set_raw(t(x, 20), Terrain::Fence);
        }
        let roofs = crate::roofs::tile_houses(&b.tiles, MAP_WIDTH, MAP_HEIGHT, &b.roofs());
        assert_eq!(roofs.len(), 1);
        for r in roofs {
            b.record(crate::buildings::Building::new(
                r.min,
                r.max,
                r.style,
                Vec::new(),
            ));
        }
        convert(&mut b);
        // Every tile of the house is floor (the doorway stays as it was); the walls stand
        // on its outer edges.
        for y in 5..=10 {
            for x in (5..=12).filter(|&x| (x, y) != (8, 10)) {
                assert_eq!(b.get(t(x, y)), Some(Terrain::WoodFloor), "{x},{y}");
            }
        }
        assert!(b.wall_between(t(5, 5), t(5, 4)) && b.wall_between(t(5, 5), t(4, 5)));
        assert!(b.wall_between(t(9, 10), t(9, 11)) && !b.wall_between(t(8, 10), t(8, 11)));
        assert!(!b.wall_between(t(6, 6), t(5, 6)) && !b.wall_between(t(8, 10), t(9, 10)));
        // The fence is ground now, with one fence along one side of it.
        assert_eq!(b.get(t(25, 20)), Some(Terrain::Grass));
        let (n, s) = (
            b.wall_between(t(25, 20), t(25, 19)),
            b.wall_between(t(25, 20), t(25, 21)),
        );
        assert!(n != s, "fence walls north {n}, south {s}");
        assert!(!b.wall_between(t(25, 20), t(26, 20)));
    }

    /// Moving every wall in the world onto edges joins no two places that were apart.
    #[test]
    fn moving_walls_onto_edges_opens_no_new_way_through() {
        let mut b = super::super::built_up();
        b.settle();
        let before = areas(&b);
        let walls_before = b.tiles.iter().filter(|&&t| movable(t)).count();
        convert(&mut b);
        let walls_after = b.tiles.iter().filter(|&&t| movable(t)).count();
        assert!(
            walls_after * 10 < walls_before,
            "only {walls_before} -> {walls_after} tile walls moved onto edges"
        );
        let after = areas(&b);
        // Each walking area after, and the areas before that it took in (with a tile of
        // each). An empty pocket walled in by accident (inside a tower a hall was built
        // over) doesn't count: only areas with someone or something in them.
        let mut sizes: std::collections::HashMap<u32, usize> = Default::default();
        for &a in &before {
            if a != NONE {
                *sizes.entry(a).or_default() += 1;
            }
        }
        let mut busy = vec![false; before.len()];
        let things = (b.objects.iter().map(|o| o.pos))
            .chain(b.spawns.iter().map(|s| s.1))
            .chain(b.item_spawns.iter().map(|s| s.pos));
        for q in things {
            for (dx, dy) in AROUND.iter().chain(&[(0, 0)]) {
                if in_map(q.x + dx, q.y + dy) {
                    let i = tile_index(q.x + dx, q.y + dy);
                    if before[i] != NONE {
                        busy[before[i] as usize] = true;
                    }
                }
            }
        }
        let mut took: std::collections::HashMap<u32, Vec<(u32, usize)>> = Default::default();
        for i in 0..before.len() {
            if before[i] == NONE || !busy[before[i] as usize] {
                continue;
            }
            let list = took.entry(after[i]).or_default();
            if !list.iter().any(|&(a, _)| a == before[i]) {
                list.push((before[i], i));
            }
        }
        let p = |k: usize| TilePos::new(k as i32 % MAP_WIDTH, k as i32 / MAP_WIDTH);
        let mut bad: Vec<String> = took
            .values()
            .filter(|l| l.len() > 1)
            .map(|l| {
                l.iter()
                    .map(|&(a, i)| format!("{:?} ({} tiles)", p(i), sizes[&a]))
                    .collect::<Vec<_>>()
                    .join(" + ")
            })
            .collect();
        bad.sort();
        assert!(
            bad.is_empty(),
            "{} new ways through:\n{}",
            bad.len(),
            bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
