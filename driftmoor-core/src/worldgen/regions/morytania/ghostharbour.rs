//! Ghostharbour, the town whose counterpart is Port Phasmatys.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The harbour basin and quay east of the town wall.
    b.fill(t(1238, 376), t(1262, 412), Terrain::Water);
    b.fill(t(1232, 376), t(1237, 412), Terrain::StoneFloor);
    b.road(&[t(1237, 388), t(1254, 388)], 3);
    b.road(&[t(1237, 401), t(1254, 401)], 3);
    b.road(&[t(1237, 395), t(1246, 395)], 2);
    // The wall, with the west gate on the trunk road and two sea gates onto the quay.
    b.town_wall(
        t(1194, 374),
        t(1231, 419),
        &[t(1194, 399), t(1231, 400), t(1231, 388), t(1212, 374)],
    );
    b.plaza(t(1195, 397), t(1230, 402));
    b.street(&[t(1213, 375), t(1213, 418)], 4);
    b.plaza(t(1215, 386), t(1230, 390));
    // The spirit font: a tall hall with the font (an altar) behind an inner screen.
    b.hall(t(1197, 377), t(1209, 396), &[t(1203, 396)]);
    b.ring(t(1198, 378), t(1208, 384), Terrain::CastleWall, &|p| {
        p.y == 384 && (1202..=1204).contains(&p.x)
    });
    b.object(t(1203, 380), O::Altar);
    b.item_spawn(t(1200, 382), I::Bones, 3, 100);
    b.npc(NpcKind::Man, t(1203, 390));
    b.bank(t(1216, 375), t(1230, 385));
    // South of the main street: shops, the tavern and houses.
    b.house(t(1196, 403), t(1202, 410), t(1199, 403));
    b.shop("Ghostharbour General Store", t(1199, 407), GENERAL);
    b.house(t(1203, 403), t(1210, 410), t(1206, 403));
    b.shop(
        "Spectral Sundries",
        t(1206, 407),
        &[
            (I::Bones, 20),
            (I::VialOfWater, 20),
            (I::Antipoison, 5),
            (I::Plank, 20),
            (I::SmallFishingNet, 3),
        ],
    );
    b.house(t(1216, 403), t(1229, 411), t(1222, 403));
    b.shop(
        "The Drowned Lantern",
        t(1222, 408),
        &[(I::Beer, 30), (I::Shrimps, 20), (I::Kebab, 10)],
    );
    b.house(t(1196, 412), t(1210, 418), t(1210, 415));
    b.house(t(1216, 413), t(1229, 418), t(1216, 415));
    b.house(t(1219, 391), t(1229, 396), t(1224, 391));
    b.object(t(1235, 383), O::FishingSpotNet);
    b.object(t(1235, 408), O::FishingSpotNet);
    b.npc(NpcKind::Guard, t(1197, 398));
    b.npc(NpcKind::Guard, t(1229, 401));
    b.creatures(Cr::Ghost, t(1212, 399), 8, 16);
    b.label("Ghostharbour", at(3687, 3512), L::Town);
}
