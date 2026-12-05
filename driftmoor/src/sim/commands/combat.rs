//! Combat options from the side panel: prayers and the special attack bar.

use crate::GameState;
use crate::assets::anim::Act;
use crate::special_combat::SpecialState;
use crate::types::{EquipSlot, Prayer};

impl GameState {
    pub(super) fn toggle_prayer(&mut self, p: Prayer) {
        if self.active_prayers.contains(&p) {
            self.active_prayers.remove(&p);
        } else if self.prayer_points > 0.0 {
            self.active_prayers.retain(|q| q.group() != p.group());
            self.active_prayers.insert(p);
            self.action.play(Act::Pray, None, 3);
        } else {
            self.log_game("You need to recharge your Prayer at an altar.");
        }
    }

    pub(super) fn toggle_special_attack(&mut self) {
        let weapon = self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
        match SpecialState::weapon_spec_cost(weapon) {
            None => self.log_game("Your weapon has no special attack."),
            Some((cost, _)) if self.spec.spec_energy < cost => {
                self.log_game("You do not have enough special attack energy.")
            }
            Some(_) => self.spec.spec_armed = !self.spec.spec_armed,
        }
    }
}
