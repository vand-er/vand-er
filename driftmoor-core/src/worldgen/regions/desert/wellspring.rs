//! Wellspring, the town whose counterpart is Nardah.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // A bridge carries the main street across the holy river.
    b.street(&[t(986, 876), t(1044, 876)], 3);
    b.plaza(t(988, 869), t(1006, 888));
    b.fountain(t(996, 881), 3, 2);
    b.bank(t(976, 858), t(985, 866));
    b.protect(t(980, 867));
    hut(b, 976, 869, 984, 874, t(984, 872));
    b.shop(
        "Wellspring General Store",
        t(980, 872),
        &[
            (ItemId::VialOfWater, 30),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::SmallFishingNet, 3),
            (ItemId::Spade, 3),
        ],
    );
    hut(b, 976, 879, 984, 886, t(984, 883));
    b.shop(
        "Wellspring Provisions",
        t(980, 883),
        &[
            (ItemId::Kebab, 20),
            (ItemId::Baguette, 10),
            (ItemId::CookedMeat, 10),
            (ItemId::Beer, 10),
        ],
    );
    stone(b, 988, 891, 1004, 902, &[t(996, 891)]);
    b.object(t(996, 899), ObjectKind::Altar);
    b.npc(NpcKind::Man, t(996, 896));
    b.item_spawn(t(990, 900), ItemId::VialOfWater, 1, 150);
    home(b, 976, 890, 984, 897, t(984, 893));
    home(b, 976, 900, 984, 907, t(984, 903));
    // East bank.
    home(b, 1024, 867, 1031, 873, t(1027, 873));
    hut(b, 1034, 867, 1041, 873, t(1037, 873));
    b.shop(
        "Wellspring Herbalist",
        t(1037, 870),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::CleanSagewort, 10),
            (ItemId::AttackPotion, 5),
            (ItemId::VialOfWater, 20),
        ],
    );
    home(b, 1024, 880, 1031, 886, t(1027, 880));
    home(b, 1034, 880, 1041, 886, t(1037, 880));
    for p in [
        t(980, 893),
        t(980, 903),
        t(1027, 870),
        t(1027, 883),
        t(1037, 883),
    ] {
        b.npc(
            if p.x % 2 == 0 {
                NpcKind::Woman
            } else {
                NpcKind::Man
            },
            p,
        );
    }
    b.group(NpcKind::Man, t(992, 879), 3, 4);
    b.group(NpcKind::Woman, t(1002, 873), 3, 4);
    b.forest(t(1030, 888), t(1046, 900), 15, None, &[ObjectKind::Tree]);
    // Crocodiles bask along the river above and below the town.
    b.creatures(Cr::Crocodile, t(1016, 912), 4, 5);
    b.creatures(Cr::Crocodile, t(1011, 845), 3, 5);
    b.creatures(Cr::Crocodile, t(1030, 945), 3, 5);
    b.label("Wellspring", t(998, 878), LabelKind::Town);
}
