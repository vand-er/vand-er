//! Vinewood, the town whose counterpart is Tai Bwo Wannai.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.ellipse_ground(t(504, 740), 17, 12, Terrain::Grass);
    b.fill_ground(t(496, 737), t(512, 743), Terrain::DirtPath);
    // Vinewood Woodsman's Store and the huts round the green.
    b.house(t(495, 730), t(502, 735), t(498, 735));
    b.shop(
        "Vinewood Woodsman's Store",
        t(498, 732),
        &[
            (ItemId::BronzeAxe, 10),
            (ItemId::Tinderbox, 10),
            (ItemId::Knife, 5),
            (ItemId::Logs, 20),
            (ItemId::Plank, 10),
            (ItemId::Hammer, 5),
            (ItemId::Antipoison, 5),
            (ItemId::Baguette, 5),
        ],
    );
    home(b, t(507, 730), t(512, 735), t(509, 735));
    home(b, t(514, 735), t(519, 741), t(514, 738));
    home(b, t(507, 745), t(512, 750), t(509, 745));
    home(b, t(495, 745), t(501, 750), t(498, 745));
    home(b, t(488, 735), t(493, 741), t(493, 738));
    b.object(t(510, 748), O::CookingRange);
    // The woodpile on the green.
    b.item_spawn(t(500, 741), ItemId::Logs, 1, 60);
    b.item_spawn(t(501, 739), ItemId::Logs, 1, 60);
    b.item_spawn(t(508, 741), ItemId::BronzeAxe, 1, 200);
    // The willow pond west of the village.
    b.blob(t(482, 750), 4, 3, Terrain::Water, false);
    b.road(&[t(489, 743), t(486, 746)], 2);
    for p in [
        t(476, 746),
        t(488, 747),
        t(477, 756),
        t(488, 755),
        t(482, 745),
    ] {
        b.object(p, O::WillowTree);
    }
    b.npc(NpcKind::Man, t(504, 740));
    b.npc(NpcKind::Man, t(492, 743));
    b.npc(NpcKind::Woman, t(511, 742));
    b.label("Vinewood", t(504, 740), LabelKind::Town);
}
