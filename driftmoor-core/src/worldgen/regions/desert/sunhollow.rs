//! Sunhollow, the town whose counterpart is Sophanem.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    b.street(&[t(910, 940), t(910, 984)], 3);
    b.street(&[t(885, 965), t(932, 965)], 3);
    b.town_wall(t(884, 945), t(928, 986), &[t(910, 945), t(928, 965)]);
    // The east gate's road joins the pyramid road.
    b.road(&[t(932, 965), t(940, 957), t(945, 945)], 2);
    // The sun temple.
    stone(b, 887, 948, 905, 962, &[t(905, 955)]);
    b.object(t(895, 952), ObjectKind::Altar);
    b.npc(NpcKind::Man, t(895, 955));
    b.npc(NpcKind::Woman, t(900, 958));
    b.item_spawn(t(889, 950), ItemId::Bones, 1, 100);
    // The graveyard.
    b.fenced(t(913, 947), t(927, 962), t(913, 955), None);
    for x in (916..=925).step_by(3) {
        for y in (950..=960).step_by(3) {
            b.block(t(x, y), Terrain::Rock);
        }
    }
    b.item_spawn(t(917, 951), ItemId::Bones, 1, 80);
    b.item_spawn(t(923, 957), ItemId::Bones, 1, 80);
    b.creatures(Cr::Zombie, t(920, 955), 2, 4);
    // The mausoleum over the tombs.
    stone(b, 913, 968, 925, 980, &[t(913, 973)]);
    for y in [970, 978] {
        for x in [916, 922] {
            b.block(t(x, y), Terrain::CastleWall);
        }
    }
    b.npc(NpcKind::Guard, t(915, 975));
    // Houses.
    home(b, 887, 968, 895, 975, t(895, 971));
    hut(b, 898, 968, 906, 975, t(906, 971));
    b.shop(
        "Sunhollow General Store",
        t(902, 972),
        &[
            (ItemId::VialOfWater, 20),
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::Spade, 3),
            (ItemId::Kebab, 10),
        ],
    );
    home(b, 887, 977, 895, 984, t(891, 977));
    home(b, 898, 977, 906, 984, t(902, 977));
    b.npc(NpcKind::Woman, t(891, 971));
    b.npc(NpcKind::Man, t(891, 980));
    b.npc(NpcKind::Woman, t(902, 980));
    b.npc(NpcKind::Guard, t(908, 947));
    b.npc(NpcKind::Guard, t(926, 964));
    b.group(NpcKind::Man, t(910, 966), 2, 3);
    b.label("Sunhollow", t(906, 962), LabelKind::City);
}
