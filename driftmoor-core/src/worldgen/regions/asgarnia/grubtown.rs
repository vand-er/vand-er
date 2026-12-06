//! Grubtown, the town whose counterpart is Goblin Village.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.blob(t(639, 389), 12, 9, Terrain::DirtPath, true);
    b.road(&[t(627, 389), t(594, 390)], 2);
    b.building(
        t(630, 380),
        t(635, 385),
        Terrain::Fence,
        Terrain::DirtPath,
        &[t(632, 385)],
    );
    b.building(
        t(640, 380),
        t(646, 385),
        Terrain::Fence,
        Terrain::DirtPath,
        &[t(643, 385)],
    );
    b.building(
        t(630, 392),
        t(636, 397),
        Terrain::Fence,
        Terrain::DirtPath,
        &[t(633, 392)],
    );
    b.building(
        t(642, 392),
        t(648, 397),
        Terrain::Fence,
        Terrain::DirtPath,
        &[t(645, 392)],
    );
    b.object(t(638, 388), O::Fire);
    b.group(NpcKind::Goblin, t(639, 389), 12, 8);
    b.item_spawn(t(644, 394), I::GoblinMail, 1, 150);
    b.item_spawn(t(632, 382), I::Bones, 1, 60);
    b.label("Grubtown", t(639, 388), L::Town);
}
