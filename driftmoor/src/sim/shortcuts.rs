//! Using an agility shortcut (see `driftmoor_core::shortcuts`): the level check, then the
//! crossing to the far end over a few ticks with the shortcut's own animation.
//! https://oldschool.runescape.wiki/w/Shortcuts

use crate::GameState;
use crate::assets::anim::Act;
use crate::types::{Skill, TilePos};
use driftmoor_core::shortcuts::{CROSSING_TICKS, ShortcutKind};

/// The animation for each kind of crossing.
pub(crate) fn act_for(kind: ShortcutKind) -> Act {
    match kind {
        ShortcutKind::Climb => Act::Clamber,
        ShortcutKind::Ledge => Act::Sidle,
        ShortcutKind::Squeeze => Act::Squeeze,
    }
}

impl GameState {
    /// The player reached the end of shortcut `index` at `end`: across to the other end if
    /// their Agility is high enough, else the level they need.
    pub(super) fn use_shortcut(&mut self, index: u16, end: TilePos) {
        if self.agility_ticks > 0 {
            return;
        }
        let Some(sc) = self.world.shortcuts.get(index as usize).copied() else {
            return;
        };
        if self.skills.get_level(Skill::Agility) < sc.level {
            self.log_game(sc.kind.too_low(sc.level));
            return;
        }
        let start = self.player_pos;
        let dest = sc.other_end(end);
        self.teleport_player(dest);
        let act = act_for(sc.kind);
        self.action.play(act, Some(dest), CROSSING_TICKS + 1);
        self.action.from = Some(start);
        self.agility_ticks = CROSSING_TICKS;
        self.log_game(sc.kind.crossed());
        self.grant_xp_tenths(Skill::Agility, sc.xp_tenths);
    }
}
