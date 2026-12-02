//! The lay of the land: forests, farms, town walls and houses, the swamp, the lake, the
//! desert, the coast and the ruins of the Blightlands. `World::new` lays down the roads,
//! towns and skilling spots first; this pass dresses the rest of the map around them.
//!
//! Every painter here is careful: blocking terrain (walls, rock, fences) never lands on a
//! road, bridge, water, an object, or a spot listed in `PROTECTED` (NPC spawns, bot posts,
//! clue targets, arena and teleport spots). A test checks that every one of those places can
//! still be reached on foot from Millbrook.

use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
use crate::world::{ObjectKind, Terrain, WorldObject};

/// Places that must stay open: NPC spawns, bot posts, clue targets and teleport spots.
pub const PROTECTED: &[(i32, i32)] = &[
    // Millbrook
    (21, 112),
    (33, 104),
    (31, 105),
    (36, 104),
    (34, 105),
    (36, 109),
    (38, 103),
    (30, 104),
    (36, 110),
    (34, 107),
    (31, 106),
    (35, 107),
    (31, 107),
    (33, 118),
    // Goblins, cows, chickens, sheep and the farm
    (53, 105),
    (55, 109),
    (58, 106),
    (54, 112),
    (56, 108),
    (54, 108),
    (57, 105),
    (62, 86),
    (66, 88),
    (71, 87),
    (68, 93),
    (61, 94),
    (64, 90),
    (69, 92),
    (51, 95),
    (53, 97),
    (55, 98),
    (57, 100),
    (59, 99),
    (58, 102),
    (55, 101),
    // Fenwick and the marsh
    (12, 122),
    (16, 122),
    (16, 128),
    (14, 125),
    (18, 136),
    (18, 139),
    (20, 136),
    (31, 140),
    (35, 141),
    (24, 140),
    (28, 145),
    (32, 145),
    (24, 139),
    // Edgemere and the Raiders' Camp
    (35, 33),
    (33, 30),
    (33, 33),
    (26, 58),
    (30, 62),
    (28, 63),
    (28, 60),
    (31, 58),
    (29, 60),
    // Trading Post and Ashford
    (64, 39),
    (70, 39),
    (66, 42),
    (69, 43),
    (82, 60),
    (92, 62),
    (96, 58),
    (78, 55),
    (82, 55),
    (85, 74),
    (88, 60),
    (92, 64),
    (85, 60),
    (80, 58),
    (84, 65),
    // The crypts and the Ember Pits
    (104, 122),
    (108, 122),
    (112, 122),
    (104, 127),
    (108, 127),
    (112, 127),
    (108, 145),
    // Blightlands
    (62, 10),
    (72, 12),
    (95, 10),
    (42, 18),
    (50, 16),
    (58, 20),
    (36, 22),
    (66, 15),
    (74, 19),
    (60, 14),
    (64, 12),
    (111, 16),
    (116, 16),
    (118, 16),
    (10, 10),
    (26, 22),
];

/// Extra region names for the new areas (nearest name wins, as before).
pub const REGIONS: &[((i32, i32), &str)] = &[
    ((10, 42), "Western Woods"),
    ((63, 136), "Duskwater Lake"),
    ((74, 117), "Golden Fields"),
    ((116, 112), "Sunscour Desert"),
    ((108, 124), "Hollow Crypts"),
    ((108, 142), "Ember Pits"),
    ((8, 150), "Tidewatch Tower"),
    ((92, 94), "Eastwood"),
    ((40, 122), "Millbrook Chapel"),
    ((118, 152), "Dunerest"),
    ((116, 60), "Ashford Hills"),
];

struct Painter<'a> {
    tiles: &'a mut [Terrain],
    objects: &'a mut Vec<WorldObject>,
    next_id: &'a mut usize,
    protected: Vec<TilePos>,
}

/// Cheap deterministic noise for scattering trees and rocks.
fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

impl Painter<'_> {
    fn idx(x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < MAP_WIDTH && y < MAP_HEIGHT).then(|| (y * MAP_WIDTH + x) as usize)
    }
    fn get(&self, x: i32, y: i32) -> Option<Terrain> {
        Self::idx(x, y).map(|i| self.tiles[i])
    }
    fn occupied(&self, x: i32, y: i32) -> bool {
        self.objects.iter().any(|o| o.pos.x == x && o.pos.y == y)
    }
    fn near_protected(&self, x: i32, y: i32, r: i32) -> bool {
        self.protected
            .iter()
            .any(|p| (p.x - x).abs() <= r && (p.y - y).abs() <= r)
    }
    /// Natural ground (grass and the like) that decoration may replace.
    fn is_soft(t: Terrain) -> bool {
        matches!(
            t,
            Terrain::Grass
                | Terrain::DarkGrass
                | Terrain::Swamp
                | Terrain::Sand
                | Terrain::BlightAsh
        )
    }

    /// Replace natural ground with another ground type.
    fn ground(&mut self, x: i32, y: i32, t: Terrain) {
        if let Some(i) = Self::idx(x, y) {
            if Self::is_soft(self.tiles[i]) {
                self.tiles[i] = t;
            }
        }
    }
    /// Paint water or sand over natural ground (lakes, coast), keeping objects' tiles dry.
    fn water(&mut self, x: i32, y: i32) {
        if !self.occupied(x, y) && !self.near_protected(x, y, 1) {
            self.ground(x, y, Terrain::Water);
        }
    }
    /// Place blocking terrain unless it would cover a road, an object or a protected spot.
    fn block(&mut self, x: i32, y: i32, t: Terrain) {
        let Some(i) = Self::idx(x, y) else { return };
        let here = self.tiles[i];
        let ok = Self::is_soft(here)
            || matches!(
                here,
                Terrain::StoneFloor | Terrain::WoodFloor | Terrain::Wheat
            );
        if ok && !self.occupied(x, y) && !self.near_protected(x, y, 0) {
            self.tiles[i] = t;
        }
    }
    fn object(&mut self, x: i32, y: i32, kind: ObjectKind) {
        let Some(t) = self.get(x, y) else { return };
        if !Self::is_soft(t) || self.occupied(x, y) || self.near_protected(x, y, 1) {
            return;
        }
        // Keep a ring of space so nothing gets boxed in.
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ] {
            if self.occupied(x + dx, y + dy) {
                return;
            }
            if let Some(n) = self.get(x + dx, y + dy) {
                if !n.is_walkable() || matches!(n, Terrain::DirtPath | Terrain::Bridge) {
                    return;
                }
            }
        }
        self.objects.push(WorldObject {
            id: *self.next_id,
            kind,
            pos: TilePos::new(x, y),
            depleted_ticks: 0,
        });
        *self.next_id += 1;
    }

    fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: Terrain) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.ground(x, y, t);
            }
        }
    }
    fn path(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.min(y1)..=y0.max(y1) {
            for x in x0.min(x1)..=x0.max(x1) {
                if let Some(i) = Self::idx(x, y) {
                    if Self::is_soft(self.tiles[i]) || self.tiles[i] == Terrain::Wheat {
                        self.tiles[i] = Terrain::DirtPath;
                    }
                }
            }
        }
    }
    /// A rectangle of blocking terrain with gaps where `open` says so.
    fn ring(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        t: Terrain,
        open: &dyn Fn(i32, i32) -> bool,
    ) {
        for x in x0..=x1 {
            for y in [y0, y1] {
                if !open(x, y) {
                    self.block(x, y, t);
                }
            }
        }
        for y in y0..=y1 {
            for x in [x0, x1] {
                if !open(x, y) {
                    self.block(x, y, t);
                }
            }
        }
    }
    /// A house: timber walls, a wooden floor, and a doorway at `door`.
    fn house(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, door: (i32, i32)) {
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                if let Some(i) = Self::idx(x, y) {
                    if Self::is_soft(self.tiles[i]) || self.tiles[i] == Terrain::StoneFloor {
                        self.tiles[i] = Terrain::WoodFloor;
                    }
                }
            }
        }
        self.ring(x0, y0, x1, y1, Terrain::HouseWall, &|x, y| (x, y) == door);
        if let Some(i) = Self::idx(door.0, door.1) {
            self.tiles[i] = Terrain::WoodFloor;
        }
    }
    /// A round tower of stone with a doorway.
    fn tower(&mut self, cx: i32, cy: i32, r: i32, door: (i32, i32)) {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt();
                if d < r as f32 - 0.5 {
                    if let Some(i) = Self::idx(x, y) {
                        if Self::is_soft(self.tiles[i]) {
                            self.tiles[i] = Terrain::StoneFloor;
                        }
                    }
                } else if d < r as f32 + 0.5 && (x, y) != door {
                    self.block(x, y, Terrain::CastleWall);
                }
            }
        }
        if let Some(i) = Self::idx(door.0, door.1) {
            self.tiles[i] = Terrain::StoneFloor;
        }
    }
    /// A rough blob of rock (hills, outcrops).
    fn rocks(&mut self, cx: i32, cy: i32, rx: i32, ry: i32) {
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let n = (hash(x, y) % 100) as f32 / 100.0;
                let d =
                    ((x - cx) as f32 / rx as f32).powi(2) + ((y - cy) as f32 / ry as f32).powi(2);
                if d + n * 0.35 < 1.0 {
                    self.block(x, y, Terrain::Rock);
                }
            }
        }
    }
    /// A loose wood: dark forest floor with trees scattered on it.
    fn forest(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, density: u32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                if self.get(x, y) == Some(Terrain::Grass) {
                    self.ground(x, y, Terrain::DarkGrass);
                }
            }
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let h = hash(x, y);
                if h % 100 < density {
                    let kind = match h % 7 {
                        0 => ObjectKind::OakTree,
                        _ => ObjectKind::Tree,
                    };
                    self.object(x, y, kind);
                }
            }
        }
    }
}

/// Dress the map. Called by `World::new` after the towns and skilling spots are placed.
pub fn paint(tiles: &mut [Terrain], objects: &mut Vec<WorldObject>, next_id: &mut usize) {
    let protected = PROTECTED
        .iter()
        .map(|&(x, y)| TilePos::new(x, y))
        .chain([crate::pvm::EMBER_PIT_ENTRANCE, crate::pvm::EMBER_PIT_ARENA])
        .collect();
    let mut p = Painter {
        tiles,
        objects,
        next_id,
        protected,
    };

    // ------------------------------------------------------------ coastline (west and south)
    for y in 27..MAP_HEIGHT {
        let wobble = (hash(0, y / 4) % 2) as i32;
        for x in 0..=1 + wobble {
            p.water(x, y);
        }
        p.ground(2 + wobble, y, Terrain::Sand);
        p.ground(3 + wobble, y, Terrain::Sand);
    }
    for x in 0..MAP_WIDTH {
        let wobble = (hash(x / 5, 7) % 2) as i32;
        for y in MAP_HEIGHT - 2 - wobble..MAP_HEIGHT {
            p.water(x, y);
        }
        p.ground(x, MAP_HEIGHT - 3 - wobble, Terrain::Sand);
        p.ground(x, MAP_HEIGHT - 4 - wobble, Terrain::Sand);
    }

    // ------------------------------------------------------------ the Blightlands: ruins and rock
    // A ruined fort: broken walls with wide gaps.
    p.ring(40, 3, 53, 10, Terrain::CastleWall, &|x, y| {
        (x + y) % 5 == 0 || x == 46 || x == 47 || y == 6
    });
    for (cx, cy, rx, ry) in [
        (82, 20, 3, 2),
        (102, 5, 3, 2),
        (55, 3, 2, 1),
        (33, 3, 2, 2),
        (88, 23, 2, 1),
        (122, 4, 3, 2),
    ] {
        p.rocks(cx, cy, rx, ry);
    }
    // Lava pools.
    for (cx, cy) in [(78, 8), (105, 22), (48, 22)] {
        for y in cy - 1..=cy + 1 {
            for x in cx - 2..=cx + 2 {
                if !p.near_protected(x, y, 1) {
                    p.ground(x, y, Terrain::BlightDitch);
                }
            }
        }
    }
    // Ruined pillars along the ditch.
    for x in (6..124).step_by(9) {
        p.block(x, 24, Terrain::CastleWall);
    }

    // ------------------------------------------------------------ Western Woods
    p.forest(4, 28, 22, 52, 40);
    p.forest(4, 66, 20, 92, 30);

    // ------------------------------------------------------------ Edgemere
    // The bank gets walls and a door; two houses and a small hall stand beside it.
    p.ring(29, 29, 37, 36, Terrain::CastleWall, &|x, y| {
        y == 36 && (32..=34).contains(&x)
    });
    p.path(33, 37, 37, 38);
    p.house(21, 30, 27, 36, (27, 33));
    p.path(28, 33, 28, 33);
    p.house(30, 40, 36, 46, (33, 40));
    p.path(33, 39, 37, 39);
    p.house(21, 39, 26, 44, (26, 41));

    // ------------------------------------------------------------ Raiders' Camp palisade
    p.ring(22, 53, 36, 67, Terrain::Fence, &|x, y| {
        (y == 60 || y == 61) || ((29..=30).contains(&x) && y == 53)
    });
    p.block(32, 56, Terrain::HouseWall);
    p.block(33, 56, Terrain::HouseWall);
    p.block(25, 65, Terrain::HouseWall);
    p.block(26, 65, Terrain::HouseWall);

    // ------------------------------------------------------------ Trading Post approach
    p.path(66, 49, 67, 59);
    for (x, y) in [(56, 31), (78, 31), (56, 50), (78, 49)] {
        p.object(x, y, ObjectKind::OakTree);
    }

    // ------------------------------------------------------------ Ashford: walls, gates, bank, houses, fountain
    p.ring(74, 50, 107, 77, Terrain::CastleWall, &|x, y| {
        (x == 74 && (59..=62).contains(&y))
            || (y == 77 && (88..=92).contains(&x))
            || (y == 50 && (88..=91).contains(&x))
            || (x == 107 && (63..=65).contains(&y))
    });
    p.fill(75, 51, 106, 51, Terrain::StoneFloor);
    p.fill(75, 77, 106, 77, Terrain::StoneFloor);
    for y in 51..=76 {
        p.ground(75, y, Terrain::StoneFloor);
        p.ground(106, y, Terrain::StoneFloor);
    }
    // Ashford bank hall around the booths.
    p.ring(76, 53, 84, 58, Terrain::HouseWall, &|x, y| {
        y == 58 && (79..=81).contains(&x)
    });
    p.house(95, 67, 101, 73, (95, 70));
    p.house(98, 57, 105, 63, (101, 63));
    p.house(76, 66, 81, 72, (81, 69));
    for y in 68..=70 {
        for x in 89..=91 {
            if let Some(i) = Painter::idx(x, y) {
                p.tiles[i] = Terrain::Water;
            }
        }
    }
    p.path(88, 78, 92, 79);
    p.path(89, 46, 90, 49);
    p.path(108, 63, 118, 64);

    // ------------------------------------------------------------ farms
    // Sheep pen by the cow field.
    p.ring(52, 99, 61, 104, Terrain::Fence, &|x, y| {
        x == 52 && (101..=102).contains(&y)
    });
    // Wheat fields with a fence and a gate onto the road, and a mill house.
    p.fill(67, 110, 81, 124, Terrain::Wheat);
    p.ring(66, 109, 82, 125, Terrain::Fence, &|x, _y| {
        (73..=74).contains(&x)
    });
    p.path(73, 108, 74, 109);
    p.path(73, 110, 74, 124);
    p.house(84, 112, 89, 117, (84, 114));
    p.path(82, 114, 83, 114);

    // ------------------------------------------------------------ Millbrook
    // Corner towers on the castle.
    for (x, y) in [(14, 96), (32, 96), (14, 116), (31, 116)] {
        for dy in 0..2 {
            for dx in 0..2 {
                p.block(x + dx, y + dy, Terrain::CastleWall);
            }
        }
    }
    // The kitchen: an inner wall with a doorway.
    for x in 17..=24 {
        if x != 22 {
            p.block(x, 108, Terrain::CastleWall);
        }
    }
    for y in 109..=115 {
        if y != 112 {
            p.block(25, y, Terrain::CastleWall);
        }
    }
    // Townhouses and the chapel south of the road.
    p.house(37, 113, 42, 118, (39, 113));
    p.house(34, 120, 42, 126, (38, 120));
    p.path(38, 119, 39, 119);
    p.path(39, 109, 39, 112);
    // A little graveyard behind the chapel: headstones as low rock.
    for (x, y) in [(28, 120), (30, 120), (28, 123), (30, 124), (32, 122)] {
        p.block(x, y, Terrain::Rock);
    }

    // ------------------------------------------------------------ Fenwick
    p.house(3, 117, 8, 122, (8, 119));
    p.house(4, 130, 8, 135, (8, 132));
    p.path(9, 119, 9, 127);
    p.path(9, 132, 9, 129);

    // ------------------------------------------------------------ swamp south of Millbrook
    for y in 130..MAP_HEIGHT {
        for x in 18..=46 {
            if p.get(x, y) == Some(Terrain::Grass) && hash(x, y) % 100 < 85 {
                p.ground(x, y, Terrain::Swamp);
            }
        }
    }
    for (cx, cy) in [(22, 150), (40, 136), (44, 150)] {
        for y in cy - 1..=cy + 1 {
            for x in cx - 2..=cx + 2 {
                p.water(x, y);
            }
        }
    }

    // ------------------------------------------------------------ Tidewatch Tower on the coast
    p.tower(10, 150, 4, (14, 150));
    p.path(15, 150, 17, 150);
    p.path(17, 130, 17, 150);

    // ------------------------------------------------------------ Duskwater Lake
    for y in 128..=144 {
        for x in 54..=74 {
            let d = ((x - 64) as f32 / 9.0).powi(2) + ((y - 136) as f32 / 7.0).powi(2);
            if d < 1.0 {
                p.water(x, y);
            } else if d < 1.35 {
                p.ground(x, y, Terrain::Sand);
            }
        }
    }
    p.forest(50, 118, 64, 128, 25);
    p.forest(66, 140, 80, 152, 30);

    // ------------------------------------------------------------ Eastwood (south of Ashford)
    p.forest(78, 82, 104, 104, 35);
    p.path(89, 80, 90, 117);

    // ------------------------------------------------------------ Sunscour Desert behind a ridge
    for y in 104..MAP_HEIGHT {
        for x in 96..MAP_WIDTH {
            p.ground(x, y, Terrain::Sand);
        }
    }
    for y in 104..MAP_HEIGHT - 4 {
        if !(116..=119).contains(&y) {
            p.block(94, y, Terrain::Rock);
            p.block(95, y, Terrain::Rock);
        }
    }
    p.path(90, 117, 100, 118);
    // The crypt yard and the volcanic ground around the Ember Pits.
    p.fill(101, 119, 115, 130, Terrain::StoneFloor);
    for y in 134..=150 {
        for x in 101..=116 {
            let d = ((x - 108) as f32 / 8.0).powi(2) + ((y - 142) as f32 / 8.0).powi(2);
            if d < 1.0 {
                p.ground(x, y, Terrain::BlightAsh);
            }
        }
    }
    for (cx, cy, rx, ry) in [
        (120, 113, 2, 2),
        (100, 152, 2, 1),
        (122, 141, 2, 2),
        (116, 106, 3, 1),
        (124, 128, 2, 3),
    ] {
        p.rocks(cx, cy, rx, ry);
    }
    // Dunerest, a desert outpost.
    p.house(113, 149, 122, 155, (113, 152));
    p.house(105, 152, 110, 155, (107, 152));
    p.path(100, 118, 101, 152);
    p.path(101, 152, 112, 152);

    // ------------------------------------------------------------ eastern hills
    p.rocks(118, 44, 4, 3);
    p.rocks(122, 80, 3, 5);
    p.rocks(112, 92, 2, 2);
    p.forest(50, 64, 64, 76, 18);
    p.forest(78, 30, 96, 44, 16);

    // ------------------------------------------------------------ lone trees and boulders on open grass
    for y in 28..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            if p.get(x, y) == Some(Terrain::Grass) {
                match hash(x * 3 + 1, y * 5 + 2) % 1000 {
                    0..=13 => p.object(x, y, ObjectKind::Tree),
                    14..=16 => p.object(x, y, ObjectKind::OakTree),
                    17..=18 => p.block(x, y, Terrain::Rock),
                    _ => {}
                }
            }
        }
    }
    p.forest(108, 30, 126, 40, 30);
    p.forest(110, 66, 126, 76, 30);
}

#[cfg(test)]
mod tests {
    use crate::GameState;
    use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos};
    use std::collections::VecDeque;

    /// Every NPC, bot, object and protected spot can still be reached on foot from Millbrook
    /// (the walled throne room is entered by its door, so it is skipped).
    #[test]
    fn everything_is_reachable_on_foot() {
        let g = GameState::new_headless();
        let w = &g.world;
        let idx = |p: TilePos| (p.y * MAP_WIDTH + p.x) as usize;
        let mut seen = vec![false; (MAP_WIDTH * MAP_HEIGHT) as usize];
        let start = TilePos::new(34, 107);
        let mut q = VecDeque::from([start]);
        seen[idx(start)] = true;
        while let Some(p) = q.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = TilePos::new(p.x + dx, p.y + dy);
                if n.x < 0 || n.y < 0 || n.x >= MAP_WIDTH || n.y >= MAP_HEIGHT || seen[idx(n)] {
                    continue;
                }
                if w.is_tile_walkable(n) {
                    seen[idx(n)] = true;
                    q.push_back(n);
                }
            }
        }
        let near = |p: TilePos| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    n.x >= 0 && n.y >= 0 && n.x < MAP_WIDTH && n.y < MAP_HEIGHT && seen[idx(n)]
                })
            })
        };
        let mut bad = Vec::new();
        let skip = |p: TilePos| crate::keep::in_throne_room(p);
        for n in &g.npcs {
            if !skip(n.pos) && !near(n.pos) {
                bad.push(format!("npc {:?} at {:?}", n.kind, n.pos));
            }
        }
        for b in &g.bots {
            if !near(b.pos) {
                bad.push(format!("bot {} at {:?}", b.name, b.pos));
            }
        }
        for o in &w.objects {
            if !skip(o.pos) && !near(o.pos) {
                bad.push(format!("object {:?} at {:?}", o.kind, o.pos));
            }
        }
        for &(x, y) in super::PROTECTED {
            let p = TilePos::new(x, y);
            if !skip(p) && !near(p) {
                bad.push(format!("protected spot {:?}", p));
            }
        }
        assert!(bad.is_empty(), "unreachable:\n{}", bad.join("\n"));
    }
}
