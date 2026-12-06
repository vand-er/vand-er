//! Blocks, items, tools, armor, mining rules, smelting and crafting recipes.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
    Sword,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ToolTier {
    Hand = 0,
    Wood = 1,
    Stone = 2,
    Iron = 3,
    Diamond = 4,
}

impl ToolTier {
    pub fn speed_multiplier(self) -> f32 {
        match self {
            ToolTier::Hand => 1.0,
            ToolTier::Wood => 2.0,
            ToolTier::Stone => 4.0,
            ToolTier::Iron => 6.0,
            ToolTier::Diamond => 8.0,
        }
    }

    pub fn max_durability(self) -> u16 {
        match self {
            ToolTier::Hand => 0,
            ToolTier::Wood => 60,
            ToolTier::Stone => 132,
            ToolTier::Iron => 251,
            ToolTier::Diamond => 1562,
        }
    }

    pub fn sword_damage(self) -> i32 {
        match self {
            ToolTier::Hand => 1,
            ToolTier::Wood => 4,
            ToolTier::Stone => 5,
            ToolTier::Iron => 6,
            ToolTier::Diamond => 8,
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => ToolTier::Wood,
            2 => ToolTier::Stone,
            3 => ToolTier::Iron,
            4 => ToolTier::Diamond,
            _ => ToolTier::Hand,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ArmorSlot {
    Helmet = 0,
    Chestplate = 1,
    Leggings = 2,
    Boots = 3,
}

impl ArmorSlot {
    pub fn defense_points(self, tier: ToolTier) -> i32 {
        let base = match self {
            ArmorSlot::Helmet => 2,
            ArmorSlot::Chestplate => 5,
            ArmorSlot::Leggings => 4,
            ArmorSlot::Boots => 2,
        };
        if tier == ToolTier::Diamond {
            base + 1
        } else {
            base
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => ArmorSlot::Helmet,
            1 => ArmorSlot::Chestplate,
            2 => ArmorSlot::Leggings,
            _ => ArmorSlot::Boots,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Block {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Cobblestone = 4,
    Planks = 5,
    Log = 6,
    Leaves = 7,
    Sand = 8,
    Water = 9,
    Lava = 10,
    Bedrock = 11,
    CoalOre = 12,
    IronOre = 13,
    DiamondOre = 14,
    CraftingTable = 15,
    Torch = 16,
    Obsidian = 17,
    Cinderrock = 18,
    Glowshard = 19,
    Portal = 20,
    Furnace = 21,
    Glass = 22,
    Wool = 23,
    Tnt = 24,
    Sapling = 25,
    Chest = 26,
}

impl Block {
    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Block::Grass,
            2 => Block::Dirt,
            3 => Block::Stone,
            4 => Block::Cobblestone,
            5 => Block::Planks,
            6 => Block::Log,
            7 => Block::Leaves,
            8 => Block::Sand,
            9 => Block::Water,
            10 => Block::Lava,
            11 => Block::Bedrock,
            12 => Block::CoalOre,
            13 => Block::IronOre,
            14 => Block::DiamondOre,
            15 => Block::CraftingTable,
            16 => Block::Torch,
            17 => Block::Obsidian,
            18 => Block::Cinderrock,
            19 => Block::Glowshard,
            20 => Block::Portal,
            21 => Block::Furnace,
            22 => Block::Glass,
            23 => Block::Wool,
            24 => Block::Tnt,
            25 => Block::Sapling,
            26 => Block::Chest,
            _ => Block::Air,
        }
    }

    pub fn is_solid(self) -> bool {
        !matches!(
            self,
            Block::Air | Block::Water | Block::Lava | Block::Torch | Block::Portal | Block::Sapling
        )
    }

    pub fn is_fluid(self) -> bool {
        matches!(self, Block::Water | Block::Lava)
    }

    /// Light passes through and neighbouring faces stay visible.
    pub fn is_transparent(self) -> bool {
        matches!(
            self,
            Block::Air
                | Block::Water
                | Block::Lava
                | Block::Leaves
                | Block::Torch
                | Block::Portal
                | Block::Glass
                | Block::Sapling
        )
    }

    /// Rendered as two crossed quads instead of a cube.
    pub fn is_cross_sprite(self) -> bool {
        matches!(self, Block::Torch | Block::Sapling)
    }

    /// Drawn in the second (alpha-blended) pass.
    pub fn is_translucent(self) -> bool {
        matches!(self, Block::Water | Block::Portal | Block::Glass)
    }

    /// Fluids can replace this block when they flow.
    pub fn is_replaceable(self) -> bool {
        matches!(self, Block::Air | Block::Torch | Block::Sapling)
    }

    pub fn light_emission(self) -> u8 {
        match self {
            Block::Torch => 14,
            Block::Glowshard | Block::Lava => 15,
            Block::Portal => 11,
            _ => 0,
        }
    }

    pub fn hardness(self) -> f32 {
        match self {
            Block::Leaves | Block::Torch | Block::Glass | Block::Tnt | Block::Sapling => 0.15,
            Block::Dirt | Block::Grass | Block::Sand | Block::Wool => 0.5,
            Block::Planks
            | Block::Log
            | Block::CraftingTable
            | Block::Cinderrock
            | Block::Chest => 1.5,
            Block::Stone | Block::Cobblestone | Block::CoalOre | Block::Furnace => 2.5,
            Block::IronOre | Block::DiamondOre => 3.5,
            Block::Obsidian => 15.0,
            Block::Glowshard => 0.4,
            Block::Bedrock | Block::Air | Block::Water | Block::Lava | Block::Portal => {
                f32::INFINITY
            }
        }
    }

    pub fn preferred_tool(self) -> Option<ToolKind> {
        match self {
            Block::Stone
            | Block::Cobblestone
            | Block::CoalOre
            | Block::IronOre
            | Block::DiamondOre
            | Block::Furnace
            | Block::Obsidian
            | Block::Cinderrock => Some(ToolKind::Pickaxe),
            Block::Planks | Block::Log | Block::CraftingTable | Block::Chest => Some(ToolKind::Axe),
            Block::Dirt | Block::Grass | Block::Sand => Some(ToolKind::Shovel),
            _ => None,
        }
    }

    pub fn min_harvest_tier(self) -> ToolTier {
        match self {
            Block::Stone
            | Block::Cobblestone
            | Block::CoalOre
            | Block::Furnace
            | Block::Cinderrock => ToolTier::Wood,
            Block::IronOre => ToolTier::Stone,
            Block::DiamondOre => ToolTier::Iron,
            Block::Obsidian => ToolTier::Diamond,
            _ => ToolTier::Hand,
        }
    }

    pub fn drop_item(self) -> Option<(Item, u8)> {
        match self {
            Block::Air
            | Block::Water
            | Block::Lava
            | Block::Bedrock
            | Block::Portal
            | Block::Glass => None,
            Block::Grass => Some((Item::Block(Block::Dirt), 1)),
            Block::Stone => Some((Item::Block(Block::Cobblestone), 1)),
            Block::CoalOre => Some((Item::Coal, 1)),
            Block::DiamondOre => Some((Item::Diamond, 1)),
            Block::Leaves => {
                if macroquad::rand::gen_range(0, 8) == 0 {
                    Some((Item::Block(Block::Sapling), 1))
                } else {
                    None
                }
            }
            other => Some((Item::Block(other), 1)),
        }
    }

    /// Atlas slot for a face. Face order: 0 top, 1 bottom, 2 +Z, 3 -Z, 4 +X, 5 -X.
    pub fn texture_slot(self, face: usize) -> usize {
        match self {
            Block::Grass => match face {
                0 => 0,
                1 => 1,
                _ => 2,
            },
            Block::Dirt => 1,
            Block::Stone => 3,
            Block::Cobblestone => 4,
            Block::Planks => 5,
            Block::Log => match face {
                0 | 1 => 7,
                _ => 6,
            },
            Block::Leaves => 8,
            Block::Sand => 9,
            Block::Water => 10,
            Block::Bedrock => 11,
            Block::CoalOre => 12,
            Block::IronOre => 13,
            Block::DiamondOre => 14,
            Block::CraftingTable => match face {
                0 => 15,
                1 => 5,
                _ => 29,
            },
            Block::Torch => 16,
            Block::Obsidian => 17,
            Block::Cinderrock => 18,
            Block::Glowshard => 19,
            Block::Portal => 20,
            Block::Furnace => match face {
                2 => 21,
                0 | 1 => 4,
                _ => 30,
            },
            Block::Lava => 22,
            Block::Glass => 23,
            Block::Wool => 24,
            Block::Tnt => match face {
                0 | 1 => 26,
                _ => 25,
            },
            Block::Sapling => 27,
            Block::Chest => match face {
                0 | 1 => 31,
                _ => 28,
            },
            Block::Air => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Block(Block),
    Stick,
    Coal,
    IronIngot,
    Diamond,
    Porkchop,
    CookedPorkchop,
    FlintAndSteel,
    Gunpowder,
    Bone,
    Feather,
    Tool(ToolKind, ToolTier),
    Armor(ArmorSlot, ToolTier),
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::Block(b) => match b {
                Block::Air => "Air",
                Block::Grass => "Grass Block",
                Block::Dirt => "Dirt",
                Block::Stone => "Stone",
                Block::Cobblestone => "Cobblestone",
                Block::Planks => "Oak Planks",
                Block::Log => "Oak Log",
                Block::Leaves => "Leaves",
                Block::Sand => "Sand",
                Block::Water => "Water",
                Block::Lava => "Lava",
                Block::Bedrock => "Bedrock",
                Block::CoalOre => "Coal Ore",
                Block::IronOre => "Iron Ore",
                Block::DiamondOre => "Diamond Ore",
                Block::CraftingTable => "Crafting Table",
                Block::Torch => "Torch",
                Block::Obsidian => "Obsidian",
                Block::Cinderrock => "Cinderrock",
                Block::Glowshard => "Glowshard",
                Block::Portal => "Rift Portal",
                Block::Furnace => "Furnace",
                Block::Glass => "Glass",
                Block::Wool => "Wool",
                Block::Tnt => "TNT",
                Block::Sapling => "Oak Sapling",
                Block::Chest => "Chest",
            },
            Item::Stick => "Stick",
            Item::Coal => "Coal",
            Item::IronIngot => "Iron Ingot",
            Item::Diamond => "Diamond",
            Item::Porkchop => "Raw Porkchop",
            Item::CookedPorkchop => "Cooked Porkchop",
            Item::FlintAndSteel => "Flint and Steel",
            Item::Gunpowder => "Gunpowder",
            Item::Bone => "Bone",
            Item::Feather => "Feather",
            Item::Tool(kind, tier) => match (tier, kind) {
                (ToolTier::Wood, ToolKind::Pickaxe) => "Wooden Pickaxe",
                (ToolTier::Wood, ToolKind::Axe) => "Wooden Axe",
                (ToolTier::Wood, ToolKind::Shovel) => "Wooden Shovel",
                (ToolTier::Wood, ToolKind::Sword) => "Wooden Sword",
                (ToolTier::Stone, ToolKind::Pickaxe) => "Stone Pickaxe",
                (ToolTier::Stone, ToolKind::Axe) => "Stone Axe",
                (ToolTier::Stone, ToolKind::Shovel) => "Stone Shovel",
                (ToolTier::Stone, ToolKind::Sword) => "Stone Sword",
                (ToolTier::Iron, ToolKind::Pickaxe) => "Iron Pickaxe",
                (ToolTier::Iron, ToolKind::Axe) => "Iron Axe",
                (ToolTier::Iron, ToolKind::Shovel) => "Iron Shovel",
                (ToolTier::Iron, ToolKind::Sword) => "Iron Sword",
                (ToolTier::Diamond, ToolKind::Pickaxe) => "Diamond Pickaxe",
                (ToolTier::Diamond, ToolKind::Axe) => "Diamond Axe",
                (ToolTier::Diamond, ToolKind::Shovel) => "Diamond Shovel",
                (ToolTier::Diamond, ToolKind::Sword) => "Diamond Sword",
                _ => "Tool",
            },
            Item::Armor(slot, tier) => match (tier, slot) {
                (ToolTier::Iron, ArmorSlot::Helmet) => "Iron Helmet",
                (ToolTier::Iron, ArmorSlot::Chestplate) => "Iron Chestplate",
                (ToolTier::Iron, ArmorSlot::Leggings) => "Iron Leggings",
                (ToolTier::Iron, ArmorSlot::Boots) => "Iron Boots",
                (ToolTier::Diamond, ArmorSlot::Helmet) => "Diamond Helmet",
                (ToolTier::Diamond, ArmorSlot::Chestplate) => "Diamond Chestplate",
                (ToolTier::Diamond, ArmorSlot::Leggings) => "Diamond Leggings",
                (ToolTier::Diamond, ArmorSlot::Boots) => "Diamond Boots",
                _ => "Armor",
            },
        }
    }

    pub fn max_stack(self) -> u8 {
        match self {
            Item::Tool(_, _)
            | Item::Armor(_, _)
            | Item::FlintAndSteel
            | Item::Porkchop
            | Item::CookedPorkchop => 1,
            _ => 64,
        }
    }

    pub fn max_durability(self) -> u16 {
        match self {
            Item::Tool(_, tier) => tier.max_durability(),
            Item::Armor(_, tier) => tier.max_durability(),
            Item::FlintAndSteel => 65,
            _ => 0,
        }
    }

    pub fn heal_amount(self) -> i32 {
        match self {
            Item::Porkchop => 3,
            Item::CookedPorkchop => 8,
            _ => 0,
        }
    }

    pub fn melee_damage(self) -> i32 {
        match self {
            Item::Tool(ToolKind::Sword, tier) => tier.sword_damage(),
            Item::Tool(_, tier) => (tier.sword_damage() / 2).max(2),
            _ => 1,
        }
    }

    pub fn icon_slot(self) -> usize {
        match self {
            Item::Block(b) => match b {
                // Side faces read better than tops for these in the inventory.
                Block::Grass | Block::Log | Block::Tnt | Block::Chest | Block::Furnace => {
                    b.texture_slot(2)
                }
                _ => b.texture_slot(0),
            },
            Item::Stick => 32,
            Item::Coal => 33,
            Item::IronIngot => 34,
            Item::Diamond => 35,
            Item::Porkchop => 36,
            Item::CookedPorkchop => 37,
            Item::FlintAndSteel => 38,
            Item::Gunpowder => 56,
            Item::Bone => 57,
            Item::Feather => 58,
            Item::Armor(slot, tier) => {
                let base = if tier == ToolTier::Diamond { 64 } else { 60 };
                base + slot as usize
            }
            Item::Tool(kind, tier) => {
                let tier_offset = match tier {
                    ToolTier::Wood | ToolTier::Hand => 0,
                    ToolTier::Stone => 1,
                    ToolTier::Iron => 2,
                    ToolTier::Diamond => 3,
                };
                let kind_base = match kind {
                    ToolKind::Pickaxe => 40,
                    ToolKind::Axe => 44,
                    ToolKind::Shovel => 48,
                    ToolKind::Sword => 52,
                };
                kind_base + tier_offset
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ItemStack {
    pub item: Item,
    pub count: u8,
    pub durability: u16,
}

impl ItemStack {
    pub fn new(item: Item, count: u8) -> Self {
        Self {
            item,
            count,
            durability: item.max_durability(),
        }
    }
}

/// Seconds needed to break `block` with `held`, and whether it drops anything.
pub fn compute_break_stats(block: Block, held: Option<ItemStack>) -> (f32, bool) {
    let hardness = block.hardness();
    if !hardness.is_finite() {
        return (f32::INFINITY, false);
    }

    let (held_kind, held_tier) = match held.map(|s| s.item) {
        Some(Item::Tool(k, t)) => (Some(k), t),
        _ => (None, ToolTier::Hand),
    };

    let is_right_tool = block.preferred_tool().is_some() && block.preferred_tool() == held_kind;
    let can_harvest = block.min_harvest_tier() == ToolTier::Hand
        || (is_right_tool && held_tier >= block.min_harvest_tier());

    let speed = if is_right_tool {
        held_tier.speed_multiplier()
    } else {
        1.0
    };
    let base_mult = if can_harvest { 1.5 } else { 5.0 };
    ((hardness * base_mult) / speed, can_harvest)
}

pub fn smelt_result(input: Item) -> Option<Item> {
    match input {
        Item::Block(Block::IronOre) => Some(Item::IronIngot),
        Item::Block(Block::Sand) => Some(Item::Block(Block::Glass)),
        Item::Block(Block::Cobblestone) => Some(Item::Block(Block::Stone)),
        Item::Block(Block::Log) => Some(Item::Coal),
        Item::Porkchop => Some(Item::CookedPorkchop),
        _ => None,
    }
}

/// Burn time in seconds.
pub fn fuel_ticks(fuel: Item) -> f32 {
    match fuel {
        Item::Coal => 80.0,
        Item::Block(Block::Planks) | Item::Block(Block::Log) => 15.0,
        Item::Stick => 5.0,
        _ => 0.0,
    }
}

/// Shaped and shapeless recipes over a 3x3 grid (row-major, index 0 = top-left).
pub fn match_recipe(grid: &[Option<ItemStack>; 9]) -> Option<ItemStack> {
    let items: Vec<(usize, Item)> = grid
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|st| (i, st.item)))
        .collect();
    if items.is_empty() {
        return None;
    }
    let at = |i: usize| grid[i].map(|s| s.item);
    let all = |slots: &[usize], it: Item| {
        items.len() == slots.len() && slots.iter().all(|&i| at(i) == Some(it))
    };

    // Log -> 4 Planks (anywhere)
    if items.len() == 1 && items[0].1 == Item::Block(Block::Log) {
        return Some(ItemStack::new(Item::Block(Block::Planks), 4));
    }

    if items.len() == 2 {
        let (p0, i0) = items[0];
        let (p1, i1) = items[1];
        // Two planks stacked vertically -> 4 Sticks
        if i0 == Item::Block(Block::Planks) && i1 == Item::Block(Block::Planks) && p1 == p0 + 3 {
            return Some(ItemStack::new(Item::Stick, 4));
        }
        // Coal over Stick -> 4 Torches
        if i0 == Item::Coal && i1 == Item::Stick && p1 == p0 + 3 {
            return Some(ItemStack::new(Item::Block(Block::Torch), 4));
        }
        // Iron Ingot + Coal (shapeless) -> Flint and Steel
        let has = |it: Item| items.iter().any(|(_, i)| *i == it);
        if has(Item::IronIngot) && has(Item::Coal) {
            return Some(ItemStack::new(Item::FlintAndSteel, 1));
        }
    }

    // 2x2 Planks -> Crafting Table
    if items.len() == 4 && items.iter().all(|(_, i)| *i == Item::Block(Block::Planks)) {
        let pos: Vec<usize> = items.iter().map(|(p, _)| *p).collect();
        if matches!(
            pos.as_slice(),
            [0, 1, 3, 4] | [1, 2, 4, 5] | [3, 4, 6, 7] | [4, 5, 7, 8]
        ) {
            return Some(ItemStack::new(Item::Block(Block::CraftingTable), 1));
        }
    }

    let ring = [0, 1, 2, 3, 5, 6, 7, 8];
    if all(&ring, Item::Block(Block::Planks)) {
        return Some(ItemStack::new(Item::Block(Block::Chest), 1));
    }
    if all(&ring, Item::Block(Block::Cobblestone)) {
        return Some(ItemStack::new(Item::Block(Block::Furnace), 1));
    }

    // Gunpowder/Sand checkerboard -> TNT
    if items.len() == 9 {
        let gp = [0, 2, 4, 6, 8]
            .iter()
            .all(|&i| at(i) == Some(Item::Gunpowder));
        let sd = [1, 3, 5, 7]
            .iter()
            .all(|&i| at(i) == Some(Item::Block(Block::Sand)));
        if gp && sd {
            return Some(ItemStack::new(Item::Block(Block::Tnt), 1));
        }
    }

    // Armor
    for (mat, tier) in [
        (Item::IronIngot, ToolTier::Iron),
        (Item::Diamond, ToolTier::Diamond),
    ] {
        for helmet in [[0, 1, 2, 3, 5], [3, 4, 5, 6, 8]] {
            if all(&helmet, mat) {
                return Some(ItemStack::new(Item::Armor(ArmorSlot::Helmet, tier), 1));
            }
        }
        if all(&[0, 2, 3, 4, 5, 6, 7, 8], mat) {
            return Some(ItemStack::new(Item::Armor(ArmorSlot::Chestplate, tier), 1));
        }
        if all(&[0, 1, 2, 3, 5, 6, 8], mat) {
            return Some(ItemStack::new(Item::Armor(ArmorSlot::Leggings, tier), 1));
        }
        for boots in [[0, 2, 3, 5], [3, 5, 6, 8]] {
            if all(&boots, mat) {
                return Some(ItemStack::new(Item::Armor(ArmorSlot::Boots, tier), 1));
            }
        }
    }

    // Tools (centre column handle)
    let materials = [
        (Item::Block(Block::Planks), ToolTier::Wood),
        (Item::Block(Block::Cobblestone), ToolTier::Stone),
        (Item::IronIngot, ToolTier::Iron),
        (Item::Diamond, ToolTier::Diamond),
    ];
    let stick = Some(Item::Stick);
    for (mat, tier) in materials {
        let m = Some(mat);
        if items.len() == 5
            && at(0) == m
            && at(1) == m
            && at(2) == m
            && at(4) == stick
            && at(7) == stick
        {
            return Some(ItemStack::new(Item::Tool(ToolKind::Pickaxe, tier), 1));
        }
        if items.len() == 5
            && at(1) == m
            && at(4) == stick
            && at(7) == stick
            && ((at(0) == m && at(3) == m) || (at(2) == m && at(5) == m))
        {
            return Some(ItemStack::new(Item::Tool(ToolKind::Axe, tier), 1));
        }
        if items.len() == 3 && at(1) == m && at(4) == stick && at(7) == stick {
            return Some(ItemStack::new(Item::Tool(ToolKind::Shovel, tier), 1));
        }
        if items.len() == 3 && at(1) == m && at(4) == m && at(7) == stick {
            return Some(ItemStack::new(Item::Tool(ToolKind::Sword, tier), 1));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(cells: &[(usize, Item)]) -> [Option<ItemStack>; 9] {
        let mut g = [None; 9];
        for &(i, it) in cells {
            g[i] = Some(ItemStack::new(it, 1));
        }
        g
    }

    #[test]
    fn block_ids_round_trip() {
        for v in 0..=26u8 {
            assert_eq!(Block::from_u8(v).to_u8(), v);
        }
    }

    #[test]
    fn basic_recipes() {
        let p = Item::Block(Block::Planks);
        assert_eq!(
            match_recipe(&grid(&[(4, Item::Block(Block::Log))]))
                .unwrap()
                .count,
            4
        );
        assert_eq!(
            match_recipe(&grid(&[(1, p), (4, p)])).unwrap().item,
            Item::Stick
        );
        assert_eq!(
            match_recipe(&grid(&[(0, p), (1, p), (3, p), (4, p)]))
                .unwrap()
                .item,
            Item::Block(Block::CraftingTable)
        );
        let ring: Vec<(usize, Item)> = [0, 1, 2, 3, 5, 6, 7, 8].iter().map(|&i| (i, p)).collect();
        assert_eq!(
            match_recipe(&grid(&ring)).unwrap().item,
            Item::Block(Block::Chest)
        );
        let s = Item::Stick;
        assert_eq!(
            match_recipe(&grid(&[(0, p), (1, p), (2, p), (4, s), (7, s)]))
                .unwrap()
                .item,
            Item::Tool(ToolKind::Pickaxe, ToolTier::Wood)
        );
        let i = Item::IronIngot;
        let chest: Vec<(usize, Item)> = [0, 2, 3, 4, 5, 6, 7, 8].iter().map(|&k| (k, i)).collect();
        assert_eq!(
            match_recipe(&grid(&chest)).unwrap().item,
            Item::Armor(ArmorSlot::Chestplate, ToolTier::Iron)
        );
    }

    #[test]
    fn harvest_rules() {
        let (_, ok) = compute_break_stats(Block::Stone, None);
        assert!(!ok);
        let pick = Some(ItemStack::new(
            Item::Tool(ToolKind::Pickaxe, ToolTier::Wood),
            1,
        ));
        let (_, ok) = compute_break_stats(Block::Stone, pick);
        assert!(ok);
        let (_, ok) = compute_break_stats(Block::DiamondOre, pick);
        assert!(!ok);
    }
}
