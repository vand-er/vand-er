//! Filling containers at wells and fountains: one a tick while the click stays pending,
//! until nothing that source fills is left (see `rules::water`).

use crate::assets::anim::Act;
use crate::rules::water::{self, Source};
use crate::types::{ItemId, ItemStack};
use crate::world::WorldObject;
use crate::{GameState, PendingInteraction};

impl GameState {
    /// Fills one container at a well or fountain. `only` is the item picked with "Use"
    /// (only that kind is filled); `None` is the Fill option, which fills anything it can.
    pub(super) fn fill_at_water(&mut self, obj: &WorldObject, only: Option<ItemId>) {
        let Some(at) = water::source(obj.kind) else {
            return;
        };
        match water::fill_one(at, &mut self.inventory, only) {
            Some((empty, _full)) => {
                self.action
                    .play(Act::Bank, Some(obj.pos), water::FILL_TICKS + 1);
                let what = empty.def().name.to_lowercase();
                self.log_spam(format!("You fill the {what} from the {}.", source_word(at)));
                // Keep filling next tick; the marker says this click has filled something.
                self.gather_clock = Some(0);
                self.pending_interaction = Some(PendingInteraction::Object(obj.id));
                self.pending_use = only.map(|id| ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                });
            }
            None => {
                self.pending_interaction = None;
                self.pending_use = None;
                // Only a click that filled nothing at all says why.
                if self.gather_clock.take().is_none() {
                    let msg = self.nothing_to_fill(at, only);
                    self.log_game(msg);
                }
            }
        }
    }

    fn nothing_to_fill(&self, at: Source, only: Option<ItemId>) -> &'static str {
        let vial_at_well = at == Source::Well
            && (only == Some(ItemId::Vial)
                || only.is_none() && self.inventory.contains(ItemId::Vial));
        if vial_at_well {
            "The water is far down the shaft; a vial won't reach it. A bucket on the rope will."
        } else if only.is_some() {
            "You can't see a way to use that there."
        } else {
            "You have nothing to fill. An empty bucket or vial would do."
        }
    }
}

fn source_word(at: Source) -> &'static str {
    match at {
        Source::Well => "well",
        Source::Fountain => "fountain",
    }
}
