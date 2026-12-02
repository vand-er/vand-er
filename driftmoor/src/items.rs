use crate::types::{EquipSlot, INVENTORY_SIZE, ItemId, ItemStack, Skill};
use macroquad::prelude::Color;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct EquipmentBonus {
    pub attack_stab: i32,
    pub attack_slash: i32,
    pub attack_crush: i32,
    pub attack_magic: i32,
    pub attack_ranged: i32,
    pub defence_stab: i32,
    pub defence_slash: i32,
    pub defence_crush: i32,
    pub defence_magic: i32,
    pub defence_ranged: i32,
    pub melee_strength: i32,
    pub prayer_bonus: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct ItemDef {
    pub name: &'static str,
    pub stackable: bool,
    pub equip_slot: Option<EquipSlot>,
    pub req_skill: Option<(Skill, u32)>,
    pub attack_speed_ticks: u8,
    pub heal_amount: u32,
    pub prayer_xp: u32,
    pub value: u32,
    pub bonus: EquipmentBonus,
    pub color: Color,
}

impl ItemId {
    pub fn def(self) -> ItemDef {
        match self {
            ItemId::Wool => ItemDef {
                name: "Ball of wool",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(240, 240, 235, 255),
            },
            ItemId::Stake => ItemDef {
                name: "Wooden stake",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(150, 105, 60, 255),
            },
            ItemId::LoveLetter => ItemDef {
                name: "Sealed letter",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(240, 220, 200, 255),
            },
            ItemId::ReplyLetter => ItemDef {
                name: "Reply letter",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(230, 200, 220, 255),
            },
            ItemId::StrangeTalisman => ItemDef {
                name: "Strange talisman",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 10,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(180, 190, 200, 255),
            },
            ItemId::ResearchNotes => ItemDef {
                name: "Research notes",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(220, 210, 170, 255),
            },
            ItemId::Antipoison => ItemDef {
                name: "Antipoison",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 60,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(170, 220, 120, 255),
            },
            ItemId::GenieLamp => ItemDef {
                name: "Lamp",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(245, 205, 55, 255),
            },
            ItemId::Baguette => ItemDef {
                name: "Baguette",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 6,
                prayer_xp: 0,
                value: 20,
                bonus: EquipmentBonus {
                    attack_crush: 1,
                    ..Default::default()
                },
                color: Color::from_rgba(215, 165, 95, 255),
            },
            ItemId::Kebab => ItemDef {
                name: "Kebab",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 8,
                prayer_xp: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(165, 115, 65, 255),
            },
            ItemId::Beer => ItemDef {
                name: "Beer",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 2,
                prayer_xp: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(225, 165, 45, 255),
            },
            ItemId::VenomfangDagger => ItemDef {
                name: "Venomfang dagger",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 60)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 30000,
                bonus: EquipmentBonus {
                    attack_stab: 40,
                    attack_slash: 25,
                    melee_strength: 40,
                    ..Default::default()
                },
                color: Color::from_rgba(175, 35, 35, 255),
            },
            ItemId::VoidlashWhip => ItemDef {
                name: "Voidlash whip",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1500000,
                bonus: EquipmentBonus {
                    attack_slash: 82,
                    melee_strength: 82,
                    ..Default::default()
                },
                color: Color::from_rgba(115, 28, 38, 255),
            },
            ItemId::DeathRune => ItemDef {
                name: "Death rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 180,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 235, 240, 255),
            },
            ItemId::BloodRune => ItemDef {
                name: "Blood rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 320,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(195, 25, 35, 255),
            },
            ItemId::Knife => ItemDef {
                name: "Knife",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(175, 180, 185, 255),
            },
            ItemId::Needle => ItemDef {
                name: "Needle",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(210, 215, 220, 255),
            },
            ItemId::LeatherBody => ItemDef {
                name: "Leather body",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 21,
                bonus: EquipmentBonus {
                    defence_stab: 2,
                    defence_slash: 3,
                    defence_crush: 4,
                    ..Default::default()
                },
                color: Color::from_rgba(125, 82, 48, 255),
            },
            ItemId::GrimySagewort => ItemDef {
                name: "Grimy sagewort",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 12,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(65, 95, 45, 255),
            },
            ItemId::CleanSagewort => ItemDef {
                name: "Sagewort",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(55, 155, 55, 255),
            },
            ItemId::VialOfWater => ItemDef {
                name: "Vial of water",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(140, 200, 245, 255),
            },
            ItemId::AttackPotion => ItemDef {
                name: "Attack potion(3)",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 45,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(85, 215, 215, 255),
            },
            ItemId::RawEssence => ItemDef {
                name: "Raw essence",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 15,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(215, 215, 225, 255),
            },
            ItemId::BoxTrap => ItemDef {
                name: "Box trap",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 38,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(140, 100, 60, 255),
            },
            ItemId::Sparkhopper => ItemDef {
                name: "Sparkhopper",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 450,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(165, 145, 130, 255),
            },
            ItemId::Hammer => ItemDef {
                name: "Hammer",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(135, 135, 140, 255),
            },
            ItemId::Plank => ItemDef {
                name: "Plank",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 100,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(185, 140, 85, 255),
            },
            ItemId::SagewortSeed => ItemDef {
                name: "Sagewort seed",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 25,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(95, 135, 65, 255),
            },
            ItemId::ClashTicket => ItemDef {
                name: "Banner Clash ticket",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(220, 175, 45, 255),
            },
            ItemId::DecorativePlatebody => ItemDef {
                name: "Decorative platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 5)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5000,
                bonus: EquipmentBonus {
                    defence_stab: 22,
                    defence_slash: 21,
                    defence_crush: 16,
                    ..Default::default()
                },
                color: Color::from_rgba(185, 35, 35, 255),
            },
            ItemId::WarlordChestplate => ItemDef {
                name: "Warlord chestplate",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 65)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 18500000,
                bonus: EquipmentBonus {
                    defence_stab: 98,
                    defence_slash: 93,
                    defence_crush: 105,
                    melee_strength: 4,
                    prayer_bonus: 1,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 115, 85, 255),
            },
            ItemId::WarlordTassets => ItemDef {
                name: "Warlord tassets",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 65)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 19200000,
                bonus: EquipmentBonus {
                    defence_stab: 71,
                    defence_slash: 63,
                    defence_crush: 68,
                    melee_strength: 2,
                    prayer_bonus: 1,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 115, 85, 255),
            },
            ItemId::WarlordGreatsword => ItemDef {
                name: "Warlord greatsword",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 75)),
                attack_speed_ticks: 6,
                heal_amount: 0,
                prayer_xp: 0,
                value: 12500000,
                bonus: EquipmentBonus {
                    attack_slash: 132,
                    attack_crush: 80,
                    melee_strength: 132,
                    prayer_bonus: 8,
                    ..Default::default()
                },
                color: Color::from_rgba(215, 205, 175, 255),
            },
            ItemId::EmberCape => ItemDef {
                name: "Ember cape",
                stackable: false,
                equip_slot: Some(EquipSlot::Cape),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 60000,
                bonus: EquipmentBonus {
                    attack_stab: 1,
                    attack_slash: 1,
                    attack_crush: 1,
                    defence_stab: 11,
                    defence_slash: 11,
                    defence_crush: 11,
                    melee_strength: 4,
                    prayer_bonus: 2,
                    ..Default::default()
                },
                color: Color::from_rgba(245, 95, 25, 255),
            },
            ItemId::MorvanesGreataxe => ItemDef {
                name: "Morvane's greataxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 7,
                heal_amount: 0,
                prayer_xp: 0,
                value: 450000,
                bonus: EquipmentBonus {
                    attack_slash: 103,
                    attack_crush: 95,
                    melee_strength: 105,
                    ..Default::default()
                },
                color: Color::from_rgba(95, 115, 85, 255),
            },
            ItemId::MorvanesPlatebody => ItemDef {
                name: "Morvane's platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 70)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 380000,
                bonus: EquipmentBonus {
                    defence_stab: 122,
                    defence_slash: 120,
                    defence_crush: 115,
                    ..Default::default()
                },
                color: Color::from_rgba(95, 115, 85, 255),
            },
            ItemId::UlrichsFlail => ItemDef {
                name: "Ulrich's flail",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 320000,
                bonus: EquipmentBonus {
                    attack_crush: 82,
                    melee_strength: 72,
                    prayer_bonus: 5,
                    ..Default::default()
                },
                color: Color::from_rgba(155, 145, 115, 255),
            },
            ItemId::KessasWarspear => ItemDef {
                name: "Kessa's warspear",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 410000,
                bonus: EquipmentBonus {
                    attack_stab: 75,
                    attack_slash: 75,
                    melee_strength: 75,
                    ..Default::default()
                },
                color: Color::from_rgba(120, 125, 110, 255),
            },
            ItemId::AntiDragonShield => ItemDef {
                name: "Anti-dragon shield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 20,
                bonus: EquipmentBonus {
                    defence_stab: 6,
                    defence_slash: 7,
                    defence_crush: 5,
                    defence_magic: 2,
                    ..Default::default()
                },
                color: Color::from_rgba(215, 110, 35, 255),
            },
            ItemId::StarmetalPlatebodyG => ItemDef {
                name: "Starmetal platebody (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 150000,
                bonus: EquipmentBonus {
                    defence_stab: 82,
                    defence_slash: 80,
                    defence_crush: 72,
                    ..Default::default()
                },
                color: Color::from_rgba(235, 195, 55, 255),
            },
            ItemId::StarmetalPlatelegsG => ItemDef {
                name: "Starmetal platelegs (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 120000,
                bonus: EquipmentBonus {
                    defence_stab: 51,
                    defence_slash: 49,
                    defence_crush: 47,
                    ..Default::default()
                },
                color: Color::from_rgba(235, 195, 55, 255),
            },
            ItemId::StarmetalFullHelmG => ItemDef {
                name: "Starmetal full helm (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 85000,
                bonus: EquipmentBonus {
                    defence_stab: 30,
                    defence_slash: 32,
                    defence_crush: 27,
                    ..Default::default()
                },
                color: Color::from_rgba(235, 195, 55, 255),
            },
            ItemId::Spade => ItemDef {
                name: "Spade",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(145, 125, 105, 255),
            },
            ItemId::ClueScroll => ItemDef {
                name: "Clue scroll",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 215, 165, 255),
            },
            ItemId::RewardCasket => ItemDef {
                name: "Reward casket",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 500,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(185, 130, 45, 255),
            },
            ItemId::DragonBones => ItemDef {
                name: "Dragon bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 72,
                value: 2200,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(255, 245, 235, 255),
            },
            ItemId::Coins => ItemDef {
                name: "Coins",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(245, 200, 30, 255),
            },
            ItemId::BronzeSword => ItemDef {
                name: "Bronze sword",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 26,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    attack_slash: 3,
                    melee_strength: 5,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::IronScimitar => ItemDef {
                name: "Iron scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 112,
                bonus: EquipmentBonus {
                    attack_stab: 2,
                    attack_slash: 10,
                    melee_strength: 9,
                    ..Default::default()
                },
                color: Color::from_rgba(140, 140, 145, 255),
            },
            ItemId::SteelScimitar => ItemDef {
                name: "Steel scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 5)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 400,
                bonus: EquipmentBonus {
                    attack_stab: 3,
                    attack_slash: 15,
                    melee_strength: 14,
                    ..Default::default()
                },
                color: Color::from_rgba(185, 190, 200, 255),
            },
            ItemId::CobaltScimitar => ItemDef {
                name: "Cobalt scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 20)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1040,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    attack_slash: 21,
                    melee_strength: 20,
                    ..Default::default()
                },
                color: Color::from_rgba(85, 105, 175, 255),
            },
            ItemId::OrichalcumScimitar => ItemDef {
                name: "Orichalcum scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 30)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 2560,
                bonus: EquipmentBonus {
                    attack_stab: 5,
                    attack_slash: 29,
                    melee_strength: 28,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 130, 85, 255),
            },
            ItemId::StarmetalScimitar => ItemDef {
                name: "Starmetal scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 25600,
                bonus: EquipmentBonus {
                    attack_stab: 7,
                    attack_slash: 45,
                    melee_strength: 44,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::WoodenShield => ItemDef {
                name: "Wooden shield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 20,
                bonus: EquipmentBonus {
                    defence_stab: 4,
                    defence_slash: 5,
                    defence_crush: 3,
                    ..Default::default()
                },
                color: Color::from_rgba(145, 95, 50, 255),
            },
            ItemId::IronKiteshield => ItemDef {
                name: "Iron kiteshield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 238,
                bonus: EquipmentBonus {
                    defence_stab: 11,
                    defence_slash: 12,
                    defence_crush: 10,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 135, 140, 255),
            },
            ItemId::StarmetalKiteshield => ItemDef {
                name: "Starmetal kiteshield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 54400,
                bonus: EquipmentBonus {
                    defence_stab: 44,
                    defence_slash: 48,
                    defence_crush: 46,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::BronzePlatebody => ItemDef {
                name: "Bronze platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 160,
                bonus: EquipmentBonus {
                    defence_stab: 15,
                    defence_slash: 14,
                    defence_crush: 9,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::IronPlatebody => ItemDef {
                name: "Iron platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 560,
                bonus: EquipmentBonus {
                    defence_stab: 21,
                    defence_slash: 20,
                    defence_crush: 14,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 135, 140, 255),
            },
            ItemId::StarmetalPlatebody => ItemDef {
                name: "Starmetal platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 65000,
                bonus: EquipmentBonus {
                    defence_stab: 82,
                    defence_slash: 80,
                    defence_crush: 72,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::BronzePlatelegs => ItemDef {
                name: "Bronze platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 80,
                bonus: EquipmentBonus {
                    defence_stab: 8,
                    defence_slash: 7,
                    defence_crush: 6,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::IronPlatelegs => ItemDef {
                name: "Iron platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,

                prayer_xp: 0,
                value: 280,
                bonus: EquipmentBonus {
                    defence_stab: 11,
                    defence_slash: 10,
                    defence_crush: 8,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 135, 140, 255),
            },
            ItemId::StarmetalPlatelegs => ItemDef {
                name: "Starmetal platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 64000,
                bonus: EquipmentBonus {
                    defence_stab: 51,
                    defence_slash: 49,
                    defence_crush: 47,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::BronzeFullHelm => ItemDef {
                name: "Bronze full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 44,
                bonus: EquipmentBonus {
                    defence_stab: 4,
                    defence_slash: 5,
                    defence_crush: 3,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::IronFullHelm => ItemDef {
                name: "Iron full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 154,
                bonus: EquipmentBonus {
                    defence_stab: 6,
                    defence_slash: 7,
                    defence_crush: 5,
                    ..Default::default()
                },
                color: Color::from_rgba(135, 135, 140, 255),
            },
            ItemId::StarmetalFullHelm => ItemDef {
                name: "Starmetal full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 35200,
                bonus: EquipmentBonus {
                    defence_stab: 30,
                    defence_slash: 32,
                    defence_crush: 27,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::BronzeAxe => ItemDef {
                name: "Bronze axe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 16,
                bonus: EquipmentBonus {
                    attack_slash: 4,
                    melee_strength: 5,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::StarmetalAxe => ItemDef {
                name: "Starmetal axe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 12800,
                bonus: EquipmentBonus {
                    attack_slash: 38,
                    melee_strength: 42,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::BronzePickaxe => ItemDef {
                name: "Bronze pickaxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    melee_strength: 5,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::StarmetalPickaxe => ItemDef {
                name: "Starmetal pickaxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp: 0,
                value: 32000,
                bonus: EquipmentBonus {
                    attack_stab: 38,
                    melee_strength: 42,
                    ..Default::default()
                },
                color: Color::from_rgba(70, 185, 205, 255),
            },
            ItemId::SmallFishingNet => ItemDef {
                name: "Small fishing net",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(180, 165, 125, 255),
            },
            ItemId::Tinderbox => ItemDef {
                name: "Tinderbox",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(130, 90, 55, 255),
            },
            ItemId::Logs => ItemDef {
                name: "Logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(125, 82, 42, 255),
            },
            ItemId::OakLogs => ItemDef {
                name: "Oak logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(148, 102, 54, 255),
            },
            ItemId::WillowLogs => ItemDef {
                name: "Willow logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 40,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(105, 92, 55, 255),
            },
            ItemId::CopperOre => ItemDef {
                name: "Copper ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(195, 115, 65, 255),
            },
            ItemId::TinOre => ItemDef {
                name: "Tin ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(180, 185, 190, 255),
            },
            ItemId::IronOre => ItemDef {
                name: "Iron ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 17,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(95, 65, 58, 255),
            },
            ItemId::Coal => ItemDef {
                name: "Coal",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 45,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(45, 45, 50, 255),
            },
            ItemId::RawShrimps => ItemDef {
                name: "Raw shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(165, 155, 165, 255),
            },
            ItemId::Shrimps => ItemDef {
                name: "Shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 3,
                prayer_xp: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 125, 95, 255),
            },
            ItemId::BurntShrimps => ItemDef {
                name: "Burnt shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 0,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(35, 35, 35, 255),
            },
            ItemId::RawBeef => ItemDef {
                name: "Raw beef",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(195, 65, 65, 255),
            },
            ItemId::CookedMeat => ItemDef {
                name: "Cooked meat",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 3,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(135, 75, 45, 255),
            },
            ItemId::Bones => ItemDef {
                name: "Bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 5, // 4.5 rounded in integer XP
                value: 1,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 230, 215, 255),
            },
            ItemId::BigBones => ItemDef {
                name: "Big bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 15,
                value: 10,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(245, 240, 225, 255),
            },
            ItemId::Cowhide => ItemDef {
                name: "Cowhide",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(155, 125, 95, 255),
            },
            ItemId::Feather => ItemDef {
                name: "Feather",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(245, 245, 250, 255),
            },
            ItemId::GoblinMail => ItemDef {
                name: "Goblin mail",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 25,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(120, 95, 65, 255),
            },
            ItemId::LawRune => ItemDef {
                name: "Law rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 180,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(40, 60, 200, 255),
            },
            ItemId::NatureRune => ItemDef {
                name: "Nature rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 150,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(50, 140, 50, 255),
            },
            ItemId::ChaosRune => ItemDef {
                name: "Chaos rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 135,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 150, 40, 255),
            },
            ItemId::CosmicRune => ItemDef {
                name: "Cosmic rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 120,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(215, 215, 70, 255),
            },
            ItemId::BodyRune => ItemDef {
                name: "Body rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 90,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(120, 90, 170, 255),
            },
            ItemId::AirRune => ItemDef {
                name: "Air rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(220, 230, 240, 255),
            },
            ItemId::MindRune => ItemDef {
                name: "Mind rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 165, 55, 255),
            },
            ItemId::WaterRune => ItemDef {
                name: "Water rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(65, 130, 235, 255),
            },
            ItemId::EarthRune => ItemDef {
                name: "Earth rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(120, 95, 55, 255),
            },
            ItemId::FireRune => ItemDef {
                name: "Fire rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(225, 65, 45, 255),
            },
            ItemId::Shortbow => ItemDef {
                name: "Shortbow",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 3,
                heal_amount: 0,
                prayer_xp: 0,
                value: 50,
                bonus: EquipmentBonus {
                    attack_ranged: 8,
                    ..Default::default()
                },
                color: Color::from_rgba(145, 95, 45, 255),
            },
            ItemId::BronzeArrow => ItemDef {
                name: "Bronze arrow",
                stackable: true,
                equip_slot: Some(EquipSlot::Ammo),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 7,
                bonus: EquipmentBonus {
                    melee_strength: 7,
                    ..Default::default()
                },
                color: Color::from_rgba(165, 110, 65, 255),
            },
            ItemId::PotOfFlour => ItemDef {
                name: "Pot of flour",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 14,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(240, 235, 225, 255),
            },
            ItemId::BucketOfMilk => ItemDef {
                name: "Bucket of milk",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(245, 248, 255, 255),
            },
            ItemId::Egg => ItemDef {
                name: "Egg",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
                color: Color::from_rgba(235, 215, 195, 255),
            },
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: Vec<Option<ItemStack>>,
    /// Items that didn't fit; the game drops these at the player's feet each tick.
    #[serde(skip)]
    pub overflow: Vec<ItemStack>,
}
impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: vec![None; INVENTORY_SIZE],
            overflow: Vec::new(),
        }
    }
}
impl Inventory {
    pub fn free_slots(&self) -> usize {
        self.slots.iter().filter(|s| s.is_none()).count()
    }
    pub fn is_full(&self) -> bool {
        self.free_slots() == 0
    }
    pub fn contains(&self, id: ItemId) -> bool {
        self.slots
            .iter()
            .flatten()
            .any(|s| s.id == id && s.amount > 0)
    }
    pub fn count(&self, id: ItemId) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|s| s.id == id)
            .map(|s| s.amount)
            .sum()
    }
    /// Adds items; whatever doesn't fit goes to `overflow` instead of being lost.
    pub fn add_or_overflow(&mut self, id: ItemId, amount: u32) {
        if self.add(id, amount) {
            return;
        }
        if id.def().stackable {
            self.overflow.push(ItemStack { id, amount });
        } else {
            for _ in 0..amount {
                if !self.add(id, 1) {
                    self.overflow.push(ItemStack { id, amount: 1 });
                }
            }
        }
    }

    pub fn add(&mut self, id: ItemId, mut amount: u32) -> bool {
        if amount == 0 {
            return true;
        }
        let def = id.def();
        if def.stackable {
            for slot in &mut self.slots {
                if let Some(stack) = slot {
                    if stack.id == id {
                        stack.amount = stack.amount.saturating_add(amount);
                        return true;
                    }
                }
            }
            for slot in &mut self.slots {
                if slot.is_none() {
                    *slot = Some(ItemStack { id, amount });
                    return true;
                }
            }
            false
        } else {
            if self.free_slots() < amount as usize {
                return false;
            }
            for slot in &mut self.slots {
                if slot.is_none() && amount > 0 {
                    *slot = Some(ItemStack { id, amount: 1 });
                    amount -= 1;
                }
            }
            true
        }
    }
    pub fn remove_one_at(&mut self, index: usize) -> Option<ItemId> {
        if index >= INVENTORY_SIZE {
            return None;
        }
        let item = self.slots[index]?;
        if item.amount > 1 {
            self.slots[index] = Some(ItemStack {
                id: item.id,
                amount: item.amount - 1,
            });
        } else {
            self.slots[index] = None;
        }
        Some(item.id)
    }
    pub fn remove_amount(&mut self, id: ItemId, mut amount: u32) -> bool {
        if self.count(id) < amount {
            return false;
        }
        for slot in &mut self.slots {
            if amount == 0 {
                break;
            }
            if let Some(stack) = slot {
                if stack.id == id {
                    let take = stack.amount.min(amount);
                    stack.amount -= take;
                    amount -= take;
                    if stack.amount == 0 {
                        *slot = None;
                    }
                }
            }
        }
        true
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Equipment {
    pub worn: HashMap<EquipSlot, ItemStack>,
}
impl Equipment {
    pub fn total_bonuses(&self) -> EquipmentBonus {
        let mut total = EquipmentBonus::default();
        for stack in self.worn.values() {
            let b = stack.id.def().bonus;
            total.attack_stab += b.attack_stab;
            total.attack_slash += b.attack_slash;
            total.attack_crush += b.attack_crush;
            total.attack_magic += b.attack_magic;
            total.attack_ranged += b.attack_ranged;
            total.defence_stab += b.defence_stab;
            total.defence_slash += b.defence_slash;
            total.defence_crush += b.defence_crush;
            total.defence_magic += b.defence_magic;
            total.defence_ranged += b.defence_ranged;
            total.melee_strength += b.melee_strength;
            total.prayer_bonus += b.prayer_bonus;
        }
        total
    }
    pub fn attack_speed(&self) -> u8 {
        self.worn
            .get(&EquipSlot::Weapon)
            .map(|w| w.id.def().attack_speed_ticks)
            .unwrap_or(4)
    }
}
