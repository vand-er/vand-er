//! The essence cavern (`driftmoor_core::essence_mine`): Magus Hollis sends you in, the
//! outcrops are mined like any rock but never run dry, and the portal takes you back.
//! https://oldschool.runescape.wiki/w/Rune_essence_mine

use crate::GameState;
use crate::assets::anim::Act;
use crate::event::{Event, Sfx};
use crate::quests::QuestStatus;
use crate::sim::teleport::Channel;
use crate::types::{ItemId, Skill};
use crate::world::WorldObject;
use driftmoor_core::essence_mine as ess;

/// Ticks from the magus's words to landing in the cavern.
const SEND_TICKS: u32 = 3;

impl GameState {
    /// Magus Hollis teleports anyone who has finished The Sealed Letter to the cavern.
    pub(super) fn talk_to_hollis(&mut self) {
        if self.quests.the_sealed_letter != QuestStatus::Completed {
            self.log_game(
                "Magus Hollis: Essence? Lord Aldwin keeps that secret close. Help him with his letter first.",
            );
            return;
        }
        self.log_game("Magus Hollis: Hold still... Venthar ossilum dravek!");
        self.start_teleport(ess::ARRIVE, SEND_TICKS, Channel::City);
    }

    /// The portal out of the cavern, back to the magus.
    pub(super) fn leave_essence_cavern(&mut self) {
        self.teleport_player(ess::return_spot());
        self.action.play(Act::Teleport, None, 2);
        self.log_game("You step through the portal and out beside Magus Hollis.");
    }

    /// Mining an essence outcrop: Mining 1 and any pickaxe; every swing at the pickaxe's pace
    /// gets an essence (5 XP), and the rock never runs dry, so it goes on until the pack is
    /// full. https://oldschool.runescape.wiki/w/Rune_Essence_(rock)
    pub(super) fn mine_essence(&mut self, obj: &WorldObject) {
        let Some(interval) = self.pickaxe_interval() else {
            return;
        };
        if self.inventory.is_full() {
            return self.stop_gathering("Your inventory is too full to hold any more essence.");
        }
        if self.skills.get_level(Skill::Mining) < ess::LEVEL {
            return self.stop_gathering(format!(
                "You need a Mining level of {} to mine this rock.",
                ess::LEVEL
            ));
        }
        self.emit(Event::Sound(Sfx::ChopMine));
        self.action.keep(Act::Mine, Some(obj.pos), 3);
        if self.gather_roll_due(interval) {
            self.inventory.add_or_overflow(ItemId::RawEssence, 1);
            self.log_spam("You mine some raw essence.");
            self.grant_xp_tenths(Skill::Mining, ess::XP_TENTHS);
        }
    }
}
