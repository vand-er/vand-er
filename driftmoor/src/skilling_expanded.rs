use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet};
use macroquad::rand::gen_range;

/// Handles Fletching (Knife + Logs), Crafting (Needle + Cowhide), and Herblore (sagewort + Vial of Water -> Attack Potion)
pub fn try_inventory_skill_use(
    item: ItemId,
    slot_idx: usize,
    inv: &mut Inventory,
    skills: &mut SkillSet,
) -> Option<(Skill, u32, String)> {
    match item {
        // 1. FLETCHING: Click Knife to fletch any logs in inventory into Arrow Shafts or Shortbow
        ItemId::Knife => {
            if inv.remove_amount(ItemId::WillowLogs, 1) {
                inv.add_or_overflow(ItemId::BronzeArrow, 30);
                return Some((
                    Skill::Fletching,
                    50,
                    "You carefully fletch the willow logs into 30 arrows.".to_string(),
                ));
            } else if inv.remove_amount(ItemId::OakLogs, 1) {
                inv.add_or_overflow(ItemId::Shortbow, 1);
                return Some((
                    Skill::Fletching,
                    35,
                    "You carefully cut the oak logs into a Shortbow.".to_string(),
                ));
            } else if inv.remove_amount(ItemId::Logs, 1) {
                inv.add_or_overflow(ItemId::BronzeArrow, 15);
                return Some((
                    Skill::Fletching,
                    20,
                    "You fletch the logs into 15 arrow shafts.".to_string(),
                ));
            }
            Some((
                Skill::Fletching,
                0,
                "You need Logs, Oak logs, or Willow logs in your inventory to fletch.".to_string(),
            ))
        }

        // 2. CRAFTING: Click Needle to craft Cowhide into Leather Body
        ItemId::Needle => {
            if inv.remove_amount(ItemId::Cowhide, 1) {
                inv.add_or_overflow(ItemId::LeatherBody, 1);
                return Some((
                    Skill::Crafting,
                    38,
                    "You stitch the cowhide into a hard Leather body.".to_string(),
                ));
            }
            Some((
                Skill::Crafting,
                0,
                "You need Cowhide in your inventory to craft leather armour.".to_string(),
            ))
        }

        // 3. HERBLORE: Click Grimy sagewort to clean it -> Clean sagewort; click Clean sagewort with Vial of Water -> Attack Potion
        ItemId::GrimySagewort => {
            inv.remove_one_at(slot_idx);
            inv.add_or_overflow(ItemId::CleanSagewort, 1);
            Some((
                Skill::Herblore,
                15,
                "You clean the dirt from the grimy sagewort leaf.".to_string(),
            ))
        }
        ItemId::CleanSagewort => {
            if inv.remove_amount(ItemId::VialOfWater, 1) {
                inv.remove_one_at(slot_idx);
                inv.add_or_overflow(ItemId::AttackPotion, 1);
                Some((
                    Skill::Herblore,
                    45,
                    "You mix the clean sagewort into a 3-dose Attack potion!".to_string(),
                ))
            } else {
                Some((
                    Skill::Herblore,
                    0,
                    "You need a Vial of water to brew an Attack potion.".to_string(),
                ))
            }
        }
        ItemId::AttackPotion => {
            inv.remove_one_at(slot_idx);
            Some((
                Skill::Attack,
                65,
                "You drink a dose of Attack potion. Your Attack power surges!".to_string(),
            ))
        }

        // 4. HUNTER: Click Box Trap to lay a snare and catch a Crimson Swift / Sparkhopper
        ItemId::BoxTrap => {
            if gen_range(0, 100) < 70 {
                inv.add_or_overflow(ItemId::Sparkhopper, 1);
                Some((
                    Skill::Hunter,
                    95,
                    "Snap! Your box trap caught a grey Sparkhopper!".to_string(),
                ))
            } else {
                Some((
                    Skill::Hunter,
                    15,
                    "Your box trap snapped shut, but the sparkhopper escaped.".to_string(),
                ))
            }
        }

        // 5. CONSTRUCTION: Click Hammer with Plank -> Build Wooden Chair in POH
        ItemId::Hammer => {
            if inv.remove_amount(ItemId::Plank, 1) {
                Some((
                    Skill::Construction,
                    85,
                    "You hammer the plank into an Oak Larder inside your Player-Owned House!"
                        .to_string(),
                ))
            } else {
                Some((
                    Skill::Construction,
                    0,
                    "You need a Plank in your inventory to build furniture.".to_string(),
                ))
            }
        }

        _ => {
            let _ = skills;
            None
        }
    }
}
