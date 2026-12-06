//! Edgemere, the town whose counterpart is Edgeville.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The bank and the houses round it: still the old town's block of the original map
    // (`old_town`, not reserved), with the named places in it.
    old_town(b, "Edgemere");
    open_air_bank(b, 745, 751, 394);
    b.anchor_on("Edgemere bank", t(748, 394), O::BankBooth);
    b.anchor("Edgemere bank dig spot", t(748, 396));
    b.anchor("Edgemere respawn", t(748, 396));
    b.anchor("Edgemere Orrin", t(750, 396));

    b.label("Edgemere", t(744, 400), L::Town);
    shop_house(
        b,
        "Edgemere General Store",
        758,
        389,
        767,
        397,
        (762, 397),
        &[
            (I::Knife, 5),
            (I::Tinderbox, 5),
            (I::Hammer, 5),
            (I::BronzePickaxe, 5),
            (I::BronzeAxe, 5),
            (I::Shrimps, 20),
            (I::VialOfWater, 10),
            (I::Needle, 5),
            (I::Thread, 20),
        ],
    );
    house(b, 770, 389, 778, 397, (774, 397));
    house(b, 758, 404, 766, 411, (762, 404));
    // The ruined house over the dungeon trapdoor.
    house(b, 757, 414, 765, 421, (761, 414));
    b.label("Edgemere dungeon", t(761, 418), L::Dungeon);
    b.region("Edgemere", t(768, 404));

    // The monastery to the north-west of the village, east of Frostpeak (Blackspire
    // Fort stands further west, past the mountain, north of Whitehold).
    hall(b, 721, 377, 737, 389, &[(729, 389)]);
    path(b, &[(729, 390), (733, 390)], 2);
    // West to the Grubtown road at the foot of Frostpeak, and down to the herb garden gate.
    path(b, &[(728, 391), (712, 393), (698, 396)], 2);
    path(b, &[(726, 391), (726, 394)], 1);
    wall_h(b, 383, 722, 736, &[728, 729, 730], T::CastleWall);
    b.object(t(729, 379), O::Altar);
    b.group(N::Man, t(729, 386), 4, 3);
    spawn(b, 723, 379, I::Bones, 1, 100);
    field(b, t(720, 395), t(732, 406), t(726, 395), Some(T::DarkGrass));
    b.object(t(725, 400), O::FarmingHerbPatch);
    b.label("Monastery", t(729, 385), L::Area);

    // The Blightlands track crosses the ditch and ends at the bank's north door.
    path(b, &[(745, 376), (746, 389)], 2);
    b.group(N::Man, t(765, 401), 2, 5);
    b.group(N::Woman, t(765, 401), 2, 5);
}
