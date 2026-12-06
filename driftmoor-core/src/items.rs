use crate::types::{EquipSlot, INVENTORY_SIZE, ItemId, ItemStack, Skill};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    /// Ammunition's ranged strength, for the ranged max hit.
    pub ranged_strength: i32,
    /// Magic damage, in percent: raises the max hit of combat spells.
    /// https://oldschool.runescape.wiki/w/Magic_damage
    pub magic_damage: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct ItemDef {
    pub name: &'static str,
    pub stackable: bool,
    pub equip_slot: Option<EquipSlot>,
    pub req_skill: Option<(Skill, u32)>,
    pub attack_speed_ticks: u8,
    pub heal_amount: u32,
    /// Prayer XP for burying it, in tenths (bones are 4.5).
    pub prayer_xp_tenths: u32,
    pub value: u32,
    pub bonus: EquipmentBonus,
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
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Stake => ItemDef {
                name: "Wooden stake",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::LoveLetter => ItemDef {
                name: "Sealed letter",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::ReplyLetter => ItemDef {
                name: "Reply letter",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::StrangeTalisman => ItemDef {
                name: "Strange talisman",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 10,
                bonus: EquipmentBonus::default(),
            },
            ItemId::ResearchNotes => ItemDef {
                name: "Research notes",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Antipoison => ItemDef {
                name: "Antipoison",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 60,
                bonus: EquipmentBonus::default(),
            },
            ItemId::GenieLamp => ItemDef {
                name: "Lamp",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Baguette => ItemDef {
                name: "Baguette",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 6,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus {
                    attack_crush: 1,
                    ..Default::default()
                },
            },
            ItemId::Kebab => ItemDef {
                name: "Kebab",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 8,
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Beer => ItemDef {
                name: "Beer",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 2,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::VenomfangDagger => ItemDef {
                name: "Venomfang dagger",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 60)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 30000,
                bonus: EquipmentBonus {
                    attack_stab: 40,
                    attack_slash: 25,
                    melee_strength: 40,
                    ..Default::default()
                },
            },
            ItemId::VoidlashWhip => ItemDef {
                name: "Voidlash whip",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1500000,
                bonus: EquipmentBonus {
                    attack_slash: 82,
                    melee_strength: 82,
                    ..Default::default()
                },
            },
            ItemId::DeathRune => ItemDef {
                name: "Death rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 180,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BloodRune => ItemDef {
                name: "Blood rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 320,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Knife => ItemDef {
                name: "Knife",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Needle => ItemDef {
                name: "Needle",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::LeatherBody => ItemDef {
                name: "Leather body",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 21,
                bonus: EquipmentBonus {
                    defence_stab: 2,
                    defence_slash: 3,
                    defence_crush: 4,
                    ..Default::default()
                },
            },
            ItemId::GrimySagewort => ItemDef {
                name: "Grimy sagewort",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 12,
                bonus: EquipmentBonus::default(),
            },
            ItemId::CleanSagewort => ItemDef {
                name: "Sagewort",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
            },
            ItemId::VialOfWater => ItemDef {
                name: "Vial of water",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::AttackPotion => ItemDef {
                name: "Attack potion(3)",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 45,
                bonus: EquipmentBonus::default(),
            },
            ItemId::RawEssence => ItemDef {
                name: "Raw essence",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 15,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BoxTrap => ItemDef {
                name: "Box trap",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 38,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Sparkhopper => ItemDef {
                name: "Sparkhopper",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 450,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Hammer => ItemDef {
                name: "Hammer",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Plank => ItemDef {
                name: "Plank",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 100,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Nails => ItemDef {
                name: "Nails",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::GlimmerStaff => ItemDef {
                name: "Glimmer staff",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1500,
                bonus: EquipmentBonus {
                    attack_crush: 6,
                    attack_magic: 6,
                    melee_strength: 4,
                    defence_magic: 4,
                    ..Default::default()
                },
            },
            ItemId::SagewortSeed => ItemDef {
                name: "Sagewort seed",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 25,
                bonus: EquipmentBonus::default(),
            },
            ItemId::ClashTicket => ItemDef {
                name: "Banner Clash ticket",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::DecorativePlatebody => ItemDef {
                name: "Decorative platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 5)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5000,
                bonus: EquipmentBonus {
                    defence_stab: 22,
                    defence_slash: 21,
                    defence_crush: 16,
                    ..Default::default()
                },
            },
            ItemId::WarlordChestplate => ItemDef {
                name: "Warlord chestplate",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 65)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 18500000,
                bonus: EquipmentBonus {
                    defence_stab: 98,
                    defence_slash: 93,
                    defence_crush: 105,
                    melee_strength: 4,
                    prayer_bonus: 1,
                    ranged_strength: 0,
                    ..Default::default()
                },
            },
            ItemId::WarlordTassets => ItemDef {
                name: "Warlord tassets",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 65)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 19200000,
                bonus: EquipmentBonus {
                    defence_stab: 71,
                    defence_slash: 63,
                    defence_crush: 68,
                    melee_strength: 2,
                    prayer_bonus: 1,
                    ranged_strength: 0,
                    ..Default::default()
                },
            },
            ItemId::WarlordGreatsword => ItemDef {
                name: "Warlord greatsword",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 75)),
                attack_speed_ticks: 6,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 12500000,
                bonus: EquipmentBonus {
                    attack_slash: 132,
                    attack_crush: 80,
                    melee_strength: 132,
                    prayer_bonus: 8,
                    ranged_strength: 0,
                    ..Default::default()
                },
            },
            ItemId::EmberCape => ItemDef {
                name: "Ember cape",
                stackable: false,
                equip_slot: Some(EquipSlot::Cape),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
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
                    ranged_strength: 0,
                    ..Default::default()
                },
            },
            ItemId::MorvanesGreataxe => ItemDef {
                name: "Morvane's greataxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 7,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 450000,
                bonus: EquipmentBonus {
                    attack_slash: 103,
                    attack_crush: 95,
                    melee_strength: 105,
                    ..Default::default()
                },
            },
            ItemId::MorvanesPlatebody => ItemDef {
                name: "Morvane's platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 70)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 380000,
                bonus: EquipmentBonus {
                    defence_stab: 122,
                    defence_slash: 120,
                    defence_crush: 115,
                    ..Default::default()
                },
            },
            ItemId::UlrichsFlail => ItemDef {
                name: "Ulrich's flail",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 320000,
                bonus: EquipmentBonus {
                    attack_crush: 82,
                    melee_strength: 72,
                    prayer_bonus: 5,
                    ranged_strength: 0,
                    ..Default::default()
                },
            },
            ItemId::KessasWarspear => ItemDef {
                name: "Kessa's warspear",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 70)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 410000,
                bonus: EquipmentBonus {
                    attack_stab: 75,
                    attack_slash: 75,
                    melee_strength: 75,
                    ..Default::default()
                },
            },
            ItemId::AntiDragonShield => ItemDef {
                name: "Anti-dragon shield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus {
                    defence_stab: 6,
                    defence_slash: 7,
                    defence_crush: 5,
                    defence_magic: 2,
                    ..Default::default()
                },
            },
            ItemId::StarmetalPlatebodyG => ItemDef {
                name: "Starmetal platebody (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 150000,
                bonus: EquipmentBonus {
                    defence_stab: 82,
                    defence_slash: 80,
                    defence_crush: 72,
                    ..Default::default()
                },
            },
            ItemId::StarmetalPlatelegsG => ItemDef {
                name: "Starmetal platelegs (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 120000,
                bonus: EquipmentBonus {
                    defence_stab: 51,
                    defence_slash: 49,
                    defence_crush: 47,
                    ..Default::default()
                },
            },
            ItemId::StarmetalFullHelmG => ItemDef {
                name: "Starmetal full helm (g)",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 85000,
                bonus: EquipmentBonus {
                    defence_stab: 30,
                    defence_slash: 32,
                    defence_crush: 27,
                    ..Default::default()
                },
            },
            ItemId::Spade => ItemDef {
                name: "Spade",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::ClueScroll => ItemDef {
                name: "Clue scroll",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::RewardCasket => ItemDef {
                name: "Reward casket",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 500,
                bonus: EquipmentBonus::default(),
            },
            ItemId::DragonBones => ItemDef {
                name: "Dragon bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 720,
                value: 2200,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Coins => ItemDef {
                name: "Coins",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BronzeSword => ItemDef {
                name: "Bronze sword",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 26,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    attack_slash: 3,
                    melee_strength: 5,
                    ..Default::default()
                },
            },
            ItemId::IronScimitar => ItemDef {
                name: "Iron scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 112,
                bonus: EquipmentBonus {
                    attack_stab: 2,
                    attack_slash: 10,
                    melee_strength: 9,
                    ..Default::default()
                },
            },
            ItemId::SteelScimitar => ItemDef {
                name: "Steel scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 5)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 400,
                bonus: EquipmentBonus {
                    attack_stab: 3,
                    attack_slash: 15,
                    melee_strength: 14,
                    ..Default::default()
                },
            },
            ItemId::CobaltScimitar => ItemDef {
                name: "Cobalt scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 20)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1040,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    attack_slash: 21,
                    melee_strength: 20,
                    ..Default::default()
                },
            },
            ItemId::OrichalcumScimitar => ItemDef {
                name: "Orichalcum scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 30)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2560,
                bonus: EquipmentBonus {
                    attack_stab: 5,
                    attack_slash: 29,
                    melee_strength: 28,
                    ..Default::default()
                },
            },
            ItemId::StarmetalScimitar => ItemDef {
                name: "Starmetal scimitar",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 25600,
                bonus: EquipmentBonus {
                    attack_stab: 7,
                    attack_slash: 45,
                    melee_strength: 44,
                    ..Default::default()
                },
            },
            ItemId::WoodenShield => ItemDef {
                name: "Wooden shield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus {
                    defence_stab: 4,
                    defence_slash: 5,
                    defence_crush: 3,
                    ..Default::default()
                },
            },
            ItemId::IronKiteshield => ItemDef {
                name: "Iron kiteshield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 238,
                bonus: EquipmentBonus {
                    defence_stab: 11,
                    defence_slash: 12,
                    defence_crush: 10,
                    ..Default::default()
                },
            },
            ItemId::StarmetalKiteshield => ItemDef {
                name: "Starmetal kiteshield",
                stackable: false,
                equip_slot: Some(EquipSlot::Shield),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 54400,
                bonus: EquipmentBonus {
                    defence_stab: 44,
                    defence_slash: 48,
                    defence_crush: 46,
                    ..Default::default()
                },
            },
            ItemId::BronzePlatebody => ItemDef {
                name: "Bronze platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 160,
                bonus: EquipmentBonus {
                    defence_stab: 15,
                    defence_slash: 14,
                    defence_crush: 9,
                    ..Default::default()
                },
            },
            ItemId::IronPlatebody => ItemDef {
                name: "Iron platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 560,
                bonus: EquipmentBonus {
                    defence_stab: 21,
                    defence_slash: 20,
                    defence_crush: 14,
                    ..Default::default()
                },
            },
            ItemId::StarmetalPlatebody => ItemDef {
                name: "Starmetal platebody",
                stackable: false,
                equip_slot: Some(EquipSlot::Body),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 65000,
                bonus: EquipmentBonus {
                    defence_stab: 82,
                    defence_slash: 80,
                    defence_crush: 72,
                    ..Default::default()
                },
            },
            ItemId::BronzePlatelegs => ItemDef {
                name: "Bronze platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 80,
                bonus: EquipmentBonus {
                    defence_stab: 8,
                    defence_slash: 7,
                    defence_crush: 6,
                    ..Default::default()
                },
            },
            ItemId::IronPlatelegs => ItemDef {
                name: "Iron platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,

                prayer_xp_tenths: 0,
                value: 280,
                bonus: EquipmentBonus {
                    defence_stab: 11,
                    defence_slash: 10,
                    defence_crush: 8,
                    ..Default::default()
                },
            },
            ItemId::StarmetalPlatelegs => ItemDef {
                name: "Starmetal platelegs",
                stackable: false,
                equip_slot: Some(EquipSlot::Legs),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 64000,
                bonus: EquipmentBonus {
                    defence_stab: 51,
                    defence_slash: 49,
                    defence_crush: 47,
                    ..Default::default()
                },
            },
            ItemId::BronzeFullHelm => ItemDef {
                name: "Bronze full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 44,
                bonus: EquipmentBonus {
                    defence_stab: 4,
                    defence_slash: 5,
                    defence_crush: 3,
                    ..Default::default()
                },
            },
            ItemId::IronFullHelm => ItemDef {
                name: "Iron full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 154,
                bonus: EquipmentBonus {
                    defence_stab: 6,
                    defence_slash: 7,
                    defence_crush: 5,
                    ..Default::default()
                },
            },
            ItemId::StarmetalFullHelm => ItemDef {
                name: "Starmetal full helm",
                stackable: false,
                equip_slot: Some(EquipSlot::Head),
                req_skill: Some((Skill::Defence, 40)),
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 35200,
                bonus: EquipmentBonus {
                    defence_stab: 30,
                    defence_slash: 32,
                    defence_crush: 27,
                    ..Default::default()
                },
            },
            ItemId::BronzeAxe => ItemDef {
                name: "Bronze axe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 16,
                bonus: EquipmentBonus {
                    attack_slash: 4,
                    melee_strength: 5,
                    ..Default::default()
                },
            },
            ItemId::StarmetalAxe => ItemDef {
                name: "Starmetal axe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 12800,
                bonus: EquipmentBonus {
                    attack_slash: 38,
                    melee_strength: 42,
                    ..Default::default()
                },
            },
            ItemId::BronzePickaxe => ItemDef {
                name: "Bronze pickaxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus {
                    attack_stab: 4,
                    melee_strength: 5,
                    ..Default::default()
                },
            },
            ItemId::StarmetalPickaxe => ItemDef {
                name: "Starmetal pickaxe",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: Some((Skill::Attack, 40)),
                attack_speed_ticks: 5,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 32000,
                bonus: EquipmentBonus {
                    attack_stab: 38,
                    melee_strength: 42,
                    ..Default::default()
                },
            },
            ItemId::SmallFishingNet => ItemDef {
                name: "Small fishing net",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Tinderbox => ItemDef {
                name: "Tinderbox",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Logs => ItemDef {
                name: "Logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::OakLogs => ItemDef {
                name: "Oak logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
            },
            ItemId::WillowLogs => ItemDef {
                name: "Willow logs",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 40,
                bonus: EquipmentBonus::default(),
            },
            ItemId::CopperOre => ItemDef {
                name: "Copper ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::TinOre => ItemDef {
                name: "Tin ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::IronOre => ItemDef {
                name: "Iron ore",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 17,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Coal => ItemDef {
                name: "Coal",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 45,
                bonus: EquipmentBonus::default(),
            },
            ItemId::RawShrimps => ItemDef {
                name: "Raw shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Shrimps => ItemDef {
                name: "Shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 3,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BurntShrimps => ItemDef {
                name: "Burnt shrimps",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 0,
                bonus: EquipmentBonus::default(),
            },
            ItemId::RawBeef => ItemDef {
                name: "Raw beef",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::CookedMeat => ItemDef {
                name: "Cooked meat",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 3,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BurntMeat => ItemDef {
                name: "Burnt meat",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 0,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Bones => ItemDef {
                name: "Bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 45,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BigBones => ItemDef {
                name: "Big bones",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 150,
                value: 10,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Cowhide => ItemDef {
                name: "Cowhide",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Feather => ItemDef {
                name: "Feather",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::GoblinMail => ItemDef {
                name: "Goblin mail",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 25,
                bonus: EquipmentBonus::default(),
            },
            ItemId::LawRune => ItemDef {
                name: "Law rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 180,
                bonus: EquipmentBonus::default(),
            },
            ItemId::NatureRune => ItemDef {
                name: "Nature rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 150,
                bonus: EquipmentBonus::default(),
            },
            ItemId::ChaosRune => ItemDef {
                name: "Chaos rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 135,
                bonus: EquipmentBonus::default(),
            },
            ItemId::CosmicRune => ItemDef {
                name: "Cosmic rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 120,
                bonus: EquipmentBonus::default(),
            },
            ItemId::WoodAsh => ItemDef {
                name: "Wood ash",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BodyRune => ItemDef {
                name: "Body rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 90,
                bonus: EquipmentBonus::default(),
            },
            ItemId::AirRune => ItemDef {
                name: "Air rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::MindRune => ItemDef {
                name: "Mind rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::WaterRune => ItemDef {
                name: "Water rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::EarthRune => ItemDef {
                name: "Earth rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::FireRune => ItemDef {
                name: "Fire rune",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Shortbow => ItemDef {
                name: "Shortbow",
                stackable: false,
                equip_slot: Some(EquipSlot::Weapon),
                req_skill: None,
                attack_speed_ticks: 3,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 50,
                bonus: EquipmentBonus {
                    attack_ranged: 8,
                    ..Default::default()
                },
            },
            ItemId::BronzeArrow => ItemDef {
                name: "Bronze arrow",
                stackable: true,
                equip_slot: Some(EquipSlot::Ammo),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 7,
                bonus: EquipmentBonus {
                    ranged_strength: 7,
                    ..Default::default()
                },
            },
            ItemId::ArrowShaft => ItemDef {
                name: "Arrow shaft",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::HeadlessArrow => ItemDef {
                name: "Headless arrow",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BronzeArrowtips => ItemDef {
                name: "Bronze arrowtips",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Bowstring => ItemDef {
                name: "Bowstring",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 5,
                bonus: EquipmentBonus::default(),
            },
            ItemId::UnstrungShortbow => ItemDef {
                name: "Unstrung shortbow",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
            },
            ItemId::FineSilk => ItemDef {
                name: "Fine silk",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 60,
                bonus: EquipmentBonus::default(),
            },
            ItemId::SeedDibber => ItemDef {
                name: "Seed dibber",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BronzeBar => ItemDef {
                name: "Bronze bar",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 8,
                bonus: EquipmentBonus::default(),
            },
            ItemId::IronBar => ItemDef {
                name: "Iron bar",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 28,
                bonus: EquipmentBonus::default(),
            },
            ItemId::SteelBar => ItemDef {
                name: "Steel bar",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 100,
                bonus: EquipmentBonus::default(),
            },
            ItemId::AttackPotion2 => ItemDef {
                name: "Attack potion(2)",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 30,
                bonus: EquipmentBonus::default(),
            },
            ItemId::AttackPotion1 => ItemDef {
                name: "Attack potion(1)",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 15,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Vial => ItemDef {
                name: "Vial",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            ItemId::SagewortPotionUnf => ItemDef {
                name: "Sagewort potion (unf)",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 20,
                bonus: EquipmentBonus::default(),
            },
            ItemId::MarshBeetle => ItemDef {
                name: "Marsh beetle",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 3,
                bonus: EquipmentBonus::default(),
            },
            ItemId::RawAnchovies => ItemDef {
                name: "Raw anchovies",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 8,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Anchovies => ItemDef {
                name: "Anchovies",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 1,
                prayer_xp_tenths: 0,
                value: 10,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BurntAnchovies => ItemDef {
                name: "Burnt fish",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::PotOfFlour => ItemDef {
                name: "Pot of flour",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 14,
                bonus: EquipmentBonus::default(),
            },
            ItemId::BucketOfMilk => ItemDef {
                name: "Bucket of milk",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Egg => ItemDef {
                name: "Egg",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 4,
                bonus: EquipmentBonus::default(),
            },
            // https://oldschool.runescape.wiki/w/Bucket
            ItemId::Bucket => ItemDef {
                name: "Bucket",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 2,
                bonus: EquipmentBonus::default(),
            },
            // https://oldschool.runescape.wiki/w/Bucket_of_water
            ItemId::BucketOfWater => ItemDef {
                name: "Bucket of water",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus::default(),
            },
            ItemId::LeatherGloves => ItemDef {
                name: "Leather gloves",
                stackable: false,
                equip_slot: Some(EquipSlot::Hands),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus {
                    defence_stab: 1,
                    defence_slash: 1,
                    defence_crush: 1,
                    ..Default::default()
                },
            },
            ItemId::LeatherBoots => ItemDef {
                name: "Leather boots",
                stackable: false,
                equip_slot: Some(EquipSlot::Feet),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 6,
                bonus: EquipmentBonus {
                    defence_stab: 1,
                    defence_slash: 1,
                    defence_crush: 1,
                    ..Default::default()
                },
            },
            ItemId::AmberAmulet => ItemDef {
                name: "Amber amulet",
                stackable: false,
                equip_slot: Some(EquipSlot::Neck),
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 450,
                bonus: EquipmentBonus {
                    attack_stab: 3,
                    attack_slash: 3,
                    attack_crush: 3,
                    prayer_bonus: 1,
                    ..Default::default()
                },
            },
            ItemId::Leather => ItemDef {
                name: "Leather",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::Thread => ItemDef {
                name: "Thread",
                stackable: true,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
            },
            ItemId::TrackingGem => ItemDef {
                name: "Tracking gem",
                stackable: false,
                equip_slot: None,
                req_skill: None,
                attack_speed_ticks: 4,
                heal_amount: 0,
                prayer_xp_tenths: 0,
                value: 1,
                bonus: EquipmentBonus::default(),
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
    /// Whether the pack holds `id` as an item (notes don't count: they can't be used).
    pub fn contains(&self, id: ItemId) -> bool {
        self.count(id) > 0
    }
    /// How many of `id` the pack holds as items, not counting notes.
    pub fn count(&self, id: ItemId) -> u32 {
        self.count_as(id, false)
    }
    /// How many of `id` the pack holds as bank notes.
    pub fn count_noted(&self, id: ItemId) -> u32 {
        self.count_as(id, true)
    }
    fn count_as(&self, id: ItemId, noted: bool) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|s| s.id == id && s.noted == noted)
            .map(|s| s.amount)
            .sum()
    }
    /// Adds items; whatever doesn't fit goes to `overflow` instead of being lost.
    pub fn add_or_overflow(&mut self, id: ItemId, amount: u32) {
        if self.add(id, amount) {
            return;
        }
        if id.def().stackable {
            self.overflow.push(ItemStack {
                id,
                amount,
                noted: false,
            });
        } else {
            for _ in 0..amount {
                if !self.add(id, 1) {
                    self.overflow.push(ItemStack {
                        id,
                        amount: 1,
                        noted: false,
                    });
                }
            }
        }
    }

    /// Adds `amount` of `id` as items: stackable ones join their stack, others take a slot
    /// each. False (and nothing added) when they don't fit.
    pub fn add(&mut self, id: ItemId, mut amount: u32) -> bool {
        if amount == 0 {
            return true;
        }
        if id.def().stackable {
            return self.add_stacked(ItemStack {
                id,
                amount,
                noted: false,
            });
        }
        if self.free_slots() < amount as usize {
            return false;
        }
        for slot in &mut self.slots {
            if slot.is_none() && amount > 0 {
                *slot = Some(ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                });
                amount -= 1;
            }
        }
        true
    }

    /// Adds `amount` of `id` as bank notes, one stack in one slot. Items that already stack
    /// have no note and come as themselves.
    pub fn add_noted(&mut self, id: ItemId, amount: u32) -> bool {
        if amount == 0 || id.def().stackable {
            return self.add(id, amount);
        }
        self.add_stacked(ItemStack {
            id,
            amount,
            noted: true,
        })
    }

    /// Adds a stack as it is (a dropped note picked up stays a note).
    pub fn add_stack(&mut self, stack: ItemStack) -> bool {
        if stack.noted {
            self.add_noted(stack.id, stack.amount)
        } else {
            self.add(stack.id, stack.amount)
        }
    }

    /// Joins the matching stack, or takes the first free slot.
    fn add_stacked(&mut self, add: ItemStack) -> bool {
        let same = |s: &ItemStack| s.id == add.id && s.noted == add.noted;
        if let Some(stack) = self.slots.iter_mut().flatten().find(|s| same(s)) {
            stack.amount = stack.amount.saturating_add(add.amount);
            return true;
        }
        match self.slots.iter_mut().find(|s| s.is_none()) {
            Some(slot) => {
                *slot = Some(add);
                true
            }
            None => false,
        }
    }
    /// Swaps two slots, as dragging one item onto another does.
    pub fn swap(&mut self, a: usize, b: usize) {
        if a < self.slots.len() && b < self.slots.len() {
            self.slots.swap(a, b);
        }
    }
    pub fn remove_one_at(&mut self, index: usize) -> Option<ItemId> {
        if index >= INVENTORY_SIZE {
            return None;
        }
        let item = self.slots[index]?;
        if item.amount > 1 {
            self.slots[index] = Some(ItemStack {
                amount: item.amount - 1,
                ..item
            });
        } else {
            self.slots[index] = None;
        }
        Some(item.id)
    }
    /// Removes `amount` of `id` carried as items (never notes); false if there aren't that many.
    pub fn remove_amount(&mut self, id: ItemId, amount: u32) -> bool {
        self.remove_as(id, amount, false)
    }
    /// Removes `amount` of `id` carried as notes; false if there aren't that many.
    pub fn remove_noted(&mut self, id: ItemId, amount: u32) -> bool {
        self.remove_as(id, amount, true)
    }
    fn remove_as(&mut self, id: ItemId, mut amount: u32, noted: bool) -> bool {
        if self.count_as(id, noted) < amount {
            return false;
        }
        for slot in &mut self.slots {
            if amount == 0 {
                break;
            }
            if let Some(stack) = slot {
                if stack.id == id && stack.noted == noted {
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
    /// Ordered, so a save always lists the slots the same way.
    pub worn: BTreeMap<EquipSlot, ItemStack>,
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
            total.ranged_strength += b.ranged_strength;
            total.magic_damage += b.magic_damage;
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
