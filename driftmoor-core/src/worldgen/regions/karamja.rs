//! Karamja: the jungle isle in the southern sea and the monkey atoll.
//!
//! - Brimharbour, the north-west port: quay and piers, a pub, a tackle shop, an
//!   armourer, a market, houses, and the great Brimharbour dungeon to the south.
//! - Emberpeak, the volcano: a rock cone with a lava crater and a rim trail; the
//!   Emberpeak caves open on its west flank, the (original) Ember Pits at its foot.
//! - Palmreach, the banana port on the east tip: jetty, plantation, store and pub.
//! - Vinewood, the woodcutters' clearing in the middle of the jungle.
//! - Hidden Kraal, the walled river village in the south: bank, shops, smithy.
//! - The Kharazi jungle in the far south: jogres, snakes and a lost shrine.
//! - Monkey Atoll, reached by glider: a walled monkey town around a temple.

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId, TilePos};
use crate::world::{ObjectKind as O, Terrain, TransportKind as K};
use crate::worldgen::{Builder, LabelKind, dungeon_area, hash};

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

/// Rectangles (x0, y0, x1, y1) kept clear of jungle trees: towns and clearings.
const CLEARINGS: &[(i32, i32, i32, i32)] = &[
    (462, 596, 530, 652),  // Brimharbour
    (578, 645, 646, 706),  // Palmreach and the plantation
    (538, 630, 574, 684),  // Emberpeak and the Ember Pits
    (486, 726, 522, 754),  // Vinewood
    (528, 802, 586, 856),  // Hidden Kraal
    (497, 860, 513, 876),  // the Kharazi shrine
    (458, 978, 504, 1020), // the monkey town
    (434, 944, 452, 962),  // the glider landing
    (566, 650, 588, 668),  // the slag rocks below Emberpeak
    (501, 822, 522, 838),  // the Kraal mine
];

pub fn build(b: &mut Builder) {
    brimharbour(b);
    emberpeak(b);
    palmreach(b);
    vinewood(b);
    hidden_kraal(b);
    kharazi(b);
    island_roads(b);
    monkey_atoll(b);
    jungle(b);
    wildlife(b);
    dungeons(b);
}

// ---------------------------------------------------------------------- helpers

/// Fill a rectangle with planking over water and ground alike (quays, piers).
fn planks(b: &mut Builder, a: TilePos, c: TilePos) {
    for y in a.y.min(c.y)..=a.y.max(c.y) {
        for x in a.x.min(c.x)..=a.x.max(c.x) {
            let p = t(x, y);
            if b.get(p)
                .is_some_and(|tt| tt == Terrain::Water || crate::worldgen::is_soft(tt))
            {
                b.set(p, Terrain::Bridge);
            }
        }
    }
}

/// Fishing spots along a shore: walkable tiles beside water, every `every`-th one.
fn shore_spots(b: &mut Builder, a: TilePos, c: TilePos, every: u32, max: u32) {
    let (mut k, mut placed) = (0, 0);
    for y in a.y..=c.y {
        for x in a.x..=c.x {
            let p = t(x, y);
            if placed >= max || !b.walkable(p) || b.is_reserved(p) {
                continue;
            }
            let n4 = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let wet = n4
                .iter()
                .any(|(dx, dy)| b.get(t(x + dx, y + dy)) == Some(Terrain::Water));
            let open = n4
                .iter()
                .filter(|(dx, dy)| b.walkable(t(x + dx, y + dy)))
                .count();
            if wet && open >= 2 {
                k += 1;
                if k % every == 0 && b.object(p, O::FishingSpotNet).is_some() {
                    placed += 1;
                }
            }
        }
    }
}

/// Rocky quarry ground (loose scree) over natural ground, for mines.
fn quarry(b: &mut Builder, c: TilePos, rx: i32, ry: i32) {
    b.ellipse_ground(c, rx, ry, Terrain::CaveFloor);
}

/// A lived-in house: walls, a door and a hearth.
fn home(b: &mut Builder, a: TilePos, c: TilePos, door: TilePos) {
    b.house(a, c, door);
    super::desert::furnish(b, a.x, a.y, c.x, c.y, door);
}

/// Dense jungle trees in a rectangle, leaving the clearings open.
fn jungle_trees(b: &mut Builder, a: TilePos, c: TilePos, density: u32, kinds: &[O]) {
    for y in a.y..=c.y {
        for x in a.x..=c.x {
            if CLEARINGS
                .iter()
                .any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1)
            {
                continue;
            }
            let h = hash(x * 13 + 7, y * 5 + 11);
            if h % 100 < density {
                b.scenery(t(x, y), kinds[(h / 100) as usize % kinds.len()]);
            }
        }
    }
}

// ---------------------------------------------------------------------- Brimharbour

fn brimharbour(b: &mut Builder) {
    // The harbour basin, the quay and three piers.
    b.fill(t(479, 596), t(505, 608), Terrain::Water);
    planks(b, t(474, 609), t(506, 611));
    planks(b, t(476, 598), t(478, 608)); // charter pier
    planks(b, t(490, 600), t(492, 608)); // ship pier
    planks(b, t(499, 600), t(501, 608)); // fishing pier
    for y in [601, 604, 607] {
        b.object(t(501, y), O::FishingSpotNet);
    }

    // Streets: the waterfront high street, a back lane and the road south.
    b.street(&[t(469, 618), t(528, 618)], 3);
    b.street(&[t(469, 631), t(516, 631)], 3);
    b.street(&[t(491, 611), t(491, 650)], 3);

    // Houses between the quay and the high street.
    home(b, t(471, 612), t(476, 616), t(473, 616));
    home(b, t(480, 612), t(487, 616), t(483, 616));
    home(b, t(495, 612), t(502, 616), t(498, 616));
    home(b, t(506, 612), t(512, 616), t(509, 616));

    // The harbour warehouse.
    b.building(
        t(510, 601),
        t(522, 610),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(516, 610)],
    );
    b.item_spawn(t(512, 603), ItemId::Hammer, 1, 200);
    b.item_spawn(t(520, 608), ItemId::Plank, 2, 150);
    b.item_spawn(t(486, 610), ItemId::SmallFishingNet, 1, 200);

    // The Salted Gull, the harbour pub.
    b.house(t(470, 621), t(482, 629), t(476, 621));
    b.object(t(480, 627), O::CookingRange);
    b.shop(
        "The Salted Gull",
        t(473, 624),
        &[
            (ItemId::Beer, 20),
            (ItemId::CookedMeat, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.item_spawn(t(478, 623), ItemId::Beer, 1, 100);
    b.item_spawn(t(480, 628), ItemId::Knife, 1, 150);

    // Brimharbour Nets and Tackle.
    b.house(t(495, 621), t(503, 627), t(495, 624));
    b.shop(
        "Brimharbour Nets and Tackle",
        t(499, 624),
        &[
            (ItemId::SmallFishingNet, 10),
            (ItemId::Feather, 300),
            (ItemId::RawShrimps, 10),
            (ItemId::Shrimps, 10),
            (ItemId::Knife, 5),
        ],
    );

    // Brimharbour Blades, for those heading into the dungeon.
    b.hall(t(506, 621), t(514, 627), &[t(510, 621)]);
    b.shop(
        "Brimharbour Blades",
        t(510, 624),
        &[
            (ItemId::BronzeSword, 5),
            (ItemId::IronScimitar, 4),
            (ItemId::SteelScimitar, 2),
            (ItemId::WoodenShield, 5),
            (ItemId::IronKiteshield, 2),
            (ItemId::AntiDragonShield, 3),
            (ItemId::Antipoison, 5),
        ],
    );

    // The market square with a stall.
    b.plaza(t(517, 621), t(527, 629));
    b.object(t(521, 624), O::SilkStall);

    // Houses south of the back lane.
    home(b, t(471, 634), t(477, 640), t(474, 634));
    home(b, t(480, 634), t(487, 640), t(483, 634));
    home(b, t(495, 634), t(502, 640), t(498, 634));
    home(b, t(505, 634), t(512, 641), t(508, 634));
    home(b, t(471, 643), t(477, 648), t(474, 643));
    home(b, t(495, 643), t(502, 648), t(495, 646));
    b.item_spawn(t(498, 637), ItemId::Tinderbox, 1, 200);

    b.npc(NpcKind::Man, t(485, 618));
    b.npc(NpcKind::Woman, t(520, 627));
    b.npc(NpcKind::Man, t(500, 631));
    b.npc(NpcKind::Woman, t(483, 637));
    b.npc(NpcKind::Guard, t(491, 645));
    b.creatures(Cr::Seagull, t(488, 610), 3, 3);
    b.label("Brimharbour", t(494, 625), LabelKind::Town);

    // The rocky knoll south-west of town that hides the dungeon.
    b.blob(t(474, 665), 7, 4, Terrain::Rock, false);
    b.road(&[t(491, 650), t(485, 656), t(476, 659)], 2);
    b.label("Brimharbour Dungeon", t(475, 660), LabelKind::Dungeon);
}

// ---------------------------------------------------------------------- Emberpeak

fn emberpeak(b: &mut Builder) {
    let c = t(556, 646);
    // The cone, the ash rim and the crater.
    b.ellipse(c, 14, 12, Terrain::Rock);
    b.ellipse(c, 8, 7, Terrain::DirtPath);
    b.ellipse(c, 5, 4, Terrain::Lava);
    // A lava tongue spilling down the southern slope.
    for (x, y) in [
        (556, 651),
        (557, 652),
        (557, 653),
        (558, 654),
        (558, 655),
        (559, 656),
        (559, 657),
    ] {
        b.set(t(x, y), Terrain::Lava);
    }
    // A trail from the coast road up to the rim.
    b.road(&[t(563, 627), t(561, 634), t(559, 640)], 2);
    // The cave mouth on the west flank.
    b.road(&[t(530, 628), t(536, 640), t(541, 646)], 2);
    b.set(t(542, 646), Terrain::DirtPath);
    b.set(t(543, 646), Terrain::DirtPath);
    b.label("Emberpeak", c, LabelKind::Area);
    b.label("Emberpeak Caves", t(543, 646), LabelKind::Dungeon);
    b.label("Ember Pits", t(558, 672), LabelKind::Dungeon);

    // Slag rocks at the eastern foot.
    quarry(b, t(577, 659), 10, 8);
    for (cx, cy, rx, ry) in [(586, 653, 2, 2), (568, 666, 2, 1), (587, 665, 1, 2)] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.mine(
        t(576, 659),
        &[(O::IronRock, 4), (O::CoalRock, 3), (O::CopperRock, 2)],
    );
}

// ---------------------------------------------------------------------- Palmreach

fn palmreach(b: &mut Builder) {
    // The jetty: a boardwalk and a pier out into the sea.
    planks(b, t(628, 671), t(641, 674));
    planks(b, t(642, 671), t(652, 673));
    b.street(&[t(596, 665), t(626, 665), t(630, 670)], 3);
    home(b, t(630, 677), t(636, 682), t(633, 677));
    b.item_spawn(t(634, 680), ItemId::SmallFishingNet, 1, 200);

    // Palmreach Supplies.
    b.house(t(598, 655), t(606, 662), t(602, 662));
    b.shop(
        "Palmreach Supplies",
        t(602, 658),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::SmallFishingNet, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 3),
            (ItemId::Hammer, 3),
            (ItemId::VialOfWater, 10),
            (ItemId::Baguette, 10),
        ],
    );

    // The Driftwood Tap.
    b.house(t(614, 655), t(624, 662), t(619, 662));
    b.object(t(622, 657), O::CookingRange);
    b.shop(
        "The Driftwood Tap",
        t(617, 658),
        &[
            (ItemId::Beer, 20),
            (ItemId::Kebab, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.item_spawn(t(620, 657), ItemId::Beer, 1, 100);

    // Cottages south of the street.
    home(b, t(598, 668), t(604, 674), t(601, 668));
    home(b, t(615, 668), t(621, 674), t(618, 668));
    home(b, t(622, 676), t(627, 681), t(624, 676));

    // The banana plantation: rows of trees inside a fence.
    b.street(&[t(596, 667), t(596, 677)], 2);
    b.fenced(t(584, 678), t(608, 700), t(596, 678), Some(Terrain::Grass));
    for x in (588..=605).step_by(3) {
        for y in (681..=697).step_by(2) {
            b.object(t(x, y), O::Tree);
        }
    }
    b.item_spawn(t(586, 680), ItemId::Spade, 1, 200);
    b.npc(NpcKind::Man, t(590, 690));
    b.npc(NpcKind::Woman, t(599, 694));
    b.label("Palmreach plantation", t(596, 689), LabelKind::Area);

    // Fishing off the south beach.
    shore_spots(b, t(626, 680), t(646, 702), 3, 5);

    b.npc(NpcKind::Man, t(610, 665));
    b.npc(NpcKind::Woman, t(625, 666));
    b.creatures(Cr::Seagull, t(645, 672), 2, 3);
    b.label("Palmreach", t(612, 665), LabelKind::Town);
    b.region("Palmreach jetty", t(646, 672));
}

// ---------------------------------------------------------------------- Vinewood

fn vinewood(b: &mut Builder) {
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

// ---------------------------------------------------------------------- Hidden Kraal

fn hidden_kraal(b: &mut Builder) {
    // The river runs from the volcano's skirts to the south coast, through the kraal.
    b.blob(t(539, 690), 4, 3, Terrain::Water, false);
    b.river(
        &[
            t(540, 692),
            t(546, 740),
            t(552, 780),
            t(558, 806),
            t(560, 830),
            t(563, 852),
            t(570, 875),
            t(576, 892),
        ],
        3,
    );
    b.ellipse_ground(t(557, 829), 24, 22, Terrain::Grass);
    b.town_wall(
        t(532, 806),
        t(582, 852),
        &[t(532, 829), t(582, 829), t(545, 852)],
    );
    // The main street crosses the river on a bridge.
    b.street(&[t(533, 829), t(581, 829)], 3);

    // Bank, west of the river.
    b.bank(t(535, 811), t(547, 820));
    b.fill_ground(t(540, 821), t(542, 827), Terrain::DirtPath);
    // Kraal Trading Post and a hut, east of the river.
    b.house(t(567, 812), t(575, 819), t(571, 819));
    b.shop(
        "Kraal Trading Post",
        t(571, 815),
        &[
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::BronzeAxe, 5),
            (ItemId::VialOfWater, 10),
            (ItemId::Baguette, 10),
            (ItemId::Spade, 3),
        ],
    );
    home(b, t(576, 811), t(580, 817), t(578, 817));
    b.item_spawn(t(578, 813), ItemId::Egg, 1, 100);

    // South of the street: herbalist, tackle hut, smithy and huts.
    b.house(t(536, 836), t(543, 842), t(539, 836));
    b.shop(
        "Kraal Herbalist",
        t(539, 839),
        &[
            (ItemId::Antipoison, 10),
            (ItemId::VialOfWater, 20),
            (ItemId::GrimySagewort, 5),
            (ItemId::SagewortSeed, 5),
            (ItemId::AttackPotion, 3),
        ],
    );
    b.house(t(546, 836), t(552, 842), t(549, 836));
    b.shop(
        "Riverside Tackle",
        t(549, 839),
        &[
            (ItemId::SmallFishingNet, 10),
            (ItemId::Feather, 300),
            (ItemId::RawShrimps, 10),
            (ItemId::Shrimps, 10),
        ],
    );
    b.house(t(536, 845), t(542, 850), t(539, 845));
    b.object(t(540, 848), O::CookingRange);
    b.item_spawn(t(537, 847), ItemId::Knife, 1, 150);
    b.hall(t(567, 836), t(575, 842), &[t(571, 836)]);
    b.object(t(569, 839), O::Anvil);
    b.object(t(573, 839), O::Furnace);
    b.item_spawn(t(571, 840), ItemId::Hammer, 1, 150);
    home(b, t(576, 836), t(580, 842), t(578, 836));
    home(b, t(567, 845), t(573, 850), t(570, 845));
    home(b, t(534, 822), t(538, 826), t(536, 826));

    // Fly fishing on the river banks.
    shore_spots(b, t(552, 832), t(568, 850), 4, 5);

    b.npc(NpcKind::Guard, t(535, 828));
    b.npc(NpcKind::Guard, t(579, 830));
    b.npc(NpcKind::Guard, t(545, 849));
    b.npc(NpcKind::Man, t(552, 829));
    b.npc(NpcKind::Woman, t(570, 826));
    b.npc(NpcKind::Man, t(577, 833));
    b.label("Hidden Kraal", t(557, 829), LabelKind::Town);

    // Rocks north-west of the kraal, with a track to the west-gate road.
    quarry(b, t(512, 830), 10, 7);
    for (cx, cy, rx, ry) in [(503, 825, 2, 2), (520, 836, 2, 1), (508, 837, 2, 1)] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.road(&[t(519, 830), t(530, 827)], 2);
    b.mine(
        t(512, 830),
        &[
            (O::IronRock, 3),
            (O::CoalRock, 4),
            (O::TinRock, 2),
            (O::CopperRock, 2),
        ],
    );
}

// ---------------------------------------------------------------------- the Kharazi jungle

fn kharazi(b: &mut Builder) {
    // A lost shrine deep in the trees.
    b.plaza(t(501, 864), t(509, 872));
    for p in [t(501, 864), t(509, 864), t(501, 872), t(509, 872)] {
        b.set(p, Terrain::Rock);
    }
    b.object(t(505, 868), O::Altar);
    b.item_spawn(t(503, 870), ItemId::Bones, 1, 100);
    b.road(&[t(545, 853), t(535, 860), t(520, 866), t(510, 868)], 2);
    b.label("Kharazi Jungle", t(500, 856), LabelKind::Area);
}

// ---------------------------------------------------------------------- roads

fn island_roads(b: &mut Builder) {
    // Palmreach west along the north coast to Brimharbour.
    b.road(
        &[
            t(596, 664),
            t(588, 650),
            t(576, 630),
            t(556, 626),
            t(530, 628),
            t(528, 618),
        ],
        2,
    );
    // Palmreach down to the Ember Pits.
    b.road(&[t(596, 666), t(580, 670), t(568, 672)], 2);
    // Brimharbour south to Vinewood.
    b.road(&[t(491, 650), t(494, 680), t(500, 710), t(504, 728)], 2);
    // Vinewood south past the fairy ring to the kraal's west gate.
    b.road(
        &[
            t(504, 751),
            t(508, 780),
            t(514, 795),
            t(522, 810),
            t(531, 829),
        ],
        2,
    );
    // Vinewood east through the jungle to the coast road.
    b.road(
        &[
            t(513, 743),
            t(521, 744),
            t(545, 735),
            t(575, 735),
            t(598, 728),
        ],
        2,
    );
    // Palmreach south along the east coast, past the glider, to the kraal's east gate.
    b.road(
        &[
            t(612, 666),
            t(612, 700),
            t(600, 720),
            t(590, 760),
            t(586, 800),
            t(588, 812),
            t(583, 829),
        ],
        2,
    );
}

// ---------------------------------------------------------------------- Monkey Atoll

fn monkey_atoll(b: &mut Builder) {
    // The glider landing on a spit north-west of the atoll.
    b.ellipse(t(444, 953), 6, 5, Terrain::DarkGrass);
    for y in 953..=980 {
        for x in 441..=447 {
            if b.get(t(x, y)) == Some(Terrain::Water) {
                b.set(t(x, y), Terrain::DarkGrass);
            }
        }
    }
    b.road(&[t(444, 956), t(446, 975), t(452, 992), t(462, 1004)], 2);

    // The monkey town: a wall round a temple, huts and two shops.
    b.ellipse_ground(t(481, 999), 22, 20, Terrain::Grass);
    b.town_wall(
        t(462, 982),
        t(500, 1016),
        &[t(462, 1004), t(481, 982), t(481, 1016)],
    );
    b.street(&[t(463, 1004), t(499, 1004)], 3);
    b.street(&[t(481, 1000), t(481, 1015)], 3);
    b.hall(t(472, 986), t(489, 999), &[t(481, 999)]);
    b.object(t(481, 990), O::Altar);
    b.item_spawn(t(477, 988), ItemId::AirRune, 5, 100);
    b.item_spawn(t(485, 988), ItemId::MindRune, 3, 100);
    home(b, t(464, 984), t(470, 990), t(467, 990));
    home(b, t(464, 993), t(470, 1000), t(467, 1000));
    home(b, t(492, 984), t(498, 990), t(495, 990));
    home(b, t(492, 993), t(498, 1000), t(495, 1000));
    b.house(t(464, 1007), t(472, 1014), t(468, 1007));
    b.shop(
        "Atoll Provisions",
        t(468, 1010),
        &[
            (ItemId::Baguette, 10),
            (ItemId::Kebab, 10),
            (ItemId::Beer, 10),
            (ItemId::Antipoison, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::Knife, 5),
        ],
    );
    b.house(t(490, 1007), t(498, 1014), t(494, 1007));
    b.shop(
        "Spellbark Hut",
        t(494, 1010),
        &[
            (ItemId::AirRune, 500),
            (ItemId::WaterRune, 500),
            (ItemId::EarthRune, 500),
            (ItemId::FireRune, 500),
            (ItemId::MindRune, 500),
            (ItemId::DeathRune, 50),
            (ItemId::BloodRune, 30),
        ],
    );
    home(b, t(474, 1008), t(478, 1013), t(476, 1008));
    b.house(t(484, 1008), t(488, 1013), t(486, 1008));
    b.object(t(486, 1011), O::CookingRange);

    b.npc(NpcKind::Guard, t(465, 1003));
    b.npc(NpcKind::Guard, t(480, 984));
    b.npc(NpcKind::Guard, t(482, 1014));
    b.npc(NpcKind::Guard, t(490, 1002));
    b.creatures(Cr::Monkey, t(481, 1004), 6, 10);
    b.label("Monkey Atoll", t(481, 999), LabelKind::Town);
    // Keep the atoll's south shore from taking a dungeon's name.
    b.region("Monkey Atoll", t(481, 1026));
}

// ---------------------------------------------------------------------- jungle and wildlife

fn jungle(b: &mut Builder) {
    let mixed = [O::Tree, O::Tree, O::OakTree];
    // The jungle isle, north to south; the Kharazi is the densest.
    jungle_trees(b, t(460, 596), t(646, 800), 24, &mixed);
    jungle_trees(b, t(460, 801), t(600, 895), 34, &[O::Tree, O::OakTree]);
    // The atoll.
    jungle_trees(b, t(434, 944), t(528, 1032), 22, &mixed);
}

fn wildlife(b: &mut Builder) {
    // Monkeys in the trees all over.
    for (c, n) in [
        (t(520, 690), 4),
        (t(590, 715), 4),
        (t(560, 770), 3),
        (t(475, 700), 3),
        (t(480, 860), 4),
    ] {
        b.creatures(Cr::Monkey, c, n, 8);
    }
    // Snakes in the undergrowth.
    for (c, n) in [
        (t(530, 770), 3),
        (t(580, 760), 3),
        (t(520, 880), 4),
        (t(475, 800), 3),
    ] {
        b.creatures(Cr::Snake, c, n, 9);
    }
    // Jogres in the Kharazi.
    b.creatures(Cr::Jogre, t(490, 850), 5, 9);
    b.creatures(Cr::Jogre, t(530, 878), 3, 6);
    // Spiders round the dungeon knoll and in the deep jungle.
    b.creatures(Cr::GiantSpider, t(486, 674), 2, 4);
    b.creatures(Cr::Spider, t(530, 705), 3, 6);
    // Crocodiles at the river mouth, scorpions on the volcano's hot rocks.
    b.creatures(Cr::Crocodile, t(568, 868), 3, 5);
    b.creatures(Cr::Scorpion, t(583, 660), 3, 3);
    // Monkeys and snakes on the atoll, outside the town.
    b.creatures(Cr::Monkey, t(454, 1012), 4, 4);
    b.creatures(Cr::Monkey, t(506, 982), 4, 4);
    b.creatures(Cr::Snake, t(490, 1020), 2, 3);
}

// ---------------------------------------------------------------------- dungeons

fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("karamja");
    b.cave_rock(t(x0, y0), t(x1, y1));
    brimharbour_dungeon(b);
    emberpeak_caves(b);
}

fn brimharbour_dungeon(b: &mut Builder) {
    let entry = t(585, 1250);
    let moss = t(622, 1256);
    let babies = t(600, 1292);
    let fire = t(652, 1302);
    let bronze = t(700, 1254);
    let iron = t(742, 1284);
    let steel = t(738, 1336);
    let red = t(684, 1352);
    let black = t(616, 1358);
    let hollow = t(586, 1386);
    let bats = t(700, 1306);
    for (c, rx, ry) in [
        (entry, 9, 6),
        (moss, 14, 9),
        (babies, 10, 8),
        (fire, 14, 10),
        (bronze, 12, 8),
        (iron, 12, 9),
        (steel, 12, 9),
        (red, 16, 10),
        (black, 13, 9),
        (hollow, 8, 6),
        (bats, 10, 8),
    ] {
        b.cave_room(c, rx, ry);
    }
    for path in [
        [entry, t(604, 1252), moss],
        [moss, t(662, 1250), bronze],
        [bronze, t(726, 1266), iron],
        [iron, t(746, 1310), steel],
        [steel, t(712, 1348), red],
        [red, t(650, 1360), black],
        [black, t(598, 1372), hollow],
        [entry, t(590, 1272), babies],
        [babies, t(626, 1298), fire],
        [moss, t(640, 1280), fire],
        [fire, t(668, 1328), red],
        [fire, t(676, 1300), bats],
        [bats, t(722, 1296), iron],
    ] {
        b.cave_tunnel(&path, 3);
    }
    super::desert::smooth_caves(b, t(561, 1232), t(765, 1398));
    b.link(
        "Karamja: Brimharbour dungeon",
        K::CaveEntrance,
        t(475, 660),
        t(475, 659),
        "Brimharbour dungeon",
        K::CaveExit,
        t(580, 1250),
        t(582, 1250),
        "Dungeon exit",
    );
    b.region("Brimharbour Dungeon", entry);
    b.item_spawn(t(588, 1252), ItemId::Antipoison, 1, 300);

    b.creatures(Cr::MossGiant, moss, 6, 9);
    b.item_spawn(t(626, 1258), ItemId::BigBones, 1, 100);
    b.creatures(Cr::BabyDragon, babies, 4, 6);
    b.creatures(Cr::FireGiant, fire, 6, 9);
    b.region("Giants' Gallery", fire);
    b.creatures(Cr::GiantBat, bats, 4, 7);
    b.creatures(Cr::BronzeDragon, bronze, 3, 7);
    b.creatures(Cr::IronDragon, iron, 3, 7);
    b.creatures(Cr::SteelDragon, steel, 3, 7);
    b.region("Metal Drakes' Halls", iron);
    b.creatures(Cr::RedDragon, red, 4, 10);
    b.item_spawn(t(690, 1356), ItemId::DragonBones, 1, 400);
    b.region("Red Wyrm Cavern", red);
    b.creatures(Cr::BlackDemon, black, 4, 8);
    b.creature(Cr::GreaterDemon, hollow);
    b.region("Demon's Hollow", hollow);
}

fn emberpeak_caves(b: &mut Builder) {
    let entry = t(790, 1245);
    let bones = t(818, 1262);
    let demons = t(795, 1287);
    let lair = t(818, 1316);
    let webs = t(786, 1318);
    for (c, rx, ry) in [
        (entry, 7, 5),
        (bones, 9, 7),
        (demons, 12, 8),
        (lair, 9, 7),
        (webs, 7, 5),
    ] {
        b.cave_room(c, rx, ry);
    }
    for path in [
        [entry, t(806, 1250), bones],
        [entry, t(792, 1266), demons],
        [bones, t(810, 1276), demons],
        [demons, t(808, 1302), lair],
        [demons, t(788, 1304), webs],
    ] {
        b.cave_tunnel(&path, 3);
    }
    super::desert::smooth_caves(b, t(766, 1232), t(838, 1398));
    // Lava seeping through the deepest chamber.
    for (x, y) in [
        (824, 1312),
        (825, 1312),
        (825, 1313),
        (812, 1321),
        (813, 1321),
        (824, 1320),
    ] {
        let p = t(x, y);
        if b.get(p) == Some(Terrain::CaveFloor) {
            b.set(p, Terrain::Lava);
        }
    }
    b.link(
        "Karamja: Emberpeak caves",
        K::CaveEntrance,
        t(543, 646),
        t(542, 646),
        "Emberpeak caves",
        K::CaveExit,
        t(788, 1245),
        t(790, 1245),
        "Cave exit",
    );
    b.region("Emberpeak Caves", entry);
    b.creatures(Cr::Skeleton, bones, 5, 7);
    b.item_spawn(t(820, 1264), ItemId::Bones, 1, 60);
    b.group(NpcKind::LesserDemon, demons, 5, 9);
    b.creatures(Cr::GiantSpider, webs, 3, 5);
    b.creature(Cr::GreaterDemon, lair);
    b.item_spawn(t(814, 1312), ItemId::FireRune, 10, 200);
    b.region("Molten Lair", lair);
}
