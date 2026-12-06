//! Camlorn, the town whose counterpart is Camelot.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.road(&[p(470, 406), p(478, 408), p(490, 408), p(490, 402)], 3);
    b.town_wall(p(474, 366), p(510, 402), &[p(490, 402)]);
    // The keep and its great hall.
    hall(b, 480, 370, 502, 386, &[p(491, 386)]);
    hall(b, 484, 372, 498, 380, &[p(491, 380)]);
    b.creatures(Cr::Paladin, p(491, 376), 3, 3);
    b.creatures(Cr::Paladin, p(486, 383), 2, 2);
    // Barracks and stables in the courtyard.
    hall(b, 476, 390, 486, 398, &[p(481, 390)]);
    house(b, 496, 390, 508, 398, p(502, 390));
    b.object(p(506, 396), O::Anvil);
    b.item_spawn(p(479, 393), I::IronFullHelm, 1, 600);
    b.creatures(Cr::WhiteKnight, p(491, 395), 6, 4);
    b.creatures(Cr::WhiteKnight, p(481, 395), 2, 2);
    b.npc(N::Guard, p(488, 404));
    b.npc(N::Guard, p(493, 404));
    b.label("Camlorn Castle", p(491, 384), L::Area);
}
