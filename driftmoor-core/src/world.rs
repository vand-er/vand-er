pub use crate::stalls::Wares;
use crate::types::{ItemId, ItemStack, TilePos, in_map, tile_index};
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
    Snow,
    /// Molten rock: impassable, but you can see over it.
    Lava,
    /// Dungeon floor and walls.
    CaveFloor,
    CaveWall,
}

impl Terrain {
    /// Colour on the minimap and the world map.
    pub fn map_rgb(self) -> (u8, u8, u8) {
        match self {
            Terrain::Grass => (62, 112, 46),
            Terrain::DirtPath => (128, 105, 72),
            Terrain::StoneFloor => (125, 125, 130),
            Terrain::Water => (38, 88, 165),
            Terrain::Sand => (195, 180, 118),
            Terrain::Bridge => (110, 72, 38),
            Terrain::CastleWall => (225, 225, 225),
            Terrain::BlightAsh => (72, 68, 66),
            Terrain::BlightDitch => (108, 70, 46),
            Terrain::DarkGrass => (38, 86, 32),
            Terrain::Swamp => (66, 80, 48),
            Terrain::Wheat => (205, 172, 80),
            Terrain::WoodFloor => (118, 80, 46),
            Terrain::Rock => (96, 90, 82),
            Terrain::HouseWall => (235, 228, 210),
            Terrain::Fence => (120, 80, 42),
            Terrain::Snow => (232, 236, 242),
            Terrain::Lava => (235, 95, 20),
            Terrain::CaveFloor => (82, 72, 62),
            Terrain::CaveWall => (28, 25, 22),
        }
    }

    pub fn is_walkable(self) -> bool {
        !matches!(
            self,
            Terrain::Water
                | Terrain::CastleWall
                | Terrain::Rock
                | Terrain::HouseWall
                | Terrain::Fence
                | Terrain::Lava
                | Terrain::CaveWall
        )
    }
    /// Walls and fences: drawn on the minimap as white lines.
    pub fn is_barrier(self) -> bool {
        matches!(
            self,
            Terrain::CastleWall | Terrain::HouseWall | Terrain::Fence
        )
    }

    /// Tall terrain that blocks line of sight (fences and water don't).
    pub fn blocks_sight(self) -> bool {
        matches!(
            self,
            Terrain::CastleWall | Terrain::Rock | Terrain::HouseWall | Terrain::CaveWall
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
    /// A gate that lets you through for a fee (Sandport's border gate).
    TollGate,
    Fire,
    Anvil,
    Furnace,
    MarketBooth,
    CoalRock,
    /// Where the player's lost items wait after a death (see `rules::death`).
    Grave,
    /// A laid box trap: `Set` waits for prey, `Caught` holds it, `Sprung` let it escape.
    BoxTrap(TrapState),
    /// Where furniture can be built (see `rules::construction`).
    BuildingPlot,
    /// A ladder, ship, spirit tree... see `World::stations`.
    Transport(TransportKind),
    /// A town well: a stone ring with a winch. Fills buckets (see `rules::water`).
    Well,
    /// One tile of a fountain's basin; a fountain is a rectangle of these.
    Fountain(Basin),
    /// A trader's stall you can browse (the silk stall is `SilkStall`). See `stalls`.
    MarketStall(Wares),
    /// A signpost at a road junction (an index into `World::signposts`). See `signposts`.
    Signpost(u16),
    /// A door in a wall: on its tile's `Side` edge, the doorway. See `walls`.
    Door(crate::walls::Side, crate::walls::DoorState),
    /// One end of an agility shortcut (an index into `World::shortcuts`). See `shortcuts`.
    Shortcut(crate::shortcuts::ShortcutKind, u16),
    /// Scenery dressing a boss arena: a sarcophagus, brazier, pillar... See `arenas`.
    ArenaProp(crate::arenas::Prop),
    /// One tile of a great outcrop of raw essence in the essence cavern: mined with any
    /// pickaxe, it never runs dry. See `essence_mine`.
    EssenceRock,
    /// The essence cavern's way out, back to Magus Hollis. See `essence_mine`.
    EssencePortal,
}

/// Where one fountain tile sits in its basin: the basin is `w` by `h` tiles and this is
/// tile (`dx`, `dy`) from its north-west corner. Kept small (at most 2 deep on one side)
/// so every tile can be reached from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Basin {
    pub w: u8,
    pub h: u8,
    pub dx: u8,
    pub dy: u8,
}

/// The different kinds of travel objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportKind {
    LadderDown,
    LadderUp,
    Trapdoor,
    StairsDown,
    StairsUp,
    CaveEntrance,
    CaveExit,
    Gangplank,
    SpiritTree,
    FairyRing,
    Glider,
    Canoe,
    Carpet,
    Minecart,
    Balloon,
    Obelisk,
    Lever,
    Portal,
}

impl TransportKind {
    pub fn name(self) -> &'static str {
        match self {
            TransportKind::LadderDown | TransportKind::LadderUp => "Ladder",
            TransportKind::Trapdoor => "Trapdoor",
            TransportKind::StairsDown | TransportKind::StairsUp => "Staircase",
            TransportKind::CaveEntrance => "Cave entrance",
            TransportKind::CaveExit => "Cave exit",
            TransportKind::Gangplank => "Gangplank",
            TransportKind::SpiritTree => "Spirit tree",
            TransportKind::FairyRing => "Fairy ring",
            TransportKind::Glider => "Glider",
            TransportKind::Canoe => "Canoe station",
            TransportKind::Carpet => "Carpet",
            TransportKind::Minecart => "Minecart",
            TransportKind::Balloon => "Balloon",
            TransportKind::Obelisk => "Obelisk",
            TransportKind::Lever => "Lever",
            TransportKind::Portal => "Portal",
        }
    }
    pub fn action(self) -> &'static str {
        match self {
            TransportKind::LadderDown | TransportKind::StairsDown | TransportKind::Trapdoor => {
                "Climb-down"
            }
            TransportKind::LadderUp | TransportKind::StairsUp => "Climb-up",
            TransportKind::CaveEntrance | TransportKind::Portal => "Enter",
            TransportKind::CaveExit => "Exit",
            TransportKind::Gangplank
            | TransportKind::Balloon
            | TransportKind::Glider
            | TransportKind::Carpet => "Travel",
            TransportKind::Minecart | TransportKind::Canoe => "Ride",
            TransportKind::SpiritTree | TransportKind::FairyRing => "Travel",
            TransportKind::Obelisk => "Activate",
            TransportKind::Lever => "Pull",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapState {
    Set,
    Caught,
    Sprung,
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
            ObjectKind::TollGate => "Toll gate",
            ObjectKind::Fire => "Fire",
            ObjectKind::Anvil => "Anvil",
            ObjectKind::BuildingPlot => "Building plot",
            ObjectKind::Furnace => "Furnace",
            ObjectKind::MarketBooth => "Trading Post booth",
            ObjectKind::CryptChest => "Crypt chest",
            ObjectKind::KeepDoor => "Keep Door",
            ObjectKind::EmberPitEntrance => "Ember Pit entrance",
            ObjectKind::AirRunebindingAltar => "Air altar",
            ObjectKind::SilkStall => "Silk stall",
            ObjectKind::AgilityLogBalance => "Log balance",
            ObjectKind::FarmingHerbPatch => "Herb patch",
            ObjectKind::CoalRock => "Coal rocks",
            ObjectKind::Grave => "Grave",
            ObjectKind::BoxTrap(TrapState::Caught) => "Shaking box trap",
            ObjectKind::BoxTrap(_) => "Box trap",
            ObjectKind::Transport(t) => t.name(),
            ObjectKind::Well => "Well",
            ObjectKind::Fountain(_) => "Fountain",
            ObjectKind::MarketStall(w) => w.stall_name(),
            ObjectKind::Signpost(_) => "Signpost",
            ObjectKind::Door(..) => "Door",
            ObjectKind::Shortcut(k, _) => k.name(),
            ObjectKind::ArenaProp(p) => p.name(),
            ObjectKind::EssenceRock => "Essence",
            ObjectKind::EssencePortal => "Portal",
        }
    }

    pub fn default_action(self) -> &'static str {
        match self {
            ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => "Chop down",
            ObjectKind::CopperRock
            | ObjectKind::TinRock
            | ObjectKind::IronRock
            | ObjectKind::CoalRock
            | ObjectKind::EssenceRock => "Mine",
            ObjectKind::FishingSpotNet => "Net",
            ObjectKind::CookingRange | ObjectKind::Fire => "Cook",
            ObjectKind::BankBooth => "Bank",
            ObjectKind::Altar => "Pray-at",
            ObjectKind::GateClosed => "Open",
            ObjectKind::GateOpen => "Close",
            ObjectKind::TollGate => "Pay-toll (10gp)",
            ObjectKind::Anvil => "Smith",
            ObjectKind::BuildingPlot => "Build",
            ObjectKind::Furnace => "Smelt",
            ObjectKind::MarketBooth => "Exchange",
            ObjectKind::CryptChest => "Open",
            ObjectKind::KeepDoor => "Open",
            ObjectKind::EmberPitEntrance => "Enter",
            ObjectKind::AirRunebindingAltar => "Craft-rune",
            ObjectKind::SilkStall => "Steal-from",
            ObjectKind::AgilityLogBalance => "Walk-across",
            ObjectKind::FarmingHerbPatch => "Plant",
            ObjectKind::Grave => "Loot",
            ObjectKind::BoxTrap(TrapState::Caught) => "Check",
            ObjectKind::BoxTrap(_) => "Dismantle",
            ObjectKind::Transport(t) => t.action(),
            ObjectKind::Well | ObjectKind::Fountain(_) => "Fill",
            ObjectKind::MarketStall(_) => "Browse",
            ObjectKind::Signpost(_) => "Read",
            ObjectKind::Door(_, crate::walls::DoorState::Closed) => "Open",
            ObjectKind::Door(..) => "Close",
            ObjectKind::Shortcut(k, _) => k.action(),
            ObjectKind::ArenaProp(p) => p.action(),
            ObjectKind::EssencePortal => "Use",
        }
    }

    /// Tall or solid scenery that blocks line of sight (and so ranged attacks and spells):
    /// trees, rocks, closed doors and gates, booths and stalls, furnaces.
    /// https://oldschool.runescape.wiki/w/Line_of_sight
    pub fn blocks_sight(self) -> bool {
        matches!(
            self,
            ObjectKind::Tree
                | ObjectKind::OakTree
                | ObjectKind::WillowTree
                | ObjectKind::CopperRock
                | ObjectKind::TinRock
                | ObjectKind::IronRock
                | ObjectKind::CoalRock
                | ObjectKind::EssenceRock
                | ObjectKind::GateClosed
                | ObjectKind::TollGate
                | ObjectKind::KeepDoor
                | ObjectKind::BankBooth
                | ObjectKind::MarketBooth
                | ObjectKind::SilkStall
                | ObjectKind::MarketStall(_)
                | ObjectKind::Furnace
        ) || matches!(self, ObjectKind::ArenaProp(p) if p.blocks_sight())
    }

    pub fn blocks_movement(self) -> bool {
        !matches!(
            self,
            ObjectKind::FishingSpotNet
                | ObjectKind::GateOpen
                | ObjectKind::Fire
                | ObjectKind::AgilityLogBalance
                | ObjectKind::Shortcut(..)
                | ObjectKind::FarmingHerbPatch
                | ObjectKind::Grave
                | ObjectKind::BoxTrap(_)
                | ObjectKind::Door(..)
                | ObjectKind::Transport(
                    TransportKind::Trapdoor
                        | TransportKind::FairyRing
                        | TransportKind::Obelisk
                        | TransportKind::Portal
                        | TransportKind::Carpet
                )
        ) && !matches!(self, ObjectKind::ArenaProp(p) if !p.blocks_movement())
    }
}

#[derive(Debug, Clone)]
pub struct WorldObject {
    pub id: usize,
    pub kind: ObjectKind,
    pub pos: TilePos,
    pub depleted_ticks: u32,
    /// Ticks an oak or willow has been cut since it last grew back.
    pub cut_ticks: u32,
    /// How long the current depletion lasts in all, for the respawn timer.
    pub depleted_total: u32,
}

impl WorldObject {
    /// Used up for `ticks`: a stump or empty rock until then.
    pub fn deplete(&mut self, ticks: u32) {
        self.depleted_ticks = ticks;
        self.depleted_total = ticks;
    }

    /// How much of the wait is left, 1 just depleted to 0 grown back.
    pub fn respawn_left(&self) -> f32 {
        if self.depleted_ticks == 0 || self.depleted_total == 0 {
            0.0
        } else {
            (self.depleted_ticks as f32 / self.depleted_total as f32).min(1.0)
        }
    }
}

/// The pile values (in coins) where loot moves up a colour tier: under the first is
/// plain, then three richer tiers.
pub const VALUE_TIERS: [u64; 3] = [1_000, 10_000, 100_000];

/// 0 for plain loot, up to 3 for a pile worth `VALUE_TIERS[2]` or more.
pub fn value_tier(value: u64) -> u8 {
    VALUE_TIERS.iter().filter(|&&t| value >= t).count() as u8
}

/// Ticks a dropped pile lies on the ground before it vanishes (2 minutes).
/// https://oldschool.runescape.wiki/w/Drop
pub const GROUND_ITEM_TICKS: u32 = 200;

#[derive(Debug, Clone)]
pub struct GroundItem {
    pub id: usize,
    pub stack: ItemStack,
    pub pos: TilePos,
    pub despawn_ticks: u32,
}

impl GroundItem {
    /// The share of its time on the ground still to go, 1 when just dropped; 0 for
    /// fixed spawns, which never vanish.
    pub fn despawn_left(&self) -> f32 {
        if self.despawn_ticks > GROUND_ITEM_TICKS {
            0.0
        } else {
            self.despawn_ticks as f32 / GROUND_ITEM_TICKS as f32
        }
    }

    /// The pile's worth in coins (each item's value times the amount).
    pub fn value(&self) -> u64 {
        self.stack.id.def().value as u64 * self.stack.amount as u64
    }

    /// True when the "Hide loot under" setting hides this pile (0 hides nothing).
    pub fn hidden_under(&self, threshold: u32) -> bool {
        threshold > 0 && self.value() < threshold as u64
    }
}

#[derive(Clone)]
pub struct World {
    pub tiles: Vec<Terrain>,
    /// Ground height at every tile corner, generated with the terrain and shared by every
    /// copy of the world. Drawing and click picking only: movement stays on the tile grid.
    pub heights: std::sync::Arc<crate::heightfield::Heightfield>,
    pub objects: Vec<WorldObject>,
    pub ground_items: Vec<GroundItem>,
    pub next_ground_id: usize,
    pub region_names: Vec<crate::worldgen::RegionName>,
    /// The collision grid (see `walls`): per tile, walls and closed doors on its edges and
    /// whether an object on it blocks movement or sight. Kept up as objects change.
    pub collision: Vec<u16>,
    /// Ticks until each opened door swings shut again, by object id.
    pub door_ttl: HashMap<usize, u32>,
    /// Remaining burn time of lit fires, by object id.
    pub fire_ttl: std::collections::HashMap<usize, u32>,
    /// Each fishing spot's (object id, home tile, ticks until it moves), set up on the
    /// first tick.
    pub spot_timers: Vec<(usize, TilePos, u32)>,
    /// Fishing spots that moved this tick (anyone fishing them stops).
    pub moved_spots: Vec<usize>,
    pub next_fire_id: usize,
    /// Transport stops (ships, ladders, spirit trees...).
    pub stations: Vec<crate::worldgen::Station>,
    /// Stairs and ladders between a building's floors (see `crate::floors`).
    pub climbs: Vec<crate::floors::Climb>,
    /// Items that lie in fixed spots and come back after being picked up.
    pub item_spawns: Vec<crate::worldgen::ItemSpawn>,
    /// Names on the world map.
    pub labels: Vec<crate::worldgen::MapLabel>,
    /// NPCs placed by world generation (on top of the original cast).
    pub npc_spawns: Vec<(crate::combat::NpcKind, TilePos)>,
    /// Shops placed by world generation.
    pub shops: Vec<crate::worldgen::ShopDef>,
    /// Signposts at road junctions (`ObjectKind::Signpost` indexes this).
    pub signposts: Vec<crate::signposts::Signpost>,
    /// Agility shortcuts (`ObjectKind::Shortcut` indexes this).
    pub shortcuts: Vec<crate::shortcuts::Shortcut>,
    /// The ship moored at each gangplank that has water to float one (see `moorings`).
    pub moorings: Vec<(TilePos, crate::moorings::Berth)>,
    /// Every building, with its footprint, doors and style (see `buildings`), shared by
    /// every copy of the world.
    pub buildings: std::sync::Arc<Vec<crate::buildings::Building>>,
    /// One roof per building, in the same order as `buildings` (see `roofs`).
    pub roofs: std::sync::Arc<Vec<crate::roofs::Roof>>,
    /// Named points other rules refer to (see `anchors`), shared by every copy of the world.
    pub anchors: std::sync::Arc<crate::anchors::Anchors>,
}

/// The Blightlands: from the ditch north to BLIGHT_NORTH, between BLIGHT_WEST and BLIGHT_EAST.
pub const BLIGHT_DITCH_Y: i32 = crate::worldgen::at(0, 3520).y;
pub const BLIGHT_NORTH: i32 = crate::worldgen::at(0, 3968).y;
pub const BLIGHT_WEST: i32 = crate::worldgen::at(2946, 0).x;
pub const BLIGHT_EAST: i32 = crate::worldgen::at(3392, 0).x;

/// The original 128 x 160 map, before it became part of the continent.
pub const LEGACY_W: i32 = 128;
pub const LEGACY_H: i32 = 160;

static TEMPLATE: std::sync::OnceLock<World> = std::sync::OnceLock::new();

/// How far a fishing spot can wander from where it started, on each axis.
pub const SPOT_ROAM: i32 = 4;

/// Ticks a lit fire burns: about one to two minutes, whatever the logs.
/// https://oldschool.runescape.wiki/w/Fire
fn fire_lifetime() -> u32 {
    crate::rng::gen_range(100, 199)
}

/// Ticks until a fishing spot moves.
fn spot_move_ticks() -> u32 {
    crate::rng::gen_range(250, 531)
}

/// How far (on each axis) the player's route search reaches from the player: 128x128.
const PLAYER_SEARCH: i32 = 64;
/// How far from an unreachable goal the player may end up instead: a 21x21 square.
const NEAREST_REACH: i32 = 10;
/// The order the player's search tries neighbours: W, E, S, N, SW, SE, NW, NE (south is +y).
const PLAYER_DIRS: [(i32, i32); 8] = [
    (-1, 0),
    (1, 0),
    (0, 1),
    (0, -1),
    (-1, 1),
    (1, 1),
    (-1, -1),
    (1, -1),
];

impl World {
    /// The world, generated once and cloned for each new game.
    pub fn new() -> Self {
        Self::template().clone()
    }

    /// The generated world every game starts from, built on first use.
    pub fn template() -> &'static World {
        TEMPLATE.get_or_init(|| {
            let built = crate::worldgen::generate();
            let mut world = Self {
                tiles: built.tiles,
                heights: std::sync::Arc::new(built.heights),
                objects: built.objects,
                ground_items: Vec::new(),
                next_ground_id: 1,
                region_names: built.regions,
                collision: built.walls,
                door_ttl: HashMap::new(),
                fire_ttl: std::collections::HashMap::new(),
                spot_timers: Vec::new(),
                moved_spots: Vec::new(),
                next_fire_id: 10_000_000.max(built.next_obj + 1),
                stations: built.stations,
                climbs: built.climbs,
                item_spawns: built.item_spawns,
                labels: built.labels,
                npc_spawns: built.spawns,
                shops: built.shops,
                signposts: built.signposts,
                shortcuts: built.shortcuts,
                moorings: Vec::new(),
                roofs: std::sync::Arc::new(built.buildings.iter().map(|b| b.roof()).collect()),
                buildings: std::sync::Arc::new(built.buildings),
                anchors: std::sync::Arc::new(built.anchors),
            };
            world.moorings = crate::moorings::moor_all(&world);
            world.rebuild_collision();
            world.tick_item_spawns(true);
            world
        })
    }

    /// Where the named anchor `name` is (see `anchors`). Panics, naming it, when no place
    /// declared it.
    pub fn anchor(&self, name: &str) -> TilePos {
        self.anchors.get(name)
    }

    /// Where the named anchor `name` is, or `None` when no place declared it.
    pub fn find_anchor(&self, name: &str) -> Option<TilePos> {
        self.anchors.find(name)
    }

    /// The original map: terrain (LEGACY_W x LEGACY_H), objects and region names, in
    /// original coordinates. World generation moves its towns into place.
    pub fn legacy_grid() -> (Vec<Terrain>, Vec<WorldObject>, Vec<(TilePos, &'static str)>) {
        const MAP_WIDTH: i32 = LEGACY_W;
        const MAP_HEIGHT: i32 = LEGACY_H;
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
                cut_ticks: 0,
                depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
            });
            next_obj_id += 1;
        }
        // Ashford Anvil & Altar
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Anvil,
            pos: TilePos::new(84, 64),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Altar,
            pos: TilePos::new(102, 55),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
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
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::Altar,
            pos: TilePos::new(20, 101),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
            cut_ticks: 0,
            depleted_total: 0,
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
            cut_ticks: 0,
            depleted_total: 0,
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
                cut_ticks: 0,
                depleted_total: 0,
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
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;

        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::KeepDoor,
            pos: TilePos::new(112, 16),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;
        // Air Runebinding Altar (South of Whitecliff/Millbrook path: 34, 112)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::AirRunebindingAltar,
            pos: TilePos::new(34, 112),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;

        // Ashford Square Silk Stall (Thieving: 88, 62)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::SilkStall,
            pos: TilePos::new(88, 62),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;

        // Millbrook Agility Log Balance (36, 102)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::AgilityLogBalance,
            pos: TilePos::new(36, 102),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;

        // Millbrook Farming Herb Patch (31, 112)
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::FarmingHerbPatch,
            pos: TilePos::new(31, 112),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;
        objects.push(WorldObject {
            id: next_obj_id,
            kind: ObjectKind::EmberPitEntrance,
            pos: TilePos::new(108, 139),
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        next_obj_id += 1;
        crate::landscape::paint(&mut tiles, &mut objects, &mut next_obj_id);
        // The Ember Pits arena (the waves spawn around 108,145): a scorched clearing
        // with lava seeping in at its edge, and nothing growing on it.
        let (cx, cy, rx, ry) = (108, 144, 7.0f32, 3.6f32);
        let in_pit =
            |x: i32, y: i32| ((x - cx) as f32 / rx).powi(2) + ((y - cy) as f32 / ry).powi(2) <= 1.0;
        for y in cy - 4..=147 {
            for x in cx - 7..=cx + 7 {
                if in_pit(x, y) {
                    set_tile(&mut tiles, x, y, Terrain::CaveFloor);
                }
            }
        }
        for (x, y) in [
            (101, 144),
            (102, 145),
            (102, 143),
            (115, 144),
            (114, 145),
            (114, 142),
            (104, 147),
            (112, 147),
            (111, 141),
        ] {
            set_tile(&mut tiles, x, y, Terrain::Lava);
        }
        objects.retain(|o| !in_pit(o.pos.x, o.pos.y) || o.kind == ObjectKind::EmberPitEntrance);
        (tiles, objects, region_names)
    }

    pub fn is_blightlands(&self, pos: TilePos) -> bool {
        // The Banner Clash arena is fenced off from the Blightlands free-for-all.
        pos.y < BLIGHT_DITCH_Y
            && pos.y >= 0
            && (BLIGHT_WEST..=BLIGHT_EAST).contains(&pos.x)
            && !crate::banner_clash::in_arena(pos)
    }
    /// Blightlands level: 1 just past the ditch, rising to 56 at the far north.
    pub fn blight_level(&self, pos: TilePos) -> u32 {
        if !self.is_blightlands(pos) {
            0
        } else {
            (((BLIGHT_DITCH_Y - pos.y) as u32 * 56) / (BLIGHT_DITCH_Y - BLIGHT_NORTH) as u32 + 1)
                .min(56)
        }
    }
    /// The ground height at world point (x, z) (x east, z = tile y), interpolated between
    /// tile corners. A tile's centre is (pos.x + 0.5, pos.y + 0.5).
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        self.heights.height_at(x, z)
    }
    /// The height of what stands at (x, z) stands on: the ground, the water over it or a
    /// bridge deck (`Heightfield::surface_at`). Actors, objects and markers use this.
    pub fn surface_at(&self, x: f32, z: f32) -> f32 {
        self.heights.surface_at(x, z)
    }

    pub fn get_terrain(&self, pos: TilePos) -> Terrain {
        if !in_map(pos.x, pos.y) {
            return Terrain::Water;
        }
        self.tiles[tile_index(pos.x, pos.y)]
    }
    pub fn is_tile_walkable(&self, pos: TilePos) -> bool {
        if !self.get_terrain(pos).is_walkable() {
            return false;
        }
        if self.collision.is_empty() {
            return !self
                .objects
                .iter()
                .any(|o| o.pos == pos && o.kind.blocks_movement());
        }
        self.collision[tile_index(pos.x, pos.y)] & crate::walls::OBJECT == 0
    }
    pub fn object_at(&self, pos: TilePos) -> Option<&WorldObject> {
        self.objects.iter().find(|o| o.pos == pos)
    }
    /// Object `id`, to change its timers. Change its kind with `set_object_kind`, which
    /// keeps the collision grid right.
    pub fn object_at_mut(&mut self, id: usize) -> Option<&mut WorldObject> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
    /// Does this tile stop a line of sight (a wall, a cliff, or a tree, rock, door...)?
    pub fn blocks_sight(&self, pos: TilePos) -> bool {
        if self.get_terrain(pos).blocks_sight() {
            return true;
        }
        if self.collision.is_empty() {
            return self
                .objects
                .iter()
                .any(|o| o.pos == pos && o.kind.blocks_sight());
        }
        in_map(pos.x, pos.y)
            && self.collision[tile_index(pos.x, pos.y)] & crate::walls::OBJECT_SIGHT != 0
    }

    /// True when nothing that blocks sight lies strictly between `a` and `b`. The line is
    /// always walked from the lower tile to the higher one, so LOS(a, b) == LOS(b, a).
    /// https://oldschool.runescape.wiki/w/Line_of_sight
    pub fn has_line_of_sight(&self, a: TilePos, b: TilePos) -> bool {
        let (a, b) = if (a.x, a.y) <= (b.x, b.y) {
            (a, b)
        } else {
            (b, a)
        };
        let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
        let (sx, sy) = (
            if a.x < b.x { 1 } else { -1 },
            if a.y < b.y { 1 } else { -1 },
        );
        let (mut x, mut y, mut err) = (a.x, a.y, dx + dy);
        loop {
            if (x, y) != (a.x, a.y) && (x, y) != (b.x, b.y) && self.blocks_sight(TilePos::new(x, y))
            {
                return false;
            }
            if (x, y) == (b.x, b.y) {
                return true;
            }
            let from = TilePos::new(x, y);
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
            if !self.sight_crosses(from, TilePos::new(x, y)) {
                return false;
            }
        }
    }
    pub fn spawn_ground_item(&mut self, stack: ItemStack, pos: TilePos) {
        // Only stackable items (and notes) share a pile; each other item lies on its own.
        if !stack.stacks() {
            for _ in 0..stack.amount {
                self.push_ground_item(
                    ItemStack {
                        id: stack.id,
                        amount: 1,
                        noted: false,
                    },
                    pos,
                );
            }
            return;
        }
        if let Some(existing) = self
            .ground_items
            .iter_mut()
            .find(|g| g.pos == pos && g.stack.id == stack.id && g.stack.noted == stack.noted)
        {
            existing.stack.amount += stack.amount;
            existing.despawn_ticks = GROUND_ITEM_TICKS;
            return;
        }
        self.push_ground_item(stack, pos);
    }
    fn push_ground_item(&mut self, stack: ItemStack, pos: TilePos) {
        self.ground_items.push(GroundItem {
            id: self.next_ground_id,
            stack,
            pos,
            despawn_ticks: GROUND_ITEM_TICKS,
        });
        self.next_ground_id += 1;
    }
    /// Respawn fixed ground items that have been picked up. With `now`, every missing
    /// item appears immediately (used when the world is created).
    pub fn tick_item_spawns(&mut self, now: bool) {
        for i in 0..self.item_spawns.len() {
            let (pos, stack) = (self.item_spawns[i].pos, self.item_spawns[i].stack);
            let present = self
                .ground_items
                .iter()
                .any(|g| g.pos == pos && g.stack.id == stack.id);
            if present {
                self.item_spawns[i].timer = 0;
                continue;
            }
            self.item_spawns[i].timer += 1;
            if now || self.item_spawns[i].timer >= self.item_spawns[i].respawn_ticks {
                self.item_spawns[i].timer = 0;
                let id = self.next_ground_id;
                self.next_ground_id += 1;
                // Fixed spawns never despawn on their own.
                self.ground_items.push(GroundItem {
                    id,
                    stack,
                    pos,
                    despawn_ticks: u32::MAX,
                });
            }
        }
    }

    /// Lights a fire on a tile; it burns for about a minute.
    /// Adds an object made during play (a grave); returns its id.
    pub fn place_object(&mut self, kind: ObjectKind, pos: TilePos) -> usize {
        let id = self.next_fire_id;
        self.next_fire_id += 1;
        self.objects.push(WorldObject {
            id,
            kind,
            pos,
            depleted_ticks: 0,
            cut_ticks: 0,
            depleted_total: 0,
        });
        self.refresh_tile(pos);
        id
    }

    pub fn remove_object(&mut self, id: usize) {
        let Some(pos) = self.objects.iter().find(|o| o.id == id).map(|o| o.pos) else {
            return;
        };
        self.objects.retain(|o| o.id != id);
        self.refresh_tile(pos);
    }

    /// How long the fire lit at `pos` has left, in ticks.
    pub fn fire_left(&self, pos: TilePos) -> Option<u32> {
        let fire = self
            .objects
            .iter()
            .find(|o| o.pos == pos && o.kind == ObjectKind::Fire)?;
        self.fire_ttl.get(&fire.id).copied()
    }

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
            cut_ticks: 0,
            depleted_total: 0,
        });
        self.fire_ttl.insert(id, fire_lifetime());
        self.refresh_tile(pos);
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
            // A fire leaves ashes where it burned.
            if let Some(pos) = self.objects.iter().find(|o| o.id == id).map(|o| o.pos) {
                self.spawn_ground_item(
                    ItemStack {
                        id: ItemId::WoodAsh,
                        amount: 1,
                        noted: false,
                    },
                    pos,
                );
            }
            self.remove_object(id);
        }
        self.tick_doors();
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
        self.tick_item_spawns(false);
        self.tick_fishing_spots();
    }

    /// Fishing spots move to another nearby stretch of water every 250 to 530 ticks.
    /// https://oldschool.runescape.wiki/w/Fishing_spots
    fn tick_fishing_spots(&mut self) {
        self.moved_spots.clear();
        if self.spot_timers.is_empty() {
            self.spot_timers = self
                .objects
                .iter()
                .filter(|o| o.kind == ObjectKind::FishingSpotNet)
                .map(|o| (o.id, o.pos, spot_move_ticks()))
                .collect();
        }
        for i in 0..self.spot_timers.len() {
            let (id, home, left) = self.spot_timers[i];
            if left > 1 {
                self.spot_timers[i].2 = left - 1;
                continue;
            }
            self.spot_timers[i].2 = spot_move_ticks();
            let Some(at) = self.objects.iter().position(|o| o.id == id) else {
                continue;
            };
            let here = self.objects[at].pos;
            let spots: Vec<TilePos> = (-SPOT_ROAM..=SPOT_ROAM)
                .flat_map(|dy| (-SPOT_ROAM..=SPOT_ROAM).map(move |dx| (dx, dy)))
                .map(|(dx, dy)| TilePos::new(home.x + dx, home.y + dy))
                .filter(|&p| p != here && self.is_fishable(p))
                .collect();
            if spots.is_empty() {
                continue;
            }
            let to = spots[crate::rng::gen_range(0, spots.len())];
            self.objects[at].pos = to;
            self.refresh_tile(here);
            self.refresh_tile(to);
            self.moved_spots.push(id);
        }
    }

    /// Water with dry land directly beside it and nothing already there (not even a moored
    /// ship): somewhere a fishing spot can be fished from the shore.
    fn is_fishable(&self, p: TilePos) -> bool {
        self.get_terrain(p) == Terrain::Water
            && self.object_at(p).is_none()
            && !crate::moorings::under_hull(self, p)
            && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| self.is_tile_walkable(TilePos::new(p.x + dx, p.y + dy)))
    }
    /// The name of the place at `pos`: on the surface, the smallest named area holding
    /// it (open country is just "Driftmoor"); underground, the nearest name in the same
    /// dungeon block.
    pub fn current_region(&self, pos: TilePos) -> &'static str {
        if self.is_blightlands(pos) {
            return "Blightlands (PvP Danger!)";
        }
        if let Some((_, floor)) = crate::floors::floor_at(pos) {
            return floor.name;
        }
        let names = self
            .region_names
            .iter()
            .filter(|r| crate::worldgen::same_area(r.pos, pos));
        if pos.y < crate::worldgen::DUNGEON_Y {
            return names
                .filter(|r| r.contains(pos))
                .min_by_key(|r| (r.reach, pos.manhattan_distance(r.pos)))
                .map_or("Driftmoor", |r| r.name);
        }
        names
            .min_by_key(|r| pos.manhattan_distance(r.pos))
            .filter(|r| pos.manhattan_distance(r.pos) <= 120)
            .map_or("Underground", |r| r.name)
    }
    /// A* over 8 directions (no corner cutting), for bots and NPCs. Gives up after
    /// exploring 60,000 tiles.
    pub fn find_path(&self, start: TilePos, goal: TilePos, adjacent_ok: bool) -> VecDeque<TilePos> {
        self.find_path_until(start, goal, 60_000, true, |p| {
            p == goal || (adjacent_ok && p.is_adjacent(goal))
        })
    }

    /// A walking route across the continent to `goal` (or beside it) for the map's route
    /// guide: the same A* with a far larger search, through closed doors (the player
    /// opens them on the way). Empty when there is none.
    pub fn long_route(&self, start: TilePos, goal: TilePos) -> VecDeque<TilePos> {
        self.find_path_until(start, goal, 3_000_000, false, |p| {
            p == goal || p.is_adjacent(goal)
        })
    }

    /// The player's route to a clicked tile (or beside it, with `adjacent_ok`). The search
    /// stays within a 128x128 square around the player, and when the goal can't be reached
    /// the route goes to the reachable tile within 10 tiles of it that is closest in a
    /// straight line (the shorter walk breaks ties). Empty when the player is already
    /// there, or there is nowhere better to stand.
    /// https://oldschool.runescape.wiki/w/Pathfinding
    pub fn player_path(
        &self,
        start: TilePos,
        goal: TilePos,
        adjacent_ok: bool,
    ) -> VecDeque<TilePos> {
        self.player_search(
            start,
            goal,
            |p| p == goal || (adjacent_ok && p.is_adjacent(goal)),
            true,
        )
    }

    /// The player's route to `goal` (or beside it), empty when it can't be reached: the
    /// same search as `player_path`, without walking toward an unreachable goal.
    pub fn player_route(
        &self,
        start: TilePos,
        goal: TilePos,
        adjacent_ok: bool,
    ) -> VecDeque<TilePos> {
        self.player_search(
            start,
            goal,
            |p| p == goal || (adjacent_ok && p.is_adjacent(goal)),
            false,
        )
    }

    /// A route out of and around a big monster's footprint to a tile beside one of its
    /// edges, where melee reaches it (also how a player under it steps out).
    pub fn find_path_to_footprint(
        &self,
        start: TilePos,
        fp: crate::types::Footprint,
    ) -> VecDeque<TilePos> {
        self.player_search(
            start,
            fp.sw,
            |p| fp.in_melee_reach(p) && self.melee_reach(p, fp.nearest(p)),
            false,
        )
    }

    /// A route to a tile directly beside `target` (not diagonal), where melee can reach it.
    /// https://oldschool.runescape.wiki/w/Attack_range
    pub fn find_path_to_melee(&self, start: TilePos, target: TilePos) -> VecDeque<TilePos> {
        self.player_search(start, target, |p| self.melee_reach(p, target), false)
    }

    /// Can someone at `from` talk to someone at `to`? From a tile beside them (not a
    /// diagonal), or across a bank booth when `over_counter` (bankers stand behind theirs).
    /// https://oldschool.runescape.wiki/w/Pathfinding
    pub fn can_converse(&self, from: TilePos, to: TilePos, over_counter: bool) -> bool {
        if self.melee_reach(from, to) {
            return true;
        }
        over_counter
            && from.chebyshev_distance(to) <= 2
            && self.objects.iter().any(|o| {
                o.kind == ObjectKind::BankBooth
                    && self.melee_reach(from, o.pos)
                    && o.pos.chebyshev_distance(to) <= 1
            })
    }

    /// A route to a tile from which `can_converse` holds.
    pub fn find_path_to_converse(
        &self,
        start: TilePos,
        target: TilePos,
        over_counter: bool,
    ) -> VecDeque<TilePos> {
        self.player_search(
            start,
            target,
            |p| self.can_converse(p, target, over_counter),
            false,
        )
    }

    /// Whether a single step from `from` to the neighbouring `to` is allowed: the tile is
    /// walkable, no wall or closed door stands on the edges crossed, and a diagonal step
    /// doesn't cut a blocked corner.
    pub fn can_step(&self, from: TilePos, to: TilePos) -> bool {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        self.is_tile_walkable(to)
            && self.edges_open(from, to)
            && (dx == 0
                || dy == 0
                || (self.is_tile_walkable(TilePos::new(from.x + dx, from.y))
                    && self.is_tile_walkable(TilePos::new(from.x, from.y + dy))))
    }

    /// One step of an NPC chasing `target`: diagonally toward it, else along x, else along
    /// y, never onto the target and never around an obstacle. None when every step is
    /// blocked, which is what makes safespots work. An NPC diagonal to its target steps
    /// sideways to get directly beside it, since melee can't reach diagonally.
    /// https://oldschool.runescape.wiki/w/Safespot, https://oldschool.runescape.wiki/w/Pathfinding
    /// Tiles in `taken` (other NPCs) are skipped too.
    pub fn npc_step(
        &self,
        from: TilePos,
        target: TilePos,
        taken: impl Fn(TilePos) -> bool,
    ) -> Option<TilePos> {
        self.naive_step(from, target)
            .filter(|&t| t != target)
            .find(|&t| self.can_step(from, t) && !taken(t))
    }

    /// One step of an NPC walking to `target` (wandering): like `npc_step`, but it may end
    /// on the target.
    pub fn npc_walk_step(
        &self,
        from: TilePos,
        target: TilePos,
        taken: impl Fn(TilePos) -> bool,
    ) -> Option<TilePos> {
        self.naive_step(from, target)
            .find(|&t| self.can_step(from, t) && !taken(t))
    }

    /// The tiles an NPC tries, in order: diagonally toward `target`, along x, along y.
    fn naive_step(&self, from: TilePos, target: TilePos) -> impl Iterator<Item = TilePos> {
        let dx = (target.x - from.x).signum();
        let dy = (target.y - from.y).signum();
        let diagonal = TilePos::new(from.x + dx, from.y + dy);
        let along_x = TilePos::new(from.x + dx, from.y);
        let along_y = TilePos::new(from.x, from.y + dy);
        [diagonal, along_x, along_y]
            .into_iter()
            .filter(move |&t| t != from)
    }

    /// The player's breadth-first search from `start` until `done`: every step costs one
    /// tick, neighbours are tried west, east, south, north, south-west, south-east,
    /// north-west, north-east, and the search stays in the 128x128 square with `start` at
    /// the north-east corner of its centre. With `fallback`, an unreachable goal gives a
    /// route to the nearest reachable tile instead (see `player_path`).
    /// https://oldschool.runescape.wiki/w/Pathfinding
    pub(crate) fn player_search(
        &self,
        start: TilePos,
        goal: TilePos,
        done: impl Fn(TilePos) -> bool,
        fallback: bool,
    ) -> VecDeque<TilePos> {
        if done(start) {
            return VecDeque::new();
        }
        const SIDE: i32 = 2 * PLAYER_SEARCH;
        // The square runs from 64 tiles west/north of the start to 63 east/south.
        let (x0, y0) = (start.x - PLAYER_SEARCH, start.y - PLAYER_SEARCH);
        let index = |p: TilePos| {
            let (x, y) = (p.x - x0, p.y - y0);
            ((0..SIDE).contains(&x) && (0..SIDE).contains(&y)).then(|| (y * SIDE + x) as usize)
        };
        // Per tile: the step count to reach it and the tile it was reached from.
        let mut seen: Vec<Option<(u32, TilePos)>> = vec![None; (SIDE * SIDE) as usize];
        seen[index(start).expect("start is inside")] = Some((0, start));
        let mut queue = VecDeque::from([start]);
        let mut found_end = None;
        'search: while let Some(curr) = queue.pop_front() {
            let steps = seen[index(curr).expect("queued tiles are inside")].map_or(0, |s| s.0);
            for (dx, dy) in PLAYER_DIRS {
                let next = TilePos::new(curr.x + dx, curr.y + dy);
                let Some(i) = index(next) else { continue };
                if seen[i].is_some() || !self.can_step(curr, next) {
                    continue;
                }
                seen[i] = Some((steps + 1, curr));
                if done(next) {
                    found_end = Some(next);
                    break 'search;
                }
                queue.push_back(next);
            }
        }
        if found_end.is_none() && fallback {
            // The closest reachable tile within 10 tiles of the goal, by straight-line
            // distance and then by the walk.
            found_end = (goal.y - NEAREST_REACH..=goal.y + NEAREST_REACH)
                .flat_map(|y| {
                    (goal.x - NEAREST_REACH..=goal.x + NEAREST_REACH)
                        .map(move |x| TilePos::new(x, y))
                })
                .filter_map(|p| index(p).and_then(|i| seen[i]).map(|(steps, _)| (p, steps)))
                .min_by_key(|&(p, steps)| {
                    let (dx, dy) = (p.x - goal.x, p.y - goal.y);
                    (dx * dx + dy * dy, steps, p.x, p.y)
                })
                .map(|(p, _)| p);
        }
        let mut path = VecDeque::new();
        if let Some(mut curr) = found_end {
            while curr != start {
                path.push_front(curr);
                curr = seen[index(curr).expect("found tiles are inside")]
                    .expect("found tiles were seen")
                    .1;
            }
        }
        path
    }

    /// A* from `start` until `done` (bots and NPCs). The goal itself may be stepped onto.
    /// Closed doors block the way only with `doors_shut`.
    fn find_path_until(
        &self,
        start: TilePos,
        goal: TilePos,
        limit: usize,
        doors_shut: bool,
        done: impl Fn(TilePos) -> bool,
    ) -> VecDeque<TilePos> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        if done(start) {
            return VecDeque::new();
        }
        // Octile distance in tenths of a tile.
        let h = |p: TilePos| {
            let (dx, dy) = ((p.x - goal.x).abs(), (p.y - goal.y).abs());
            10 * dx.max(dy) + 4 * dx.min(dy)
        };
        let mut open = BinaryHeap::new();
        let mut came_from: HashMap<TilePos, (TilePos, i32)> = HashMap::new();
        came_from.insert(start, (start, 0));
        open.push(Reverse((h(start), 0, start.x, start.y)));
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
        while let Some(Reverse((_, g, x, y))) = open.pop() {
            let curr = TilePos::new(x, y);
            if came_from.get(&curr).is_some_and(|&(_, best)| best < g) {
                continue;
            }
            visited_count += 1;
            if visited_count > limit {
                break;
            }
            if done(curr) {
                found_end = Some(curr);
                break;
            }
            for (dx, dy) in DIRS {
                let next = TilePos::new(curr.x + dx, curr.y + dy);
                if next != goal && !self.is_tile_walkable(next) {
                    continue;
                }
                let passable = if doors_shut {
                    self.edges_open(curr, next)
                } else {
                    self.edges_open_but_doors(curr, next)
                };
                if !passable {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    let side_a = TilePos::new(curr.x + dx, curr.y);
                    let side_b = TilePos::new(curr.x, curr.y + dy);
                    if !self.is_tile_walkable(side_a) || !self.is_tile_walkable(side_b) {
                        continue;
                    }
                }
                let ng = g + if dx != 0 && dy != 0 { 14 } else { 10 };
                if came_from.get(&next).is_none_or(|&(_, best)| ng < best) {
                    came_from.insert(next, (curr, ng));
                    open.push(Reverse((ng + h(next), ng, next.x, next.y)));
                }
            }
        }
        let mut path = VecDeque::new();
        if let Some(mut curr) = found_end {
            while curr != start {
                path.push_front(curr);
                curr = came_from[&curr].0;
            }
        }
        path
    }
}
