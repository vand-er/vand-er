//! Thornhold, the town whose counterpart is Burthorpe.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.plaza(t(587, 358), t(596, 372));
    // The castle.
    b.hall(t(562, 346), t(582, 362), &[t(582, 354)]);
    b.hall(t(566, 349), t(576, 358), &[t(576, 353)]);
    b.object(t(571, 350), O::Altar);
    b.object(t(580, 360), O::CookingRange);
    b.object(t(564, 348), O::Anvil);
    b.npc(NpcKind::Guard, t(579, 351));
    b.npc(NpcKind::Guard, t(579, 357));
    b.npc(NpcKind::Guard, t(584, 354));
    b.group(NpcKind::Man, t(571, 353), 2, 2);
    // The warriors' hall.
    b.hall(t(598, 342), t(615, 356), &[t(598, 350)]);
    b.object(t(601, 344), O::Anvil);
    b.object(t(613, 354), O::AgilityLogBalance);
    b.creatures(Cr::Barbarian, t(607, 349), 4, 4);
    b.item_spawn(t(611, 344), I::BronzeSword, 1, 100);
    b.label("Warriors' Hall", t(607, 349), L::Area);
    // The armour shop and cottages.
    b.house(t(597, 360), t(606, 368), t(597, 364));
    b.shop(
        "Thornhold Armour",
        t(602, 364),
        &[
            (I::BronzeFullHelm, 5),
            (I::BronzePlatebody, 5),
            (I::BronzePlatelegs, 5),
            (I::IronFullHelm, 3),
            (I::IronPlatebody, 2),
            (I::IronPlatelegs, 2),
            (I::IronKiteshield, 2),
        ],
    );
    counter(b, t(602, 364), t(597, 364));
    cottage(b, t(578, 366), t(586, 373), t(586, 369));
    cottage(b, t(597, 370), t(605, 376), t(597, 373));
    b.npc(NpcKind::Woman, t(590, 368));
    b.label("Thornhold", t(590, 360), L::Town);
    b.label("Troll path", t(580, 328), L::Area);
}
