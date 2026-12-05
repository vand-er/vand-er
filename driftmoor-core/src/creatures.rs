//! The wider world's monsters and bosses, defined as data. Each creature has a level,
//! hitpoints, a body shape for its 3D model, colours, a size, and a drop table.
//! `NpcKind::Creature(Cr)` turns any of them into a regular NPC.

use crate::rng::gen_range;
use crate::types::{ItemId, ItemStack};
use serde::{Deserialize, Serialize};

/// Body plans the 3D renderer knows how to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Humanoid,
    Giant,
    Skeleton,
    Ghost,
    Quadruped,
    Bear,
    Dragon,
    Spider,
    Scorpion,
    Crab,
    Serpent,
    Blob,
    Bird,
    Demon,
    Bat,
    Insect,
}

#[derive(Debug, Clone, Copy)]
pub struct Drop {
    pub item: ItemId,
    pub min: u32,
    pub max: u32,
    /// Chance out of 1000.
    pub per_mille: u16,
}

const fn d(item: ItemId, min: u32, max: u32, per_mille: u16) -> Drop {
    Drop {
        item,
        min,
        max,
        per_mille,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CrDef {
    pub name: &'static str,
    pub level: u32,
    pub hp: u32,
    pub aggressive: bool,
    pub shape: Shape,
    pub body: (u8, u8, u8),
    pub head: (u8, u8, u8),
    pub scale: f32,
    pub boss: bool,
    /// Always dropped (bones and the like).
    pub always: Option<ItemId>,
    /// Coin drop range (min, max); (0, 0) for none.
    pub coins: (u32, u32),
    pub drops: &'static [Drop],
}

macro_rules! creatures {
    ($($v:ident => $def:expr,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Cr { $($v,)* }
        impl Cr {
            #[cfg(test)]
            pub const ALL: &'static [Cr] = &[$(Cr::$v,)*];
            pub fn def(self) -> CrDef {
                match self { $(Cr::$v => $def,)* }
            }
        }
    };
}

#[allow(clippy::too_many_arguments)]
const fn c(
    name: &'static str,
    level: u32,
    hp: u32,
    aggressive: bool,
    shape: Shape,
    body: (u8, u8, u8),
    head: (u8, u8, u8),
    scale: f32,
    always: Option<ItemId>,
    coins: (u32, u32),
    drops: &'static [Drop],
) -> CrDef {
    CrDef {
        name,
        level,
        hp,
        aggressive,
        shape,
        body,
        head,
        scale,
        boss: false,
        always,
        coins,
        drops,
    }
}

const fn boss(mut def: CrDef) -> CrDef {
    def.boss = true;
    def
}

use ItemId as I;
use Shape as S;
const B: Option<ItemId> = Some(I::Bones);
const BB: Option<ItemId> = Some(I::BigBones);
const DB: Option<ItemId> = Some(I::DragonBones);
const NONE: Option<ItemId> = None;
const SKIN: (u8, u8, u8) = (225, 185, 150);

// Shared drop tables.
const LOW: &[Drop] = &[
    d(I::BronzeArrow, 2, 8, 120),
    d(I::AirRune, 3, 9, 100),
    d(I::MindRune, 2, 6, 80),
    d(I::BronzeSword, 1, 1, 25),
];
const MID: &[Drop] = &[
    d(I::IronScimitar, 1, 1, 30),
    d(I::IronFullHelm, 1, 1, 25),
    d(I::FireRune, 5, 20, 120),
    d(I::WaterRune, 5, 20, 100),
    d(I::Coal, 1, 3, 60),
    d(I::ClueScroll, 1, 1, 8),
];
const HIGH: &[Drop] = &[
    d(I::SteelScimitar, 1, 1, 40),
    d(I::CobaltScimitar, 1, 1, 20),
    d(I::DeathRune, 3, 10, 80),
    d(I::BloodRune, 2, 6, 50),
    d(I::IronPlatebody, 1, 1, 25),
    d(I::ClueScroll, 1, 1, 15),
];
const ELITE: &[Drop] = &[
    d(I::OrichalcumScimitar, 1, 1, 30),
    d(I::StarmetalFullHelm, 1, 1, 12),
    d(I::StarmetalPlatelegs, 1, 1, 8),
    d(I::DeathRune, 10, 40, 150),
    d(I::BloodRune, 10, 30, 100),
    d(I::ClueScroll, 1, 1, 25),
];
const DRAGON: &[Drop] = &[
    d(I::StarmetalScimitar, 1, 1, 6),
    d(I::CobaltScimitar, 1, 1, 40),
    d(I::FireRune, 20, 60, 200),
    d(I::StarmetalFullHelm, 1, 1, 10),
];
const BOSS: &[Drop] = &[
    d(I::StarmetalPlatebody, 1, 1, 80),
    d(I::StarmetalPlatelegs, 1, 1, 100),
    d(I::StarmetalKiteshield, 1, 1, 100),
    d(I::StarmetalScimitar, 1, 1, 150),
    d(I::VoidlashWhip, 1, 1, 25),
    d(I::VenomfangDagger, 1, 1, 25),
    d(I::DeathRune, 50, 150, 300),
    d(I::BloodRune, 40, 120, 250),
    d(I::RewardCasket, 1, 1, 60),
];
const IMP: &[Drop] = &[
    d(I::Feather, 1, 4, 200),
    d(I::Egg, 1, 1, 100),
    d(I::Beer, 1, 1, 80),
    d(I::Tinderbox, 1, 1, 60),
];
const GHOSTLY: &[Drop] = &[d(I::AirRune, 5, 15, 200)];
const FARM: &[Drop] = &[d(I::Feather, 2, 6, 300), d(I::Egg, 1, 1, 100)];
const HIDE: &[Drop] = &[d(I::Cowhide, 1, 1, 1000)];
const HERB: &[Drop] = &[
    d(I::GrimySagewort, 1, 1, 200),
    d(I::SagewortSeed, 1, 2, 120),
];
const DRUID: &[Drop] = &[
    d(I::GrimySagewort, 1, 2, 350),
    d(I::SagewortSeed, 1, 3, 150),
    d(I::AirRune, 5, 15, 100),
    d(I::EarthRune, 5, 15, 100),
];
const KNIGHT: &[Drop] = &[
    d(I::IronFullHelm, 1, 1, 60),
    d(I::IronPlatelegs, 1, 1, 40),
    d(I::IronKiteshield, 1, 1, 30),
    d(I::SteelScimitar, 1, 1, 30),
];
const FISHY: &[Drop] = &[d(I::RawShrimps, 1, 3, 400), d(I::Shrimps, 1, 2, 150)];
const ORE: &[Drop] = &[
    d(I::CopperOre, 1, 2, 150),
    d(I::TinOre, 1, 2, 150),
    d(I::IronOre, 1, 2, 120),
    d(I::Coal, 1, 2, 120),
    d(I::BronzePickaxe, 1, 1, 40),
];

creatures! {
    // ------------------------------------------------------------ vermin and wildlife
    Rat => c("Rat", 1, 2, false, S::Quadruped, (110, 100, 95), (130, 110, 105), 0.4, NONE, (0, 0), &[]),
    GiantRat => c("Giant rat", 6, 8, true, S::Quadruped, (95, 80, 70), (120, 100, 90), 0.6, B, (0, 0), &[]),
    Spider => c("Spider", 1, 2, false, S::Spider, (60, 45, 35), (70, 55, 40), 0.4, NONE, (0, 0), &[]),
    GiantSpider => c("Giant spider", 27, 32, true, S::Spider, (55, 40, 30), (80, 30, 30), 0.9, NONE, (0, 0), &[]),
    Imp => c("Imp", 7, 8, false, S::Humanoid, (175, 40, 30), (200, 60, 40), 0.55, NONE, (0, 0), IMP),
    Duck => c("Duck", 1, 3, false, S::Bird, (240, 240, 235), (60, 120, 60), 0.5, B, (0, 0), FARM),
    Seagull => c("Seagull", 3, 6, false, S::Bird, (235, 235, 240), (250, 250, 250), 0.55, B, (0, 0), FARM),
    Wolf => c("Wolf", 25, 34, true, S::Quadruped, (120, 120, 125), (150, 150, 155), 0.9, B, (0, 0), &[]),
    WhiteWolf => c("White wolf", 38, 44, true, S::Quadruped, (225, 225, 230), (240, 240, 245), 1.0, B, (0, 0), &[]),
    Bear => c("Bear", 21, 27, false, S::Bear, (90, 60, 35), (100, 70, 45), 1.1, BB, (0, 0), HIDE),
    Unicorn => c("Unicorn", 15, 19, false, S::Quadruped, (245, 245, 250), (255, 240, 200), 1.0, B, (0, 0), &[]),
    Scorpion => c("Scorpion", 14, 17, true, S::Scorpion, (90, 50, 30), (110, 60, 35), 0.8, NONE, (0, 0), &[]),
    KingScorpion => c("Great scorpion", 32, 30, true, S::Scorpion, (45, 30, 25), (60, 35, 30), 1.1, NONE, (0, 0), &[]),
    Snake => c("Snake", 24, 22, true, S::Serpent, (70, 110, 40), (90, 130, 50), 0.8, B, (0, 0), &[]),
    Crocodile => c("Crocodile", 63, 62, true, S::Serpent, (60, 85, 45), (75, 100, 55), 1.3, BB, (0, 0), &[]),
    Monkey => c("Monkey", 3, 6, false, S::Humanoid, (120, 80, 45), (150, 110, 70), 0.5, B, (0, 0), &[]),
    Jogre => c("Jungle brute", 53, 60, true, S::Giant, (70, 100, 55), (85, 120, 65), 1.4, BB, (5, 60), MID),
    RockCrab => c("Boulder crab", 13, 50, true, S::Crab, (120, 115, 105), (140, 130, 120), 1.0, NONE, (0, 0), FISHY),
    SandCrab => c("Dune crab", 15, 60, true, S::Crab, (200, 180, 120), (215, 195, 140), 1.0, NONE, (0, 0), FISHY),
    Dagannoth => c("Deepfang", 74, 70, true, S::Serpent, (60, 70, 45), (80, 95, 55), 1.4, BB, (0, 0), HIGH),
    KalphiteWorker => c("Hive worker", 28, 40, true, S::Insect, (150, 130, 60), (170, 150, 70), 0.9, NONE, (0, 0), &[]),
    KalphiteSoldier => c("Hive soldier", 85, 90, true, S::Insect, (120, 100, 40), (150, 120, 50), 1.3, NONE, (0, 0), HIGH),
    Bat => c("Bat", 6, 8, true, S::Bat, (50, 40, 40), (60, 50, 50), 0.5, B, (0, 0), &[]),
    GiantBat => c("Giant bat", 27, 32, true, S::Bat, (60, 45, 40), (80, 60, 50), 0.9, B, (0, 0), &[]),
    // ------------------------------------------------------------ people
    Mugger => c("Mugger", 6, 8, true, S::Humanoid, (70, 60, 50), SKIN, 1.0, B, (1, 20), LOW),
    Thief => c("Thief", 14, 17, false, S::Humanoid, (40, 40, 45), SKIN, 1.0, B, (5, 40), LOW),
    Highwayman => c("Highwayman", 5, 13, true, S::Humanoid, (30, 30, 30), SKIN, 1.0, B, (5, 30), LOW),
    Bandit => c("Bandit", 22, 27, true, S::Humanoid, (150, 120, 80), (200, 160, 120), 1.0, B, (10, 120), MID),
    Barbarian => c("Barbarian", 10, 14, false, S::Humanoid, (140, 90, 50), SKIN, 1.05, B, (3, 30), LOW),
    DarkWarrior => c("Dark warrior", 8, 17, true, S::Humanoid, (35, 30, 40), (60, 55, 65), 1.0, B, (2, 30), LOW),
    BlackKnight => c("Dusk knight", 33, 42, true, S::Humanoid, (25, 25, 30), (40, 40, 45), 1.05, B, (10, 60), KNIGHT),
    WhiteKnight => c("Dawn knight", 36, 52, false, S::Humanoid, (230, 230, 235), (240, 240, 245), 1.05, B, (10, 60), KNIGHT),
    Paladin => c("Paladin", 62, 66, false, S::Humanoid, (210, 200, 160), (230, 220, 180), 1.05, B, (40, 200), HIGH),
    Pirate => c("Pirate", 23, 20, true, S::Humanoid, (120, 30, 30), SKIN, 1.0, B, (5, 60), MID),
    Druid => c("Druid", 13, 20, false, S::Humanoid, (230, 230, 220), (230, 230, 220), 1.0, B, (0, 0), DRUID),
    ChaosDruid => c("Wild druid", 13, 20, true, S::Humanoid, (60, 50, 50), SKIN, 1.0, B, (1, 20), DRUID),
    Dwarf => c("Dwarf", 10, 16, false, S::Humanoid, (130, 90, 50), (190, 120, 70), 0.7, B, (2, 25), ORE),
    ChaosDwarf => c("Rogue dwarf", 48, 61, true, S::Humanoid, (110, 30, 30), (200, 120, 80), 0.75, B, (10, 80), ORE),
    Gnome => c("Gnome", 1, 5, false, S::Humanoid, (90, 140, 70), (210, 170, 130), 0.6, B, (1, 10), &[]),
    ElfWarrior => c("Elf warrior", 90, 105, false, S::Humanoid, (60, 110, 60), (230, 220, 200), 1.05, B, (20, 150), HIGH),
    Ogre => c("Ogre", 53, 60, true, S::Giant, (120, 140, 80), (140, 160, 95), 1.5, BB, (5, 50), MID),
    Troll => c("Mountain troll", 69, 90, true, S::Giant, (100, 100, 90), (120, 120, 110), 1.5, BB, (10, 80), MID),
    IceTroll => c("Ice troll", 82, 95, true, S::Giant, (180, 200, 220), (200, 220, 235), 1.5, BB, (10, 80), HIGH),
    Werewolf => c("Werewolf", 24, 60, true, S::Bear, (90, 80, 70), (110, 95, 80), 1.2, B, (5, 60), MID),
    Vampyre => c("Vampire", 64, 60, true, S::Humanoid, (50, 20, 30), (200, 200, 210), 1.0, B, (10, 120), HIGH),
    Ghoul => c("Ghoul", 42, 50, true, S::Humanoid, (90, 110, 90), (120, 140, 120), 1.0, B, (0, 0), MID),
    // ------------------------------------------------------------ undead and giants
    Skeleton => c("Skeleton", 21, 24, true, S::Skeleton, (225, 220, 205), (235, 230, 215), 1.0, B, (3, 40), LOW),
    Zombie => c("Zombie", 13, 22, true, S::Humanoid, (80, 100, 70), (120, 150, 110), 1.0, B, (2, 30), LOW),
    Ghost => c("Ghost", 19, 25, true, S::Ghost, (220, 225, 235), (235, 240, 250), 1.0, NONE, (0, 0), GHOSTLY),
    HillGiant => c("Hill giant", 28, 35, true, S::Giant, (130, 100, 70), (190, 150, 110), 1.6, BB, (5, 50), MID),
    MossGiant => c("Bog giant", 42, 60, true, S::Giant, (70, 120, 60), (90, 140, 75), 1.7, BB, (10, 80), MID),
    IceGiant => c("Ice giant", 53, 70, true, S::Giant, (170, 200, 230), (190, 215, 240), 1.7, BB, (10, 80), MID),
    FireGiant => c("Fire giant", 86, 111, true, S::Giant, (200, 90, 40), (230, 130, 60), 1.8, BB, (20, 150), HIGH),
    IceWarrior => c("Frost warrior", 57, 59, true, S::Humanoid, (160, 200, 235), (190, 220, 245), 1.1, NONE, (0, 0), MID),
    EarthWarrior => c("Stone warrior", 51, 54, true, S::Humanoid, (110, 90, 60), (130, 110, 80), 1.1, B, (5, 60), MID),
    // ------------------------------------------------------------ demons, dragons, slayer beasts
    GreaterDemon => c("Pit demon", 92, 87, true, S::Demon, (170, 30, 25), (200, 40, 30), 1.7, BB, (20, 200), HIGH),
    BlackDemon => c("Shadow demon", 172, 157, true, S::Demon, (30, 25, 30), (45, 35, 45), 1.9, BB, (50, 400), ELITE),
    Hellhound => c("Cinderhound", 122, 116, true, S::Quadruped, (150, 30, 20), (190, 60, 30), 1.4, BB, (0, 0), HIGH),
    BabyDragon => c("Baby dragon", 48, 50, true, S::Dragon, (70, 130, 70), (90, 150, 90), 0.9, BB, (0, 0), &[]),
    GreenDragon => c("Green dragon", 79, 75, true, S::Dragon, (60, 140, 60), (80, 160, 80), 1.5, DB, (20, 200), DRAGON),
    BlueDragon => c("Blue dragon", 111, 105, true, S::Dragon, (60, 90, 170), (80, 110, 190), 1.6, DB, (30, 250), DRAGON),
    RedDragon => c("Red dragon", 152, 140, true, S::Dragon, (170, 40, 30), (190, 60, 40), 1.7, DB, (40, 300), DRAGON),
    BlackDragon => c("Black dragon", 227, 190, true, S::Dragon, (30, 30, 35), (50, 50, 55), 1.9, DB, (60, 400), DRAGON),
    BronzeDragon => c("Copperscale dragon", 131, 122, true, S::Dragon, (170, 120, 60), (190, 140, 70), 1.6, DB, (30, 250), DRAGON),
    IronDragon => c("Ironscale dragon", 189, 165, true, S::Dragon, (120, 120, 125), (140, 140, 145), 1.7, DB, (40, 300), DRAGON),
    SteelDragon => c("Steelscale dragon", 246, 210, true, S::Dragon, (170, 175, 185), (190, 195, 205), 1.8, DB, (60, 400), DRAGON),
    LavaDragon => c("Magma dragon", 252, 230, true, S::Dragon, (80, 30, 20), (230, 110, 40), 1.8, DB, (60, 400), DRAGON),
    CrawlingHand => c("Grasping hand", 8, 16, true, S::Insect, (200, 170, 140), (210, 180, 150), 0.5, B, (0, 0), &[]),
    Banshee => c("Banshee", 23, 22, true, S::Ghost, (200, 210, 180), (220, 230, 200), 1.0, NONE, (0, 0), MID),
    Bloodveld => c("Lashtongue", 76, 120, true, S::Blob, (170, 60, 70), (200, 80, 90), 1.2, B, (5, 60), MID),
    Gargoyle => c("Gargoyle", 111, 105, true, S::Demon, (110, 110, 115), (130, 130, 135), 1.5, NONE, (20, 200), HIGH),
    Nechryael => c("Plaguewing", 115, 105, true, S::Demon, (120, 40, 50), (150, 60, 70), 1.5, NONE, (20, 200), HIGH),
    AbyssalDemon => c("Void fiend", 124, 150, true, S::Demon, (90, 30, 90), (120, 50, 120), 1.5, NONE, (20, 300), ELITE),
    Turoth => c("Cave creeper", 23, 22, true, S::Insect, (110, 120, 60), (130, 140, 70), 0.8, NONE, (0, 0), HERB),
    // ------------------------------------------------------------ bosses
    Burrowmaw => boss(c("Burrowmaw", 230, 200, true, S::Quadruped, (70, 55, 45), (90, 70, 55), 2.4, BB, (500, 3000), BOSS)),
    HiveQueen => boss(c("Hive Queen Kheth", 333, 255, true, S::Insect, (150, 120, 40), (190, 160, 60), 2.6, BB, (1000, 5000), BOSS)),
    Gorrumb => boss(c("Gorrumb the Hill Lord", 106, 120, true, S::Giant, (120, 90, 60), (180, 140, 100), 2.2, BB, (300, 2000), BOSS)),
    Mossheart => boss(c("Mossheart", 159, 140, true, S::Giant, (50, 110, 50), (70, 130, 60), 2.3, BB, (300, 2000), BOSS)),
    Riftspawn => boss(c("Riftspawn", 305, 250, true, S::Blob, (140, 60, 200), (200, 120, 240), 2.2, NONE, (1000, 5000), BOSS)),
    UrsokTheAncient => boss(c("Ursok the Ancient", 470, 255, true, S::Bear, (80, 55, 30), (100, 70, 40), 2.8, BB, (1000, 6000), BOSS)),
    Silkmother => boss(c("Silkmother", 464, 255, true, S::Spider, (40, 30, 30), (120, 30, 30), 2.8, NONE, (1000, 6000), BOSS)),
    BoneLord => boss(c("Bone Lord Varkath", 454, 255, true, S::Skeleton, (210, 205, 190), (230, 225, 210), 2.4, BB, (1000, 6000), BOSS)),
    Stingqueen => boss(c("Stingqueen", 225, 200, true, S::Scorpion, (40, 25, 20), (70, 40, 30), 2.4, NONE, (500, 4000), BOSS)),
    Tidewrath => boss(c("Tidewrath", 303, 255, true, S::Serpent, (40, 70, 60), (60, 100, 80), 2.6, BB, (800, 5000), BOSS)),
    Venomcoil => boss(c("Venomcoil", 725, 255, true, S::Serpent, (60, 150, 60), (90, 180, 80), 3.0, NONE, (2000, 8000), BOSS)),
    Frostwyrm => boss(c("Frostwyrm", 732, 255, true, S::Dragon, (150, 190, 220), (190, 220, 240), 3.0, DB, (2000, 8000), BOSS)),
    SpiritColossus => boss(c("Spirit Colossus", 785, 255, true, S::Giant, (200, 210, 230), (230, 235, 245), 3.0, NONE, (3000, 10000), BOSS)),
    Skywarden => boss(c("Skywarden Aeryth", 580, 255, true, S::Bird, (200, 200, 220), (230, 230, 240), 2.6, BB, (2000, 8000), BOSS)),
    SeraphCommander => boss(c("Seraph Commander", 596, 255, true, S::Humanoid, (240, 230, 190), (250, 245, 220), 2.2, BB, (2000, 8000), BOSS)),
    AshGeneral => boss(c("The Ash General", 650, 255, true, S::Demon, (90, 30, 20), (150, 50, 30), 2.6, BB, (2000, 8000), BOSS)),
    Cradlemother => boss(c("Cradlemother", 318, 255, true, S::Spider, (90, 80, 60), (140, 110, 80), 2.6, NONE, (800, 5000), BOSS)),
    DeepKraken => boss(c("Deep Kraken", 291, 255, true, S::Serpent, (60, 40, 70), (90, 60, 100), 2.8, NONE, (1000, 6000), BOSS)),
}

impl Cr {
    /// Combat stats for this creature, in the shape the combat code uses.
    pub fn stats(self) -> crate::combat::NpcStats {
        let def = self.def();
        let lvl = def.level;
        // Spread the combat level across attack, strength and defence.
        let base = (lvl * 3 / 4).max(1);
        let bonus = (lvl as i32 / 3).min(if def.boss { 160 } else { 120 });
        crate::combat::NpcStats {
            name: def.name,
            combat_level: lvl,
            max_hp: def.hp,
            attack: base,
            strength: base,
            defence: base,
            attack_bonus: bonus,
            strength_bonus: bonus,
            defence_bonus: bonus,
            attack_speed: if def.boss { 5 } else { 4 },
            aggressive: def.aggressive,
            attackable: true,
            respawn_ticks: if def.boss { 150 } else { 25 + lvl.min(100) / 2 },
        }
    }

    pub fn roll_drops(self) -> Vec<ItemStack> {
        let def = self.def();
        let mut out = Vec::new();
        if let Some(item) = def.always {
            out.push(ItemStack {
                id: item,
                amount: 1,
                noted: false,
            });
        }
        if def.coins.1 > 0 && gen_range(0, 100) < 70 {
            out.push(ItemStack {
                id: ItemId::Coins,
                amount: gen_range(def.coins.0, def.coins.1 + 1),
                noted: false,
            });
        }
        let rolls = if def.boss { 3 } else { 1 };
        for _ in 0..rolls {
            for drop in def.drops {
                if gen_range(0u32, 1000) < drop.per_mille as u32 {
                    out.push(ItemStack {
                        id: drop.item,
                        amount: gen_range(drop.min, drop.max + 1),
                        noted: false,
                    });
                    break;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_creature_is_sane() {
        let mut names = std::collections::HashSet::new();
        for cr in Cr::ALL {
            let def = cr.def();
            assert!(def.hp > 0 && def.level > 0, "{:?}", cr);
            assert!(names.insert(def.name), "duplicate name {}", def.name);
            for d in def.drops {
                assert!(d.min <= d.max && d.per_mille <= 1000, "{:?}", cr);
            }
        }
    }
}
