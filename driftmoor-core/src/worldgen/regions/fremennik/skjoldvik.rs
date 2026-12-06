//! Skjoldvik, the town whose counterpart is Rellekka.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The harbour basin cut into the shore, with three piers for the ships.
    b.fill(t(366, 246), t(385, 255), Terrain::Water);
    pier(b, t(376, 250), t(388, 251)); // ice pier (Frostwyrm Isle)
    pier(b, t(360, 243), t(373, 244)); // west pier (Dagannoth Isle)
    pier(b, t(362, 235), t(378, 236)); // north pier (the Kingdom Isles)
    // The quay along the basin and up to the north pier.
    b.street(&[t(388, 262), t(388, 238), t(378, 238)], 3);
    b.street(&[t(374, 241), t(374, 245)], 2);
    // Fishing off the piers and the quay.
    for p in [
        t(372, 247),
        t(372, 254),
        t(370, 240),
        t(386, 246),
        t(386, 255),
        t(368, 258),
    ] {
        shore_spot(b, p);
    }

    // Main street from the south road up to the market square, and the side streets.
    b.street(&[t(400, 300), t(400, 262)], 3);
    b.street(&[t(388, 257), t(430, 257)], 3);
    b.street(&[t(388, 275), t(430, 275)], 3);
    b.street(&[t(414, 248), t(414, 232)], 3);
    b.street(&[t(430, 257), t(430, 280)], 3);

    // The longhall: the chieftain's hall, with the bank vault at its north end.
    b.building(
        t(390, 236),
        t(412, 248),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(400, 248), t(401, 248)],
    );
    // Vault partition: a timber screen with an opening in the middle.
    wall_line(b, &[t(391, 241), t(397, 241)], Terrain::HouseWall, &[]);
    wall_line(b, &[t(404, 241), t(411, 241)], Terrain::HouseWall, &[]);
    b.bank_booths(
        &[
            t(393, 239),
            t(395, 239),
            t(405, 239),
            t(407, 239),
            t(409, 239),
        ],
        (0, -1),
    );
    b.object(t(410, 246), ObjectKind::CookingRange);
    b.item_spawn(t(409, 246), ItemId::Knife, 1, 200);
    b.item_spawn(t(392, 246), ItemId::Beer, 1, 150);
    b.npc(NpcKind::Guard, t(399, 245));
    b.npc(NpcKind::Guard, t(403, 245));
    b.npc(NpcKind::Cook, t(408, 244));
    b.npc(NpcKind::Man, t(395, 244));

    // Market square in front of the longhall.
    b.plaza(t(390, 250), t(412, 263));
    b.object(t(392, 253), ObjectKind::SilkStall);
    b.object(
        t(392, 259),
        ObjectKind::MarketStall(crate::stalls::Wares::Fish),
    );
    b.object(
        t(410, 253),
        ObjectKind::MarketStall(crate::stalls::Wares::Furs),
    );
    b.object(t(410, 259), ObjectKind::SilkStall);
    b.npc(NpcKind::Woman, t(396, 255));
    b.npc(NpcKind::Man, t(406, 260));
    b.npc(NpcKind::Guard, t(401, 252));

    // Fishmonger on the quay, south of the basin.
    b.house(t(374, 258), t(385, 265), t(380, 258));
    b.shop(
        "Skjoldvik Fishmonger",
        t(380, 262),
        &[
            (ItemId::SmallFishingNet, 5),
            (ItemId::RawShrimps, 20),
            (ItemId::Shrimps, 20),
        ],
    );
    counter(b, t(380, 262), t(380, 258));
    b.object(t(384, 264), ObjectKind::CookingRange);
    b.item_spawn(t(376, 263), ItemId::RawShrimps, 1, 120);
    // General store east of the square.
    b.house(t(416, 250), t(426, 255), t(421, 255));
    b.shop(
        "Skjoldvik Trading Hut",
        t(421, 252),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::Needle, 5),
            (ItemId::Thread, 20),
            (ItemId::VialOfWater, 20),
            (ItemId::Logs, 20),
            (ItemId::Beer, 10),
        ],
    );
    counter(b, t(421, 252), t(421, 255));
    // The helm-smith, with his anvil.
    b.house(t(416, 259), t(426, 266), t(421, 259));
    b.shop(
        "Hjalmar's Helms and Mail",
        t(421, 263),
        &[
            (ItemId::BronzeFullHelm, 5),
            (ItemId::IronFullHelm, 3),
            (ItemId::WoodenShield, 5),
            (ItemId::IronKiteshield, 2),
            (ItemId::BronzePlatebody, 3),
            (ItemId::BronzePlatelegs, 3),
            (ItemId::IronPlatebody, 2),
            (ItemId::IronPlatelegs, 2),
        ],
    );
    counter(b, t(421, 263), t(421, 259));
    b.object(t(424, 264), ObjectKind::Anvil);
    b.object(t(418, 264), ObjectKind::Furnace);

    // Houses along the lower streets.
    for (a, c, d) in [
        (t(386, 265), t(395, 271), t(395, 268)),
        (t(405, 265), t(412, 271), t(405, 268)),
        (t(386, 278), t(395, 284), t(395, 281)),
        (t(405, 278), t(412, 284), t(405, 281)),
        (t(416, 278), t(426, 284), t(421, 278)),
        (t(416, 268), t(426, 273), t(421, 273)),
        (t(417, 234), t(427, 241), t(417, 237)),
        (t(417, 243), t(427, 248), t(417, 246)),
        (t(378, 266), t(384, 272), t(384, 269)),
    ] {
        cottage(b, a, c, d);
    }
    b.npc(NpcKind::Woman, t(390, 268));
    b.npc(NpcKind::Man, t(408, 281));
    b.npc(NpcKind::Woman, t(421, 281));
    b.npc(NpcKind::Man, t(380, 240));
    b.npc(NpcKind::Man, t(386, 253));

    // A yak pen and a herb garden behind the houses.
    b.fenced(t(380, 287), t(394, 296), t(394, 291), None);
    b.group(NpcKind::Cow, t(387, 291), 3, 3);
    b.fenced(
        t(416, 287),
        t(430, 296),
        t(416, 291),
        Some(Terrain::DarkGrass),
    );
    b.object(t(420, 290), ObjectKind::FarmingHerbPatch);
    b.object(t(425, 293), ObjectKind::FarmingHerbPatch);

    // A palisade round the landward side, with gates on every road.
    wall_line(
        b,
        &[t(376, 299), t(434, 299), t(434, 230), t(380, 230)],
        Terrain::Fence,
        &[
            t(400, 299),
            t(434, 275),
            t(414, 230),
            t(401, 230),
            t(400, 230),
            t(399, 299),
            t(401, 299),
            t(434, 274),
            t(434, 276),
        ],
    );

    // ...and down the west side to the shore below the harbour.
    wall_line(
        b,
        &[t(376, 299), t(376, 280), t(358, 268)],
        Terrain::Fence,
        &[],
    );

    b.label("Skjoldvik", t(400, 258), LabelKind::Town);
    b.region("Skjoldvik harbour", t(378, 250));
}
