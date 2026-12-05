//! What each bot wears. In OSRS every worn item shows on the character, so a
//! player's gear can be read at a glance (https://oldschool.runescape.wiki/w/Equipment).
//! Bots don't bank or shop for gear, so they get a set picked from their role and
//! levels when they spawn: fighters in metal armour of the best tier their Defence
//! allows, skillers in leather with the tool they work with, traders in plain clothes
//! and a trinket. Every item obeys its own level requirement (`ItemDef::req_skill`),
//! and the small choices (a helm or bare head, gloves, a gilded set) come from the
//! bot's id, so the same bot always dresses the same.
//!
//! The fighters also dress for how they fight. A pure (Defence left at 1, see
//! https://oldschool.runescape.wiki/w/Pure) wears no metal and no shield, just leather and
//! a blade. A brawler fights with bare fists, which OSRS allows with nothing in the weapon
//! slot (https://oldschool.runescape.wiki/w/Unarmed), so it wears gloves and keeps its
//! hands free.

use crate::bots::BotRole;
use crate::types::{EquipSlot, ItemId, SkillSet};

/// A bot's worn items, one per slot.
pub type Worn = Vec<(EquipSlot, ItemId)>;

/// A small, fixed hash of a bot id and a question number (0..1).
fn roll(id: usize, k: u32) -> f32 {
    let mut x = (id as u32).wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65536.0
}

fn can_wear(skills: &SkillSet, id: ItemId) -> bool {
    id.def()
        .req_skill
        .is_none_or(|(skill, level)| skills.get_level(skill) >= level)
}

/// The first item of `choices` (best first) the bot can wear.
fn best(skills: &SkillSet, choices: &[ItemId]) -> Option<ItemId> {
    choices.iter().copied().find(|&id| can_wear(skills, id))
}

fn is_fighter(role: BotRole) -> bool {
    matches!(
        role,
        BotRole::MillbrookCowSlayer
            | BotRole::GoblinFighter
            | BotRole::RaiderBrawler
            | BotRole::BlightPker
    )
}

/// The gear a bot spawns in. `shield` is whether its outfit carries a shield.
pub fn bot_gear(id: usize, role: BotRole, skills: &SkillSet, shield: bool) -> Worn {
    use ItemId as I;
    let mut worn = Worn::new();
    let mut put = |slot: EquipSlot, item: Option<ItemId>| {
        if let Some(item) = item {
            worn.push((slot, item));
        }
    };
    if is_fighter(role) {
        let pure = skills.get_level(crate::types::Skill::Defence) <= 1;
        let brawler = role == BotRole::RaiderBrawler;
        let gilded = roll(id, 1) < 0.5;
        let (helm, body, legs): (&[ItemId], &[ItemId], &[ItemId]) = if gilded {
            (
                &[I::StarmetalFullHelmG, I::IronFullHelm],
                &[I::StarmetalPlatebodyG, I::IronPlatebody],
                &[I::StarmetalPlatelegsG, I::IronPlatelegs],
            )
        } else {
            (
                &[I::StarmetalFullHelm, I::IronFullHelm],
                &[I::StarmetalPlatebody, I::IronPlatebody],
                &[I::StarmetalPlatelegs, I::IronPlatelegs],
            )
        };
        // Low levels wear what they can afford: bronze, or leather on top.
        let low = skills.get_level(crate::types::Skill::Defence) < 10;
        let pick =
            |set: &[ItemId], cheap: ItemId| if low { Some(cheap) } else { best(skills, set) };
        if pure {
            // Bare-headed, and leather or just the tunic on top.
            if roll(id, 3) < 0.6 {
                put(EquipSlot::Body, Some(I::LeatherBody));
            }
        } else {
            if roll(id, 2) < 0.7 {
                put(EquipSlot::Head, pick(helm, I::BronzeFullHelm));
            }
            let leather_top = low && roll(id, 3) < 0.5;
            put(
                EquipSlot::Body,
                if leather_top {
                    Some(I::LeatherBody)
                } else {
                    pick(body, I::BronzePlatebody)
                },
            );
            put(EquipSlot::Legs, pick(legs, I::BronzePlatelegs));
        }
        let blades = [
            I::StarmetalScimitar,
            I::OrichalcumScimitar,
            I::CobaltScimitar,
            I::SteelScimitar,
            I::IronScimitar,
        ];
        let weapon = if brawler {
            None
        } else if low && !pure && roll(id, 4) < 0.5 {
            Some(I::BronzeSword)
        } else {
            best(skills, &blades)
        };
        put(EquipSlot::Weapon, weapon);
        if shield && !pure && !brawler {
            let shields = [I::StarmetalKiteshield, I::IronKiteshield];
            put(
                EquipSlot::Shield,
                if low {
                    Some(I::WoodenShield)
                } else {
                    best(skills, &shields)
                },
            );
        }
        // The cape from the fire pits, worn only by those strong enough to earn it.
        if skills.combat_level() >= 60 {
            put(EquipSlot::Cape, Some(I::EmberCape));
        }
        if skills.get_level(crate::types::Skill::Attack) >= 30 || roll(id, 5) < 0.25 {
            put(EquipSlot::Neck, Some(I::AmberAmulet));
        }
        if brawler || roll(id, 6) < 0.5 {
            put(EquipSlot::Hands, Some(I::LeatherGloves));
        }
        if roll(id, 7) < 0.75 {
            put(EquipSlot::Feet, Some(I::LeatherBoots));
        }
        return worn;
    }
    let tool = match role {
        BotRole::FenwickWoodcutter => best(skills, &[I::StarmetalAxe, I::BronzeAxe]),
        BotRole::SwampMiner => best(skills, &[I::StarmetalPickaxe, I::BronzePickaxe]),
        _ => None,
    };
    put(EquipSlot::Weapon, tool);
    let trader = matches!(role, BotRole::BankStanderMerchant | BotRole::MarketTrader);
    let jerkin = !trader && roll(id, 3) < 0.6;
    if jerkin {
        put(EquipSlot::Body, Some(I::LeatherBody));
    }
    if tool.is_some() && roll(id, 6) < 0.7 {
        put(EquipSlot::Hands, Some(I::LeatherGloves));
    }
    // Everyone out working the land at least has boots or a jerkin.
    if roll(id, 7) < 0.8 || (!trader && !jerkin) {
        put(EquipSlot::Feet, Some(I::LeatherBoots));
    }
    if trader || roll(id, 5) < 0.15 {
        put(EquipSlot::Neck, Some(I::AmberAmulet));
    }
    worn
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bots::SimBot;
    use std::collections::BTreeSet;

    #[test]
    fn every_bot_wears_items_it_may_wear_in_their_slots() {
        for bot in SimBot::spawn_mmo_population() {
            let mut slots = BTreeSet::new();
            for &(slot, item) in &bot.worn {
                assert_eq!(
                    item.def().equip_slot,
                    Some(slot),
                    "{} wears {item:?}",
                    bot.name
                );
                assert!(
                    can_wear(&bot.skills, item),
                    "{} can't wear {item:?}",
                    bot.name
                );
                assert!(slots.insert(slot), "{} wears two in {slot:?}", bot.name);
            }
        }
    }

    #[test]
    fn the_same_bot_always_dresses_the_same() {
        let a = SimBot::spawn_mmo_population();
        let b = SimBot::spawn_mmo_population();
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.worn, y.worn);
        }
    }

    #[test]
    fn gear_follows_level_and_role() {
        let bots = SimBot::spawn_mmo_population();
        let wears = |name: &str, item: ItemId| {
            bots.iter()
                .find(|b| b.name == name)
                .unwrap()
                .worn
                .iter()
                .any(|&(_, i)| i == item)
        };
        // The strongest fighter has the cape and top-tier blade; a level 5 woodcutter
        // carries a bronze axe and no armour.
        assert!(wears("Moorlord_Aldric", ItemId::EmberCape));
        assert!(wears("Moorlord_Aldric", ItemId::StarmetalScimitar));
        assert!(wears("wc_lvl_78_plz", ItemId::BronzeAxe));
        let fighters_in_starmetal = bots
            .iter()
            .filter(|b| {
                b.worn.iter().any(|&(_, i)| {
                    matches!(i, ItemId::StarmetalPlatebody | ItemId::StarmetalPlatebodyG)
                })
            })
            .count();
        assert!(fighters_in_starmetal >= 2);
        // Not a crowd of clones: most bots wear a set nobody else does.
        let sets: std::collections::HashSet<Vec<(EquipSlot, ItemId)>> =
            bots.iter().map(|b| b.worn.clone()).collect();
        assert!(sets.len() >= 18, "only {} distinct sets", sets.len());
    }

    #[test]
    fn fighters_dress_for_how_they_fight() {
        let bots = SimBot::spawn_mmo_population();
        let has = |b: &SimBot, slot: EquipSlot| b.worn.iter().any(|w| w.0 == slot);
        let mut pures = 0;
        for b in bots.iter().filter(|b| is_fighter(b.role)) {
            if b.role == BotRole::RaiderBrawler {
                assert!(!has(b, EquipSlot::Weapon), "{} holds a weapon", b.name);
                assert!(has(b, EquipSlot::Hands), "{} has bare knuckles", b.name);
                assert!(!has(b, EquipSlot::Shield), "{} carries a shield", b.name);
            }
            if b.skills.get_level(crate::types::Skill::Defence) <= 1 {
                pures += 1;
                for slot in [EquipSlot::Head, EquipSlot::Legs, EquipSlot::Shield] {
                    assert!(!has(b, slot), "the pure {} wears {slot:?}", b.name);
                }
                assert!(
                    b.worn
                        .iter()
                        .all(|&(slot, i)| slot != EquipSlot::Body || i == ItemId::LeatherBody),
                    "the pure {} wears metal",
                    b.name
                );
            }
        }
        assert!(pures >= 3, "only {pures} pures");
        // Not every fighter carries a sword: the brawlers fight bare-handed.
        let unarmed = bots
            .iter()
            .filter(|b| is_fighter(b.role) && !has(b, EquipSlot::Weapon))
            .count();
        assert!(unarmed >= 2);
    }
}
