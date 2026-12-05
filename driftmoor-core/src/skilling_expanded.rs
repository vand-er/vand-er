use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, Skill, SkillSet};

/// Handles Crafting (Needle + Cowhide) and Construction practice (Hammer + Plank). Herblore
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

        // CONSTRUCTION: a hammer on a plank is joinery practice (there is nowhere to build yet).
        ItemId::Hammer => {
            if inv.remove_amount(ItemId::Plank, 1) {
                Some((
                    Skill::Construction,
                    85,
                    "You practise your joinery on the plank, but build nothing that lasts."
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

/// HUNTER: a laid box trap springs. The trap comes back to the inventory, maybe
/// with a Sparkhopper in it.
pub fn spring_box_trap(inv: &mut Inventory) -> (Skill, u32, String) {
    inv.add_or_overflow(ItemId::BoxTrap, 1);
    if gen_range(0, 100) < 70 {
        inv.add_or_overflow(ItemId::Sparkhopper, 1);
        (
            Skill::Hunter,
            95,
            "Snap! Your box trap caught a grey Sparkhopper!".to_string(),
        )
    } else {
        (
            Skill::Hunter,
            15,
            "Your box trap snapped shut, but the sparkhopper escaped.".to_string(),
        )
    }
}
