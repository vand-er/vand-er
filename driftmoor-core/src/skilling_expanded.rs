use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet};

/// Handles Crafting (Needle + Cowhide) and points a used hammer at building plots. Herblore
/// is in `rules::potions` and the sim.
pub fn try_inventory_skill_use(
    item: ItemId,
    _slot_idx: usize,
    inv: &mut Inventory,
    skills: &mut SkillSet,
) -> Option<(Skill, u32, String)> {
    match item {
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

        // CONSTRUCTION happens at building plots (`rules::construction`).
        ItemId::Hammer => Some((
            Skill::Construction,
            0,
            "Take a hammer, planks and nails to a building plot to build furniture.".to_string(),
        )),

        _ => {
            let _ = skills;
            None
        }
    }
}
