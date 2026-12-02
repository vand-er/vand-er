use crate::types::{ItemStack, MAP_HEIGHT, MAP_WIDTH, TilePos};
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terrain {
    Grass,
    DirtPath,
    StoneFloor,
    Water,
    #[allow(dead_code)]
    Sand,
    Bridge,
    CastleWall,
    BlightAsh,
    BlightDitch,
    /// Forest floor.
    DarkGrass,
    Swamp,
    Wheat,
    /// Inside houses.
    WoodFloor,
    /// Hills, outcrops and headstones.
    Rock,
    /// Timber-framed house walls.
    HouseWall,
    /// Wooden fences around farms and camps.
    Fence,
}

impl Terrain {
    pub fn is_walkable(self) -> bool {
        !matches!(
            self,
            Terrain::Water
                | Terrain::CastleWall
                | Terrain::Rock
                | Terrain::HouseWall
                | Terrain::Fence
        )
    }
    /// Tall terrain that blocks line of sight (fences and water don't).
    pub fn blocks_sight(self) -> bool {
        matches!(
            self,
            Terrain::CastleWall | Terrain::Rock | Terrain::HouseWall
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    EmberPitEntrance,
    AirRunebindingAltar,
    SilkStall,
    AgilityLogBalance,
    FarmingHerbPatch,
    CryptChest,
    KeepDoor,
    Tree,
    OakTree,
    WillowTree,
    CopperRock,
    TinRock,
    IronRock,
    FishingSpotNet,
    CookingRange,
    BankBooth,
    Altar,
    GateClosed,
    GateOpen,
    Fire,
    Anvil,
    Furnace,
    MarketBooth,
}

impl ObjectKind {
    pub fn name(self) -> &'static str {
        match self {
            ObjectKind::Tree => "Tree",
            ObjectKind::OakTree => "Oak",
            ObjectKind::WillowTree => "Willow",
            ObjectKind::CopperRock => "Copper rocks",
            ObjectKind::TinRock => "Tin rocks",
            ObjectKind::IronRock => "Iron rocks",
            ObjectKind::FishingSpotNet => "Fishing spot",
            ObjectKind::CookingRange => "Cooking range",
            ObjectKind::BankBooth => "Bank booth",
            ObjectKind::Altar => "Altar",
            ObjectKind::GateClosed | ObjectKind::GateOpen => "Gate",
            ObjectKind::Fire => "Fire",
            ObjectKind::Anvil => "Anvil",
            ObjectKind::Furnace => "Furnace",
            ObjectKind::MarketBooth => "Trading Post booth",
            ObjectKind::CryptChest => "Crypt chest",
            ObjectKind::KeepDoor => "Keep Door",
            ObjectKind::EmberPitEntrance => "Ember Pit entrance",
            ObjectKind::AirRunebindingAltar => "Air altar",
            ObjectKind::SilkStall => "Silk stall",
            ObjectKind::AgilityLogBalance => "Log balance",
            ObjectKind::FarmingHerbPatch => "Herb patch",
        }
    }

    pub fn default_action(self) -> &'static str {
        match self {
            ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => "Chop down",
            ObjectKind::CopperRock | ObjectKind::TinRock | ObjectKind::IronRock => "Mine",
            ObjectKind::FishingSpotNet => "Net",
            ObjectKind::CookingRange | ObjectKind::Fire => "Cook",
            ObjectKind::BankBooth => "Bank",
            ObjectKind::Altar => "Pray-at",
            ObjectKind::GateClosed => "Open",
            ObjectKind::GateOpen => "Close",
            ObjectKind::Anvil => "Smith",
            ObjectKind::Furnace => "Smelt",
            ObjectKind::MarketBooth => "Exchange",
            ObjectKind::CryptChest => "Open",
            ObjectKind::KeepDoor => "Open",
            ObjectKind::EmberPitEntrance => "Enter",
            ObjectKind::AirRunebindingAltar => "Craft-rune",
            ObjectKind::SilkStall => "Steal-from",
            ObjectKind::AgilityLogBalance => "Walk-across",
            ObjectKind::FarmingHerbPatch => "Plant",
        }
    }

    pub fn blocks_movement(self) -> bool {
        !matches!(
            self,
            ObjectKind::FishingSpotNet
                | ObjectKind::GateOpen
                | ObjectKind::Fire
                | ObjectKind::AgilityLogBalance
                | ObjectKind::FarmingHerbPatch
        )
    }
}

#[derive(Debug, Clone)]
pub struct WorldObject {
    pub id: usize,
    pub kind: ObjectKind,
    pub pos: TilePos,
    pub depleted_ticks: u32,
}

#[derive(Debug, Clone)]
pub struct GroundItem {
    pub id: usize,
    pub stack: ItemStack,
    pub pos: TilePos,
    pub despawn_ticks: u32,
}

pub struct World {
    pub tiles: Vec<Terrain>,
    pub objects: Vec<WorldObject>,
    pub ground_items: Vec<GroundItem>,
    pub next_ground_id: usize,
    pub region_names: Vec<(TilePos, &'static str)>,
    /// Tiles blocked by objects, rebuilt every tick (pathfinding hot path).
    pub blocked: Vec<bool>,
    /// Remaining burn time of lit fires, by object id.
    pub fire_ttl: std::collections::HashMap<usize, u32>,
    pub next_fire_id: usize,
}

impl World {
    pub fn new() -> Self {
        let mut tiles = vec![Terrain::Grass; (MAP_WIDTH * MAP_HEIGHT) as usize];
        let mut objects = Vec::new();
        let mut next_obj_id = 1;

        let set_tile = |tiles: &mut Vec<Terrain>, x: i32, y: i32, t: Terrain| {
            if x >= 0 && y >= 0 && x < MAP_WIDTH && y < MAP_HEIGHT {
                tiles[(y * MAP_WIDTH + x) as usize] = t;
            }
        };

        // ============================================================
        // 1. BLIGHTLANDS (North: y = 0..26, Blightlands Ditch at y = 26)
        // ============================================================
        for y in 0..26 {
            for x in 0..MAP_WIDTH {
                set_tile(&mut tiles, x, y, Terrain::BlightAsh);
            }
        }
        for x in 0..MAP_WIDTH {
            set_tile(&mut tiles, x, 26, Terrain::BlightDitch);
        }

        // ============================================================
        // 2. RIVER MILL (North-South from y = 27..160 around x = 44..48)
        // ============================================================
        for y in 27..MAP_HEIGHT {
            let meander = ((y as f32 * 0.10).sin() * 2.0) as i32;
            for dx in 0..4 {
                set_tile(&mut tiles, 44 + meander + dx, y, Terrain::Water);
            }
        }

        // ============================================================
        // 3. EDGEMERE & RAIDERS' CAMP (West of River Mill: y = 28..72)
        // ============================================================
        // Edgemere Bank (x = 30..36, y = 30..35)
        for y in 30..=35 {
            for x in 30..=36 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }
        for bx in [31, 33, 35] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::BankBooth,
                pos: TilePos::new(bx, 31),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        // Raiders' Camp Longhouse (x = 24..34, y = 55..65)
        for y in 55..=65 {
            for x in 24..=34 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }

        // ============================================================
        // 4. ASHFORD SQUARE & TRADING POST (East of River Mill: y = 30..75)
        // ============================================================
        // Trading Post Plaza (x = 58..76, y = 32..48)
        for y in 32..=48 {
            for x in 58..=76 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }
        for gx in [64, 67, 70] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::MarketBooth,
                pos: TilePos::new(gx, 40),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }

        // Ashford Central Square & West Bank (x = 76..106, y = 52..76)
        for y in 52..=76 {
            for x in 76..=106 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }
        // Ashford West Bank booths
        for bx in [78, 80, 82] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::BankBooth,
                pos: TilePos::new(bx, 56),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        // Ashford Anvil & Altar
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Anvil,
            pos: TilePos::new(84, 64),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Altar,
            pos: TilePos::new(102, 55),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        // ============================================================
        // 5. MILLBROOK KEEP (South-West: x = 16..32, y = 98..116)
        // ============================================================
        for y in 98..=116 {
            for x in 16..=32 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }
        // Warlord's Keep throne room: walled in, entered only through the Keep Door.
        for x in 113..=123 {
            set_tile(&mut tiles, x, 11, Terrain::CastleWall);
            set_tile(&mut tiles, x, 21, Terrain::CastleWall);
        }
        for y in 11..=21 {
            set_tile(&mut tiles, 113, y, Terrain::CastleWall);
            set_tile(&mut tiles, 123, y, Terrain::CastleWall);
        }
        for x in 16..=32 {
            set_tile(&mut tiles, x, 98, Terrain::CastleWall);
            set_tile(&mut tiles, x, 116, Terrain::CastleWall);
        }
        for y in 98..=116 {
            set_tile(&mut tiles, 16, y, Terrain::CastleWall);
            if !(105..=109).contains(&y) {
                set_tile(&mut tiles, 32, y, Terrain::CastleWall);
            }
        }
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::CookingRange,
            pos: TilePos::new(20, 113),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Altar,
            pos: TilePos::new(20, 101),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        // ============================================================
        // 6. MAIN ROADS & BRIDGES CONNECTING ALL CITIES
        // ============================================================
        // North-South Grand Highway (x = 38..39, y = 26..142)
        for y in 26..=142 {
            set_tile(&mut tiles, 38, y, Terrain::DirtPath);
            set_tile(&mut tiles, 39, y, Terrain::DirtPath);
        }
        // Millbrook East-West Road & Bridge (y = 106..107)
        for x in 32..=96 {
            set_tile(&mut tiles, x, 106, Terrain::DirtPath);
            set_tile(&mut tiles, x, 107, Terrain::DirtPath);
        }
        for x in 42..=51 {
            set_tile(&mut tiles, x, 106, Terrain::Bridge);
            set_tile(&mut tiles, x, 107, Terrain::Bridge);
        }
        // Raiders' Camp -> Ashford Bridge & Road (y = 60..61)
        for x in 34..=92 {
            set_tile(&mut tiles, x, 60, Terrain::DirtPath);
            set_tile(&mut tiles, x, 61, Terrain::DirtPath);
        }
        for x in 42..=51 {
            set_tile(&mut tiles, x, 60, Terrain::Bridge);
            set_tile(&mut tiles, x, 61, Terrain::Bridge);
        }
        // Road to Fenwick Village (y = 128..129)
        for x in 8..=38 {
            set_tile(&mut tiles, x, 128, Terrain::DirtPath);
            set_tile(&mut tiles, x, 129, Terrain::DirtPath);
        }

        // ============================================================
        // 7. FENWICK VILLAGE BANK & WILLOWS (x = 10..18, y = 122..144)
        // ============================================================
        for y in 122..=127 {
            for x in 10..=18 {
                set_tile(&mut tiles, x, y, Terrain::StoneFloor);
            }
        }
        for bx in [12, 14, 16] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::BankBooth,

                pos: TilePos::new(bx, 123),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        for y in 134..=144 {
            for x in 10..=17 {
                set_tile(&mut tiles, x, y, Terrain::Water);
            }
        }
        for wy in [133, 136, 139, 142] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::WillowTree,
                pos: TilePos::new(19, wy),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        // ============================================================
        // 8. MILLBROOK MARSH MINING & FISHING (y = 138..154)
        // ============================================================
        for y in 146..=154 {
            for x in 26..=40 {
                set_tile(&mut tiles, x, y, Terrain::Water);
            }
        }
        for fx in [28, 32, 36] {
            objects.push(WorldObject {
                id: next_obj_id,
                kind: ObjectKind::FishingSpotNet,
                pos: TilePos::new(fx, 146),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        let rocks = [
            (23, 138, ObjectKind::CopperRock),
            (24, 140, ObjectKind::CopperRock),
            (22, 142, ObjectKind::TinRock),
            (24, 143, ObjectKind::TinRock),
            (21, 145, ObjectKind::IronRock),
            (88, 78, ObjectKind::IronRock),
            (90, 79, ObjectKind::CopperRock),
            (91, 81, ObjectKind::TinRock),
        ];
        for (rx, ry, kind) in rocks {
            objects.push(WorldObject {
                id: next_obj_id,
                kind,
                pos: TilePos::new(rx, ry),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        // ============================================================
        // 9. MILLBROOK COW PASTURE & FURNACE
        // ============================================================
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Furnace,
            pos: TilePos::new(33, 118),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        for x in 56..=78 {
            set_tile(&mut tiles, x, 80, Terrain::CastleWall);
            if x != 64 {
                set_tile(&mut tiles, x, 98, Terrain::CastleWall);
            }
        }
        for y in 80..=98 {
            set_tile(&mut tiles, 56, y, Terrain::CastleWall);
            set_tile(&mut tiles, 78, y, Terrain::CastleWall);
        }
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::GateOpen,
            pos: TilePos::new(64, 98),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        // Trees across Driftmoor
        let tree_coords = [
            (26, 90, ObjectKind::Tree),
            (30, 87, ObjectKind::OakTree),
            (34, 92, ObjectKind::Tree),
            (28, 122, ObjectKind::Tree),
            (24, 125, ObjectKind::OakTree),
            (53, 112, ObjectKind::Tree),
            (58, 116, ObjectKind::OakTree),
            (63, 111, ObjectKind::Tree),
            (54, 46, ObjectKind::OakTree),
            (52, 52, ObjectKind::Tree),
            (108, 62, ObjectKind::OakTree),
            (110, 68, ObjectKind::Tree),
            (24, 42, ObjectKind::Tree),
        ];
        for (tx, ty, kind) in tree_coords {
            objects.push(WorldObject {
                id: next_obj_id,
                kind,
                pos: TilePos::new(tx, ty),
                depleted_ticks: 0,
            });
            next_obj_id += 1;
        }
        let region_names = vec![
            (TilePos::new(64, 12), "Blightlands (PvP Zone!)"),
            (TilePos::new(34, 33), "Edgemere"),
            (TilePos::new(29, 60), "Raiders' Camp"),
            (TilePos::new(67, 40), "Trading Post"),
            (TilePos::new(90, 64), "Ashford Square"),
            (TilePos::new(24, 107), "Millbrook Castle"),
            (TilePos::new(37, 107), "Millbrook Courtyard"),
            (TilePos::new(14, 126), "Fenwick Village"),
            (TilePos::new(30, 142), "Millbrook Marsh"),
            (TilePos::new(66, 89), "Millbrook Cow Field"),
        ];
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::CryptChest,
            pos: TilePos::new(108, 120),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::KeepDoor,
            pos: TilePos::new(112, 16),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        // Air Runebinding Altar (South of Whitecliff/Millbrook path: 34, 112)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::AirRunebindingAltar,
            pos: TilePos::new(34, 112),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        // Ashford Square Silk Stall (Thieving: 88, 62)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::SilkStall,
            pos: TilePos::new(88, 62),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        // Millbrook Agility Log Balance (36, 102)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::AgilityLogBalance,
            pos: TilePos::new(36, 102),
            depleted_ticks: 0,
        });
        next_obj_id += 1;

        // Millbrook Farming Herb Patch (31, 112)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::FarmingHerbPatch,
            pos: TilePos::new(31, 112),
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::EmberPitEntrance,
            pos: crate::pvm::EMBER_PIT_ENTRANCE,
            depleted_ticks: 0,
        });
        next_obj_id += 1;
        let mut region_names = region_names;
        crate::landscape::paint(&mut tiles, &mut objects, &mut next_obj_id);
        region_names.extend(
            crate::landscape::REGIONS
                .iter()
                .map(|&((x, y), n)| (TilePos::new(x, y), n)),
        );
        let mut world = Self {
            tiles,
            objects,
            ground_items: Vec::new(),
            next_ground_id: 1,
            region_names,
            blocked: Vec::new(),
            fire_ttl: std::collections::HashMap::new(),
            next_fire_id: 100_000,
        };
        world.rebuild_blocked();
        world
    }
    pub fn is_blightlands(&self, pos: TilePos) -> bool {
        // The Banner Clash arena is fenced off from the Blightlands free-for-all.
        pos.y < 26 && !crate::banner_clash::in_arena(pos)
    }
    pub fn blight_level(&self, pos: TilePos) -> u32 {
        if pos.y >= 26 {
            0
        } else {
            ((26 - pos.y) as u32 / 2) + 1
        }
    }
    pub fn get_terrain(&self, pos: TilePos) -> Terrain {
        if pos.x < 0 || pos.y < 0 || pos.x >= MAP_WIDTH || pos.y >= MAP_HEIGHT {
            return Terrain::Water;
        }
        self.tiles[(pos.y * MAP_WIDTH + pos.x) as usize]
    }
    pub fn is_tile_walkable(&self, pos: TilePos) -> bool {
        if !self.get_terrain(pos).is_walkable() {
            return false;
        }
        if self.blocked.is_empty() {
            return !self
                .objects
                .iter()
                .any(|o| o.pos == pos && o.kind.blocks_movement());
        }
        !self.blocked[(pos.y * MAP_WIDTH + pos.x) as usize]
    }
    pub fn object_at(&self, pos: TilePos) -> Option<&WorldObject> {
        self.objects.iter().find(|o| o.pos == pos)
    }
    pub fn object_at_mut(&mut self, id: usize) -> Option<&mut WorldObject> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
    /// True when nothing that blocks sight (castle walls) lies strictly between `a` and `b`.
    pub fn has_line_of_sight(&self, a: TilePos, b: TilePos) -> bool {
        let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
        let (sx, sy) = (
            if a.x < b.x { 1 } else { -1 },
            if a.y < b.y { 1 } else { -1 },
        );
        let (mut x, mut y, mut err) = (a.x, a.y, dx + dy);
        loop {
            if (x, y) == (b.x, b.y) {
                return true;
            }
            if (x, y) != (a.x, a.y) && self.get_terrain(TilePos::new(x, y)).blocks_sight() {
                return false;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }
    pub fn spawn_ground_item(&mut self, stack: ItemStack, pos: TilePos) {
        // Only stackable items share a pile; each non-stackable item lies on its own.
        if !stack.id.def().stackable {
            for _ in 0..stack.amount {
                self.push_ground_item(
                    ItemStack {
                        id: stack.id,
                        amount: 1,
                    },
                    pos,
                );
            }
            return;
        }
        if let Some(existing) = self
            .ground_items
            .iter_mut()
            .find(|g| g.pos == pos && g.stack.id == stack.id)
        {
            existing.stack.amount += stack.amount;
            existing.despawn_ticks = 200;
            return;
        }
        self.push_ground_item(stack, pos);
    }
    fn push_ground_item(&mut self, stack: ItemStack, pos: TilePos) {
        self.ground_items.push(GroundItem {
            id: self.next_ground_id,
            stack,
            pos,
            despawn_ticks: 200,
        });
        self.next_ground_id += 1;
    }
    pub fn rebuild_blocked(&mut self) {
        self.blocked = vec![false; (MAP_WIDTH * MAP_HEIGHT) as usize];
        for obj in &self.objects {
            if obj.kind.blocks_movement()
                && obj.pos.x >= 0
                && obj.pos.y >= 0
                && obj.pos.x < MAP_WIDTH
                && obj.pos.y < MAP_HEIGHT
            {
                self.blocked[(obj.pos.y * MAP_WIDTH + obj.pos.x) as usize] = true;
            }
        }
    }

    /// Lights a fire on a tile; it burns for about a minute.
    pub fn light_fire(&mut self, pos: TilePos) -> bool {
        if self.objects.iter().any(|o| o.pos == pos) {
            return false;
        }
        let id = self.next_fire_id;
        self.next_fire_id += 1;
        self.objects.push(WorldObject {
            id,
            kind: ObjectKind::Fire,
            pos,
            depleted_ticks: 0,
        });
        self.fire_ttl.insert(id, 100);
        true
    }

    pub fn tick(&mut self) {
        let mut burnt_out = Vec::new();
        for (id, ttl) in self.fire_ttl.iter_mut() {
            *ttl = ttl.saturating_sub(1);
            if *ttl == 0 {
                burnt_out.push(*id);
            }
        }
        for id in burnt_out {
            self.fire_ttl.remove(&id);
            self.objects.retain(|o| o.id != id);
        }
        self.rebuild_blocked();
        for obj in &mut self.objects {
            if obj.depleted_ticks > 0 {
                obj.depleted_ticks -= 1;
            }
        }
        self.ground_items.retain_mut(|g| {
            if g.despawn_ticks > 0 {
                g.despawn_ticks -= 1;
                g.despawn_ticks > 0
            } else {
                false
            }
        });
    }
    pub fn current_region(&self, pos: TilePos) -> &'static str {
        if self.is_blightlands(pos) {
            return "Blightlands (PvP Danger!)";
        }
        self.region_names
            .iter()
            .min_by_key(|(rpos, _)| pos.manhattan_distance(*rpos))
            .map(|(_, name)| *name)
            .unwrap_or("Driftmoor")
    }
    pub fn find_path(&self, start: TilePos, goal: TilePos, adjacent_ok: bool) -> VecDeque<TilePos> {
        if start == goal || (adjacent_ok && start.is_adjacent(goal)) {
            return VecDeque::new();
        }
        let mut queue = VecDeque::new();
        let mut came_from: HashMap<TilePos, TilePos> = HashMap::new();
        queue.push_back(start);
        came_from.insert(start, start);
        const DIRS: [(i32, i32); 8] = [
            (-1, 0),
            (1, 0),
            (0, 1),
            (0, -1),
            (-1, 1),
            (1, 1),
            (-1, -1),
            (1, -1),
        ];
        let mut found_end = None;
        let mut visited_count = 0;
        while let Some(curr) = queue.pop_front() {
            visited_count += 1;
            if visited_count > (MAP_WIDTH * MAP_HEIGHT) as usize {
                break;
            }
            if curr == goal || (adjacent_ok && curr.is_adjacent(goal)) {
                found_end = Some(curr);
                break;
            }
            for (dx, dy) in DIRS {
                let next = TilePos::new(curr.x + dx, curr.y + dy);
                if came_from.contains_key(&next) {
                    continue;
                }
                if next != goal && !self.is_tile_walkable(next) {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    let side_a = TilePos::new(curr.x + dx, curr.y);
                    let side_b = TilePos::new(curr.x, curr.y + dy);
                    if !self.is_tile_walkable(side_a) || !self.is_tile_walkable(side_b) {
                        continue;
                    }
                }
                came_from.insert(next, curr);
                queue.push_back(next);
            }
        }
        let mut path = VecDeque::new();
        if let Some(mut curr) = found_end {
            while curr != start {
                path.push_front(curr);
                curr = came_from[&curr];
            }
        }
        path
    }
}
