use crate::items::Inventory;
use crate::types::{ItemId, Skill, SkillSet};

/// Points a used hammer at building plots. Herblore is in `rules::potions` and leather
/// crafting in `rules::crafting`.
pub fn try_inventory_skill_use(
    item: ItemId,
    _slot_idx: usize,
    _inv: &mut Inventory,
    skills: &mut SkillSet,
) -> Option<(Skill, u32, String)> {
    match item {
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
