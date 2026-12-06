//! World inspector (creative mode, headless). See `CREATIVE.md`.
//!
//! `DRIFTMOOR_INSPECT="x,y,w,h" DRIFTMOOR_INSPECT_OUT=out.png cargo test inspect_rect -- --ignored --nocapture`
//! renders a zoomed crop of the generated world with objects and NPC spawns marked,
//! writes `out.txt` listing everything in the rect, and prints heuristic warnings
//! (unreachable things, dead-end rivers, doors onto walls, bridges to nowhere...).

use crate::GameState;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map, tile_index};
use crate::world::{ObjectKind, Terrain, World};
use macroquad::color::Color;
use macroquad::texture::Image;
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;

/// One heuristic finding.
pub struct Warning {
    pub kind: &'static str,
    pub pos: TilePos,
    pub msg: String,
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, p: TilePos) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
    fn parse(s: &str) -> Option<Self> {
        let v: Vec<i32> = s
            .split(',')
            .map(|t| t.trim().parse().ok())
            .collect::<Option<_>>()?;
        let [x, y, w, h] = v[..] else { return None };
        let x = x.clamp(0, MAP_WIDTH - 1);
        let y = y.clamp(0, MAP_HEIGHT - 1);
        Some(Self {
            x,
            y,
            w: w.clamp(1, MAP_WIDTH - x),
            h: h.clamp(1, MAP_HEIGHT - y),
        })
    }
}

const D4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const D8: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

fn p(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

fn is_door(k: ObjectKind) -> bool {
    matches!(
        k,
        ObjectKind::GateClosed | ObjectKind::GateOpen | ObjectKind::KeepDoor
    )
}

fn is_wall(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::HouseWall | Terrain::CastleWall | Terrain::Fence | Terrain::CaveWall
    )
}

fn is_tree(k: ObjectKind) -> bool {
    matches!(
        k,
        ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree
    )
}

/// Everything the inspector looks at, gathered once from a fresh headless game.
pub struct Snapshot {
    pub world: World,
    /// (name, spawn tile, attackable)
    pub npcs: Vec<(String, TilePos, bool)>,
    pub bots: Vec<(String, TilePos)>,
    /// (shop name, keeper tile)
    pub shops: Vec<(String, TilePos)>,
    /// Tile -> blocking object kind (for nicer messages).
    obj_at: HashMap<TilePos, ObjectKind>,
}

impl Snapshot {
    pub fn new() -> Self {
        let g = GameState::new_headless();
        let npcs = g
            .npcs
            .iter()
            .map(|n| {
                (
                    n.kind.stats().name.to_string(),
                    n.pos,
                    n.kind.stats().attackable,
                )
            })
            .collect();
        let bots = g.bots.iter().map(|b| (b.name.to_string(), b.pos)).collect();
        let shops = g
            .shops
            .iter()
            .map(|s| s.name.clone())
            .zip(g.shop_keepers.iter().copied())
            .collect();
        let obj_at = g.world.objects.iter().map(|o| (o.pos, o.kind)).collect();
        Self {
            world: g.world,
            npcs,
            bots,
            shops,
            obj_at,
        }
    }

    fn terrain(&self, q: TilePos) -> Terrain {
        self.world.get_terrain(q)
    }

    /// Walkable, treating gates and doors as open.
    fn passable(&self, q: TilePos) -> bool {
        if !in_map(q.x, q.y) || !self.terrain(q).is_walkable() {
            return false;
        }
        match self.obj_at.get(&q) {
            Some(k) => !k.blocks_movement() || is_door(*k),
            None => true,
        }
    }

    fn describe(&self, q: TilePos) -> String {
        match self.obj_at.get(&q) {
            Some(k) if k.blocks_movement() && !is_door(*k) => {
                format!("{} at {},{}", k.name(), q.x, q.y)
            }
            _ => format!("{:?} at {},{}", self.terrain(q), q.x, q.y),
        }
    }
}

/// Connected components of tiles matching `pred` (4-way, or 8-way with `diagonal`),
/// as (label per tile, tiles per label). Label 0 = not part of any component.
fn components(
    w: &World,
    diagonal: bool,
    pred: impl Fn(Terrain) -> bool,
) -> (Vec<u32>, Vec<Vec<TilePos>>) {
    let dirs: &[(i32, i32)] = if diagonal { &D8 } else { &D4 };
    let n = (MAP_WIDTH * MAP_HEIGHT) as usize;
    let mut label = vec![0u32; n];
    let mut comps: Vec<Vec<TilePos>> = vec![Vec::new()];
    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            if label[tile_index(x, y)] != 0 || !pred(w.tiles[tile_index(x, y)]) {
                continue;
            }
            let id = comps.len() as u32;
            let mut tiles = vec![p(x, y)];
            label[tile_index(x, y)] = id;
            let mut i = 0;
            while i < tiles.len() {
                let c = tiles[i];
                i += 1;
                for &(dx, dy) in dirs {
                    let q = p(c.x + dx, c.y + dy);
                    if in_map(q.x, q.y)
                        && label[tile_index(q.x, q.y)] == 0
                        && pred(w.tiles[tile_index(q.x, q.y)])
                    {
                        label[tile_index(q.x, q.y)] = id;
                        tiles.push(q);
                    }
                }
            }
            comps.push(tiles);
        }
    }
    (label, comps)
}

/// The farthest tile of a component from `from`, walking inside it (and the distance).
fn farthest(label: &[u32], id: u32, from: TilePos) -> (TilePos, u32) {
    // (8-way, matching the water components)
    let mut dist: HashMap<TilePos, u32> = HashMap::from([(from, 0)]);
    let mut q = VecDeque::from([from]);
    let mut best = (from, 0);
    while let Some(c) = q.pop_front() {
        let d = dist[&c];
        if d > best.1 {
            best = (c, d);
        }
        for (dx, dy) in D8 {
            let n = p(c.x + dx, c.y + dy);
            if in_map(n.x, n.y) && label[tile_index(n.x, n.y)] == id && !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                q.push_back(n);
            }
        }
    }
    best
}

/// All heuristic warnings for things inside `r`.
pub fn warnings(s: &Snapshot, r: Rect) -> Vec<Warning> {
    let w = &s.world;
    let mut out = Vec::new();
    let mut warn =
        |kind: &'static str, pos: TilePos, msg: String| out.push(Warning { kind, pos, msg });

    // ---------------------------------------------------------------- reachability
    let seen = crate::worldgen_tests::reach::reachable(w, w.anchor("Millbrook start"));
    let near = |q: TilePos| {
        (-1..=1).any(|dx| {
            (-1..=1).any(|dy| in_map(q.x + dx, q.y + dy) && seen[tile_index(q.x + dx, q.y + dy)])
        })
    };
    let throne = crate::keep::in_throne_room;
    for (name, q, attackable) in &s.npcs {
        if !r.contains(*q) {
            continue;
        }
        if !s.terrain(*q).is_walkable() {
            warn(
                "npc-in-wall",
                *q,
                format!("{name} spawns on {:?}", s.terrain(*q)),
            );
        } else if !(-1..=1)
            .any(|dx| (-1..=1).any(|dy| (dx, dy) != (0, 0) && s.passable(p(q.x + dx, q.y + dy))))
        {
            warn(
                "npc-boxed-in",
                *q,
                format!("{name} has no open tile around it"),
            );
        }
        let banker = name == "Banker" && crate::worldgen_tests::reach::over_counter(w, &seen, *q);
        if !throne(*q) && !near(*q) && !banker {
            let kind = match name.as_str() {
                "Shopkeeper" => "shop-unreachable",
                "Banker" => "bank-unreachable",
                _ if *attackable => "monster-unreachable",
                _ => "npc-unreachable",
            };
            warn(
                kind,
                *q,
                format!("{name} can't be reached from Millbrook (walking + transport)"),
            );
        }
    }
    for (name, q) in &s.shops {
        if r.contains(*q) && !near(*q) {
            warn(
                "shop-unreachable",
                *q,
                format!("shop '{name}': keeper can't be reached"),
            );
        }
    }
    for o in &w.objects {
        if !r.contains(o.pos) {
            continue;
        }
        if !s.terrain(o.pos).is_walkable() && o.kind != ObjectKind::FishingSpotNet {
            warn(
                "object-on-wall",
                o.pos,
                format!("{} sits on {:?}", o.kind.name(), s.terrain(o.pos)),
            );
        }
        if !throne(o.pos) && !near(o.pos) {
            let kind = if is_tree(o.kind) {
                "tree-unreachable"
            } else {
                "object-unreachable"
            };
            warn(kind, o.pos, format!("{} can't be reached", o.kind.name()));
        }
    }
    for sp in &w.item_spawns {
        if r.contains(sp.pos) && !near(sp.pos) {
            warn(
                "item-unreachable",
                sp.pos,
                format!("item spawn {:?} can't be reached", sp.stack.id),
            );
        }
    }

    // ---------------------------------------------------------------- transport
    let mut per_network: HashMap<&str, usize> = HashMap::new();
    for st in &w.stations {
        *per_network.entry(st.network).or_default() += 1;
    }
    for st in &w.stations {
        if !r.contains(st.pos) {
            continue;
        }
        if !w.is_tile_walkable(st.arrive) {
            warn(
                "station-arrival-blocked",
                st.arrive,
                format!(
                    "'{}' ({}) lands travellers on {}",
                    st.name,
                    st.network,
                    s.describe(st.arrive)
                ),
            );
        }
        if per_network[st.network] < 2 {
            warn(
                "station-lonely",
                st.pos,
                format!("'{}' is the only stop of network '{}'", st.name, st.network),
            );
        }
    }

    // ---------------------------------------------------------------- doors and gates
    for o in w
        .objects
        .iter()
        .filter(|o| is_door(o.kind) && r.contains(o.pos))
    {
        let q = o.pos;
        let ns = s.passable(p(q.x, q.y - 1)) && s.passable(p(q.x, q.y + 1));
        let ew = s.passable(p(q.x - 1, q.y)) && s.passable(p(q.x + 1, q.y));
        if !ns && !ew {
            warn(
                "gate-blocked",
                q,
                format!("{} has no open tiles on two opposite sides", o.kind.name()),
            );
        }
    }
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let q = p(x, y);
            // Only doorways you can actually stand in matter (sealed decorative
            // towers are skipped).
            if !s.passable(q) || !seen[tile_index(x, y)] {
                continue;
            }
            for (wall_a, wall_b, side_a, side_b) in [
                ((-1, 0), (1, 0), (0, -1), (0, 1)),
                ((0, -1), (0, 1), (-1, 0), (1, 0)),
            ] {
                // A doorway is a gap in a straight wall: two wall tiles on each side.
                let t = |d: (i32, i32)| s.terrain(p(x + d.0, y + d.1));
                let twice = |d: (i32, i32)| (2 * d.0, 2 * d.1);
                if !(is_wall(t(wall_a))
                    && is_wall(t(wall_b))
                    && is_wall(t(twice(wall_a)))
                    && is_wall(t(twice(wall_b))))
                {
                    continue;
                }
                let a = p(x + side_a.0, y + side_a.1);
                let b = p(x + side_b.0, y + side_b.1);
                // A doorway: open on one side, blocked on the other.
                let (oa, ob) = (s.passable(a), s.passable(b));
                if oa != ob {
                    let bad = if oa { b } else { a };
                    if !is_wall(s.terrain(bad))
                        || s.obj_at
                            .get(&bad)
                            .is_some_and(|k| k.blocks_movement() && !is_door(*k))
                    {
                        warn(
                            "door-blocked",
                            q,
                            format!("doorway opens onto {}", s.describe(bad)),
                        );
                    } else {
                        warn(
                            "door-onto-wall",
                            q,
                            format!("doorway opens onto {}", s.describe(bad)),
                        );
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- water
    let wet = |t: Terrain| matches!(t, Terrain::Water | Terrain::Bridge);
    let (wlabel, wcomps) = components(w, true, wet);
    let big: Vec<bool> = wcomps
        .iter()
        .map(|c| {
            c.len() >= 5000
                || c.iter()
                    .any(|t| t.x == 0 || t.y == 0 || t.x == MAP_WIDTH - 1 || t.y == MAP_HEIGHT - 1)
        })
        .collect();
    let mut done = vec![false; wcomps.len()];
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let id = wlabel[tile_index(x, y)] as usize;
            if id == 0 || done[id] {
                continue;
            }
            done[id] = true;
            let tiles = &wcomps[id];
            let size = tiles.len();
            if big[id] {
                continue; // the sea, or a big lake
            }
            // Pockets on a beach next to the sea or a big lake are fine.
            let coastal = || {
                tiles.iter().any(|t| {
                    (-3..=3).any(|dy| {
                        (-3..=3).any(|dx| {
                            let (qx, qy) = (t.x + dx, t.y + dy);
                            in_map(qx, qy) && {
                                let o = wlabel[tile_index(qx, qy)] as usize;
                                o != 0 && o != id && big[o]
                            }
                        })
                    })
                })
            };
            if size < 12 && !coastal() {
                warn(
                    "water-speck",
                    tiles[0],
                    format!("isolated water of {size} tiles"),
                );
                continue;
            }
            let (a, _) = farthest(&wlabel, id as u32, tiles[0]);
            let (b, diam) = farthest(&wlabel, id as u32, a);
            if diam >= 15 && size as u32 <= 8 * diam {
                warn(
                    "river-dead-end",
                    a,
                    format!(
                        "river of {size} tiles reaches neither sea nor lake: ends at {},{} and {},{}",
                        a.x, a.y, b.x, b.y
                    ),
                );
            }
        }
    }

    // ---------------------------------------------------------------- bridges
    let (blabel, bcomps) = components(w, false, |t| t == Terrain::Bridge);
    let mut done = vec![false; bcomps.len()];
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let id = blabel[tile_index(x, y)] as usize;
            if id == 0 || done[id] {
                continue;
            }
            done[id] = true;
            let tiles = &bcomps[id];
            let mut water = false;
            let mut landings: Vec<TilePos> = Vec::new();
            for t in tiles {
                for (dx, dy) in D4 {
                    let n = p(t.x + dx, t.y + dy);
                    match s.terrain(n) {
                        Terrain::Bridge => {}
                        Terrain::Water | Terrain::Lava => water = true,
                        _ if s.passable(n) => {
                            if !landings.contains(&n) {
                                landings.push(n);
                            }
                        }
                        _ => {}
                    }
                }
            }
            let at = tiles[0];
            if !water {
                warn(
                    "bridge-over-land",
                    at,
                    format!("bridge of {} tiles with no water beside it", tiles.len()),
                );
                continue;
            }
            if landings.is_empty() {
                warn(
                    "bridge-isolated",
                    at,
                    format!("bridge of {} tiles has no walkable end", tiles.len()),
                );
                continue;
            }
            // Count separate landing clusters (8-way).
            let mut cluster = vec![usize::MAX; landings.len()];
            let mut clusters = 0;
            for i in 0..landings.len() {
                if cluster[i] != usize::MAX {
                    continue;
                }
                cluster[i] = clusters;
                let mut stack = vec![i];
                while let Some(j) = stack.pop() {
                    for k in 0..landings.len() {
                        if cluster[k] == usize::MAX
                            && landings[k].chebyshev_distance(landings[j]) <= 1
                        {
                            cluster[k] = clusters;
                            stack.push(k);
                        }
                    }
                }
                clusters += 1;
            }
            // Jetties into the sea or a big lake are fine; so is anything by a ship or fishing spot.
            let into_big_water = tiles.iter().any(|t| {
                D4.iter().any(|(dx, dy)| {
                    let (qx, qy) = (t.x + dx, t.y + dy);
                    in_map(qx, qy)
                        && s.terrain(p(qx, qy)) == Terrain::Water
                        && big[wlabel[tile_index(qx, qy)] as usize]
                })
            });
            let pier = into_big_water
                || w.objects.iter().any(|o| {
                    matches!(
                        o.kind,
                        ObjectKind::Transport(_) | ObjectKind::FishingSpotNet
                    ) && tiles.iter().any(|t| t.chebyshev_distance(o.pos) <= 2)
                });
            if clusters == 1 && tiles.len() >= 3 && !pier {
                warn(
                    "bridge-dead-end",
                    at,
                    format!(
                        "bridge of {} tiles only touches land on one side (near {},{})",
                        tiles.len(),
                        landings[0].x,
                        landings[0].y
                    ),
                );
            }
        }
    }
    out
}

// -------------------------------------------------------------------- picture

/// A 3x5 pixel font for digits.
const DIGITS: [[&str; 5]; 10] = [
    ["111", "101", "101", "101", "111"],
    ["010", "110", "010", "010", "111"],
    ["111", "001", "111", "100", "111"],
    ["111", "001", "111", "001", "111"],
    ["101", "101", "111", "001", "001"],
    ["111", "100", "111", "001", "111"],
    ["111", "100", "111", "101", "111"],
    ["111", "001", "001", "001", "001"],
    ["111", "101", "111", "101", "111"],
    ["111", "101", "111", "001", "111"],
];

struct Canvas {
    img: Image,
    w: i32,
    h: i32,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Self {
            img: Image::gen_image_color(w as u16, h as u16, Color::from_rgba(24, 24, 28, 255)),
            w,
            h,
        }
    }
    /// Top-left origin (`export_png` flips, so store rows bottom-up).
    fn put(&mut self, x: i32, y: i32, c: Color) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.img.set_pixel(x as u32, (self.h - 1 - y) as u32, c);
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }
    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for xx in x..x + w {
            self.put(xx, y, c);
            self.put(xx, y + h - 1, c);
        }
        for yy in y..y + h {
            self.put(x, yy, c);
            self.put(x + w - 1, yy, c);
        }
    }
    /// Digits at 2x size.
    fn number(&mut self, x: i32, y: i32, n: i32, c: Color) {
        for (i, ch) in n.to_string().chars().enumerate() {
            let Some(d) = ch.to_digit(10) else { continue };
            for (row, bits) in DIGITS[d as usize].iter().enumerate() {
                for (col, b) in bits.chars().enumerate() {
                    if b == '1' {
                        self.rect(
                            x + i as i32 * 8 + col as i32 * 2,
                            y + row as i32 * 2,
                            2,
                            2,
                            c,
                        );
                    }
                }
            }
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn object_color(k: ObjectKind) -> Color {
    match k {
        ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => rgb(12, 52, 12),
        ObjectKind::CopperRock
        | ObjectKind::TinRock
        | ObjectKind::IronRock
        | ObjectKind::CoalRock => rgb(150, 105, 70),
        ObjectKind::EssenceRock => rgb(206, 210, 222),
        ObjectKind::Transport(_) | ObjectKind::EmberPitEntrance => rgb(0, 255, 255),
        ObjectKind::BankBooth => rgb(255, 230, 0),
        ObjectKind::GateClosed | ObjectKind::GateOpen | ObjectKind::KeepDoor => rgb(255, 130, 0),
        ObjectKind::FishingSpotNet => rgb(150, 225, 255),
        _ => rgb(255, 255, 255),
    }
}

fn npc_color(name: &str, attackable: bool) -> Color {
    match name {
        "Shopkeeper" => rgb(255, 30, 30),
        "Banker" => rgb(255, 160, 0),
        _ if attackable => rgb(255, 0, 255),
        _ => rgb(255, 160, 210),
    }
}

/// Draw the rect at `scale` pixels per tile, with markers and warning boxes.
pub fn render(s: &Snapshot, r: Rect, scale: i32, warns: &[Warning], path: &str) {
    let (ml, mt) = (40, 16);
    let mut c = Canvas::new(r.w * scale + ml, r.h * scale + mt);
    let step = if scale >= 4 {
        10
    } else if scale >= 2 {
        50
    } else {
        100
    };
    for ty in 0..r.h {
        for tx in 0..r.w {
            let (x, y) = (r.x + tx, r.y + ty);
            // Walls are drawn darker than on the world map so they stand out from snow.
            let (rr, gg, bb) = match s.terrain(p(x, y)) {
                Terrain::CastleWall => (45, 45, 60),
                Terrain::HouseWall => (175, 95, 70),
                t => t.map_rgb(),
            };
            let mut col = rgb(rr, gg, bb);
            if (x + y) % 2 == 0 && scale >= 4 {
                col = Color::new(col.r * 0.94, col.g * 0.94, col.b * 0.94, 1.0);
            }
            c.rect(ml + tx * scale, mt + ty * scale, scale, scale, col);
            // Grid lines every `step` tiles.
            if scale >= 3 {
                let dark = Color::new(col.r * 0.55, col.g * 0.55, col.b * 0.55, 1.0);
                if x % step == 0 {
                    c.rect(ml + tx * scale, mt + ty * scale, 1, scale, dark);
                }
                if y % step == 0 {
                    c.rect(ml + tx * scale, mt + ty * scale, scale, 1, dark);
                }
            }
        }
    }
    // Coordinate rulers.
    let white = rgb(230, 230, 230);
    for x in r.x..r.x + r.w {
        if x % step == 0 {
            c.number(ml + (x - r.x) * scale + 2, 2, x, white);
        }
    }
    for y in r.y..r.y + r.h {
        if y % step == 0 {
            c.number(2, mt + (y - r.y) * scale + 2, y, white);
        }
    }
    let px = |q: TilePos| (ml + (q.x - r.x) * scale, mt + (q.y - r.y) * scale);
    let inset = if scale >= 4 { 1 } else { 0 };
    for o in s.world.objects.iter().filter(|o| r.contains(o.pos)) {
        let (x, y) = px(o.pos);
        c.rect(
            x + inset,
            y + inset,
            scale - 2 * inset,
            scale - 2 * inset,
            object_color(o.kind),
        );
    }
    for sp in s.world.item_spawns.iter().filter(|sp| r.contains(sp.pos)) {
        let (x, y) = px(sp.pos);
        let d = (scale / 3).max(1);
        c.rect(
            x + scale / 2 - d / 2,
            y + scale / 2 - d / 2,
            d,
            d,
            rgb(255, 255, 255),
        );
    }
    for (name, q, attackable) in s.npcs.iter().filter(|n| r.contains(n.1)) {
        let (x, y) = px(*q);
        if scale >= 4 {
            c.rect(x, y, scale, scale, rgb(0, 0, 0));
        }
        c.rect(
            x + inset,
            y + inset,
            scale - 2 * inset,
            scale - 2 * inset,
            npc_color(name, *attackable),
        );
    }
    for l in s.world.labels.iter().filter(|l| r.contains(l.pos)) {
        let (x, y) = px(l.pos);
        let k = scale.max(3);
        c.rect(x - k, y + scale / 2, 2 * k + scale, 1, rgb(255, 255, 0));
        c.rect(x + scale / 2, y - k, 1, 2 * k + scale, rgb(255, 255, 0));
    }
    for wn in warns.iter().filter(|wn| r.contains(wn.pos)) {
        let (x, y) = px(wn.pos);
        let g = scale.max(2);
        c.outline(x - g, y - g, scale + 2 * g, scale + 2 * g, rgb(255, 0, 0));
        c.outline(
            x - g - 1,
            y - g - 1,
            scale + 2 * g + 2,
            scale + 2 * g + 2,
            rgb(255, 0, 0),
        );
    }
    c.img.export_png(path);
}

/// The text listing of everything in the rect.
pub fn listing(s: &Snapshot, r: Rect, warns: &[Warning]) -> String {
    let w = &s.world;
    let mut t = String::new();
    let _ = writeln!(
        t,
        "Driftmoor inspector: x {}..{}, y {}..{} ({}x{} tiles)",
        r.x,
        r.x + r.w - 1,
        r.y,
        r.y + r.h - 1,
        r.w,
        r.h
    );
    let _ = writeln!(
        t,
        "Picture legend: red=shopkeeper, orange=banker, magenta=monster, pink=other NPC, yellow=bank booth,"
    );
    let _ = writeln!(
        t,
        "  cyan=transport, orange square=gate/door, light blue=fishing, brown=ore, dark green=tree, white=other object,"
    );
    let _ = writeln!(
        t,
        "  small white dot=item spawn, yellow cross=map label, red box=warning."
    );
    let _ = writeln!(
        t,
        "  Terrain as on the world map, except castle walls are dark slate and house walls red-brown.\n"
    );

    let _ = writeln!(t, "== Warnings ({})", warns.len());
    for wn in warns {
        let _ = writeln!(t, "  [{}] {},{}: {}", wn.kind, wn.pos.x, wn.pos.y, wn.msg);
    }
    let _ = writeln!(t, "\n== Map labels");
    for l in w.labels.iter().filter(|l| r.contains(l.pos)) {
        let _ = writeln!(t, "  {},{}  {} ({:?})", l.pos.x, l.pos.y, l.name, l.kind);
    }
    let _ = writeln!(t, "\n== Region names");
    for n in w.region_names.iter().filter(|n| r.contains(n.pos)) {
        let _ = writeln!(
            t,
            "  {},{}  {} (reach {})",
            n.pos.x, n.pos.y, n.name, n.reach
        );
    }
    let _ = writeln!(t, "\n== Transport stations");
    for st in w.stations.iter().filter(|st| r.contains(st.pos)) {
        let kind = w
            .objects
            .iter()
            .find(|o| o.id == st.object_id)
            .map(|o| o.kind.name())
            .unwrap_or("?");
        let _ = writeln!(
            t,
            "  {},{}  {} [{}] network={} cost={} arrive={},{}",
            st.pos.x, st.pos.y, st.name, kind, st.network, st.cost, st.arrive.x, st.arrive.y
        );
    }
    let _ = writeln!(t, "\n== Shops");
    for (name, q) in s.shops.iter().filter(|(_, q)| r.contains(*q)) {
        let _ = writeln!(t, "  {},{}  {}", q.x, q.y, name);
    }
    let _ = writeln!(t, "\n== NPC spawns");
    let mut npcs: Vec<_> = s.npcs.iter().filter(|n| r.contains(n.1)).collect();
    npcs.sort_by_key(|n| (n.0.clone(), n.1.y, n.1.x));
    for (name, q, _) in npcs {
        let _ = writeln!(t, "  {},{}  {}", q.x, q.y, name);
    }
    for (name, q) in s.bots.iter().filter(|b| r.contains(b.1)) {
        let _ = writeln!(t, "  {},{}  {} (bot player, wanders)", q.x, q.y, name);
    }
    let _ = writeln!(t, "\n== Objects");
    let mut objs: Vec<_> = w.objects.iter().filter(|o| r.contains(o.pos)).collect();
    objs.sort_by_key(|o| (o.kind.name(), o.pos.y, o.pos.x));
    let mut trees: Vec<String> = Vec::new();
    for o in objs {
        if is_tree(o.kind) {
            trees.push(format!("{}@{},{}", o.kind.name(), o.pos.x, o.pos.y));
        } else {
            let _ = writeln!(t, "  {},{}  {}", o.pos.x, o.pos.y, o.kind.name());
        }
    }
    if !trees.is_empty() {
        let _ = writeln!(t, "  trees ({}): {}", trees.len(), trees.join(" "));
    }
    let _ = writeln!(t, "\n== Item spawns");
    for sp in w.item_spawns.iter().filter(|sp| r.contains(sp.pos)) {
        let _ = writeln!(
            t,
            "  {},{}  {:?} x{}",
            sp.pos.x, sp.pos.y, sp.stack.id, sp.stack.amount
        );
    }
    t
}

/// Counts by kind plus the first few examples, for the console.
pub fn summary(warns: &[Warning], examples: usize) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for wn in warns {
        match counts.iter_mut().find(|(k, _)| *k == wn.kind) {
            Some(c) => c.1 += 1,
            None => counts.push((wn.kind, 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    let mut t = format!("{} warnings:", warns.len());
    for (k, n) in &counts {
        let _ = write!(t, " {k}={n}");
    }
    t.push('\n');
    for wn in warns.iter().take(examples) {
        let _ = writeln!(t, "  [{}] {},{}: {}", wn.kind, wn.pos.x, wn.pos.y, wn.msg);
    }
    if warns.len() > examples {
        let _ = writeln!(
            t,
            "  ... ({} more in the .txt file)",
            warns.len() - examples
        );
    }
    t
}

#[test]
#[ignore = "tool: run with DRIFTMOOR_INSPECT=x,y,w,h (see CREATIVE.md)"]
fn inspect_rect() {
    let spec = std::env::var("DRIFTMOOR_INSPECT").unwrap_or_else(|_| "0,0,1400,1040".into());
    let r = Rect::parse(&spec).expect("DRIFTMOOR_INSPECT must be x,y,w,h");
    let out = std::env::var("DRIFTMOOR_INSPECT_OUT").unwrap_or_else(|_| "inspect.png".into());
    // Pixels per tile: as asked, else as big as fits in about 4000 px.
    let scale = std::env::var("DRIFTMOOR_INSPECT_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| (4000 / r.w.max(r.h)).clamp(1, 8));
    let s = Snapshot::new();
    let mut warns = warnings(&s, r);
    warns.sort_by_key(|wn| (wn.kind, wn.pos.y, wn.pos.x));
    render(&s, r, scale, &warns, &out);
    let txt = std::path::Path::new(&out).with_extension("txt");
    std::fs::write(&txt, listing(&s, r, &warns)).expect("write listing");
    println!(
        "inspector: wrote {} ({} px/tile) and {}",
        out,
        scale,
        txt.display()
    );
    print!("{}", summary(&warns, 40));
}

#[test]
fn inspector_runs_on_a_small_rect() {
    let s = Snapshot::new();
    let home = driftmoor_core::anchors::anchor("Millbrook start");
    let r = Rect {
        x: home.x - 20,
        y: home.y - 20,
        w: 40,
        h: 40,
    };
    let warns = warnings(&s, r);
    let text = listing(&s, r, &warns);
    assert!(text.contains("== NPC spawns"));
    assert!(s.npcs.iter().any(|n| r.contains(n.1)));
}
