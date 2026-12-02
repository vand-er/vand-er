//! World generation for the full continent.
//!
//! The map is built in passes by a [`Builder`]:
//! 1. `base`: oceans, coastlines, rivers, mountains, biomes, the Blightlands and the
//!    trunk roads between kingdoms.
//! 2. `legacy`: the original towns are stamped in, moved to their new places.
//! 3. One pass per kingdom (`misthalin`, `asgarnia`, ...): towns, buildings, shops,
//!    banks, NPCs, monsters, bosses, mines, dungeons and loot spawns.
//! 4. `transport`: ships, spirit trees, fairy rings, gliders and the like.
//! 5. `decor`: scattered trees and rocks on open ground.
//!
//! Positions are usually written with [`at`], which converts "atlas" coordinates
//! (east = larger x, north = larger y, roughly 1.25 atlas units per tile) into tiles.
//! Dungeons live in the band of the map below the surface (`y >= DUNGEON_Y`); each
//! kingdom has its own rectangle there ([`dungeon_area`]).

pub mod base;
pub mod legacy_stamp;
pub mod transport;
pub mod regions;

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::economy::GeneralStore;
use crate::types::{ItemId, ItemStack, MAP_HEIGHT, MAP_WIDTH, SURFACE_H, TilePos, in_map, tile_index};
use crate::world::{ObjectKind, Terrain, TransportKind, WorldObject};

/// Atlas coordinates to tiles. The atlas runs west to east 2160..3910 and south to
/// north 2690..3990; the surface of the map is 1400 x 1040 tiles.
pub const fn at(ax: i32, ay: i32) -> TilePos {
    TilePos::new((ax - 2160) * 4 / 5, (3990 - ay) * 4 / 5)
}

/// The top of the underground band.
pub const DUNGEON_Y: i32 = 1060;

/// Each kingdom's rectangle in the underground band (x0, y0, x1, y1), inclusive.
pub fn dungeon_area(kingdom: &str) -> (i32, i32, i32, i32) {
    match kingdom {
        "misthalin" => (0, 1060, 279, 1229),
        "asgarnia" => (280, 1060, 559, 1229),
        "kandarin" => (560, 1060, 839, 1229),
        "fremennik" => (840, 1060, 1119, 1229),
        "wilderness" => (1120, 1060, 1399, 1229),
        "desert" => (0, 1230, 279, 1399),
        "morytania" => (280, 1230, 559, 1399),
        "karamja" => (560, 1230, 839, 1399),
        "tirannwn" => (840, 1230, 1119, 1399),
        _ => (1120, 1230, 1399, 1399),
    }
}

/// A shop: who runs it and what it sells.
#[derive(Clone)]
pub struct ShopDef {
    pub keeper: TilePos,
    pub store: GeneralStore,
}

/// One stop of a transport network (a ship's gangplank, a spirit tree, a ladder...).
#[derive(Debug, Clone)]
pub struct Station {
    /// The object you click.
    pub object_id: usize,
    pub pos: TilePos,
    /// Where you arrive when travelling here.
    pub arrive: TilePos,
    pub name: &'static str,
    /// Stations of the same network connect to each other.
    pub network: &'static str,
    /// Coins charged to travel from this network (0 = free).
    pub cost: u32,
}

/// An item that lies on the ground and comes back after it is picked up.
#[derive(Debug, Clone)]
pub struct ItemSpawn {
    pub pos: TilePos,
    pub stack: ItemStack,
    pub respawn_ticks: u32,
    pub timer: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    City,
    Town,
    Area,
    Dungeon,
    Boss,
}

/// A name shown on the world map.
#[derive(Debug, Clone)]
pub struct MapLabel {
    pub name: &'static str,
    pub pos: TilePos,
    pub kind: LabelKind,
}

/// Everything the passes produce.
pub struct Builder {
    pub tiles: Vec<Terrain>,
    /// Tiles belonging to a moved original town: later passes leave them alone.
    pub reserved: Vec<bool>,
    /// Object id per tile (0 = none), to keep placement fast.
    occupant: Vec<usize>,
    pub objects: Vec<WorldObject>,
    next_obj: usize,
    pub spawns: Vec<(NpcKind, TilePos)>,
    pub shops: Vec<ShopDef>,
    pub stations: Vec<Station>,
    pub item_spawns: Vec<ItemSpawn>,
    pub regions: Vec<(TilePos, &'static str)>,
    pub labels: Vec<MapLabel>,
    /// Spots that must stay open (NPC spawns, arrival tiles...).
    protected: Vec<bool>,
}

/// Cheap deterministic noise.
pub fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

/// Natural ground that decoration may replace.
pub fn is_soft(t: Terrain) -> bool {
    matches!(
        t,
        Terrain::Grass | Terrain::DarkGrass | Terrain::Swamp | Terrain::Sand | Terrain::BlightAsh | Terrain::Snow
    )
}

impl Builder {
    pub fn new() -> Self {
        let n = (MAP_WIDTH * MAP_HEIGHT) as usize;
        Self {
            tiles: vec![Terrain::Water; n],
            reserved: vec![false; n],
            occupant: vec![0; n],
            objects: Vec::new(),
            next_obj: 1,
            spawns: Vec::new(),
            shops: Vec::new(),
            stations: Vec::new(),
            item_spawns: Vec::new(),
            regions: Vec::new(),
            labels: Vec::new(),
            protected: vec![false; n],
        }
    }

    // ------------------------------------------------------------------ tile access
    pub fn get(&self, p: TilePos) -> Option<Terrain> {
        in_map(p.x, p.y).then(|| self.tiles[tile_index(p.x, p.y)])
    }
    pub fn is_reserved(&self, p: TilePos) -> bool {
        in_map(p.x, p.y) && self.reserved[tile_index(p.x, p.y)]
    }
    pub fn occupied(&self, p: TilePos) -> bool {
        in_map(p.x, p.y) && self.occupant[tile_index(p.x, p.y)] != 0
    }
    pub fn walkable(&self, p: TilePos) -> bool {
        self.get(p).is_some_and(|t| t.is_walkable()) && !self.occupied(p)
    }
    fn is_protected(&self, p: TilePos) -> bool {
        in_map(p.x, p.y) && self.protected[tile_index(p.x, p.y)]
    }
    /// Keep a tile open (no walls, rocks or objects will be placed on it later).
    pub fn protect(&mut self, p: TilePos) {
        if in_map(p.x, p.y) {
            let i = tile_index(p.x, p.y);
            self.protected[i] = true;
        }
    }
    /// Set a tile unconditionally (unless it belongs to a moved original town).
    pub fn set(&mut self, p: TilePos, t: Terrain) {
        if in_map(p.x, p.y) && !self.reserved[tile_index(p.x, p.y)] {
            self.tiles[tile_index(p.x, p.y)] = t;
        }
    }
    /// Set a tile even inside a reserved area (used by the legacy stamp).
    pub fn set_raw(&mut self, p: TilePos, t: Terrain) {
        if in_map(p.x, p.y) {
            self.tiles[tile_index(p.x, p.y)] = t;
        }
    }
    pub fn reserve(&mut self, p: TilePos) {
        if in_map(p.x, p.y) {
            self.reserved[tile_index(p.x, p.y)] = true;
        }
    }
    /// Replace natural ground with another ground type.
    pub fn ground(&mut self, p: TilePos, t: Terrain) {
        if let Some(cur) = self.get(p) {
            if is_soft(cur) && !self.is_reserved(p) {
                self.set(p, t);
            }
        }
    }
    /// Place blocking terrain (walls, rock, fences) unless it would cover a road, water,
    /// an object, a protected spot or a moved original town.
    pub fn block(&mut self, p: TilePos, t: Terrain) {
        let Some(cur) = self.get(p) else { return };
        let ok = is_soft(cur) || matches!(cur, Terrain::StoneFloor | Terrain::WoodFloor | Terrain::Wheat | Terrain::CaveFloor);
        if ok && !self.occupied(p) && !self.is_protected(p) && !self.is_reserved(p) {
            self.set(p, t);
        }
    }

    // ------------------------------------------------------------------ shapes
    pub fn fill(&mut self, a: TilePos, b: TilePos, t: Terrain) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                self.set(TilePos::new(x, y), t);
            }
        }
    }
    /// Like `fill`, but only over natural ground.
    pub fn fill_ground(&mut self, a: TilePos, b: TilePos, t: Terrain) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                self.ground(TilePos::new(x, y), t);
            }
        }
    }
    /// An ellipse of terrain, set unconditionally (rx, ry are radii in tiles).
    pub fn ellipse(&mut self, c: TilePos, rx: i32, ry: i32, t: Terrain) {
        for y in c.y - ry..=c.y + ry {
            for x in c.x - rx..=c.x + rx {
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2) + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d <= 1.0 {
                    self.set(TilePos::new(x, y), t);
                }
            }
        }
    }
    /// An ellipse over natural ground only.
    pub fn ellipse_ground(&mut self, c: TilePos, rx: i32, ry: i32, t: Terrain) {
        for y in c.y - ry..=c.y + ry {
            for x in c.x - rx..=c.x + rx {
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2) + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d <= 1.0 {
                    self.ground(TilePos::new(x, y), t);
                }
            }
        }
    }
    /// A rough, noisy blob (natural-looking lakes, swamps, rocky outcrops).
    pub fn blob(&mut self, c: TilePos, rx: i32, ry: i32, t: Terrain, only_ground: bool) {
        for y in c.y - ry - 2..=c.y + ry + 2 {
            for x in c.x - rx - 2..=c.x + rx + 2 {
                let n = (hash(x, y) % 100) as f32 / 100.0;
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2) + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d + n * 0.3 < 1.0 {
                    let p = TilePos::new(x, y);
                    if only_ground {
                        self.ground(p, t);
                    } else if t.is_walkable() {
                        self.set(p, t);
                    } else {
                        self.block(p, t);
                    }
                }
            }
        }
    }
    /// Fill a polygon given in atlas coordinates (see [`at`]).
    pub fn polygon_atlas(&mut self, pts: &[(i32, i32)], t: Terrain) {
        let tiles: Vec<TilePos> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        self.polygon(&tiles, t);
    }
    /// Fill a polygon (scanline, even-odd rule).
    pub fn polygon(&mut self, pts: &[TilePos], t: Terrain) {
        if pts.len() < 3 {
            return;
        }
        let y0 = pts.iter().map(|p| p.y).min().unwrap().max(0);
        let y1 = pts.iter().map(|p| p.y).max().unwrap().min(MAP_HEIGHT - 1);
        for y in y0..=y1 {
            let fy = y as f32 + 0.5;
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                let (ay, by) = (a.y as f32, b.y as f32);
                if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                    xs.push(a.x as f32 + (fy - ay) / (by - ay) * (b.x - a.x) as f32);
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if let [xa, xb] = pair {
                    for x in xa.round() as i32..xb.round() as i32 {
                        self.set(TilePos::new(x, y), t);
                    }
                }
            }
        }
    }
    /// Walk a polyline, calling `f` for each tile of a `width`-wide brush.
    fn stroke(&mut self, pts: &[TilePos], width: i32, f: &mut dyn FnMut(&mut Self, TilePos)) {
        let r = width / 2;
        for seg in pts.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let steps = (b.x - a.x).abs().max((b.y - a.y).abs()).max(1);
            for s in 0..=steps {
                let x = a.x + (b.x - a.x) * s / steps;
                let y = a.y + (b.y - a.y) * s / steps;
                for dy in -r..=width - 1 - r {
                    for dx in -r..=width - 1 - r {
                        f(self, TilePos::new(x + dx, y + dy));
                    }
                }
            }
        }
    }
    /// A river: water along a polyline, with a gentle meander.
    pub fn river(&mut self, pts: &[TilePos], width: i32) {
        let mut wobbly = Vec::new();
        for seg in pts.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let steps = ((b.x - a.x).abs().max((b.y - a.y).abs()) / 6).max(1);
            for s in 0..steps {
                let x = a.x + (b.x - a.x) * s / steps;
                let y = a.y + (b.y - a.y) * s / steps;
                let w = (hash(x / 3, y / 3) % 3) as i32 - 1;
                wobbly.push(TilePos::new(x + w, y + w));
            }
        }
        wobbly.push(*pts.last().unwrap());
        self.stroke(&wobbly, width, &mut |b, p| {
            if !b.is_reserved(p) && !b.occupied(p) {
                b.set(p, Terrain::Water);
            }
        });
    }
    /// A road along a polyline. Crossing water makes a bridge; walls and rock stay.
    pub fn road(&mut self, pts: &[TilePos], width: i32) {
        self.stroke(pts, width, &mut |b, p| {
            if b.is_reserved(p) || b.occupied(p) {
                return;
            }
            match b.get(p) {
                Some(Terrain::Water) | Some(Terrain::Lava) => b.set(p, Terrain::Bridge),
                Some(t) if is_soft(t) || t == Terrain::Wheat || t == Terrain::Rock => b.set(p, Terrain::DirtPath),
                _ => {}
            }
        });
    }
    /// A road given in atlas coordinates.
    pub fn road_atlas(&mut self, pts: &[(i32, i32)], width: i32) {
        let tiles: Vec<TilePos> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        self.road(&tiles, width);
    }
    /// A river given in atlas coordinates.
    pub fn river_atlas(&mut self, pts: &[(i32, i32)], width: i32) {
        let tiles: Vec<TilePos> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        self.river(&tiles, width);
    }
    /// A paved street (stone) along a polyline.
    pub fn street(&mut self, pts: &[TilePos], width: i32) {
        self.stroke(pts, width, &mut |b, p| {
            if b.is_reserved(p) || b.occupied(p) {
                return;
            }
            match b.get(p) {
                Some(Terrain::Water) => b.set(p, Terrain::Bridge),
                Some(t) if is_soft(t) || t == Terrain::DirtPath || t == Terrain::Wheat => b.set(p, Terrain::StoneFloor),
                _ => {}
            }
        });
    }
    /// A mountain ridge: impassable rock along a polyline, with optional gaps
    /// (each gap is a point; a 5-tile opening is left around it).
    pub fn ridge(&mut self, pts: &[TilePos], width: i32, gaps: &[TilePos]) {
        let gaps = gaps.to_vec();
        self.stroke(pts, width, &mut |b, p| {
            if gaps.iter().any(|g| (g.x - p.x).abs() <= 2 + width / 2 && (g.y - p.y).abs() <= 2 + width / 2) {
                if let Some(t) = b.get(p) {
                    if t == Terrain::Rock {
                        b.set(p, Terrain::DirtPath);
                    }
                }
                return;
            }
            if let Some(t) = b.get(p) {
                if is_soft(t) {
                    b.block(p, Terrain::Rock);
                }
            }
        });
    }

    // ------------------------------------------------------------------ buildings
    /// A rectangle of blocking terrain with gaps where `open` says so.
    pub fn ring(&mut self, a: TilePos, b: TilePos, t: Terrain, open: &dyn Fn(TilePos) -> bool) {
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        for x in x0..=x1 {
            for y in [y0, y1] {
                let p = TilePos::new(x, y);
                if !open(p) {
                    self.block(p, t);
                }
            }
        }
        for y in y0..=y1 {
            for x in [x0, x1] {
                let p = TilePos::new(x, y);
                if !open(p) {
                    self.block(p, t);
                }
            }
        }
    }
    /// A town wall around a rectangle, with gates (each gate is a 4-tile opening
    /// centred on the given wall tile).
    pub fn town_wall(&mut self, a: TilePos, b: TilePos, gates: &[TilePos]) {
        let gates = gates.to_vec();
        self.ring(a, b, Terrain::CastleWall, &|p| gates.iter().any(|g| (g.x - p.x).abs() <= 2 && (g.y - p.y).abs() <= 2));
        for g in &gates {
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let p = TilePos::new(g.x + dx, g.y + dy);
                    if self.get(p).is_some_and(is_soft) {
                        self.set(p, Terrain::DirtPath);
                    }
                }
            }
        }
    }
    /// A building: walls of `wall`, a floor of `floor`, and doorways.
    pub fn building(&mut self, a: TilePos, b: TilePos, wall: Terrain, floor: Terrain, doors: &[TilePos]) {
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                let p = TilePos::new(x, y);
                if let Some(t) = self.get(p) {
                    if is_soft(t) || matches!(t, Terrain::StoneFloor | Terrain::DirtPath | Terrain::WoodFloor | Terrain::Wheat) {
                        self.set(p, floor);
                    }
                }
            }
        }
        let doors = doors.to_vec();
        self.ring(a, b, wall, &|p| doors.contains(&p));
        for d in doors {
            if self.get(d).is_some_and(|t| t.is_walkable() || is_soft(t)) {
                self.set(d, floor);
            }
        }
    }
    /// A timber house with a wooden floor.
    pub fn house(&mut self, a: TilePos, b: TilePos, door: TilePos) {
        self.building(a, b, Terrain::HouseWall, Terrain::WoodFloor, &[door]);
    }
    /// A stone hall (castle wall, stone floor).
    pub fn hall(&mut self, a: TilePos, b: TilePos, doors: &[TilePos]) {
        self.building(a, b, Terrain::CastleWall, Terrain::StoneFloor, doors);
    }
    /// A round stone tower with a doorway.
    pub fn tower(&mut self, c: TilePos, r: i32, door: TilePos) {
        for y in c.y - r..=c.y + r {
            for x in c.x - r..=c.x + r {
                let p = TilePos::new(x, y);
                let d = (((x - c.x).pow(2) + (y - c.y).pow(2)) as f32).sqrt();
                if d < r as f32 - 0.5 {
                    if self.get(p).is_some_and(|t| is_soft(t) || t == Terrain::DirtPath) {
                        self.set(p, Terrain::StoneFloor);
                    }
                } else if d < r as f32 + 0.5 && p != door {
                    self.block(p, Terrain::CastleWall);
                }
            }
        }
        if self.get(door).is_some() {
            self.set(door, Terrain::StoneFloor);
        }
    }
    /// A plaza of paving.
    pub fn plaza(&mut self, a: TilePos, b: TilePos) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                let p = TilePos::new(x, y);
                if self.get(p).is_some_and(|t| is_soft(t) || t == Terrain::DirtPath) {
                    self.set(p, Terrain::StoneFloor);
                }
            }
        }
    }
    /// A fenced field (farm, pen) with a gate.
    pub fn fenced(&mut self, a: TilePos, b: TilePos, gate: TilePos, inside: Option<Terrain>) {
        if let Some(t) = inside {
            for y in a.y.min(b.y) + 1..a.y.max(b.y) {
                for x in a.x.min(b.x) + 1..a.x.max(b.x) {
                    self.ground(TilePos::new(x, y), t);
                }
            }
        }
        self.ring(a, b, Terrain::Fence, &|p| (p.x - gate.x).abs() <= 1 && (p.y - gate.y).abs() <= 1);
    }

    // ------------------------------------------------------------------ objects
    /// Place an object on any walkable tile that has no object yet. Returns its id.
    pub fn object(&mut self, p: TilePos, kind: ObjectKind) -> Option<usize> {
        let t = self.get(p)?;
        if self.occupied(p) || !t.is_walkable() {
            return None;
        }
        let id = self.next_obj;
        self.next_obj += 1;
        self.objects.push(WorldObject { id, kind, pos: p, depleted_ticks: 0 });
        self.occupant[tile_index(p.x, p.y)] = id;
        Some(id)
    }
    /// Place an object only where it can't box anything in: natural ground, nothing
    /// around it, no road or protected spot next to it. Used for scattered scenery.
    pub fn scenery(&mut self, p: TilePos, kind: ObjectKind) -> Option<usize> {
        let t = self.get(p)?;
        if !is_soft(t) || self.occupied(p) || self.is_reserved(p) {
            return None;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                let n = TilePos::new(p.x + dx, p.y + dy);
                if self.occupied(n) || self.is_protected(n) {
                    return None;
                }
                if let Some(nt) = self.get(n) {
                    if !nt.is_walkable() || matches!(nt, Terrain::DirtPath | Terrain::Bridge | Terrain::StoneFloor) {
                        return None;
                    }
                }
            }
        }
        self.object(p, kind)
    }
    /// Scatter trees through a rectangle (density = percent of candidate tiles).
    pub fn forest(&mut self, a: TilePos, b: TilePos, density: u32, floor: Option<Terrain>, kinds: &[ObjectKind]) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                let p = TilePos::new(x, y);
                if let Some(f) = floor {
                    if self.get(p) == Some(Terrain::Grass) {
                        self.ground(p, f);
                    }
                }
            }
        }
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                let h = hash(x * 7 + 3, y * 11 + 5);
                if h % 100 < density {
                    let kind = kinds[(h / 100) as usize % kinds.len()];
                    self.scenery(TilePos::new(x, y), kind);
                }
            }
        }
    }
    /// A cluster of rocks for mining around a point.
    pub fn mine(&mut self, c: TilePos, rocks: &[(ObjectKind, u32)]) {
        let mut k = 0u32;
        for &(kind, n) in rocks {
            let mut placed = 0;
            while placed < n && k < 400 {
                let h = hash(c.x * 31 + k as i32, c.y * 17 - k as i32);
                let p = TilePos::new(c.x + (h % 15) as i32 - 7, c.y + ((h / 15) % 11) as i32 - 5);
                k += 1;
                if self.get(p).is_some_and(|t| t.is_walkable()) && !self.occupied(p) && !self.is_protected(p) && !self.is_reserved(p) {
                    // Keep an open neighbour so every rock can be reached.
                    let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .filter(|(dx, dy)| self.walkable(TilePos::new(p.x + dx, p.y + dy)))
                        .count();
                    if open >= 2 {
                        self.object(p, kind);
                        placed += 1;
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ people and things
    pub fn npc(&mut self, kind: NpcKind, p: TilePos) {
        self.protect(p);
        self.spawns.push((kind, p));
    }
    pub fn creature(&mut self, cr: Cr, p: TilePos) {
        self.npc(NpcKind::Creature(cr), p);
    }
    /// Several of a kind scattered around `c` (within `r` tiles) on walkable ground.
    pub fn group(&mut self, kind: NpcKind, c: TilePos, n: u32, r: i32) {
        let mut placed = 0;
        let mut k = 0;
        while placed < n && k < 200 {
            let h = hash(c.x * 13 + k, c.y * 7 - k * 3);
            let p = TilePos::new(c.x + (h % (2 * r as u32 + 1)) as i32 - r, c.y + ((h >> 8) % (2 * r as u32 + 1)) as i32 - r);
            k += 1;
            if self.walkable(p) {
                self.npc(kind, p);
                placed += 1;
            }
        }
    }
    pub fn creatures(&mut self, cr: Cr, c: TilePos, n: u32, r: i32) {
        self.group(NpcKind::Creature(cr), c, n, r);
    }
    /// A shop run by a shopkeeper standing at `keeper`.
    pub fn shop(&mut self, name: &str, keeper: TilePos, stock: &[(ItemId, u32)]) {
        self.npc(NpcKind::Shopkeeper, keeper);
        self.shops.push(ShopDef { keeper, store: GeneralStore::named(name, stock) });
    }
    /// A bank: booths along `booths` (a row of tiles) with a banker behind each pair.
    /// Bankers stand on `banker_row_offset` (dx, dy) from each booth.
    pub fn bank_booths(&mut self, booths: &[TilePos], banker_offset: (i32, i32)) {
        for (i, &b) in booths.iter().enumerate() {
            self.object(b, ObjectKind::BankBooth);
            if i % 2 == 0 {
                self.npc(NpcKind::Banker, TilePos::new(b.x + banker_offset.0, b.y + banker_offset.1));
            }
        }
    }
    /// A complete bank building: a stone hall with a door on the south side and a row
    /// of booths along the north wall, bankers behind them.
    pub fn bank(&mut self, a: TilePos, b: TilePos) {
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        let door = TilePos::new((x0 + x1) / 2, y1);
        self.hall(a, b, &[door]);
        let booths: Vec<TilePos> = (x0 + 2..x1 - 1).step_by(2).map(|x| TilePos::new(x, y0 + 2)).collect();
        for &bt in &booths {
            self.object(bt, ObjectKind::BankBooth);
        }
        for (i, bt) in booths.iter().enumerate() {
            if i % 2 == 0 {
                self.npc(NpcKind::Banker, TilePos::new(bt.x, bt.y - 1));
            }
        }
    }
    /// An item lying on the ground that respawns after being picked up.
    pub fn item_spawn(&mut self, p: TilePos, item: ItemId, amount: u32, respawn_ticks: u32) {
        self.protect(p);
        self.item_spawns.push(ItemSpawn { pos: p, stack: ItemStack { id: item, amount }, respawn_ticks, timer: 0 });
    }
    /// A region name (the nearest name wins in the top-left corner of the screen).
    pub fn region(&mut self, name: &'static str, p: TilePos) {
        self.regions.push((p, name));
    }
    /// A name on the world map (also used as a region name).
    pub fn label(&mut self, name: &'static str, p: TilePos, kind: LabelKind) {
        self.labels.push(MapLabel { name, pos: p, kind });
        if kind != LabelKind::Boss {
            self.regions.push((p, name));
        }
    }
    /// A transport stop. `arrive` is where travellers appear (kept open).
    pub fn station(&mut self, kind: TransportKind, pos: TilePos, arrive: TilePos, name: &'static str, network: &'static str, cost: u32) {
        // Clear the spot if something is in the way.
        if self.get(pos).is_some_and(|t| !t.is_walkable()) {
            self.set_raw(pos, Terrain::StoneFloor);
        }
        if self.get(arrive).is_some_and(|t| !t.is_walkable()) {
            self.set_raw(arrive, Terrain::StoneFloor);
        }
        if self.occupied(pos) {
            let id = self.occupant[tile_index(pos.x, pos.y)];
            self.objects.retain(|o| o.id != id);
            self.occupant[tile_index(pos.x, pos.y)] = 0;
        }
        if self.occupied(arrive) {
            let id = self.occupant[tile_index(arrive.x, arrive.y)];
            self.objects.retain(|o| o.id != id);
            self.occupant[tile_index(arrive.x, arrive.y)] = 0;
        }
        self.protect(arrive);
        if let Some(object_id) = self.object(pos, ObjectKind::Transport(kind)) {
            self.stations.push(Station { object_id, pos, arrive, name, network, cost });
        }
    }
    /// Two linked stations (a ladder down to a dungeon and back up, a ship and its
    /// return trip). `a_arrive`/`b_arrive` are the landing tiles beside each end.
    #[allow(clippy::too_many_arguments)]
    pub fn link(
        &mut self,
        network: &'static str,
        kind_a: TransportKind,
        a: TilePos,
        a_arrive: TilePos,
        name_a: &'static str,
        kind_b: TransportKind,
        b: TilePos,
        b_arrive: TilePos,
        name_b: &'static str,
    ) {
        self.station(kind_a, a, a_arrive, name_a, network, 0);
        self.station(kind_b, b, b_arrive, name_b, network, 0);
    }

    // ------------------------------------------------------------------ caves
    /// Fill a dungeon rectangle with solid cave rock (do this first).
    pub fn cave_rock(&mut self, a: TilePos, b: TilePos) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                self.set(TilePos::new(x, y), Terrain::CaveWall);
            }
        }
    }
    /// Carve an irregular cave chamber.
    pub fn cave_room(&mut self, c: TilePos, rx: i32, ry: i32) {
        for y in c.y - ry - 1..=c.y + ry + 1 {
            for x in c.x - rx - 1..=c.x + rx + 1 {
                let n = (hash(x, y) % 100) as f32 / 100.0;
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2) + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d + n * 0.25 < 1.05 {
                    self.set(TilePos::new(x, y), Terrain::CaveFloor);
                }
            }
        }
    }
    /// Carve a tunnel between points.
    pub fn cave_tunnel(&mut self, pts: &[TilePos], width: i32) {
        self.stroke(pts, width, &mut |b, p| {
            if b.get(p).is_some_and(|t| t == Terrain::CaveWall) {
                b.set(p, Terrain::CaveFloor);
            }
        });
    }

    /// Turn everything into the parts a `World` needs.
    pub fn finish(mut self) -> Built {
        // A later pass may have flooded the shore under a fishing spot; drop any
        // spot that no longer has dry land beside it.
        let tiles = &self.tiles;
        let dry = |x: i32, y: i32| in_map(x, y) && tiles[tile_index(x, y)].is_walkable();
        self.objects.retain(|o| {
            o.kind != ObjectKind::FishingSpotNet
                || dry(o.pos.x, o.pos.y)
                || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| dry(o.pos.x + dx, o.pos.y + dy))
        });
        // Walls drawn after a creature was placed can land on top of it: move such
        // spawns to the nearest open tile, or drop them.
        let tiles = &self.tiles;
        let open = |p: TilePos| in_map(p.x, p.y) && tiles[tile_index(p.x, p.y)].is_walkable();
        self.spawns = std::mem::take(&mut self.spawns)
            .into_iter()
            .filter_map(|(k, p)| {
                (0..=3i32)
                    .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| TilePos::new(p.x + dx, p.y + dy))))
                    .find(|&q| open(q))
                    .map(|q| (k, q))
            })
            .collect();
        Built {
            tiles: self.tiles,
            objects: self.objects,
            next_obj: self.next_obj,
            spawns: self.spawns,
            shops: self.shops,
            stations: self.stations,
            item_spawns: self.item_spawns,
            regions: self.regions,
            labels: self.labels,
        }
    }
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Built {
    pub tiles: Vec<Terrain>,
    pub objects: Vec<WorldObject>,
    pub next_obj: usize,
    pub spawns: Vec<(NpcKind, TilePos)>,
    pub shops: Vec<ShopDef>,
    pub stations: Vec<Station>,
    pub item_spawns: Vec<ItemSpawn>,
    pub regions: Vec<(TilePos, &'static str)>,
    pub labels: Vec<MapLabel>,
}

/// Build the whole world, once. `World::new` clones the result.
pub fn generate() -> Built {
    let mut b = Builder::new();
    base::paint(&mut b);
    legacy_stamp::stamp(&mut b);
    regions::build_all(&mut b);
    transport::build(&mut b);
    base::decorate(&mut b);
    debug_assert!(b.tiles.len() == (MAP_WIDTH * MAP_HEIGHT) as usize);
    let _ = SURFACE_H;
    b.finish()
}

#[cfg(test)]
mod timing {
    #[test]
    fn generation_is_fast_enough() {
        let t = std::time::Instant::now();
        let _ = super::generate();
        let took = t.elapsed();
        let w = crate::world::World::new();
        let t = std::time::Instant::now();
        for _ in 0..10 {
            let _ = w.clone();
        }
        let t2 = std::time::Instant::now();
        let mut g = crate::GameState::new_headless();
        let new_state = t2.elapsed();
        let t3 = std::time::Instant::now();
        for _ in 0..50 {
            g.game_tick();
        }
        println!("generate {:?}, 10 clones {:?}, new_state {:?}, 50 ticks {:?}", took, t2 - t, new_state, t3.elapsed());
    }
}

/// `DRIFTMOOR_MAP_PNG=<file> cargo test -p driftmoor export_map_png` writes the surface
/// as a picture (one pixel per tile) for checking the geography.
#[cfg(test)]
mod export {
    #[test]
    fn export_map_png() {
        let Some(path) = std::env::var_os("DRIFTMOOR_MAP_PNG") else { return };
        let w = crate::world::World::new();
        let (mw, mh) = (crate::types::MAP_WIDTH as u16, crate::types::MAP_HEIGHT as u16);
        let mut img = macroquad::texture::Image::gen_image_color(mw, mh, macroquad::color::BLACK);
        for y in 0..mh as i32 {
            for x in 0..mw as i32 {
                let (r, g, b) = w.get_terrain(crate::types::TilePos::new(x, y)).map_rgb();
                img.set_pixel(x as u32, y as u32, macroquad::color::Color::from_rgba(r, g, b, 255));
            }
        }
        for o in &w.objects {
            let c = match o.kind {
                crate::world::ObjectKind::Transport(_) => macroquad::color::Color::from_rgba(0, 255, 255, 255),
                crate::world::ObjectKind::BankBooth => macroquad::color::Color::from_rgba(255, 220, 0, 255),
                _ => macroquad::color::Color::from_rgba(20, 55, 20, 255),
            };
            img.set_pixel(o.pos.x as u32, o.pos.y as u32, c);
        }
        for (_, p) in &w.npc_spawns {
            img.set_pixel(p.x as u32, p.y as u32, macroquad::color::Color::from_rgba(255, 0, 255, 255));
        }
        img.export_png(&path.to_string_lossy());
    }
}

/// Reachability: starting in Millbrook, walking and using every transport network,
/// you can get next to every NPC, shop, object, item spawn and transport stop.
/// (The walled throne room, entered by its door, is skipped.)
#[cfg(test)]
pub(crate) mod reach {
    use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map, tile_index};
    use crate::world::World;
    use std::collections::{HashMap, VecDeque};

    /// Tiles reachable from `start` (walking plus transport).
    pub fn reachable(w: &World, start: TilePos) -> Vec<bool> {
        let mut by_pos: HashMap<TilePos, Vec<TilePos>> = HashMap::new();
        for (i, s) in w.stations.iter().enumerate() {
            let dests = w
                .stations
                .iter()
                .enumerate()
                .filter(|(j, d)| *j != i && d.network == s.network)
                .map(|(_, d)| d.arrive);
            by_pos.entry(s.pos).or_default().extend(dests);
        }
        let mut seen = vec![false; (MAP_WIDTH * MAP_HEIGHT) as usize];
        let mut q = VecDeque::from([start]);
        seen[tile_index(start.x, start.y)] = true;
        while let Some(p) = q.pop_front() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    if !in_map(n.x, n.y) {
                        continue;
                    }
                    if let Some(dests) = by_pos.get(&n) {
                        for &d in dests {
                            if in_map(d.x, d.y) && !seen[tile_index(d.x, d.y)] {
                                seen[tile_index(d.x, d.y)] = true;
                                q.push_back(d);
                            }
                        }
                    }
                    if (dx == 0 || dy == 0) && !seen[tile_index(n.x, n.y)] && w.is_tile_walkable(n) {
                        seen[tile_index(n.x, n.y)] = true;
                        q.push_back(n);
                    }
                }
            }
        }
        seen
    }

    /// Everything in the world that can't be reached, as readable lines.
    pub fn unreachable(w: &World, npcs: &[(String, TilePos)]) -> Vec<String> {
        let seen = reachable(w, crate::legacy::legacy(34, 107));
        let near = |p: TilePos| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    in_map(n.x, n.y) && seen[tile_index(n.x, n.y)]
                })
            })
        };
        let skip = |p: TilePos| crate::keep::in_throne_room(p);
        let mut bad = Vec::new();
        for (name, p) in npcs {
            if !skip(*p) && !near(*p) {
                bad.push(format!("npc {} at {:?}", name, p));
            }
        }
        for o in &w.objects {
            if !skip(o.pos) && !near(o.pos) {
                bad.push(format!("object {:?} at {:?}", o.kind, o.pos));
            }
        }
        for s in &w.item_spawns {
            if !near(s.pos) {
                bad.push(format!("item spawn {:?} at {:?}", s.stack.id, s.pos));
            }
        }
        bad
    }

    #[test]
    fn everything_is_reachable() {
        let g = crate::GameState::new_headless();
        let npcs: Vec<(String, TilePos)> = g
            .npcs
            .iter()
            .map(|n| (n.kind.stats().name.to_string(), n.pos))
            .chain(g.bots.iter().map(|b| (b.name.to_string(), b.pos)))
            .collect();
        let bad = unreachable(&g.world, &npcs);
        assert!(bad.is_empty(), "{} unreachable things, for example:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    }
}
