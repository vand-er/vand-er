use crate::items::EquipmentBonus;
use crate::types::{CombatStyle, HitSplat, ItemId, ItemStack, Prayer, Skill, SkillSet, TilePos};
use macroquad::prelude::Color;
use macroquad::rand::gen_range;
use std::collections::{HashSet, VecDeque};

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
    Grubfoot,
    EmberImp,
    CinderHound,
    MagmaGolem,
    RabidRooster,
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
    /// A monster or boss from the creature table (`creatures.rs`).
    Creature(crate::creatures::Cr),
}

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
    pub body_color: Color,
    pub head_color: Color,
}

impl NpcKind {
    pub fn stats(self) -> NpcStats {
        match self {
            NpcKind::Creature(cr) => cr.stats(),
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
                body_color: Color::from_rgba(70, 70, 90, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(40, 20, 45, 255),
                head_color: Color::from_rgba(200, 200, 210, 255),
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
                body_color: Color::from_rgba(150, 90, 140, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(235, 235, 230, 255),
                head_color: Color::from_rgba(60, 55, 50, 255),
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
                body_color: Color::from_rgba(60, 120, 60, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(170, 60, 80, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(120, 30, 40, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(60, 70, 150, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(80, 120, 50, 255),
                head_color: Color::from_rgba(90, 140, 60, 255),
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
                body_color: Color::from_rgba(200, 70, 20, 255),
                head_color: Color::from_rgba(240, 140, 40, 255),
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
                body_color: Color::from_rgba(70, 40, 30, 255),
                head_color: Color::from_rgba(230, 90, 30, 255),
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
                body_color: Color::from_rgba(90, 40, 30, 255),
                head_color: Color::from_rgba(255, 120, 30, 255),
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
                body_color: Color::from_rgba(185, 45, 45, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(110, 95, 70, 255),
                head_color: Color::from_rgba(95, 80, 60, 255),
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
                body_color: Color::from_rgba(135, 35, 35, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(120, 95, 155, 255),
                head_color: Color::from_rgba(165, 145, 195, 255),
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
                body_color: Color::from_rgba(215, 75, 25, 255),
                head_color: Color::from_rgba(245, 145, 35, 255),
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
                body_color: Color::from_rgba(38, 125, 48, 255),
                head_color: Color::from_rgba(25, 95, 35, 255),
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
                body_color: Color::from_rgba(45, 75, 165, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(65, 95, 155, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(145, 65, 115, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(85, 125, 65, 255),
                head_color: Color::from_rgba(95, 145, 70, 255),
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
                body_color: Color::from_rgba(235, 230, 225, 255),
                head_color: Color::from_rgba(70, 50, 40, 255),
            },
            NpcKind::RabidRooster => NpcStats {
                name: "Rabid Rooster",
                combat_level: 19,
                max_hp: 25,
                attack: 18,
                strength: 18,
                defence: 15,
                attack_bonus: 0,
                strength_bonus: 0,
                defence_bonus: 0,
                attack_speed: 4,
                aggressive: true,
                attackable: true,
                respawn_ticks: 9999,
                body_color: Color::from_rgba(245, 245, 240, 255),
                head_color: Color::from_rgba(235, 35, 35, 255),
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
                body_color: Color::from_rgba(245, 245, 240, 255),
                head_color: Color::from_rgba(220, 45, 35, 255),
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
                body_color: Color::from_rgba(55, 135, 65, 255),
                head_color: Color::from_rgba(70, 165, 80, 255),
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
                body_color: Color::from_rgba(30, 30, 38, 255),
                head_color: Color::from_rgba(55, 45, 65, 255),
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
                body_color: Color::from_rgba(155, 110, 70, 255),
                head_color: Color::from_rgba(215, 165, 120, 255),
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
                body_color: Color::from_rgba(145, 40, 40, 255),
                head_color: Color::from_rgba(180, 185, 195, 255),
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
                body_color: Color::from_rgba(175, 28, 28, 255),
                head_color: Color::from_rgba(135, 18, 18, 255),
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
                body_color: Color::from_rgba(245, 245, 245, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(65, 65, 75, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(120, 80, 45, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                body_color: Color::from_rgba(45, 85, 145, 255),
                head_color: Color::from_rgba(225, 185, 150, 255),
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
                });
                drops.push(ItemStack {
                    id: ItemId::Wool,
                    amount: 1,
                });
            }
            NpcKind::NightStalker => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 300,
                });
            }
            NpcKind::EmberImp | NpcKind::CinderHound | NpcKind::MagmaGolem => {}
            NpcKind::WarlordGrukk => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 20000,
                });
                let r = gen_range(0, 100);
                if r < 20 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordChestplate,
                        amount: 1,
                    });
                } else if r < 40 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordTassets,
                        amount: 1,
                    });
                } else if r < 55 {
                    drops.push(ItemStack {
                        id: ItemId::WarlordGreatsword,
                        amount: 1,
                    });
                }
            }
            NpcKind::Magmaw => {
                drops.push(ItemStack {
                    id: ItemId::EmberCape,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 16000,
                });
            }
            NpcKind::Vyrnax => {
                drops.push(ItemStack {
                    id: ItemId::DragonBones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: 5000,
                });
                drops.push(ItemStack {
                    id: ItemId::StarmetalPlatebodyG,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::ClueScroll,
                    amount: 1,
                });
            }
            NpcKind::Man | NpcKind::Woman => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                let r = gen_range(0, 100);
                if r < 45 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(3, 25),
                    });
                } else if r < 65 {
                    drops.push(ItemStack {
                        id: ItemId::EarthRune,
                        amount: 4,
                    });
                } else if r < 80 {
                    drops.push(ItemStack {
                        id: ItemId::MindRune,
                        amount: 6,
                    });
                }
            }
            NpcKind::Goblin => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                let r = gen_range(0, 100);
                if r < 40 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(1, 15),
                    });
                } else if r < 55 {
                    drops.push(ItemStack {
                        id: ItemId::GoblinMail,
                        amount: 1,
                    });
                } else if r < 70 {
                    drops.push(ItemStack {
                        id: ItemId::WaterRune,
                        amount: 6,
                    });
                } else if r < 82 {
                    drops.push(ItemStack {
                        id: ItemId::BronzeSword,
                        amount: 1,
                    });
                }
            }
            NpcKind::Cow => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Cowhide,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::RawBeef,
                    amount: 1,
                });
            }
            NpcKind::RabidRooster => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Feather,
                    amount: 50,
                });
            }
            NpcKind::Chicken => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Feather,
                    amount: gen_range(5, 15),
                });
            }
            NpcKind::GiantFrog => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                });
                if gen_range(0, 100) < 50 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(15, 60),
                    });
                }
            }
            NpcKind::DarkWizard => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                let r = gen_range(0, 100);
                if r < 45 {
                    drops.push(ItemStack {
                        id: ItemId::AirRune,
                        amount: 10,
                    });
                } else if r < 75 {
                    drops.push(ItemStack {
                        id: ItemId::FireRune,
                        amount: 10,
                    });
                } else {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(10, 45),
                    });
                }
            }
            NpcKind::Raider => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                if gen_range(0, 100) < 55 {
                    drops.push(ItemStack {
                        id: ItemId::Coins,
                        amount: gen_range(8, 35),
                    });
                } else {
                    drops.push(ItemStack {
                        id: ItemId::IronScimitar,
                        amount: 1,
                    });
                }
            }
            NpcKind::Guard => {
                drops.push(ItemStack {
                    id: ItemId::Bones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: gen_range(15, 50),
                });
                if gen_range(0, 100) < 25 {
                    drops.push(ItemStack {
                        id: ItemId::SteelScimitar,
                        amount: 1,
                    });
                }
            }
            NpcKind::LesserDemon => {
                drops.push(ItemStack {
                    id: ItemId::BigBones,
                    amount: 1,
                });
                drops.push(ItemStack {
                    id: ItemId::Coins,
                    amount: gen_range(120, 460),
                });
                if gen_range(0, 100) < 18 {
                    drops.push(ItemStack {
                        id: ItemId::StarmetalFullHelm,
                        amount: 1,
                    });
                } else if gen_range(0, 100) < 12 {
                    drops.push(ItemStack {
                        id: ItemId::StarmetalScimitar,
                        amount: 1,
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
    pub path: VecDeque<TilePos>,
    pub hitsplats: Vec<HitSplat>,
    pub overhead_text: Option<(String, u8)>,
    /// Poison damage dealt every 20 ticks, dropping by 1 each time.
    pub poison: u32,
    pub poison_timer: u8,
    /// Ticks left frozen in place (Frost Storm); a frozen NPC can't move.
    pub frozen_ticks: u8,
}
impl Npc {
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
            path: VecDeque::new(),
            hitsplats: Vec::new(),
            overhead_text: None,
            poison: 0,
            poison_timer: 0,
            frozen_ticks: 0,
        }
    }
    /// Marks the NPC dead and starts its respawn timer. A dead NPC keeps no
    /// poison, freeze or targets, so nothing carries over to its respawn.
    pub fn die(&mut self) {
        self.current_hp = 0;
        self.respawn_timer = self.kind.stats().respawn_ticks;
        self.target_player = false;
        self.target_bot_id = None;
        self.poison = 0;
        self.poison_timer = 0;
        self.frozen_ticks = 0;
        self.path.clear();
    }
    pub fn is_alive(&self) -> bool {
        self.respawn_timer == 0 && self.current_hp > 0
    }
}
pub fn calculate_melee_hit(
    skills: &SkillSet,
    bonus: &EquipmentBonus,
    style: CombatStyle,
    prayers: &HashSet<Prayer>,
    target_def_level: u32,
    target_def_bonus: i32,
    target_protect_melee: bool,
) -> u32 {
    let mut str_lvl = skills.get_level(Skill::Strength) as f32;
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
    let max_hit =
        (0.5 + effective_str * ((bonus.melee_strength as f32) + 64.0) / 640.0).floor() as u32;
    let mut att_lvl = skills.get_level(Skill::Attack) as f32;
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
    let best_att_bonus = bonus
        .attack_slash
        .max(bonus.attack_stab)
        .max(bonus.attack_crush);
    let attack_roll = (effective_att * ((best_att_bonus + 64) as f32)) as i32;
    let effective_def = (target_def_level + 9) as f32;
    let defence_roll = (effective_def * ((target_def_bonus + 64) as f32)) as i32;
    let hit_chance = if attack_roll > defence_roll {
        1.0 - ((defence_roll + 2) as f32) / (2.0 * ((attack_roll + 1) as f32))
    } else {
        (attack_roll as f32) / (2.0 * ((defence_roll + 1) as f32))
    };
    let roll: f32 = gen_range(0.0, 1.0);
    if roll > hit_chance.clamp(0.02, 0.98) {
        return 0;
    }
    let mut dmg = gen_range(0, max_hit + 1);
    if target_protect_melee {
        dmg = (dmg as f32 * 0.6).floor() as u32;
    }
    dmg
}
pub fn calculate_npc_melee_hit(
    npc: NpcStats,
    player_skills: &SkillSet,
    player_bonus: &EquipmentBonus,
    player_style: CombatStyle,
    player_prayers: &HashSet<Prayer>,
) -> u32 {
    if player_prayers.contains(&Prayer::WardMelee) {
        return 0;
    }
    let effective_str = (npc.strength + 9) as f32;
    let max_hit = (0.5 + effective_str * ((npc.strength_bonus + 64) as f32) / 640.0).floor() as u32;
    let effective_att = (npc.attack + 9) as f32;
    let attack_roll = (effective_att * ((npc.attack_bonus + 64) as f32)) as i32;
    let mut def_lvl = player_skills.get_level(Skill::Defence) as f32;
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
    let effective_def = def_lvl + style_def + 8.0;
    let avg_def_bonus =
        (player_bonus.defence_stab + player_bonus.defence_slash + player_bonus.defence_crush) / 3;
    let defence_roll = (effective_def * ((avg_def_bonus + 64) as f32)) as i32;
    let hit_chance = if attack_roll > defence_roll {
        1.0 - ((defence_roll + 2) as f32) / (2.0 * ((attack_roll + 1) as f32))
    } else {
        (attack_roll as f32) / (2.0 * ((defence_roll + 1) as f32))
    };
    if gen_range(0.0, 1.0) > hit_chance.clamp(0.02, 0.98) {
        return 0;
    }
    gen_range(0, max_hit + 1)
}
