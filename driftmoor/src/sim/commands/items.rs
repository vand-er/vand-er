//! Inventory and equipment: using, dropping, equipping and unequipping items.

use crate::GameState;
use crate::assets::anim::Act;
use crate::clues::ClueState;
use crate::event::{Event, Sfx};
use crate::quests::QuestStatus;
use crate::random_events::RandomEventManager;
use crate::rules::{firemaking, fletching, potions};
use crate::skilling_expanded;
use crate::types::{EquipSlot, ItemId, ItemStack, Skill};

/// Normal food: ticks before the next eat, also added to the attack delay.
/// https://oldschool.runescape.wiki/w/Food
const FOOD_DELAY: u8 = 3;
/// Ticks per bone buried. https://oldschool.runescape.wiki/w/Game_tick/Action_lengths
const BURY_DELAY: u8 = 2;

impl GameState {
    /// The "use" option on an inventory item. The first handler that recognises the item
    /// wins; anything left over with an equipment slot is worn.
    pub(super) fn use_inventory_slot(&mut self, idx: usize) {
        let Some(stack) = self.inventory.slots.get(idx).and_then(|s| *s) else {
            return;
        };
        if self.offer_pair(stack.id) {
            return;
        }
        let handled = self.use_special_item(idx, stack.id)
            || self.use_for_skill(idx, stack.id)
            || self.consume(idx, stack.id)
            || self.burn_logs(idx, stack.id);
        if !handled {
            self.equip_from_slot(idx, stack);
        }
    }

    /// Uses the item in slot `a` on the item in slot `b`: whatever the pair makes
    /// (`rules::item_use`), or a line saying nothing happens.
    pub(super) fn use_item_on_item(&mut self, a: usize, b: usize) {
        use driftmoor_core::rules::item_use::{Combo, combine};
        self.ui.selected_use = None;
        let item = |i: usize| self.inventory.slots.get(i).copied().flatten().map(|s| s.id);
        let (Some(x), Some(y)) = (item(a), item(b)) else {
            return;
        };
        // The slot holding `id`, one of the two.
        let slot_of = |id: ItemId| if x == id { a } else { b };
        match combine(x, y) {
            Combo::Fletch(recipes) => self.offer_fletching(&recipes),
            Combo::Sew => self.offer_sewing(),
            Combo::Light(logs) => {
                let idx = slot_of(logs);
                self.burn_logs(idx, logs);
            }
            Combo::Use(id) => {
                if !self.offer_pair(id) {
                    let idx = slot_of(id);
                    self.use_for_skill(idx, id);
                }
            }
            Combo::Nothing => self.log_game("You can't see a way to use those together."),
        }
    }

    /// With materials for more than one of a pair's product (herb into vial, hide with a
    /// needle), opens the Make-X menu for it; false when one go is all there is.
    fn offer_pair(&mut self, first: ItemId) -> bool {
        use crate::sim::making::{MakeChoice, MakeJob};
        let Some((_, product)) = driftmoor_core::rules::item_use::pair(first) else {
            return false;
        };
        let job = MakeJob::Use(first);
        if self.make_available(job) <= 1 {
            return false;
        }
        self.offer_make(vec![MakeChoice {
            job,
            product,
            can: true,
        }]);
        true
    }

    /// The Hitpoints orb's click: drinks a carried antipoison while poisoned.
    /// https://oldschool.runescape.wiki/w/Minimap
    pub(super) fn cure_from_orb(&mut self) {
        if !self.spec.poison.is_active() {
            return;
        }
        let slot = self
            .inventory
            .slots
            .iter()
            .position(|s| s.is_some_and(|s| s.id == ItemId::Antipoison));
        match slot {
            Some(idx) => self.use_inventory_slot(idx),
            None => self.log_game("You have nothing to cure the poison."),
        }
    }

    /// Items with their own one-off behaviour (lamps, traps, clue gear, antipoison).
    fn use_special_item(&mut self, idx: usize, id: ItemId) -> bool {
        match id {
            // The lamp asks which skill first; `rub_lamp` spends it.
            ItemId::GenieLamp => self.ui.lamp_open = true,
            ItemId::BoxTrap => self.lay_box_trap(idx),
            ItemId::Antipoison => {
                self.inventory.remove_one_at(idx);
                self.action.play(Act::Drink, None, 3);
                self.spec.poison.cure();
                self.log_game("You drink the antipoison. The poison is cured.");
            }
            ItemId::TrackingGem => {
                let check = self.pvm.check_task();
                self.log_game(check);
            }
            ItemId::ClueScroll => {
                let hint = self.clues.current_hint().to_string();
                self.action.play(Act::Read, None, 4);
                self.log_game(format!("Clue Scroll: {}", hint));
            }
            ItemId::Spade => {
                self.action.play(Act::Dig, None, 4);
                let msg = self.clues.try_dig(self.player_pos, &mut self.inventory);
                self.log_game(msg);
            }
            ItemId::RewardCasket => {
                self.inventory.remove_one_at(idx);
                self.action.play(Act::Loot, None, 3);
                self.emit(Event::Sound(Sfx::LevelUp));
                let msg = ClueState::open_casket(&mut self.inventory);
                self.log_game(msg);
            }
            _ => return false,
        }
        true
    }

    /// Makes one batch of a fletching recipe.
    pub(crate) fn fletch(&mut self, recipe: usize) {
        let Some(r) = fletching::RECIPES.get(recipe) else {
            return;
        };
        let level = self.skills.get_level(Skill::Fletching);
        match fletching::make(recipe, level, &mut self.inventory) {
            fletching::Made::Made { n, xp_tenths } => {
                let (id, _) = r.makes;
                self.action.play(Act::Fletch, None, 3);
                self.log_spam(format!("You make {} {}.", n, id.def().name));
                self.grant_xp_tenths(Skill::Fletching, xp_tenths);
            }
            fletching::Made::TooLow => self.log_game(format!(
                "You need a Fletching level of {} to do that.",
                r.level
            )),
            fletching::Made::Missing => {
                let need: Vec<_> = r.uses.iter().map(|(id, _)| id.def().name).collect();
                self.log_game(format!("You need {} to do that.", need.join(" and ")));
            }
        }
    }

    /// A fletching tool or material on its own: the one recipe it can make now, or a hint
    /// to choose from the menu when there are several (or none).
    fn use_for_fletching(&mut self, id: ItemId) -> bool {
        let options: Vec<usize> = fletching::RECIPES
            .iter()
            .enumerate()
            .filter(|(_, r)| r.used_by_clicking(id))
            .map(|(i, _)| i)
            .collect();
        if options.is_empty() {
            return false;
        }
        if options
            .iter()
            .all(|&i| fletching::RECIPES[i].batch(&self.inventory) == 0)
        {
            self.log_game(format!(
                "You have nothing to use the {} with.",
                id.def().name
            ));
        } else {
            self.offer_fletching(&options);
        }
        true
    }

    /// Tool-on-material skilling (fletching, crafting, herblore, construction).
    pub(crate) fn use_for_skill(&mut self, idx: usize, id: ItemId) -> bool {
        if self.use_for_fletching(id) || self.use_for_crafting(id) || self.use_for_herblore(idx, id)
        {
            return true;
        }
        let Some((skill, xp, msg)) = skilling_expanded::try_inventory_skill_use(
            id,
            idx,
            &mut self.inventory,
            &mut self.skills,
        ) else {
            return false;
        };
        self.log_game(msg);
        if xp > 0 {
            let act = match skill {
                Skill::Fletching => Act::Fletch,
                Skill::Crafting => Act::Craft,
                Skill::Herblore => Act::Herblore,
                Skill::Construction => Act::Construct,
                _ => Act::Drink,
            };
            self.action.play(act, None, 4);
            self.grant_xp(skill, xp);
        }
        true
    }

    /// Cleaning a grimy herb, mixing a clean one into a vial of water, and finishing the
    /// unfinished potion with a marsh beetle (`rules::potions`).
    fn use_for_herblore(&mut self, idx: usize, id: ItemId) -> bool {
        let level = self.skills.get_level(Skill::Herblore);
        match id {
            ItemId::GrimySagewort => {
                if level < potions::CLEAN_LEVEL {
                    self.log_game(format!(
                        "You need a Herblore level of {} to clean this herb.",
                        potions::CLEAN_LEVEL
                    ));
                    return true;
                }
                self.inventory.slots[idx] = Some(ItemStack {
                    id: ItemId::CleanSagewort,
                    amount: 1,
                    noted: false,
                });
                self.action.play(Act::Herblore, None, 2);
                self.log_spam("You clean the dirt from the sagewort.");
                self.grant_xp_tenths(Skill::Herblore, potions::CLEAN_XP_TENTHS);
            }
            ItemId::CleanSagewort | ItemId::VialOfWater => {
                if id == ItemId::VialOfWater && !self.inventory.contains(ItemId::CleanSagewort) {
                    return false;
                }
                if level < potions::ATTACK_POTION_LEVEL {
                    self.log_game(format!(
                        "You need a Herblore level of {} to make this potion.",
                        potions::ATTACK_POTION_LEVEL
                    ));
                    return true;
                }
                if !self.inventory.contains(ItemId::VialOfWater) {
                    self.log_game("You need a vial of water to mix the sagewort into.");
                    return true;
                }
                self.inventory.remove_amount(ItemId::CleanSagewort, 1);
                self.inventory.remove_amount(ItemId::VialOfWater, 1);
                self.inventory.add_or_overflow(ItemId::SagewortPotionUnf, 1);
                self.action.play(Act::Herblore, None, 2);
                self.log_game("You put the sagewort into the vial of water.");
            }
            ItemId::SagewortPotionUnf | ItemId::MarshBeetle => {
                if id == ItemId::MarshBeetle && !self.inventory.contains(ItemId::SagewortPotionUnf)
                {
                    return false;
                }
                if level < potions::ATTACK_POTION_LEVEL {
                    self.log_game(format!(
                        "You need a Herblore level of {} to make this potion.",
                        potions::ATTACK_POTION_LEVEL
                    ));
                    return true;
                }
                if !self.inventory.contains(ItemId::MarshBeetle) {
                    self.log_game("You need a marsh beetle to finish this potion.");
                    return true;
                }
                self.inventory.remove_amount(ItemId::SagewortPotionUnf, 1);
                self.inventory.remove_amount(ItemId::MarshBeetle, 1);
                self.inventory.add_or_overflow(ItemId::AttackPotion, 1);
                self.action.play(Act::Herblore, None, 2);
                self.log_game("You crush the beetle into the mixture and make an Attack potion.");
                self.grant_xp_tenths(Skill::Herblore, potions::ATTACK_POTION_XP_TENTHS);
            }
            _ => return false,
        }
        true
    }

    /// Eating food and burying bones. A click during the eat or bury delay is ignored.
    fn consume(&mut self, idx: usize, id: ItemId) -> bool {
        let def = id.def();
        if def.heal_amount > 0 {
            if self.eat_delay > 0 {
                return true;
            }
            self.eat_delay = FOOD_DELAY;
            // A cooldown of 0 or 1 both attack on the next tick, so count from 1.
            self.attack_cooldown = self.attack_cooldown.max(1) + FOOD_DELAY;
            self.inventory.remove_one_at(idx);
            let act = if id == ItemId::Beer {
                Act::Drink
            } else {
                Act::Eat
            };
            self.action.play(act, None, 3);
            let max_hp = self.skills.get_level(Skill::Hitpoints);
            self.player_hp = (self.player_hp + def.heal_amount).min(max_hp);
            self.log_game(format!(
                "You eat the {}. It heals some health.",
                def.name.to_lowercase()
            ));
            return true;
        }
        if let Some(dose) = potions::dose(id) {
            if self.drink_delay > 0 {
                return true;
            }
            self.drink_delay = potions::DRINK_DELAY;
            self.inventory.slots[idx] = Some(ItemStack {
                id: dose.next,
                amount: 1,
                noted: false,
            });
            self.action.play(Act::Drink, None, 3);
            let base = self.skills.get_level(dose.skill);
            self.skills.boost(dose.skill, (dose.boost)(base));
            let left = match dose.next {
                ItemId::AttackPotion2 => "You have 2 doses of potion left.",
                ItemId::AttackPotion1 => "You have 1 dose of potion left.",
                _ => "You have finished your potion.",
            };
            self.log_game(format!(
                "You drink some of your {} potion. {left}",
                dose.skill.name().to_lowercase()
            ));
            return true;
        }
        if def.prayer_xp_tenths > 0 {
            if self.bury_delay > 0 {
                return true;
            }
            self.bury_delay = BURY_DELAY;
            self.inventory.remove_one_at(idx);
            self.action.play(Act::Bury, None, 3);
            self.log_spam("You bury the bones.");
            self.grant_xp_tenths(Skill::Prayer, def.prayer_xp_tenths);
            return true;
        }
        false
    }

    /// Starts lighting logs on the player's tile when they carry a tinderbox and have the
    /// level; the attempts roll in `tick_firemaking`.
    fn burn_logs(&mut self, _idx: usize, id: ItemId) -> bool {
        let Some(logs) = firemaking::logs(id) else {
            return false;
        };
        if self.skills.get_level(Skill::Firemaking) < logs.level {
            self.log_game(format!(
                "You need a Firemaking level of {} to burn {}.",
                logs.level,
                id.def().name.to_lowercase()
            ));
            return true;
        }
        if !self.inventory.contains(ItemId::Tinderbox) {
            self.log_game("You need a tinderbox to light a fire.");
            return true;
        }
        if self.world.objects.iter().any(|o| o.pos == self.player_pos) {
            self.log_game("You can't light a fire here.");
            return true;
        }
        self.player_path.clear();
        self.pending_interaction = None;
        self.firemaking = Some((id, firemaking::ATTEMPT_TICKS));
        self.action.play(
            Act::Firemake,
            Some(self.player_pos),
            firemaking::ATTEMPT_TICKS + 1,
        );
        self.log_game("You attempt to light the logs.");
        true
    }

    /// Wears the item in `idx`, swapping out whatever was in its slot.
    pub(super) fn equip_from_slot(&mut self, idx: usize, stack: ItemStack) {
        let def = stack.id.def();
        if stack.noted {
            return;
        }
        if matches!(
            stack.id,
            ItemId::StarmetalPlatebody | ItemId::StarmetalPlatebodyG
        ) && self.quests.wyrmbane != QuestStatus::Completed
        {
            self.log_game(
                "You must complete the Wyrmbane quest before equipping a Starmetal Platebody.",
            );
            return;
        }
        let Some(slot) = def.equip_slot else {
            return;
        };
        if let Some((req_skill, req_lvl)) = def.req_skill {
            if self.skills.get_level(req_skill) < req_lvl {
                self.log_game(format!(
                    "You need a {} level of {} to equip this item.",
                    req_skill.name(),
                    req_lvl
                ));
                return;
            }
        }
        self.action.play(Act::Equip, None, 2);
        match self.equipment.worn.get_mut(&slot) {
            // Stackable ammo joins the matching worn stack.
            Some(w) if def.stackable && w.id == stack.id => {
                w.amount += stack.amount;
                self.inventory.slots[idx] = None;
            }
            _ => {
                self.inventory.slots[idx] = self.equipment.worn.insert(slot, stack);
            }
        }
    }

    pub(super) fn drop_inventory_slot(&mut self, idx: usize) {
        if let Some(stack) = self.inventory.slots[idx].take() {
            self.world.spawn_ground_item(stack, self.player_pos);
            self.action.play(Act::Drop, None, 2);
        }
    }

    pub(super) fn unequip(&mut self, slot: EquipSlot) {
        let Some(item) = self.equipment.worn.get(&slot).copied() else {
            return;
        };
        self.action.play(Act::Equip, None, 2);
        let fits = !self.inventory.is_full()
            || (item.id.def().stackable && self.inventory.contains(item.id));
        if fits {
            self.equipment.worn.remove(&slot);
            self.inventory.add_or_overflow(item.id, item.amount);
        } else {
            self.log_game("You don't have enough inventory space.");
        }
    }

    /// Spends a lamp on the chosen skill.
    pub(super) fn rub_lamp(&mut self, skill: Skill) {
        self.ui.lamp_open = false;
        let Some(idx) = self
            .inventory
            .slots
            .iter()
            .position(|s| s.is_some_and(|s| s.id == ItemId::GenieLamp))
        else {
            return;
        };
        self.inventory.remove_one_at(idx);
        self.action.play(Act::Rub, None, 3);
        let (xp, msg) = RandomEventManager::rub_genie_lamp(&self.skills, skill);
        self.log_game(msg);
        self.grant_xp(skill, xp);
    }
}
