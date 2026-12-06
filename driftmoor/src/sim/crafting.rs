//! Leather crafting in the sim: the tanner's service, and sewing leather with a needle and
//! thread through the Make-X menu (`rules::crafting` holds the levels, XP and thread use).

use crate::assets::anim::Act;
use crate::sim::making::{MakeChoice, MakeJob};
use crate::sim::state::GameState;
use crate::types::{ItemId, Skill};
use driftmoor_core::rules::crafting::{self, LEATHER, Sewn, Tanned};

impl GameState {
    /// The tanner tans every cowhide carried that the player can pay for.
    pub(crate) fn talk_to_tanner(&mut self, name: &str) {
        let line = match crafting::tan(&mut self.inventory) {
            Tanned::Tanned(n) => format!(
                "{name}: There you go, {n} piece{} of leather for {} coin{}.",
                if n == 1 { "" } else { "s" },
                n * crafting::TAN_FEE,
                if n * crafting::TAN_FEE == 1 { "" } else { "s" },
            ),
            Tanned::NoCoins => format!(
                "{name}: I charge {} coin a hide, and you've no coins on you.",
                crafting::TAN_FEE
            ),
            Tanned::NoHides => format!(
                "{name}: Bring me cowhides and I'll tan them into leather, {} coin a hide.",
                crafting::TAN_FEE
            ),
        };
        self.log_game(line);
    }

    /// Sews one leather item (`LEATHER[recipe]`).
    pub(crate) fn sew(&mut self, recipe: usize) {
        let Some(r) = LEATHER.get(recipe) else {
            return;
        };
        let level = self.skills.get_level(Skill::Crafting);
        match crafting::sew(recipe, level, &mut self.inventory, &mut self.thread_used) {
            Sewn::Made {
                xp_tenths,
                thread_spent,
            } => {
                self.action.play(Act::Craft, None, 3);
                self.log_spam(format!("You make {}.", r.makes.def().name));
                if thread_spent {
                    self.log_spam("You use up a spool of thread.");
                }
                self.grant_xp_tenths(Skill::Crafting, xp_tenths);
            }
            Sewn::TooLow => self.log_game(format!(
                "You need a Crafting level of {} to make {}.",
                r.level,
                r.makes.def().name
            )),
            Sewn::NoNeedle => self.log_game("You need a needle to sew leather."),
            Sewn::NoThread => self.log_game("You need some thread to sew with."),
            Sewn::NoLeather => self.log_game("You need leather to sew that."),
        }
    }

    /// How many leather items the pack can be sewn into now.
    pub(crate) fn sew_available(&self) -> u32 {
        let inv = &self.inventory;
        if !inv.contains(ItemId::Needle) || !inv.contains(ItemId::Thread) {
            return 0;
        }
        inv.count(ItemId::Leather)
    }

    /// The sewing menu: gloves, boots and body, greyed when the Crafting level is too low.
    pub(crate) fn offer_sewing(&mut self) {
        let inv = &self.inventory;
        let hint = if !inv.contains(ItemId::Leather) {
            Some(if inv.contains(ItemId::Cowhide) {
                "The cowhide has to be tanned into leather first. A tanner will do it for a coin."
            } else {
                "You need leather to sew."
            })
        } else if !inv.contains(ItemId::Needle) {
            Some("You need a needle to sew leather.")
        } else if !inv.contains(ItemId::Thread) {
            Some("You need some thread to sew with.")
        } else {
            None
        };
        if let Some(hint) = hint {
            self.log_game(hint);
            return;
        }
        let level = self.skills.get_level(Skill::Crafting);
        let choices: Vec<MakeChoice> = (LEATHER.iter().enumerate())
            .map(|(i, r)| MakeChoice {
                job: MakeJob::Sew(i),
                product: r.makes,
                can: level >= r.level,
            })
            .collect();
        self.offer_make(choices);
    }

    /// A needle, thread or leather used on its own (or a needle on a hide): the sewing menu.
    pub(crate) fn use_for_crafting(&mut self, id: ItemId) -> bool {
        if !crafting::sews(id) {
            return false;
        }
        self.offer_sewing();
        true
    }
}
