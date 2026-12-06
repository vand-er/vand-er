use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const TICK_DURATION: f32 = 0.600; // Authentic 600ms Driftmoor game tick
/// The surface spans y 0..SURFACE_H; the band below it holds the dungeons.
pub const MAP_X0: i32 = 0;
pub const MAP_Y0: i32 = 0;
pub const MAP_WIDTH: i32 = 1400;
pub const MAP_HEIGHT: i32 = 1400;
pub const SURFACE_H: i32 = 1040;

/// Is (x, y) on the map?
pub const fn in_map(x: i32, y: i32) -> bool {
    x >= MAP_X0 && y >= MAP_Y0 && x < MAP_X0 + MAP_WIDTH && y < MAP_Y0 + MAP_HEIGHT
}

/// Index of an on-map tile in the flat tile arrays.
pub const fn tile_index(x: i32, y: i32) -> usize {
    ((y - MAP_Y0) * MAP_WIDTH + (x - MAP_X0)) as usize
}
pub const INVENTORY_SIZE: usize = 28;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn chebyshev_distance(self, other: Self) -> i32 {
        (self.x - other.x).abs().max((self.y - other.y).abs())
    }

    pub fn manhattan_distance(self, other: Self) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn is_adjacent(self, other: Self) -> bool {
        self.chebyshev_distance(other) == 1
    }

    /// Directly north, south, east or west of `other`: where melee can reach.
    pub fn is_cardinal_to(self, other: Self) -> bool {
        self.manhattan_distance(other) == 1
    }
}

/// The square of tiles a monster stands on: `size` tiles along each edge, east and north
/// of its south-west tile `sw`, which is its position (OSRS wiki: Game square).
/// North is toward smaller y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Footprint {
    pub sw: TilePos,
    pub size: i32,
}

impl Footprint {
    pub fn contains(self, p: TilePos) -> bool {
        (self.sw.x..self.sw.x + self.size).contains(&p.x)
            && (self.sw.y - self.size + 1..=self.sw.y).contains(&p.y)
    }

    /// The footprint tile closest to `p` (`p` itself when inside).
    pub fn nearest(self, p: TilePos) -> TilePos {
        TilePos::new(
            p.x.clamp(self.sw.x, self.sw.x + self.size - 1),
            p.y.clamp(self.sw.y - self.size + 1, self.sw.y),
        )
    }

    /// Melee reaches a big monster from a tile straight beside one of its edges.
    pub fn in_melee_reach(self, p: TilePos) -> bool {
        !self.contains(p) && self.nearest(p).is_cardinal_to(p)
    }

    /// Tiles from `p` to the footprint's nearest tile.
    pub fn distance(self, p: TilePos) -> i32 {
        self.nearest(p).chebyshev_distance(p)
    }

    /// World offset from the south-west tile's centre to the footprint's centre (x, z).
    pub fn centre_offset(size: i32) -> (f32, f32) {
        let h = (size - 1) as f32 / 2.0;
        (h, -h)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Skill {
    Attack,
    Hitpoints,
    Mining,
    Strength,
    Agility,
    Smithing,
    Defence,
    Herblore,
    Fishing,
    Ranged,
    Thieving,
    Cooking,
    Prayer,
    Crafting,
    Firemaking,
    Magic,
    Fletching,
    Woodcutting,
    Runebinding,
    Slayer,
    Farming,
    Construction,
    Hunter,
}

impl Skill {
    pub const ALL: [Skill; 23] = [
        Skill::Attack,
        Skill::Hitpoints,
        Skill::Mining,
        Skill::Strength,
        Skill::Agility,
        Skill::Smithing,
        Skill::Defence,
        Skill::Herblore,
        Skill::Fishing,
        Skill::Ranged,
        Skill::Thieving,
        Skill::Cooking,
        Skill::Prayer,
        Skill::Crafting,
        Skill::Firemaking,
        Skill::Magic,
        Skill::Fletching,
        Skill::Woodcutting,
        Skill::Runebinding,
        Skill::Slayer,
        Skill::Farming,
        Skill::Construction,
        Skill::Hunter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Skill::Attack => "Attack",
            Skill::Hitpoints => "Hitpoints",
            Skill::Mining => "Mining",
            Skill::Strength => "Strength",
            Skill::Agility => "Agility",
            Skill::Smithing => "Smithing",
            Skill::Defence => "Defence",
            Skill::Herblore => "Herblore",
            Skill::Fishing => "Fishing",
            Skill::Ranged => "Ranged",
            Skill::Thieving => "Thieving",
            Skill::Cooking => "Cooking",
            Skill::Prayer => "Prayer",
            Skill::Crafting => "Crafting",
            Skill::Firemaking => "Firemaking",
            Skill::Magic => "Magic",
            Skill::Fletching => "Fletching",
            Skill::Woodcutting => "Woodcutting",
            Skill::Runebinding => "Runebinding",
            Skill::Slayer => "Slayer",
            Skill::Farming => "Farming",
            Skill::Construction => "Construction",
            Skill::Hunter => "Hunter",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EquipSlot {
    Head,
    Cape,
    Neck,
    Weapon,
    Body,
    Shield,
    Legs,
    Hands,
    Feet,
    Ring,
    Ammo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CombatStyle {
    Accurate,
    Aggressive,
    Defensive,
    Controlled,
}

/// A colour as (red, green, blue). The simulation stores appearance this way; the renderer
/// turns it into a draw colour (see `palette.rs`).
pub type Rgb = (u8, u8, u8);

/// The prayers the player has switched on. Ordered, so anything summed over them (like the
/// drain) comes out the same every run.
pub type ActivePrayers = BTreeSet<Prayer>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Prayer {
    HardyHide,
    SurgeOfMight,
    KeenMind,
    StoneHide,
    TitansMight,
    QuickenedMind,
    WardMagic,
    WardMissiles,
    WardMelee,
}

impl Prayer {
    /// Every prayer, in prayer-book order (by level).
    pub const ALL: [Prayer; 9] = [
        Prayer::HardyHide,
        Prayer::SurgeOfMight,
        Prayer::KeenMind,
        Prayer::StoneHide,
        Prayer::TitansMight,
        Prayer::QuickenedMind,
        Prayer::WardMagic,
        Prayer::WardMissiles,
        Prayer::WardMelee,
    ];

    /// Prayers in the same group can't be on together: turning one on turns the others off
    /// (Defence, Strength, Attack, and the three Wards).
    /// https://oldschool.runescape.wiki/w/Prayer
    pub fn group(self) -> u8 {
        match self {
            Prayer::HardyHide | Prayer::StoneHide => 0,
            Prayer::SurgeOfMight | Prayer::TitansMight => 1,
            Prayer::KeenMind | Prayer::QuickenedMind => 2,
            Prayer::WardMagic | Prayer::WardMissiles | Prayer::WardMelee => 3,
        }
    }

    /// The Ward shown over the head while it is on (protection prayers draw an overhead
    /// icon). https://oldschool.runescape.wiki/w/Protect_from_Magic
    pub fn overhead(active: &ActivePrayers) -> Option<Prayer> {
        active.iter().copied().find(|p| p.group() == 3)
    }

    pub fn name(self) -> &'static str {
        match self {
            Prayer::HardyHide => "Hardy Hide",
            Prayer::SurgeOfMight => "Surge of Might",
            Prayer::KeenMind => "Keen Mind",
            Prayer::StoneHide => "Stone Hide",
            Prayer::TitansMight => "Titan's Might",
            Prayer::QuickenedMind => "Quickened Mind",
            Prayer::WardMagic => "Ward against Magic",
            Prayer::WardMissiles => "Ward against Missiles",
            Prayer::WardMelee => "Ward against Melee",
        }
    }

    pub fn required_level(self) -> u32 {
        match self {
            Prayer::HardyHide => 1,
            Prayer::SurgeOfMight => 4,
            Prayer::KeenMind => 7,
            Prayer::StoneHide => 10,
            Prayer::TitansMight => 13,
            Prayer::QuickenedMind => 16,
            Prayer::WardMagic => 37,
            Prayer::WardMissiles => 40,
            Prayer::WardMelee => 43,
        }
    }

    /// What the prayer does, for its tooltip (the numbers are the ones `combat` uses).
    pub fn description(self) -> &'static str {
        match self {
            Prayer::HardyHide => "Raises your Defence by 5%.",
            Prayer::SurgeOfMight => "Raises your Strength by 5%.",
            Prayer::KeenMind => "Raises your Attack by 5%.",
            Prayer::StoneHide => "Raises your Defence by 10%.",
            Prayer::TitansMight => "Raises your Strength by 10%.",
            Prayer::QuickenedMind => "Raises your Attack by 10%.",
            Prayer::WardMagic => "Blocks magic attacks from monsters.",
            Prayer::WardMissiles => "Blocks ranged attacks from monsters.",
            Prayer::WardMelee => "Blocks melee attacks from monsters.",
        }
    }

    /// The tooltip: name, level, effect and drain.
    pub fn tooltip(self) -> String {
        let drain = crate::rules::prayer_drain::drain_effect(self);
        // With no prayer bonus a point goes every 60 / drain ticks of 0.6 s.
        let secs = 36.0 / drain as f32;
        format!(
            "{} (level {})\n{}\nDrain rate: {} (a point every {} s)",
            self.name(),
            self.required_level(),
            self.description(),
            drain,
            if secs.fract() == 0.0 {
                format!("{secs}")
            } else {
                format!("{secs:.1}")
            }
        )
    }

    /// The drain effect of every active prayer together (see `rules::prayer_drain`).
    pub fn total_drain(active: &ActivePrayers) -> u32 {
        active
            .iter()
            .map(|&p| crate::rules::prayer_drain::drain_effect(p))
            .sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemId {
    Wool,
    Stake,
    LoveLetter,
    ReplyLetter,
    StrangeTalisman,
    ResearchNotes,
    Antipoison,
    GenieLamp,
    Baguette,
    Kebab,
    Beer,
    VenomfangDagger,
    VoidlashWhip,
    DeathRune,
    BloodRune,
    Knife,
    Needle,
    LeatherBody,
    GrimySagewort,
    CleanSagewort,
    VialOfWater,
    AttackPotion,
    RawEssence,
    BoxTrap,
    Sparkhopper,
    Hammer,
    Plank,
    Nails,
    GlimmerStaff,
    SagewortSeed,
    ClashTicket,
    DecorativePlatebody,
    WarlordChestplate,
    WarlordTassets,
    WarlordGreatsword,
    EmberCape,
    MorvanesGreataxe,
    MorvanesPlatebody,
    UlrichsFlail,
    KessasWarspear,
    Coins,
    BronzeSword,
    IronScimitar,
    SteelScimitar,
    CobaltScimitar,
    OrichalcumScimitar,
    StarmetalScimitar,
    WoodenShield,
    IronKiteshield,
    StarmetalKiteshield,
    AntiDragonShield,
    BronzePlatebody,
    IronPlatebody,
    StarmetalPlatebody,
    StarmetalPlatebodyG,
    BronzePlatelegs,
    IronPlatelegs,
    StarmetalPlatelegs,
    StarmetalPlatelegsG,
    BronzeFullHelm,
    IronFullHelm,
    StarmetalFullHelm,
    StarmetalFullHelmG,
    BronzeAxe,
    StarmetalAxe,
    BronzePickaxe,
    StarmetalPickaxe,
    SmallFishingNet,
    Tinderbox,
    Spade,
    ClueScroll,
    RewardCasket,
    Logs,
    OakLogs,
    WillowLogs,
    CopperOre,
    TinOre,
    IronOre,
    Coal,
    RawShrimps,
    Shrimps,
    BurntShrimps,
    RawBeef,
    CookedMeat,
    BurntMeat,
    Bones,
    BigBones,
    DragonBones,
    Cowhide,
    Feather,
    GoblinMail,
    AirRune,
    MindRune,
    WaterRune,
    EarthRune,
    FireRune,
    Shortbow,
    BronzeArrow,
    ArrowShaft,
    HeadlessArrow,
    BronzeArrowtips,
    Bowstring,
    UnstrungShortbow,
    FineSilk,
    SeedDibber,
    BronzeBar,
    IronBar,
    SteelBar,
    AttackPotion2,
    AttackPotion1,
    Vial,
    SagewortPotionUnf,
    MarshBeetle,
    RawAnchovies,
    Anchovies,
    BurntAnchovies,
    PotOfFlour,
    BucketOfMilk,
    Egg,
    LawRune,
    NatureRune,
    ChaosRune,
    CosmicRune,
    BodyRune,
    /// Left where a fire burns out.
    WoodAsh,
    // New items go last, and the last one is named in `every_item_is_listed_once`.
    /// An empty bucket: fill it at a well or a fountain (see `rules::water`).
    Bucket,
    BucketOfWater,
    LeatherGloves,
    LeatherBoots,
    AmberAmulet,
    /// Tanned cowhide, sewn with a needle and thread (`rules::crafting`).
    Leather,
    Thread,
    /// Bought from Orrin for Slayer points: checks the current task (`slayer_rewards`).
    TrackingGem,
}

impl ItemId {
    /// Every item in the game, once each (the icon atlas, item search and tests use it).
    pub const ALL: [ItemId; 133] = {
        use ItemId as I;
        [
            I::Wool,
            I::Stake,
            I::LoveLetter,
            I::ReplyLetter,
            I::StrangeTalisman,
            I::ResearchNotes,
            I::Antipoison,
            I::GenieLamp,
            I::Baguette,
            I::Kebab,
            I::Beer,
            I::VenomfangDagger,
            I::VoidlashWhip,
            I::DeathRune,
            I::BloodRune,
            I::Knife,
            I::Needle,
            I::LeatherBody,
            I::GrimySagewort,
            I::CleanSagewort,
            I::VialOfWater,
            I::AttackPotion,
            I::RawEssence,
            I::BoxTrap,
            I::Sparkhopper,
            I::Hammer,
            I::Plank,
            I::Nails,
            I::GlimmerStaff,
            I::SagewortSeed,
            I::ClashTicket,
            I::DecorativePlatebody,
            I::WarlordChestplate,
            I::WarlordTassets,
            I::WarlordGreatsword,
            I::EmberCape,
            I::MorvanesGreataxe,
            I::MorvanesPlatebody,
            I::UlrichsFlail,
            I::KessasWarspear,
            I::Coins,
            I::BronzeSword,
            I::IronScimitar,
            I::SteelScimitar,
            I::CobaltScimitar,
            I::OrichalcumScimitar,
            I::StarmetalScimitar,
            I::WoodenShield,
            I::IronKiteshield,
            I::StarmetalKiteshield,
            I::AntiDragonShield,
            I::BronzePlatebody,
            I::IronPlatebody,
            I::StarmetalPlatebody,
            I::StarmetalPlatebodyG,
            I::BronzePlatelegs,
            I::IronPlatelegs,
            I::StarmetalPlatelegs,
            I::StarmetalPlatelegsG,
            I::BronzeFullHelm,
            I::IronFullHelm,
            I::StarmetalFullHelm,
            I::StarmetalFullHelmG,
            I::BronzeAxe,
            I::StarmetalAxe,
            I::BronzePickaxe,
            I::StarmetalPickaxe,
            I::SmallFishingNet,
            I::Tinderbox,
            I::Spade,
            I::ClueScroll,
            I::RewardCasket,
            I::Logs,
            I::OakLogs,
            I::WillowLogs,
            I::CopperOre,
            I::TinOre,
            I::IronOre,
            I::Coal,
            I::RawShrimps,
            I::Shrimps,
            I::BurntShrimps,
            I::RawBeef,
            I::CookedMeat,
            I::BurntMeat,
            I::Bones,
            I::BigBones,
            I::DragonBones,
            I::Cowhide,
            I::Feather,
            I::GoblinMail,
            I::AirRune,
            I::MindRune,
            I::WaterRune,
            I::EarthRune,
            I::FireRune,
            I::LawRune,
            I::NatureRune,
            I::ChaosRune,
            I::CosmicRune,
            I::BodyRune,
            I::Shortbow,
            I::BronzeArrow,
            I::ArrowShaft,
            I::HeadlessArrow,
            I::BronzeArrowtips,
            I::Bowstring,
            I::UnstrungShortbow,
            I::FineSilk,
            I::SeedDibber,
            I::BronzeBar,
            I::IronBar,
            I::SteelBar,
            I::AttackPotion2,
            I::AttackPotion1,
            I::Vial,
            I::SagewortPotionUnf,
            I::MarshBeetle,
            I::RawAnchovies,
            I::Anchovies,
            I::BurntAnchovies,
            I::PotOfFlour,
            I::BucketOfMilk,
            I::Egg,
            I::WoodAsh,
            I::Bucket,
            I::BucketOfWater,
            I::LeatherGloves,
            I::LeatherBoots,
            I::AmberAmulet,
            I::Leather,
            I::Thread,
            I::TrackingGem,
        ]
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: ItemId,
    pub amount: u32,
    /// A bank note for `id`: it stacks in the pack but can't be eaten, worn or used until a
    /// bank (a deposit, or using it on a booth) swaps it back.
    /// https://oldschool.runescape.wiki/w/Bank_note
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub noted: bool,
}

impl ItemStack {
    /// True when more than one fits in a slot: stackable items, and any note.
    pub fn stacks(&self) -> bool {
        self.noted || self.id.def().stackable
    }
}

/// What a hitsplat shows: a hit (red, blue for 0), healing, or poison (green).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplatKind {
    #[default]
    Damage,
    Heal,
    Poison,
    /// A max hit (10 or more): drawn with a gold trim when the setting is on.
    MaxHit,
}

/// How many ticks a hitsplat shows: OSRS splats last one to two ticks (OSRS wiki: Hitsplat).
pub const SPLAT_TICKS: u8 = 2;

/// Ticks an overhead health bar stays up after the last hitsplat fades, so it shows only
/// while in combat (OSRS wiki: Hitpoints).
pub const HP_BAR_TICKS: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitSplat {
    pub damage: u32,
    pub ticks_remaining: u8,
    pub kind: SplatKind,
    /// Dealt by or to the player. Hits others deal are drawn tinted (OSRS wiki: Hitsplat).
    pub mine: bool,
}

impl HitSplat {
    /// A splat the player dealt or took, shown for `SPLAT_TICKS`.
    pub fn new(damage: u32, kind: SplatKind) -> Self {
        Self {
            damage,
            ticks_remaining: SPLAT_TICKS,
            kind,
            mine: true,
        }
    }

    /// A splat someone else dealt (a bot's hit on a monster): drawn tinted.
    pub fn by_other(damage: u32, kind: SplatKind) -> Self {
        Self {
            mine: false,
            ..Self::new(damage, kind)
        }
    }

    /// Ages an actor's splats one tick and keeps its health bar up while they show and for
    /// `HP_BAR_TICKS` after.
    pub fn age(splats: &mut Vec<HitSplat>, hp_bar_ticks: &mut u8) {
        splats.retain_mut(|h| {
            h.ticks_remaining = h.ticks_remaining.saturating_sub(1);
            h.ticks_remaining > 0
        });
        *hp_bar_ticks = if splats.is_empty() {
            hp_bar_ticks.saturating_sub(1)
        } else {
            HP_BAR_TICKS
        };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarTab {
    Combat,
    Skills,
    Quests,
    Inventory,
    Equipment,
    Prayer,
    Magic,
    Leaderboard,
    Music,
    Settings,
    Friends,
    Logout,
    Loot,
    XpTracker,
}

#[derive(Debug, Clone, Default)]
pub struct ChatMessage {
    pub sender: Option<String>,
    pub text: String,
    pub is_trade: bool,
    #[allow(dead_code)]
    pub is_game: bool,
    /// A repetitive skilling line ("You get some logs."), hidden by the Filtered game mode.
    pub spam: bool,
    /// The tick it was said on (stamped at the end of that tick), for chat timestamps.
    pub tick: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillSet {
    /// XP in tenths: OSRS keeps XP as a fixed-point number with one decimal (oak logs give
    /// 37.5) but only ever shows whole XP. https://oldschool.runescape.wiki/w/Experience
    /// Saved under `xp` (whole XP before save version 13). Ordered, so a save always lists
    /// the skills the same way.
    #[serde(rename = "xp")]
    tenths: BTreeMap<Skill, u32>,
    /// Temporary boosts (or drains) over the base level, from potions; they wear off one
    /// level a minute (`rules::potions`).
    #[serde(default)]
    pub boosts: BTreeMap<Skill, i32>,
}

impl Default for SkillSet {
    fn default() -> Self {
        let mut tenths = BTreeMap::new();
        for skill in Skill::ALL {
            tenths.insert(skill, if skill == Skill::Hitpoints { 11540 } else { 0 });
        }
        Self {
            tenths,
            boosts: BTreeMap::new(),
        }
    }
}

/// The most XP a skill can hold, in tenths (200,000,000.0 XP).
pub const MAX_XP_TENTHS: u32 = 2_000_000_000;

impl SkillSet {
    /// XP needed for each level 1..=99, computed once (this is called thousands of
    /// times per frame for name tags and the leaderboard).
    fn xp_table() -> &'static [u32; 100] {
        static TABLE: std::sync::OnceLock<[u32; 100]> = std::sync::OnceLock::new();
        TABLE.get_or_init(|| {
            let mut t = [0u32; 100];
            let mut points = 0.0f64;
            for level in 2..=99usize {
                let l = (level - 1) as f64;
                points += (l + 300.0 * 2.0f64.powf(l / 7.0)).floor();
                t[level] = (points / 4.0).floor() as u32;
            }
            t
        })
    }

    pub fn xp_for_level(level: u32) -> u32 {
        Self::xp_table()[level.clamp(1, 99) as usize]
    }

    pub fn level_for_xp(xp: u32) -> u32 {
        let t = Self::xp_table();
        (1..=99u32)
            .rev()
            .find(|&l| xp >= t[l as usize])
            .unwrap_or(1)
    }

    pub fn get_level(&self, skill: Skill) -> u32 {
        Self::level_for_xp(self.get_xp(skill))
    }

    /// The level with any boost: what combat rolls use. Requirements, combat level and
    /// total level use the base `get_level`.
    pub fn boosted_level(&self, skill: Skill) -> u32 {
        let boost = self.boosts.get(&skill).copied().unwrap_or(0);
        (self.get_level(skill) as i32 + boost).max(0) as u32
    }

    /// Raises the skill to `amount` over its base level, unless it is boosted higher already.
    pub fn boost(&mut self, skill: Skill, amount: u32) {
        let b = self.boosts.entry(skill).or_insert(0);
        *b = (*b).max(amount as i32);
    }

    /// Moves every boost one level back toward the base level.
    pub fn restore_one(&mut self) {
        for b in self.boosts.values_mut() {
            *b -= b.signum();
        }
        self.boosts.retain(|_, b| *b != 0);
    }

    /// Whole XP, as the game shows it (the tenths are never shown).
    pub fn get_xp(&self, skill: Skill) -> u32 {
        self.get_xp_tenths(skill) / 10
    }

    pub fn get_xp_tenths(&self, skill: Skill) -> u32 {
        *self.tenths.get(&skill).unwrap_or(&0)
    }

    /// Sets a skill to exactly `xp` whole XP.
    pub fn set_xp(&mut self, skill: Skill, xp: u32) {
        self.tenths
            .insert(skill, xp.saturating_mul(10).min(MAX_XP_TENTHS));
    }

    /// Adds whole XP; returns the new level if it went up.
    pub fn add_xp(&mut self, skill: Skill, amount: u32) -> Option<u32> {
        self.add_xp_tenths(skill, amount.saturating_mul(10))
    }

    /// Adds XP given in tenths; returns the new level if it went up.
    pub fn add_xp_tenths(&mut self, skill: Skill, tenths: u32) -> Option<u32> {
        let old_lvl = self.get_level(skill);
        let entry = self.tenths.entry(skill).or_insert(0);
        *entry = entry.saturating_add(tenths).min(MAX_XP_TENTHS);
        let new_lvl = self.get_level(skill);
        (new_lvl > old_lvl).then_some(new_lvl)
    }

    /// Turns XP saved as whole numbers (saves before version 13) into tenths.
    pub fn whole_xp_to_tenths(&mut self) {
        for xp in self.tenths.values_mut() {
            *xp = xp.saturating_mul(10).min(MAX_XP_TENTHS);
        }
    }

    pub fn combat_level(&self) -> u32 {
        let att = self.get_level(Skill::Attack) as f32;
        let str_lvl = self.get_level(Skill::Strength) as f32;
        let def = self.get_level(Skill::Defence) as f32;
        let hp = self.get_level(Skill::Hitpoints) as f32;
        let pray = self.get_level(Skill::Prayer) as f32;
        let rng = self.get_level(Skill::Ranged) as f32;
        let mag = self.get_level(Skill::Magic) as f32;

        let base = 0.25 * (def + hp + (pray / 2.0).floor());
        let melee = 0.325 * (att + str_lvl);
        let range = 0.325 * ((rng * 1.5).floor());
        let mage = 0.325 * ((mag * 1.5).floor());
        (base + melee.max(range).max(mage)).floor() as u32
    }

    pub fn total_level(&self) -> u32 {
        Skill::ALL.iter().map(|&s| self.get_level(s)).sum()
    }

    /// Whole experience across every skill.
    pub fn total_xp(&self) -> u64 {
        Skill::ALL
            .iter()
            .map(|&s| self.get_xp_tenths(s) as u64)
            .sum::<u64>()
            / 10
    }

    /// How far through its current level a skill is, 0..1; 1 at level 99.
    pub fn level_progress(&self, skill: Skill) -> f32 {
        let lvl = self.get_level(skill);
        if lvl >= 99 {
            return 1.0;
        }
        let (from, to) = (Self::xp_for_level(lvl), Self::xp_for_level(lvl + 1));
        (self.get_xp(skill) - from) as f32 / (to - from) as f32
    }
}

#[cfg(test)]
mod splat_tests {
    use super::*;

    #[test]
    fn a_splat_shows_two_ticks_and_the_bar_lingers_after() {
        let (mut splats, mut bar) = (vec![HitSplat::new(4, SplatKind::Damage)], 0);
        HitSplat::age(&mut splats, &mut bar);
        assert_eq!(splats.len(), 1, "gone after one tick");
        assert_eq!(bar, HP_BAR_TICKS);
        HitSplat::age(&mut splats, &mut bar);
        assert!(splats.is_empty(), "a splat outlived two ticks");
        for _ in 0..HP_BAR_TICKS {
            HitSplat::age(&mut splats, &mut bar);
        }
        assert_eq!(bar, 0, "the health bar stayed up out of combat");
    }

    #[test]
    fn hits_by_others_are_marked() {
        assert!(HitSplat::new(3, SplatKind::Damage).mine);
        let other = HitSplat::by_other(3, SplatKind::Damage);
        assert!(!other.mine);
        assert_eq!(other.ticks_remaining, SPLAT_TICKS);
    }
}

#[cfg(test)]
mod prayer_tests {
    use super::*;

    #[test]
    fn only_a_ward_shows_overhead() {
        let mut on = ActivePrayers::new();
        assert_eq!(Prayer::overhead(&on), None);
        on.insert(Prayer::StoneHide);
        assert_eq!(
            Prayer::overhead(&on),
            None,
            "a stat prayer has no overhead icon"
        );
        on.insert(Prayer::WardMissiles);
        assert_eq!(Prayer::overhead(&on), Some(Prayer::WardMissiles));
    }

    #[test]
    fn prayer_tooltips_say_effect_and_drain() {
        assert_eq!(
            Prayer::StoneHide.tooltip(),
            "Stone Hide (level 10)\nRaises your Defence by 10%.\nDrain rate: 6 (a point every 6 s)"
        );
        assert!(Prayer::WardMelee.tooltip().ends_with("(a point every 3 s)"));
        let spec =
            crate::special_combat::SpecialState::spec_description(Some(ItemId::VoidlashWhip));
        assert_eq!(
            spec.as_deref(),
            Some("Lash\nRolls to hit twice and keeps the better hit.\nCost: 50% special energy")
        );
        assert_eq!(
            crate::special_combat::SpecialState::spec_description(None),
            None
        );
    }

    #[test]
    fn level_progress_and_total_xp() {
        let mut s = SkillSet::default();
        let base = s.total_xp();
        let lvl = s.get_level(Skill::Mining);
        let (from, to) = (SkillSet::xp_for_level(lvl), SkillSet::xp_for_level(lvl + 1));
        s.add_xp(
            Skill::Mining,
            from + (to - from) / 2 - s.get_xp(Skill::Mining),
        );
        assert!((s.level_progress(Skill::Mining) - 0.5).abs() < 0.01);
        assert!(s.total_xp() > base);
        s.add_xp(Skill::Mining, 14_000_000);
        assert_eq!(s.level_progress(Skill::Mining), 1.0);
    }

    #[test]
    fn xp_keeps_tenths_but_shows_whole_xp() {
        let mut s = SkillSet::default();
        // Two oak logs: 37.5 then 75.0; the first shows as 37.
        s.add_xp_tenths(Skill::Woodcutting, 375);
        assert_eq!(s.get_xp(Skill::Woodcutting), 37);
        s.add_xp_tenths(Skill::Woodcutting, 375);
        assert_eq!(s.get_xp(Skill::Woodcutting), 75);
        assert_eq!(s.get_xp_tenths(Skill::Woodcutting), 750);
        // Level 2 at 83 XP, not 82.9.
        s.set_xp(Skill::Mining, 0);
        s.add_xp_tenths(Skill::Mining, 829);
        assert_eq!(s.get_level(Skill::Mining), 1);
        assert_eq!(s.add_xp_tenths(Skill::Mining, 1), Some(2));
        // Capped at 200,000,000.0 XP.
        s.add_xp(Skill::Attack, 250_000_000);
        assert_eq!(s.get_xp(Skill::Attack), 200_000_000);
    }

    #[test]
    fn every_item_is_listed_once() {
        let mut seen: Vec<usize> = ItemId::ALL.iter().map(|&id| id as usize).collect();
        seen.sort_unstable();
        let last = ItemId::TrackingGem as usize;
        assert_eq!(
            seen,
            (0..=last).collect::<Vec<_>>(),
            "ItemId::ALL misses or repeats an item"
        );
    }
}
