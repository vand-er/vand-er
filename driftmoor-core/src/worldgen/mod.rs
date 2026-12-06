//! World generation for the full continent.
//!
//! The map is built in passes by a [`Builder`]:
//! 1. `base`: oceans, coastlines, rivers, mountains, biomes, the Blightlands and the
//!    trunk roads between kingdoms.
//! 2. `legacy`: the original map's sites are stamped in, moved to their new places (the
//!    old towns' blocks wait for their towns' builds: `legacy_stamp::stamp_town`).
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
mod edge_walls;
pub mod floors;
pub mod heights;
mod legacy_anchors;
pub mod legacy_stamp;
pub mod regions;
pub mod style;
pub mod transport;

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::economy::GeneralStore;
use crate::types::{
    ItemId, ItemStack, MAP_HEIGHT, MAP_WIDTH, SURFACE_H, TilePos, in_map, tile_index,
};
use crate::walls::{DoorState, Material, Side};
use crate::world::{ObjectKind, Terrain, TransportKind, WorldObject};

/// Atlas coordinates to tiles. The atlas runs west to east 2160..3910 and south to
/// north 2690..3990; the surface of the map is 1400 x 1040 tiles.
pub const fn at(ax: i32, ay: i32) -> TilePos {
    TilePos::new((ax - 2160) * 4 / 5, (3990 - ay) * 4 / 5)
}

/// The top of the underground band.
pub const DUNGEON_Y: i32 = 1060;

/// Each kingdom's rectangle in the underground band (x0, y0, x1, y1), inclusive.
/// Which part of the map a tile belongs to: 0 for the surface, otherwise one of the dungeon
/// blocks of `dungeon_area`. Only tiles of the player's own area are drawn, so a dungeon
/// never shows the surface beside it (OSRS keeps dungeons far from the surface).
/// https://oldschool.runescape.wiki/w/Edgeville_Dungeon
///
/// Each upper floor (`crate::floors`) is a part of its own, so a building's floors never
/// show each other or the dungeon beside them.
pub fn area_id(pos: TilePos) -> u8 {
    if let Some((i, _)) = crate::floors::floor_at(pos) {
        return 100 + i as u8;
    }
    if pos.y < DUNGEON_Y {
        0
    } else {
        let row = ((pos.y - DUNGEON_Y) / 170).min(1);
        let col = (pos.x.max(0) / 280).min(4);
        1 + (row * 5 + col) as u8
    }
}

/// Are two tiles in the same part of the map?
pub fn same_area(a: TilePos, b: TilePos) -> bool {
    area_id(a) == area_id(b)
}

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
    /// A quest the player must finish before this network takes them.
    pub requires: Option<crate::quests::QuestId>,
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

/// A place name and the square it covers: every tile within `reach` tiles of `pos`
/// (counting diagonals as one) is in it. Where squares overlap, the smallest wins.
/// https://oldschool.runescape.wiki/w/Music (areas are bounded, not "nearest name")
#[derive(Debug, Clone, Copy)]
pub struct RegionName {
    pub pos: TilePos,
    pub reach: i32,
    pub name: &'static str,
    /// The kingdom pass that named it (None for station names), which picks its music.
    pub realm: Option<Realm>,
}

/// The kingdom a named place belongs to. Each has its own music track (`crate::music`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Realm {
    Misthalin,
    Asgarnia,
    Kandarin,
    Fremennik,
    Wilderness,
    Desert,
    Morytania,
    Karamja,
    Tirannwn,
    Underworld,
}

impl RegionName {
    pub fn contains(&self, p: TilePos) -> bool {
        (p.x - self.pos.x).abs().max((p.y - self.pos.y).abs()) <= self.reach
    }
}

/// How far a name reaches: a small place by default, more for towns and cities.
pub const REGION_REACH: i32 = 18;
fn label_reach(kind: LabelKind) -> i32 {
    match kind {
        LabelKind::City => 45,
        LabelKind::Town => 30,
        _ => 22,
    }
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
    /// Stairs and ladders between planes (see `crate::floors`).
    pub climbs: Vec<crate::floors::Climb>,
    pub item_spawns: Vec<ItemSpawn>,
    pub regions: Vec<RegionName>,
    pub labels: Vec<MapLabel>,
    pub signposts: Vec<crate::signposts::Signpost>,
    /// The kingdom whose places are being named (see `RegionName::realm`).
    pub realm: Option<Realm>,
    pub shortcuts: Vec<crate::shortcuts::Shortcut>,
    /// Lone peaks that raise the ground under them (`heights::Peak`).
    pub peaks: Vec<heights::Peak>,
    /// Spots that must stay open (NPC spawns, arrival tiles...).
    protected: Vec<bool>,
    /// Walls on tile edges (see `walls`).
    pub walls: Vec<u16>,
    /// Every building, with its footprint, doors and style (see `buildings`).
    pub buildings: Vec<crate::buildings::Building>,
    /// Named points other rules refer to (see `anchors`).
    pub anchors: crate::anchors::Anchors,
}

/// The widest tower ring (in tiles from its centre) that gets a spire.
const TOWER_SPIRE_R: i32 = 3;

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
        Terrain::Grass
            | Terrain::DarkGrass
            | Terrain::Swamp
            | Terrain::Sand
            | Terrain::BlightAsh
            | Terrain::Snow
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
            climbs: Vec::new(),
            item_spawns: Vec::new(),
            regions: Vec::new(),
            labels: Vec::new(),
            signposts: Vec::new(),
            realm: None,
            shortcuts: Vec::new(),
            peaks: Vec::new(),
            protected: vec![false; n],
            walls: crate::walls::empty_grid(),
            buildings: Vec::new(),
            anchors: crate::anchors::Anchors::default(),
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
        let ok = is_soft(cur)
            || matches!(
                cur,
                Terrain::StoneFloor | Terrain::WoodFloor | Terrain::Wheat | Terrain::CaveFloor
            );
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
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2)
                    + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d <= 1.0 {
                    self.set(TilePos::new(x, y), t);
                }
            }
        }
    }
    /// A lone peak: the ground within `rx` x `ry` tiles of `c` rises in a rounded dome to
    /// `height` tiles at the middle, whatever lies on it (see `heights::Peak`).
    pub fn peak(&mut self, c: TilePos, rx: f32, ry: f32, height: f32) {
        self.peaks.push(heights::Peak {
            x: c.x as f32 + 0.5,
            y: c.y as f32 + 0.5,
            rx,
            ry,
            height,
        });
    }
    /// An ellipse over natural ground only.
    pub fn ellipse_ground(&mut self, c: TilePos, rx: i32, ry: i32, t: Terrain) {
        for y in c.y - ry..=c.y + ry {
            for x in c.x - rx..=c.x + rx {
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2)
                    + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
                if d <= 1.0 {
                    self.ground(TilePos::new(x, y), t);
                }
            }
        }
    }
    /// A rough blob with a bending edge (natural-looking lakes, swamps, rocky outcrops).
    pub fn blob(&mut self, c: TilePos, rx: i32, ry: i32, t: Terrain, only_ground: bool) {
        for y in c.y - ry - 2..=c.y + ry + 2 {
            for x in c.x - rx - 2..=c.x + rx + 2 {
                // Smooth noise a few tiles across, so the edge bends instead of fraying
                // into single-tile specks.
                let n = heights::value_noise(x as f32, y as f32, 4.0, c.x ^ (c.y << 8));
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2)
                    + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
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
                Some(t) if is_soft(t) || t == Terrain::Wheat || t == Terrain::Rock => {
                    b.set(p, Terrain::DirtPath)
                }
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
                Some(t) if is_soft(t) || t == Terrain::DirtPath || t == Terrain::Wheat => {
                    b.set(p, Terrain::StoneFloor)
                }
                _ => {}
            }
        });
    }
    /// A mountain ridge: impassable rock along a polyline, with optional gaps
    /// (each gap is a point; a 5-tile opening is left around it).
    pub fn ridge(&mut self, pts: &[TilePos], width: i32, gaps: &[TilePos]) {
        let gaps = gaps.to_vec();
        self.stroke(pts, width, &mut |b, p| {
            if gaps
                .iter()
                .any(|g| (g.x - p.x).abs() <= 2 + width / 2 && (g.y - p.y).abs() <= 2 + width / 2)
            {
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
        self.ring(a, b, Terrain::CastleWall, &|p| {
            gates
                .iter()
                .any(|g| (g.x - p.x).abs() <= 2 && (g.y - p.y).abs() <= 2)
        });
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
    /// A wall of `material` on the `side` edge of `p` (and the matching edge beyond).
    pub fn wall_edge(&mut self, p: TilePos, side: Side, material: Material) {
        crate::walls::set_wall(&mut self.walls, p, side, material);
    }

    /// Does a wall stand on any edge of `p`?
    pub fn has_walls(&self, p: TilePos) -> bool {
        in_map(p.x, p.y) && self.walls[tile_index(p.x, p.y)] & crate::walls::WALLS != 0
    }

    /// Is there a wall on the edge between cardinal neighbours `a` and `b`?
    pub fn wall_between(&self, a: TilePos, b: TilePos) -> bool {
        crate::walls::shut(&self.walls, a, b, crate::walls::WALLS)
    }

    /// Knock out the wall on the `side` edge of `p` (a ruin's hole).
    pub fn clear_wall_edge(&mut self, p: TilePos, side: Side) {
        crate::walls::set_edge(&mut self.walls, p, side, false, Side::bit);
    }

    /// Can a building claim this tile (natural ground or a floor, nothing on it, not kept
    /// open, not part of a moved original town)?
    fn buildable(&self, p: TilePos) -> bool {
        self.get(p).is_some_and(|t| {
            is_soft(t)
                || matches!(
                    t,
                    Terrain::StoneFloor | Terrain::DirtPath | Terrain::WoodFloor | Terrain::Wheat
                )
        }) && !self.occupied(p)
            && !self.is_protected(p)
            && !self.is_reserved(p)
    }

    /// A building: a floor of `floor` over the whole rectangle, walls of `wall` on its
    /// outer edges and a door in each doorway (timber houses get closed doors, stone halls
    /// doors that stand open, fenced pens plain gaps). Every tile inside the walls can be
    /// stood on. A border tile that can't be built on (a road, a
    /// kept-open spot) is left as it is, without walls: a gap. See `walls`.
    /// https://oldschool.runescape.wiki/w/Pathfinding
    pub fn building(
        &mut self,
        a: TilePos,
        b: TilePos,
        wall: Terrain,
        floor: Terrain,
        doors: &[TilePos],
    ) {
        let (material, door) = match wall {
            Terrain::HouseWall => (Material::Timber, Some(DoorState::Closed)),
            Terrain::Fence => (Material::Fence, None),
            _ => (Material::Stone, Some(DoorState::Fixed)),
        };
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        let mut border = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = TilePos::new(x, y);
                let on_border = x == x0 || x == x1 || y == y0 || y == y1;
                if !on_border {
                    if self.get(p).is_some_and(|t| {
                        is_soft(t)
                            || matches!(
                                t,
                                Terrain::StoneFloor
                                    | Terrain::DirtPath
                                    | Terrain::WoodFloor
                                    | Terrain::Wheat
                            )
                    }) {
                        self.set(p, floor);
                    }
                } else if doors.contains(&p) {
                    if self.get(p).is_some_and(|t| t.is_walkable() || is_soft(t)) {
                        self.set(p, floor);
                    }
                    border.push(p);
                } else if self.buildable(p) {
                    self.set(p, floor);
                    border.push(p);
                }
            }
        }
        let mut placed = Vec::new();
        for p in border {
            let outer = [
                (p.y == y0, Side::N),
                (p.x == x1, Side::E),
                (p.y == y1, Side::S),
                (p.x == x0, Side::W),
            ];
            let is_door = doors.contains(&p);
            // A doorway opens through one outer edge (the first, at a corner).
            let way_out = outer.iter().find(|o| o.0).map(|o| o.1);
            for (on, side) in outer {
                if !on {
                    continue;
                }
                if is_door && Some(side) == way_out {
                    if let Some(state) = door
                        && self.object(p, ObjectKind::Door(side, state)).is_some()
                    {
                        placed.push(crate::buildings::Door { pos: p, side });
                    }
                } else {
                    self.wall_edge(p, side, material);
                }
            }
        }
        // Keep the doors in the order given: the first is the front door.
        placed.sort_by_key(|d| doors.iter().position(|&p| p == d.pos));
        if let Some(roof) = crate::roofs::style_for(material) {
            self.record(crate::buildings::Building::new(a, b, roof, placed));
        }
    }
    /// Record a building (none in the dungeons, which have rock overhead, but the dwarven
    /// city's, whose cavern is high enough for roofs). One with no
    /// doors yet gets its doorways found and doored once its walls are on tile edges
    /// (`Builder::finish`).
    pub fn record(&mut self, building: crate::buildings::Building) {
        if building.min.y < DUNGEON_Y || building.style == style::Style::Dwarven {
            crate::buildings::add(&mut self.buildings, building);
        }
    }
    /// The roofs over the buildings recorded so far.
    pub fn roofs(&self) -> Vec<crate::roofs::Roof> {
        self.buildings.iter().map(|b| b.roof()).collect()
    }
    /// A castle keep walled with tile walls round `a..=b` (see `RoofStyle::Keep`): its
    /// gateways get their doors once the walls are done.
    pub fn keep(&mut self, a: TilePos, b: TilePos) {
        self.record(crate::buildings::Building::new(
            a,
            b,
            crate::roofs::RoofStyle::Keep,
            Vec::new(),
        ));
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
                    if self
                        .get(p)
                        .is_some_and(|t| is_soft(t) || t == Terrain::DirtPath)
                    {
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
        // A small tower is capped with a spire; bigger rings are walled yards.
        if r <= TOWER_SPIRE_R {
            let (a, b) = (
                TilePos::new(c.x - r, c.y - r),
                TilePos::new(c.x + r, c.y + r),
            );
            // Its door faces out from the middle, standing open like a hall's. A door
            // inside the ring leaves it a closed turret (a town wall's corner): no door.
            let (dx, dy) = (door.x - c.x, door.y - c.y);
            let on_ring = ((dx * dx + dy * dy) as f32).sqrt() >= r as f32 - 0.5;
            let side = match (dx.abs() >= dy.abs(), dx > 0, dy > 0) {
                (true, true, _) => Side::E,
                (true, false, _) => Side::W,
                (false, _, true) => Side::S,
                (false, _, false) => Side::N,
            };
            let doors = on_ring
                .then(|| self.object(door, ObjectKind::Door(side, DoorState::Fixed)))
                .flatten()
                .map(|_| crate::buildings::Door { pos: door, side });
            self.record(crate::buildings::Building::new(
                a,
                b,
                crate::roofs::RoofStyle::Spire,
                doors.into_iter().collect(),
            ));
        }
    }
    /// A plaza of paving.
    pub fn plaza(&mut self, a: TilePos, b: TilePos) {
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                let p = TilePos::new(x, y);
                if self
                    .get(p)
                    .is_some_and(|t| is_soft(t) || t == Terrain::DirtPath)
                {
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
        self.ring(a, b, Terrain::Fence, &|p| {
            (p.x - gate.x).abs() <= 1 && (p.y - gate.y).abs() <= 1
        });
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
        self.objects.push(WorldObject {
            id,
            kind,
            pos: p,
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        self.occupant[tile_index(p.x, p.y)] = id;
        Some(id)
    }
    /// Take away the object on a tile, if there is one (an arena wall going up over a tree).
    pub fn remove_object(&mut self, p: TilePos) {
        if !self.occupied(p) {
            return;
        }
        let i = tile_index(p.x, p.y);
        let id = self.occupant[i];
        self.objects.retain(|o| o.id != id);
        self.occupant[i] = 0;
    }
    /// A well on paving: replaces whatever was there (an old water tile, say).
    pub fn well(&mut self, p: TilePos) -> Option<usize> {
        self.set_raw(p, Terrain::StoneFloor);
        self.object(p, ObjectKind::Well)
    }
    /// A fountain whose basin covers `w` by `h` tiles from `nw`, on paving, with a ring of
    /// paving around it. At most 2 deep one way, so every basin tile can be reached.
    pub fn fountain(&mut self, nw: TilePos, w: u8, h: u8) {
        debug_assert!(
            w.min(h) <= 2,
            "a fountain's middle tiles must stay reachable"
        );
        for y in -1..=h as i32 {
            for x in -1..=w as i32 {
                let p = TilePos::new(nw.x + x, nw.y + y);
                let inside = (0..w as i32).contains(&x) && (0..h as i32).contains(&y);
                if inside || self.get(p) == Some(Terrain::Water) {
                    self.set_raw(p, Terrain::StoneFloor);
                }
            }
        }
        for dy in 0..h {
            for dx in 0..w {
                let p = TilePos::new(nw.x + dx as i32, nw.y + dy as i32);
                self.object(
                    p,
                    ObjectKind::Fountain(crate::world::Basin { w, h, dx, dy }),
                );
            }
        }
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
                if self.occupied(n) || self.is_protected(n) || self.has_walls(n) {
                    return None;
                }
                if let Some(nt) = self.get(n) {
                    if !nt.is_walkable()
                        || matches!(
                            nt,
                            Terrain::DirtPath | Terrain::Bridge | Terrain::StoneFloor
                        )
                    {
                        return None;
                    }
                }
            }
        }
        self.object(p, kind)
    }
    /// Scatter trees through a rectangle (density = percent of candidate tiles).
    pub fn forest(
        &mut self,
        a: TilePos,
        b: TilePos,
        density: u32,
        floor: Option<Terrain>,
        kinds: &[ObjectKind],
    ) {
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
                if self.get(p).is_some_and(|t| t.is_walkable())
                    && !self.occupied(p)
                    && !self.is_protected(p)
                    && !self.is_reserved(p)
                {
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
            let p = TilePos::new(
                c.x + (h % (2 * r as u32 + 1)) as i32 - r,
                c.y + ((h >> 8) % (2 * r as u32 + 1)) as i32 - r,
            );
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
        self.shops.push(ShopDef {
            keeper,
            store: GeneralStore::named(name, stock),
        });
    }
    /// A bank counter: a booth on every tile of the straight row from `a` to `b`, and a
    /// banker behind each booth, `behind` (dx, dy) from it. The counter is unbroken, so
    /// the staff aisle behind it is closed to players, who bank across the booths.
    /// https://oldschool.runescape.wiki/w/Bank_booth
    pub fn bank_counter(&mut self, a: TilePos, b: TilePos, behind: (i32, i32)) {
        let (dx, dy) = ((b.x - a.x).signum(), (b.y - a.y).signum());
        let n = (b.x - a.x).abs().max((b.y - a.y).abs());
        for k in 0..=n {
            let p = TilePos::new(a.x + dx * k, a.y + dy * k);
            self.object(p, ObjectKind::BankBooth);
            let staff = TilePos::new(p.x + behind.0, p.y + behind.1);
            if self.object_kind_at(p) == Some(ObjectKind::BankBooth)
                && self.get(staff).is_some_and(|t| t.is_walkable())
            {
                self.npc(NpcKind::Banker, staff);
            }
        }
    }
    /// The kind of object on `p`, if any.
    fn object_kind_at(&self, p: TilePos) -> Option<ObjectKind> {
        if !self.occupied(p) {
            return None;
        }
        let id = self.occupant[tile_index(p.x, p.y)];
        self.objects.iter().find(|o| o.id == id).map(|o| o.kind)
    }
    /// Whether a wall stands on the edge `side` of `p`.
    fn wall_on(&self, p: TilePos, side: crate::walls::Side) -> bool {
        in_map(p.x, p.y) && self.walls[tile_index(p.x, p.y)] & side.bit() != 0
    }
    /// A bank inside a room built some other way: booths along `booths` (a row of
    /// tiles), joined into one counter that runs on to the room's walls at both ends
    /// (when walls are near), with a banker behind each booth at `banker_offset`.
    pub fn bank_booths(&mut self, booths: &[TilePos], banker_offset: (i32, i32)) {
        let (Some(&first), Some(&last)) = (booths.first(), booths.last()) else {
            return;
        };
        let along_x = first.y == last.y;
        let key = |p: &TilePos| if along_x { p.x } else { p.y };
        let lo = *booths.iter().min_by_key(|p| key(p)).unwrap();
        let hi = *booths.iter().max_by_key(|p| key(p)).unwrap();
        let (step, side_lo, side_hi) = if along_x {
            ((1, 0), crate::walls::Side::W, crate::walls::Side::E)
        } else {
            ((0, 1), crate::walls::Side::N, crate::walls::Side::S)
        };
        // Run on from an end to the wall, if one stands within a few tiles.
        let reach = |b: &Self, from: TilePos, sign: i32, side: crate::walls::Side| {
            let mut p = from;
            for _ in 0..6 {
                if b.wall_on(p, side) {
                    return Some(p);
                }
                let q = TilePos::new(p.x + step.0 * sign, p.y + step.1 * sign);
                if !b.walkable(q) {
                    return b.get(q).is_some_and(|t| !t.is_walkable()).then_some(p);
                }
                p = q;
            }
            None
        };
        let (a, c) = match (reach(self, lo, -1, side_lo), reach(self, hi, 1, side_hi)) {
            (Some(a), Some(c)) => (a, c),
            _ => (lo, hi),
        };
        self.bank_counter(a, c, banker_offset);
    }
    /// A complete bank building: a stone hall with a door on the south side and an
    /// unbroken counter of booths across it near the north wall, bankers behind it.
    pub fn bank(&mut self, a: TilePos, b: TilePos) {
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        let door = TilePos::new((x0 + x1) / 2, y1);
        self.hall(a, b, &[door]);
        self.bank_counter(TilePos::new(x0, y0 + 2), TilePos::new(x1, y0 + 2), (0, -1));
    }
    /// An item lying on the ground that respawns after being picked up.
    pub fn item_spawn(&mut self, p: TilePos, item: ItemId, amount: u32, respawn_ticks: u32) {
        self.protect(p);
        self.item_spawns.push(ItemSpawn {
            pos: p,
            stack: ItemStack {
                id: item,
                amount,
                noted: false,
            },
            respawn_ticks,
            timer: 0,
        });
    }
    /// A region name for the tiles around `p` (see `RegionName`).
    pub fn region(&mut self, name: &'static str, p: TilePos) {
        self.region_reach(name, p, REGION_REACH);
    }
    /// A region name reaching `reach` tiles from `p`.
    pub fn region_reach(&mut self, name: &'static str, p: TilePos, reach: i32) {
        self.regions.push(RegionName {
            pos: p,
            reach,
            name,
            realm: self.realm,
        });
    }
    /// A named anchor at `p` (see `anchors`): declare it where the place is built.
    pub fn anchor(&mut self, name: &'static str, p: TilePos) {
        self.anchors.declare(name, p);
    }
    /// A named anchor at `p`, which must hold a `kind` object (a booth, a station): panics,
    /// naming it, when the object isn't there.
    pub fn anchor_on(&mut self, name: &'static str, p: TilePos, kind: ObjectKind) {
        assert!(
            self.object_kind_at(p) == Some(kind),
            "named anchor {name:?}: no {kind:?} at {p:?}"
        );
        self.anchor(name, p);
    }
    /// A named anchor on the `kind` object nearest `near` (within 16 tiles), such as one
    /// booth of a bank just built. Panics when there is none: the place didn't build.
    pub fn anchor_object(&mut self, name: &'static str, near: TilePos, kind: ObjectKind) {
        let p = self
            .objects
            .iter()
            .filter(|o| o.kind == kind && o.pos.chebyshev_distance(near) <= 16)
            .min_by_key(|o| (o.pos.chebyshev_distance(near), o.pos.y, o.pos.x))
            .map(|o| o.pos)
            .unwrap_or_else(|| panic!("named anchor {name:?}: no {kind:?} near {near:?}"));
        self.anchor(name, p);
    }
    /// A name on the world map (also used as a region name).
    pub fn label(&mut self, name: &'static str, p: TilePos, kind: LabelKind) {
        self.labels.push(MapLabel { name, pos: p, kind });
        if kind != LabelKind::Boss {
            self.region_reach(name, p, label_reach(kind));
        }
    }
    /// A transport stop. `arrive` is where travellers appear (kept open).
    pub fn station(
        &mut self,
        kind: TransportKind,
        pos: TilePos,
        arrive: TilePos,
        name: &'static str,
        network: &'static str,
        cost: u32,
    ) {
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
            self.stations.push(Station {
                object_id,
                pos,
                arrive,
                name,
                network,
                cost,
                requires: crate::rules::transport::unlock(network),
            });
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
        // A stop's name is where it leads, so the stair down names the dungeon below.
        if b.y >= DUNGEON_Y && a.y < DUNGEON_Y {
            self.region(name_a, b_arrive);
        }
        if a.y >= DUNGEON_Y && b.y < DUNGEON_Y {
            self.region(name_b, a_arrive);
        }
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
                let d = ((x - c.x) as f32 / rx.max(1) as f32).powi(2)
                    + ((y - c.y) as f32 / ry.max(1) as f32).powi(2);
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

    /// Fishing spots are patches of water by a walkable shore, fished from the land
    /// (https://oldschool.runescape.wiki/w/Fishing_spot). Regions place them on the shore
    /// tile itself, so move each one onto the nearest free water tile (up to two tiles
    /// away) that has walkable land beside it, or drop it when there is none.
    fn spots_onto_water(&mut self) {
        const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut keep = vec![true; self.objects.len()];
        for i in 0..self.objects.len() {
            let o = &self.objects[i];
            if o.kind != ObjectKind::FishingSpotNet {
                continue;
            }
            let from = o.pos;
            let fishable = |b: &Self, p: TilePos| {
                b.get(p) == Some(Terrain::Water)
                    && (!b.occupied(p) || p == from)
                    && SIDES
                        .iter()
                        .any(|&(dx, dy)| b.open_shore(TilePos::new(p.x + dx, p.y + dy)))
            };
            if fishable(self, from) {
                continue;
            }
            // Nearest first: the four sides, then the diagonals, then two tiles out.
            let mut near: Vec<TilePos> = (-2..=2i32)
                .flat_map(|dy| (-2..=2i32).map(move |dx| TilePos::new(from.x + dx, from.y + dy)))
                .filter(|&p| p != from)
                .collect();
            near.sort_by_key(|p| {
                let (dx, dy) = ((p.x - from.x).abs(), (p.y - from.y).abs());
                (dx.max(dy), dx + dy)
            });
            // Moving off the shore frees that tile, so it can be the bank fished from.
            let id = self.occupant[tile_index(from.x, from.y)];
            self.occupant[tile_index(from.x, from.y)] = 0;
            match near.into_iter().find(|&p| fishable(self, p)) {
                Some(to) => {
                    self.occupant[tile_index(to.x, to.y)] = id;
                    self.objects[i].pos = to;
                    // A named anchor on the spot moves with it.
                    self.anchors.follow(from, to);
                }
                None => keep[i] = false,
            }
        }
        let mut k = keep.into_iter();
        self.objects.retain(|_| k.next().unwrap_or(true));
    }

    /// Whether `p` is walkable land that opens onto more than a walled-in pocket, so a
    /// player can stand there to fish.
    fn open_shore(&self, p: TilePos) -> bool {
        const ROOMY: usize = 16;
        if !self.walkable(p) {
            return false;
        }
        let mut seen = vec![p];
        let mut next = 0;
        while next < seen.len() && seen.len() < ROOMY {
            let at = seen[next];
            next += 1;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = TilePos::new(at.x + dx, at.y + dy);
                if self.walkable(n) && !self.wall_between(at, n) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
        }
        seen.len() >= ROOMY
    }

    /// Turn everything into the parts a `World` needs.
    pub fn finish(mut self) -> Built {
        self.settle();
        edge_walls::convert(&mut self);
        self.door_old_buildings();
        Built {
            heights: heights::build(&self.tiles, &self.peaks, &self.buildings),
            tiles: self.tiles,
            objects: self.objects,
            next_obj: self.next_obj,
            spawns: self.spawns,
            shops: self.shops,
            stations: self.stations,
            climbs: self.climbs,
            item_spawns: self.item_spawns,
            regions: self.regions,
            labels: self.labels,
            signposts: self.signposts,
            walls: self.walls,
            shortcuts: self.shortcuts,
            buildings: self.buildings,
            anchors: self.anchors,
        }
    }

    /// Tidying before the walls move onto edges: fishing spots onto water, creatures off
    /// walls, and roofs for the tile-walled houses.
    fn settle(&mut self) {
        // A later pass may have flooded the shore under a fishing spot; drop any
        // spot that no longer has dry land beside it.
        let tiles = &self.tiles;
        let dry = |x: i32, y: i32| in_map(x, y) && tiles[tile_index(x, y)].is_walkable();
        self.objects.retain(|o| {
            o.kind != ObjectKind::FishingSpotNet
                || dry(o.pos.x, o.pos.y)
                || [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| dry(o.pos.x + dx, o.pos.y + dy))
        });
        self.spots_onto_water();
        // Walls drawn after a creature was placed can land on top of it: move such
        // spawns to the nearest open tile, or drop them.
        let tiles = &self.tiles;
        let open = |p: TilePos| in_map(p.x, p.y) && tiles[tile_index(p.x, p.y)].is_walkable();
        self.spawns = std::mem::take(&mut self.spawns)
            .into_iter()
            .filter_map(|(k, p)| {
                (0..=3i32)
                    .flat_map(|r| {
                        (-r..=r).flat_map(move |dy| {
                            (-r..=r).map(move |dx| TilePos::new(p.x + dx, p.y + dy))
                        })
                    })
                    .find(|&q| open(q))
                    .map(|q| (k, q))
            })
            .collect();
        let old_houses =
            crate::roofs::tile_houses(&self.tiles, MAP_WIDTH, MAP_HEIGHT, &self.roofs());
        for roof in old_houses {
            self.record(crate::buildings::Building::new(
                roof.min,
                roof.max,
                roof.style,
                Vec::new(),
            ));
        }
    }

    /// Doors in the doorways of the buildings recorded without any (the tile-walled
    /// houses, the keep, towers broken open), once their walls are on tile edges. They stand open for
    /// good, so every way in and out stays as it was.
    fn door_old_buildings(&mut self) {
        for i in 0..self.buildings.len() {
            if !self.buildings[i].doors.is_empty() {
                continue;
            }
            let open = |p: TilePos| {
                self.get(p).is_some_and(|t| t.is_walkable())
                    && !self.object_kind_at(p).is_some_and(|k| k.blocks_movement())
            };
            let walled = |p: TilePos, side: Side| {
                crate::walls::shut(&self.walls, p, side.beyond(p), crate::walls::WALLS)
            };
            let found = crate::buildings::doorways(&self.buildings[i], open, walled);
            let mut doors = Vec::new();
            for d in found {
                let kind = ObjectKind::Door(d.side, DoorState::Fixed);
                if self.object_kind_at(d.pos).is_some_and(|k| k == kind)
                    || self.object(d.pos, kind).is_some()
                {
                    doors.push(d);
                }
            }
            self.buildings[i].doors = doors;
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
    /// Corner heights built from the finished tiles (never saved).
    pub heights: crate::heightfield::Heightfield,
    pub objects: Vec<WorldObject>,
    pub next_obj: usize,
    pub spawns: Vec<(NpcKind, TilePos)>,
    pub shops: Vec<ShopDef>,
    pub stations: Vec<Station>,
    pub climbs: Vec<crate::floors::Climb>,
    pub item_spawns: Vec<ItemSpawn>,
    pub regions: Vec<RegionName>,
    pub labels: Vec<MapLabel>,
    pub signposts: Vec<crate::signposts::Signpost>,
    /// Walls on tile edges (see `walls`).
    pub walls: Vec<u16>,
    pub shortcuts: Vec<crate::shortcuts::Shortcut>,
    pub buildings: Vec<crate::buildings::Building>,
    pub anchors: crate::anchors::Anchors,
}

/// Build the whole world, once. `World::new` clones the result.
/// Each town's steward on the first free tile nearest its respawn point.
fn place_stewards(b: &mut Builder) {
    for (i, w) in crate::respawn::RESPAWN_POINTS.iter().enumerate() {
        let a = b.anchors.get(w.anchor);
        'search: for r in 1..10 {
            for dy in -r..=r {
                for dx in -r..=r {
                    let p = TilePos::new(a.x + dx, a.y + dy);
                    let free = b.get(p).is_some_and(|t| t.is_walkable()) && !b.occupied(p);
                    if (dx.abs() == r || dy.abs() == r) && free {
                        b.npc(NpcKind::Steward(i as u8), p);
                        break 'search;
                    }
                }
            }
        }
    }
}

/// A signpost beside every road junction whose roads lead somewhere named (see
/// `signposts`). Runs after the towns and roads are all down, before the scattered trees.
fn place_signposts(b: &mut Builder) {
    let tiles = b.tiles.clone();
    let terrain = |p: TilePos| in_map(p.x, p.y).then(|| tiles[tile_index(p.x, p.y)]);
    for c in crate::signposts::junctions(&terrain, MAP_WIDTH) {
        let Some(arms) = crate::signposts::arms_at(c, &terrain, &b.regions) else {
            continue;
        };
        let free =
            |p: TilePos| terrain(p).is_some_and(is_soft) && !b.occupied(p) && !b.is_protected(p);
        let Some(pos) = crate::signposts::post_spot(c, &terrain, free) else {
            continue;
        };
        let index = b.signposts.len() as u16;
        if b.object(pos, ObjectKind::Signpost(index)).is_some() {
            b.signposts.push(crate::signposts::Signpost {
                pos,
                junction: c,
                arms,
            });
        }
    }
}

/// An object at each end of every agility shortcut (see `shortcuts`). Runs last, so the
/// ends land clear of trees and the other objects keep their ids.
fn place_shortcuts(b: &mut Builder) {
    for spot in crate::shortcuts::SPOTS {
        let tiles = &b.tiles;
        let terrain = |p: TilePos| in_map(p.x, p.y).then(|| tiles[tile_index(p.x, p.y)]);
        let free = |p: TilePos| !b.occupied(p);
        let Some(ends) = crate::shortcuts::fit(spot, &terrain, &free) else {
            continue;
        };
        let index = b.shortcuts.len() as u16;
        for end in ends {
            b.object(end, ObjectKind::Shortcut(spot.kind, index));
        }
        b.shortcuts.push(crate::shortcuts::Shortcut {
            kind: spot.kind,
            level: spot.level,
            xp_tenths: spot.xp_tenths,
            ends,
        });
    }
}

pub fn generate() -> Built {
    built_up().finish()
}

/// Every kingdom built, before `Builder::finish`.
fn built_up() -> Builder {
    let mut b = Builder::new();
    base::paint(&mut b);
    legacy_stamp::stamp(&mut b);
    regions::build_all(&mut b);
    floors::build(&mut b);
    crate::arenas::build(&mut b);
    transport::build(&mut b);
    place_signposts(&mut b);
    base::decorate(&mut b);
    place_stewards(&mut b);
    place_shortcuts(&mut b);
    debug_assert!(b.tiles.len() == (MAP_WIDTH * MAP_HEIGHT) as usize);
    let _ = SURFACE_H;
    b
}
