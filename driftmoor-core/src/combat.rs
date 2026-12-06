use crate::items::EquipmentBonus;
use crate::rng::gen_range;
use crate::rules::accuracy::roll_hit;
use crate::rules::attack_type::MeleeType;
use crate::types::{
    ActivePrayers, CombatStyle, HitSplat, ItemId, ItemStack, Prayer, Skill, SkillSet, TilePos,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum NpcKind {
    Corwin,
    NightStalker,
    Ada,
    Sheep,
    Tomas,
    Elsie,
    Aldwin,
    Mirela,
    /// The magus who teleports you to the essence cavern (`essence_mine`).
    Hollis,
    Grubfoot,
    EmberImp,
    CinderHound,
    MagmaGolem,
    Pell,
    WarlordGrukk,
    Orrin,
    Morvane,
    Ulrich,
    Kessa,
    Brannoc,
    Sylas,
    Ezrin,
    Magmaw,
    Vyrnax,
    Guildmaster,
    Man,
    Woman,
    Goblin,
    Cow,
    Chicken,
    GiantFrog,
    DarkWizard,
    Raider,
    Guard,
    LesserDemon,
    Cook,
    Banker,
    Shopkeeper,
    MarketClerk,
    /// Changes a character's look, free of charge (`appearance.rs`).
    Tailor,
    /// Tans cowhides into leather for a coin each (`rules::crafting`).
    Tanner,
    /// A town steward who sets where you wake after dying (`respawn::RESPAWN_POINTS[i]`).
    Steward(u8),
    /// A monster or boss from the creature table (`creatures.rs`).
    Creature(crate::creatures::Cr),
    /// A random-event visitor: talk to them for a gift, or dismiss them.
    Visitor(crate::random_events::RandomEventKind),
}

/// How an NPC attacks. Melee reaches the four tiles beside it; ranged and magic reach
/// `NPC_DISTANCE_REACH` tiles in line of sight. Each is blocked in full by its ward prayer.
/// https://oldschool.runescape.wiki/w/Protection_prayers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackStyle {
    Melee,
    Ranged,
    Magic,
}

/// Ticks a thawed NPC can't be frozen again (ice spells). https://oldschool.runescape.wiki/w/Freeze
pub const FREEZE_IMMUNITY_TICKS: u8 = 5;

/// How far an NPC's ranged or magic attack reaches.
pub const NPC_DISTANCE_REACH: u32 = 7;

#[derive(Debug, Clone, Copy)]
pub struct NpcStats {
    pub name: &'static str,
    pub combat_level: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub strength: u32,
    pub defence: u32,
    pub attack_bonus: i32,
    pub strength_bonus: i32,
    pub defence_bonus: i32,
    pub attack_speed: u8,
    pub aggressive: bool,
    pub attackable: bool,
    pub respawn_ticks: u32,
}

impl NpcKind {
    /// How this monster attacks in melee.
    pub fn melee_type(self) -> MeleeType {
        use crate::creatures::Shape as S;
        match self {
            NpcKind::Creature(cr) => match cr.def().shape {
                S::Spider | S::Scorpion | S::Insect | S::Serpent | S::Bird | S::Bat => {
                    MeleeType::Stab
                }
                S::Giant | S::Crab | S::Blob | S::Ghost => MeleeType::Crush,
                S::Humanoid | S::Skeleton | S::Quadruped | S::Bear | S::Dragon | S::Demon => {
                    MeleeType::Slash
                }
            },
            NpcKind::Guard | NpcKind::Chicken | NpcKind::EmberImp => MeleeType::Stab,
            NpcKind::NightStalker
            | NpcKind::CinderHound
            | NpcKind::Raider
            | NpcKind::WarlordGrukk
            | NpcKind::Vyrnax
            | NpcKind::LesserDemon
            | NpcKind::Sheep => MeleeType::Slash,
            _ => MeleeType::Crush,
        }
    }

    /// Defence bonus against one melee type: the base bonus shifted by what the body is
    /// weak or strong against (bones and shells break under crush, scales turn blades,
    /// soft bodies soak up blunt blows).
    pub fn melee_defence(self, t: MeleeType) -> i32 {
        use crate::creatures::Shape as S;
        let base = self.stats().defence_bonus;
        // (stab, slash, crush)
        let shift = match self {
            NpcKind::Creature(cr) => match cr.def().shape {
                S::Skeleton => (20, 10, -20),
                S::Crab | S::Scorpion | S::Insect | S::Spider => (10, 15, -15),
                S::Blob | S::Serpent | S::Ghost => (-10, 0, 15),
                S::Dragon => (-10, 10, 10),
                S::Quadruped | S::Bear | S::Bird | S::Bat => (5, -10, 5),
                S::Giant => (-10, 5, 5),
                S::Humanoid | S::Demon => (0, 0, 0),
            },
            // Armoured fighters shrug off blades but dent under crush.
            NpcKind::Guard | NpcKind::Raider | NpcKind::WarlordGrukk => (5, 10, -10),
            NpcKind::MagmaGolem | NpcKind::Magmaw => (10, 15, -15),
            NpcKind::Vyrnax => (-10, 10, 10),
            NpcKind::Cow | NpcKind::Sheep => (5, -10, 5),
            _ => (0, 0, 0),
        };
        base + match t {
            MeleeType::Stab => shift.0,
            MeleeType::Slash => shift.1,
            MeleeType::Crush => shift.2,
        }
    }

    /// How far from its spawn an NPC wanders when idle: 0 for those that keep their post
    /// (bankers, shopkeepers, guards, bosses), a little for townsfolk, and the usual 5 for
    /// everything else (OSRS wiki: Non-player character).
    pub fn wander_radius(self) -> i32 {
        match self {
            NpcKind::Banker
            | NpcKind::Shopkeeper
            | NpcKind::MarketClerk
            | NpcKind::Tailor
            | NpcKind::Tanner
            | NpcKind::Steward(_)
            | NpcKind::Guard
            | NpcKind::Guildmaster
            | NpcKind::Pell
            | NpcKind::Orrin
            | NpcKind::Cook
            | NpcKind::Visitor(_)
            | NpcKind::WarlordGrukk
            | NpcKind::Magmaw
            | NpcKind::Vyrnax
            | NpcKind::Morvane
            | NpcKind::Ulrich
            | NpcKind::Kessa
            | NpcKind::Brannoc
            | NpcKind::Sylas
            | NpcKind::Ezrin => 0,
            NpcKind::Corwin
            | NpcKind::Ada
            | NpcKind::Tomas
            | NpcKind::Elsie
            | NpcKind::Aldwin
            | NpcKind::Mirela
            | NpcKind::Hollis => 2,
            NpcKind::Creature(cr) if cr.def().boss => 0,
            _ => 5,
        }
    }

    /// Bosses: the ones that keep a kill count.
    pub fn is_boss(self) -> bool {
        match self {
            NpcKind::Magmaw | NpcKind::WarlordGrukk | NpcKind::Vyrnax => true,
            NpcKind::Creature(cr) => cr.def().boss,
            _ => false,
        }
    }

    /// Bosses, minigame waves and random-event monsters fight anyone, whatever their level
    /// and however long the player has been about (OSRS wiki: Tolerance, exceptions).
    pub fn always_aggressive(self) -> bool {
        match self {
            NpcKind::NightStalker
            | NpcKind::EmberImp
            | NpcKind::CinderHound
            | NpcKind::MagmaGolem
            | NpcKind::Magmaw
            | NpcKind::WarlordGrukk
            | NpcKind::Vyrnax => true,
            NpcKind::Creature(cr) => cr.def().boss,
            _ => false,
        }
    }

    pub fn attack_style(self) -> AttackStyle {
        use crate::creatures::Cr;
        match self {
            NpcKind::DarkWizard | NpcKind::Creature(Cr::DeepKraken) => AttackStyle::Magic,
            NpcKind::Creature(Cr::Skywarden) => AttackStyle::Ranged,
            _ => AttackStyle::Melee,
        }
    }

    pub fn stats(self) -> NpcStats {
        match self {
            NpcKind::Creature(cr) => cr.stats(),
            NpcKind::Visitor(v) => NpcStats {
                name: match v {
                    crate::random_events::RandomEventKind::Genie => "Wandering genie",
                    crate::random_events::RandomEventKind::TravellingBaker => "Travelling baker",
                    crate::random_events::RandomEventKind::TipsyMiner => "Tipsy miner",
                },
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 0,
            },
            NpcKind::Corwin => NpcStats {
                name: "Watchman Corwin",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::NightStalker => NpcStats {
                name: "Night Stalker",
                combat_level: 34,
                max_hp: 40,
                attack: 30,
                strength: 30,
                defence: 25,
                attack_bonus: 15,
                strength_bonus: 15,
                defence_bonus: 12,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 100,
            },
            NpcKind::Ada => NpcStats {
                name: "Weaver Ada",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Sheep => NpcStats {
                name: "Sheep",
                combat_level: 2,
                max_hp: 6,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 20,
            },
            NpcKind::Tomas => NpcStats {
                name: "Tomas",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Elsie => NpcStats {
                name: "Elsie",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Aldwin => NpcStats {
                name: "Lord Aldwin",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Mirela => NpcStats {
                name: "Sage Mirela",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Hollis => NpcStats {
                name: "Magus Hollis",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::Grubfoot => NpcStats {
                name: "Chief Grubfoot",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 30,
            },
            NpcKind::EmberImp => NpcStats {
                name: "Ember Imp",
                combat_level: 22,
                max_hp: 20,
                attack: 20,
                strength: 18,
                defence: 15,
                attack_bonus: 10,
                strength_bonus: 9,
                defence_bonus: 7,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 30,
            },
            NpcKind::CinderHound => NpcStats {
                name: "Cinder Hound",
                combat_level: 45,
                max_hp: 40,
                attack: 40,
                strength: 40,
                defence: 35,
                attack_bonus: 20,
                strength_bonus: 20,
                defence_bonus: 17,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 30,
            },
            NpcKind::MagmaGolem => NpcStats {
                name: "Magma Golem",
                combat_level: 90,
                max_hp: 80,
                attack: 70,
                strength: 70,
                defence: 70,
                attack_bonus: 35,
                strength_bonus: 35,
                defence_bonus: 35,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 30,
            },
            NpcKind::Pell => NpcStats {
                name: "Pell (Banner Clash)",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::WarlordGrukk => NpcStats {
                name: "Warlord Grukk",
                combat_level: 624,
                max_hp: 255,
                attack: 220,
                strength: 210,
                defence: 190,
                attack_bonus: 75,
                strength_bonus: 65,
                defence_bonus: 55,
                attack_speed: 6,
                aggressive: true,
                attackable: true,
                respawn_ticks: 60,
            },
            NpcKind::Orrin => NpcStats {
                name: "Orrin (Slayer Master)",
                combat_level: 146,
                max_hp: 100,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Morvane
            | NpcKind::Ulrich
            | NpcKind::Kessa
            | NpcKind::Brannoc
            | NpcKind::Sylas
            | NpcKind::Ezrin => NpcStats {
                name: match self {
                    NpcKind::Morvane => "Morvane the Wretched",
                    NpcKind::Ulrich => "Ulrich the Defiled",
                    NpcKind::Kessa => "Kessa the Infested",
                    NpcKind::Brannoc => "Brannoc the Corrupted",
                    NpcKind::Sylas => "Sylas the Tainted",
                    _ => "Ezrin the Blighted",
                },
                combat_level: 115,
                max_hp: 100,
                attack: 85,
                strength: 85,
                defence: 80,
                attack_bonus: 35,
                strength_bonus: 30,
                defence_bonus: 35,
                attack_speed: 5,
                aggressive: true,
                attackable: true,
                respawn_ticks: 40,
            },
            NpcKind::Magmaw => NpcStats {
                name: "Magmaw",
                combat_level: 640,
                max_hp: 250,
                attack: 180,
                strength: 160,
                defence: 140,
                attack_bonus: 60,
                strength_bonus: 55,
                defence_bonus: 45,
                attack_speed: 8,
                aggressive: true,
                attackable: true,
                respawn_ticks: 90,
            },
            NpcKind::Vyrnax => NpcStats {
                name: "Vyrnax",
                combat_level: 83,
                max_hp: 80,
                attack: 65,
                strength: 68,
                defence: 70,
                attack_bonus: 15,
                strength_bonus: 12,
                defence_bonus: 10,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 60,
            },
            NpcKind::Guildmaster => NpcStats {
                name: "Guildmaster",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Man => NpcStats {
                name: "Man",
                combat_level: 2,
                max_hp: 7,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 25,
            },
            NpcKind::Woman => NpcStats {
                name: "Woman",
                combat_level: 2,
                max_hp: 7,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 25,
            },
            NpcKind::Goblin => NpcStats {
                name: "Goblin",
                combat_level: 2,
                max_hp: 5,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: -15,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 20,
            },
            NpcKind::Cow => NpcStats {
                name: "Cow",
                combat_level: 2,
                max_hp: 8,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: -21,
                attack_speed: 6,
                aggressive: false,
                attackable: true,
                respawn_ticks: 25,
            },
            NpcKind::Chicken => NpcStats {
                name: "Chicken",
                combat_level: 1,
                max_hp: 3,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: -42,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 18,
            },
            NpcKind::GiantFrog => NpcStats {
                name: "Giant frog",
                combat_level: 13,
                max_hp: 23,
                attack: 11,
                strength: 10,
                defence: 11,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 30,
            },
            NpcKind::DarkWizard => NpcStats {
                name: "Dark wizard",
                combat_level: 7,
                max_hp: 12,
                attack: 5,
                strength: 5,
                defence: 5,
                attack_bonus: 8,
                strength_bonus: 6,
                defence_bonus: 2,
                attack_speed: 5,
                aggressive: true,
                attackable: true,
                respawn_ticks: 35,
            },
            NpcKind::Raider => NpcStats {
                name: "Raider",
                combat_level: 10,
                max_hp: 14,
                attack: 8,
                strength: 8,
                defence: 6,
                attack_bonus: 4,
                strength_bonus: 5,
                defence_bonus: 2,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 28,
            },
            NpcKind::Guard => NpcStats {
                name: "Guard",
                combat_level: 21,
                max_hp: 22,
                attack: 19,
                strength: 18,
                defence: 14,
                attack_bonus: 12,
                strength_bonus: 10,
                defence_bonus: 18,
                attack_speed: 4,
                aggressive: false,
                attackable: true,
                respawn_ticks: 30,
            },
            NpcKind::LesserDemon => NpcStats {
                name: "Lesser demon",
                combat_level: 82,
                max_hp: 79,
                attack: 68,
                strength: 70,
                defence: 71,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 45,
            },
            NpcKind::Cook => NpcStats {
                name: "Baker Hilda",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Banker => NpcStats {
                name: "Banker",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Shopkeeper => NpcStats {
                name: "Shop keeper",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::MarketClerk => NpcStats {
                name: "Trading Post Clerk",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Tailor => NpcStats {
                name: "Odile the Tailor",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Steward(_) => NpcStats {
                name: "Steward",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
            NpcKind::Tanner => NpcStats {
                name: "Bram the Tanner",
                combat_level: 0,
                max_hp: 10,
                attack: 1,
                strength: 1,
                defence: 1,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: false,
                attackable: false,
                respawn_ticks: 10,
            },
        }
    }

    pub fn roll_drops(self) -> Vec<ItemStack> {
        let mut drops = Vec::new();
        match self {
            NpcKind::Creature(cr) => return cr.roll_drops(),
            NpcKind::Sheep => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Wool,
                    amount: 1,
                    noted: false,
                });
            }
            NpcKind::NightStalker => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 300,
                    noted: false,
                });
            }
            NpcKind::EmberImp | NpcKind::CinderHound | NpcKind::MagmaGolem => {}
            NpcKind::WarlordGrukk => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 20000,
                    noted: false,
                });
                let r = gen_range(0, 100);
                if r < 20 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordChestplate,
                        amount: 1,
                        noted: false,
                    });
                } else if r < 40 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordTassets,
                        amount: 1,
                        noted: false,
                    });
                } else if r < 55 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordGreatsword,
                        amount: 1,
                        noted: false,
                    });
                }
            }
            NpcKind::Magmaw => {
                drops.push(ItemStack {
                    id: ItemId::EmberCape,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 16000,
                    noted: false,
                });
            }
            NpcKind::Vyrnax => {
                drops.push(ItemStack {
                    id: ItemId::DragonBones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 5000,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::StarmetalPlatebodyG,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::ClueScroll,
                    amount: 1,
                    noted: false,
                });
            }
            NpcKind::Man | NpcKind::Woman => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                let r = gen_range(0, 100);
                if r < 45 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(3, 25),
                        noted: false,
                    });
                } else if r < 65 {
                    drops.push(ItemStack {
                        id: ItemId::EarthRune,
                        amount: 4,
                        noted: false,
                    });
                } else if r < 80 {
                    drops.push(ItemStack {
                        id: ItemId::MindRune,
                        amount: 6,
                        noted: false,
                    });
                }
            }
            NpcKind::Goblin => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                let r = gen_range(0, 100);
                if r < 40 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(1, 15),
                        noted: false,
                    });
                } else if r < 55 {
                    drops.push(ItemStack {
                        id: ItemId::GoblinMail,
                        amount: 1,
                        noted: false,
                    });
                } else if r < 70 {
                    drops.push(ItemStack {
                        id: ItemId::WaterRune,
                        amount: 6,
                        noted: false,
                    });
                } else if r < 82 {
                    drops.push(ItemStack {
                        id: ItemId::BronzeSword,
                        amount: 1,
                        noted: false,
                    });
                }
            }
            NpcKind::Cow => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Cowhide,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::RawBeef,
                    amount: 1,
                    noted: false,
                });
            }
            NpcKind::Chicken => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Feather,
                    amount: gen_range(5, 15),
                    noted: false,
                });
            }
            NpcKind::GiantFrog => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                    noted: false,
                });
                if gen_range(0, 100) < 50 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(15, 60),
                        noted: false,
                    });
                }
            }
            NpcKind::DarkWizard => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                let r = gen_range(0, 100);
                if r < 45 {
                    drops.push(ItemStack {
                        id: ItemId::AirRune,
                        amount: 10,
                        noted: false,
                    });
                } else if r < 75 {
                    drops.push(ItemStack {
                        id: ItemId::FireRune,
                        amount: 10,
                        noted: false,
                    });
                } else {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(10, 45),
                        noted: false,
                    });
                }
            }
            NpcKind::Raider => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                if gen_range(0, 100) < 55 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(8, 35),
                        noted: false,
                    });
                } else {
                    drops.push(ItemStack {
                        id: ItemId::IronScimitar,
                        amount: 1,
                        noted: false,
                    });
                }
            }
            NpcKind::Guard => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: gen_range(15, 50),
                    noted: false,
                });
                if gen_range(0, 100) < 25 {
                    drops.push(ItemStack {
                        id: ItemId::SteelScimitar,
                        amount: 1,
                        noted: false,
                    });
                }
            }
            NpcKind::LesserDemon => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                    noted: false,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: gen_range(120, 460),
                    noted: false,
                });
                if gen_range(0, 100) < 18 {
                    drops.push(ItemStack {
                        id: ItemId::StarmetalFullHelm,
                        amount: 1,
                        noted: false,
                    });
                } else if gen_range(0, 100) < 12 {
                    drops.push(ItemStack {
                        id: ItemId::StarmetalScimitar,
                        amount: 1,
                        noted: false,
                    });
                }
            }
            _ => {}
        }
        drops
    }
}
#[derive(Debug, Clone)]
pub struct Npc {
    pub id: usize,
    pub kind: NpcKind,
    pub pos: TilePos,
    pub prev_pos: TilePos,
    pub spawn_pos: TilePos,
    pub current_hp: u32,
    pub respawn_timer: u32,
    pub attack_cooldown: u8,
    pub target_player: bool,
    pub target_bot_id: Option<usize>,
    pub hitsplats: Vec<HitSplat>,
    /// Ticks the health bar stays up after the last hitsplat (see `HitSplat::age`).
    pub hp_bar_ticks: u8,
    pub overhead_text: Option<(String, u8)>,
    pub poison: crate::rules::poison::Poison,
    /// Ticks left frozen in place (Frost Storm); a frozen NPC can't move but still fights.
    pub frozen_ticks: u8,
    /// Ticks after a freeze ends before another can take hold.
    pub freeze_immune_ticks: u8,
    /// Where an idle NPC is wandering to, a step a tick.
    pub wander_to: Option<TilePos>,
}
impl NpcKind {
    /// Tiles along each edge of the monster's footprint: the biggest bosses stand on 3x3,
    /// demons, the warlord and large creatures on 2x2 (OSRS wiki: Game square).
    pub fn size(self) -> i32 {
        match self {
            NpcKind::Magmaw | NpcKind::Vyrnax => 3,
            NpcKind::WarlordGrukk | NpcKind::LesserDemon => 2,
            NpcKind::Creature(cr) if cr.def().scale >= 1.5 => 2,
            _ => 1,
        }
    }
}

impl Npc {
    /// The tiles the monster stands on.
    pub fn footprint(&self) -> crate::types::Footprint {
        crate::types::Footprint {
            sw: self.pos,
            size: self.kind.size(),
        }
    }

    pub fn new(id: usize, kind: NpcKind, spawn_pos: TilePos) -> Self {
        let stats = kind.stats();
        Self {
            id,
            kind,
            pos: spawn_pos,
            prev_pos: spawn_pos,
            spawn_pos,
            current_hp: stats.max_hp,
            respawn_timer: 0,
            attack_cooldown: 0,
            target_player: false,
            target_bot_id: None,
            hitsplats: Vec::new(),
            hp_bar_ticks: 0,
            overhead_text: None,
            poison: Default::default(),
            frozen_ticks: 0,
            freeze_immune_ticks: 0,
            wander_to: None,
        }
    }
    /// Whether the overhead health bar is up: only in combat, while hitsplats show and for
    /// a few ticks after (OSRS wiki: Hitpoints).
    pub fn shows_hp_bar(&self) -> bool {
        self.hp_bar_ticks > 0 || !self.hitsplats.is_empty()
    }

    /// Marks the NPC dead and starts its respawn timer. A dead NPC keeps no
    /// poison, freeze or targets, so nothing carries over to its respawn.
    pub fn die(&mut self) {
        self.current_hp = 0;
        self.respawn_timer = self.kind.stats().respawn_ticks;
        self.wander_to = None;
        self.target_player = false;
        self.target_bot_id = None;
        self.poison.cure();
        self.frozen_ticks = 0;
        self.freeze_immune_ticks = 0;
    }

    /// Freezes for `ticks` unless already frozen or still immune from the last freeze.
    /// https://oldschool.runescape.wiki/w/Freeze
    pub fn freeze(&mut self, ticks: u8) {
        if self.frozen_ticks == 0 && self.freeze_immune_ticks == 0 {
            self.frozen_ticks = ticks;
        }
    }

    /// One tick of a freeze. Returns whether the NPC is held in place this tick; the
    /// immunity starts the tick the freeze ends.
    pub fn tick_freeze(&mut self) -> bool {
        if self.frozen_ticks > 0 {
            self.frozen_ticks -= 1;
            if self.frozen_ticks == 0 {
                self.freeze_immune_ticks = FREEZE_IMMUNITY_TICKS;
            }
            return true;
        }
        self.freeze_immune_ticks = self.freeze_immune_ticks.saturating_sub(1);
        false
    }
    pub fn is_alive(&self) -> bool {
        self.respawn_timer == 0 && self.current_hp > 0
    }
}
/// One melee hit of `attack_type`; `target_def_bonus` is the target's defence against that
/// type.
#[allow(clippy::too_many_arguments)]
/// The melee max hit from boosted Strength, prayer, stance and strength bonus.
pub fn melee_max_hit(
    skills: &SkillSet,
    bonus: &EquipmentBonus,
    style: CombatStyle,
    prayers: &ActivePrayers,
) -> u32 {
    let mut str_lvl = skills.boosted_level(Skill::Strength) as f32;
    if prayers.contains(&Prayer::TitansMight) {
        str_lvl = (str_lvl * 1.10).floor();
    } else if prayers.contains(&Prayer::SurgeOfMight) {
        str_lvl = (str_lvl * 1.05).floor();
    }
    let style_str = match style {
        CombatStyle::Aggressive => 3.0,
        CombatStyle::Controlled => 1.0,
        _ => 0.0,
    };
    let effective_str = str_lvl + style_str + 8.0;
    (0.5 + effective_str * ((bonus.melee_strength as f32) + 64.0) / 640.0).floor() as u32
}

/// Max hits from this much damage up get the trimmed hitsplat (the OSRS default
/// leaves hits under 10 plain). https://oldschool.runescape.wiki/w/Hitsplat
pub const MAX_HIT_TRIM_FROM: u32 = 10;

/// Whether a hit gets the trimmed max-hit hitsplat.
pub fn is_trimmed_max_hit(damage: u32, max_hit: u32) -> bool {
    damage >= MAX_HIT_TRIM_FROM && damage == max_hit
}

pub fn calculate_melee_hit(
    skills: &SkillSet,
    bonus: &EquipmentBonus,
    style: CombatStyle,
    attack_type: MeleeType,
    prayers: &ActivePrayers,
    target_def_level: u32,
    target_def_bonus: i32,
    target_protect_melee: bool,
) -> u32 {
    let max_hit = melee_max_hit(skills, bonus, style, prayers);
    let mut att_lvl = skills.boosted_level(Skill::Attack) as f32;
    if prayers.contains(&Prayer::QuickenedMind) {
        att_lvl = (att_lvl * 1.10).floor();
    } else if prayers.contains(&Prayer::KeenMind) {
        att_lvl = (att_lvl * 1.05).floor();
    }
    let style_att = match style {
        CombatStyle::Accurate => 3.0,
        CombatStyle::Controlled => 1.0,
        _ => 0.0,
    };
    let effective_att = att_lvl + style_att + 8.0;
    let attack_roll = (effective_att * ((bonus.attack_bonus(attack_type) + 64) as f32)) as i32;
    let effective_def = (target_def_level + 9) as f32;
    let defence_roll = (effective_def * ((target_def_bonus + 64) as f32)) as i32;
    if !roll_hit(attack_roll.max(0) as u32, defence_roll.max(0) as u32) {
        return 0;
    }
    let mut dmg = gen_range(0, max_hit + 1);
    if target_protect_melee {
        dmg = (dmg as f32 * 0.6).floor() as u32;
    }
    dmg
}
/// One NPC attack on the player in the given style: 0 through the matching ward, else an
/// accuracy roll against the player's defence for that style, then the damage roll.
pub fn calculate_npc_hit(
    npc: NpcStats,
    style: AttackStyle,
    melee_type: MeleeType,
    player_skills: &SkillSet,
    player_bonus: &EquipmentBonus,
    player_style: CombatStyle,
    player_prayers: &ActivePrayers,
) -> u32 {
    let ward = match style {
        AttackStyle::Melee => Prayer::WardMelee,
        AttackStyle::Ranged => Prayer::WardMissiles,
        AttackStyle::Magic => Prayer::WardMagic,
    };
    if player_prayers.contains(&ward) {
        return 0;
    }
    let effective_str = (npc.strength + 9) as f32;
    let max_hit = (0.5 + effective_str * ((npc.strength_bonus + 64) as f32) / 640.0).floor() as u32;
    let effective_att = (npc.attack + 9) as f32;
    let attack_roll = (effective_att * ((npc.attack_bonus + 64) as f32)) as i32;
    let mut def_lvl = player_skills.boosted_level(Skill::Defence) as f32;
    if player_prayers.contains(&Prayer::StoneHide) {
        def_lvl = (def_lvl * 1.10).floor();
    } else if player_prayers.contains(&Prayer::HardyHide) {
        def_lvl = (def_lvl * 1.05).floor();
    }
    let style_def = match player_style {
        CombatStyle::Defensive => 3.0,
        CombatStyle::Controlled => 1.0,
        _ => 0.0,
    };
    let (effective_def, def_bonus) = match style {
        AttackStyle::Melee => (
            def_lvl + style_def + 8.0,
            player_bonus.defence_bonus(melee_type),
        ),
        AttackStyle::Ranged => (def_lvl + style_def + 8.0, player_bonus.defence_ranged),
        // Magic defence is 70% Magic level and 30% Defence.
        // https://oldschool.runescape.wiki/w/Defence
        AttackStyle::Magic => (
            (player_skills.boosted_level(Skill::Magic) as f32 * 0.7 + (def_lvl + style_def) * 0.3)
                .floor()
                + 8.0,
            player_bonus.defence_magic,
        ),
    };
    let defence_roll = (effective_def * ((def_bonus + 64) as f32)) as i32;
    if !roll_hit(attack_roll.max(0) as u32, defence_roll.max(0) as u32) {
        return 0;
    }
    gen_range(0, max_hit + 1)
}

#[cfg(test)]
mod attack_type_tests {
    use super::*;
    use crate::creatures::Cr;

    #[test]
    fn the_attack_roll_uses_the_chosen_type() {
        crate::rng::seed(7);
        let mut skills = SkillSet::default();
        skills.add_xp(Skill::Attack, SkillSet::xp_for_level(60));
        skills.add_xp(Skill::Strength, SkillSet::xp_for_level(60));
        let bonus = EquipmentBonus {
            attack_crush: 120,
            melee_strength: 40,
            ..Default::default()
        };
        let prayers = ActivePrayers::new();
        let landed = |t| {
            (0..2000)
                .filter(|_| {
                    calculate_melee_hit(
                        &skills,
                        &bonus,
                        CombatStyle::Accurate,
                        t,
                        &prayers,
                        60,
                        60,
                        false,
                    ) > 0
                })
                .count()
        };
        let crush = landed(MeleeType::Crush);
        let stab = landed(MeleeType::Stab);
        assert!(crush > stab + 300, "crush landed {crush}, stab {stab}");
    }

    #[test]
    fn skeletons_are_weak_to_crush() {
        let skeleton = Cr::ALL
            .iter()
            .find(|c| c.def().shape == crate::creatures::Shape::Skeleton)
            .copied()
            .expect("a skeleton");
        let k = NpcKind::Creature(skeleton);
        assert!(k.melee_defence(MeleeType::Crush) < k.melee_defence(MeleeType::Slash));
        assert!(k.melee_defence(MeleeType::Crush) < k.melee_defence(MeleeType::Stab));
    }
}
