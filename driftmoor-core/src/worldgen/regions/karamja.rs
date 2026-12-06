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

mod brimharbour;
mod hidden_kraal;
mod palmreach;
mod vinewood;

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
    brimharbour::build(b);
    emberpeak(b);
    palmreach::build(b);
    vinewood::build(b);
    hidden_kraal::build(b);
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
