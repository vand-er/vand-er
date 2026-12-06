//! The fjord kingdom: Skjoldvik and its harbour, the frozen north with its snowy
//! villages and the Frostjaw peaks, the troll highlands with Grimtop and the troll
//! fortress, the ruins of Godspire Keep over the War of the Gods, the lighthouse, and
//! the islands out west (Dagannoth Isle, the Kingdom Isles, Frostwyrm Isle).
//!
//! Dungeons (all in the fremennik underground rectangle): the fjord slayer caves, the
//! War of the Gods and the Dagannoth caves.

use super::asgarnia::{cottage, counter, quarry, smooth_caves};
use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId, TilePos};
use crate::world::{ObjectKind, Terrain, TransportKind};
use crate::worldgen::{Builder, LabelKind, at, dungeon_area, hash, is_soft};

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    skjoldvik(b);
    beaches_and_roads(b);
    snowy_north(b);
    troll_highlands(b);
    godspire(b);
    lighthouse(b);
    dagannoth_isle(b);
    kingdom_isles(b);
    frostwyrm_isle(b);
    dungeons(b);
}

// ---------------------------------------------------------------------- helpers

/// A jetty: water becomes planking, land under it becomes boards.
fn pier(b: &mut Builder, a: TilePos, c: TilePos) {
    for y in a.y.min(c.y)..=a.y.max(c.y) {
        for x in a.x.min(c.x)..=a.x.max(c.x) {
            let p = t(x, y);
            match b.get(p) {
                Some(Terrain::Water) => b.set(p, Terrain::Bridge),
                Some(g) if is_soft(g) => b.set(p, Terrain::WoodFloor),
                _ => {}
            }
        }
    }
}

/// Blocking terrain along a straight polyline, leaving gaps around `gaps`.
fn wall_line(b: &mut Builder, pts: &[TilePos], kind: Terrain, gaps: &[TilePos]) {
    for seg in pts.windows(2) {
        let (a, c) = (seg[0], seg[1]);
        let steps = (c.x - a.x).abs().max((c.y - a.y).abs()).max(1);
        for s in 0..=steps {
            let p = t(a.x + (c.x - a.x) * s / steps, a.y + (c.y - a.y) * s / steps);
            if gaps
                .iter()
                .any(|g| (g.x - p.x).abs() <= 1 && (g.y - p.y).abs() <= 1)
            {
                continue;
            }
            b.block(p, kind);
        }
    }
}

/// A broken curtain wall: a ring with crumbled stretches and gates.
fn ruined_ring(b: &mut Builder, a: TilePos, c: TilePos, gates: &[TilePos]) {
    let gates = gates.to_vec();
    b.ring(a, c, Terrain::CastleWall, &|p| {
        gates
            .iter()
            .any(|g| (g.x - p.x).abs() <= 2 && (g.y - p.y).abs() <= 2)
            || hash(p.x / 3, p.y / 3) % 7 == 0
    });
}

/// A small timber hut around `c` (7 x 5) with a door on the given side and a stove.
fn hut(b: &mut Builder, c: TilePos, door: TilePos) {
    cottage(b, t(c.x - 3, c.y - 2), t(c.x + 3, c.y + 2), door);
}

/// A net fishing spot on the nearest open shore tile (land beside water) to `p`.
fn shore_spot(b: &mut Builder, p: TilePos) {
    for r in 0..6 {
        for dy in -r..=r {
            for dx in -r..=r {
                let s = t(p.x + dx, p.y + dy);
                if !b.walkable(s) || b.is_reserved(s) || b.get(s) == Some(Terrain::Bridge) {
                    continue;
                }
                let wet = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(ax, ay)| b.get(t(s.x + ax, s.y + ay)) == Some(Terrain::Water));
                let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter(|(ax, ay)| b.walkable(t(s.x + ax, s.y + ay)))
                    .count();
                if wet && open >= 2 {
                    b.object(s, ObjectKind::FishingSpotNet);
                    return;
                }
            }
        }
    }
}

/// Clear a tile to walkable ground if it is rock or snow-covered rock.
fn clear(b: &mut Builder, p: TilePos, g: Terrain) {
    if b.get(p)
        .is_some_and(|cur| is_soft(cur) || cur == Terrain::Rock)
        && !b.is_reserved(p)
    {
        b.set(p, g);
    }
}

// ---------------------------------------------------------------------- Skjoldvik

fn skjoldvik(b: &mut Builder) {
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

fn beaches_and_roads(b: &mut Builder) {
    // Rock crab beaches north and south of the town.
    b.blob(t(383, 212), 6, 9, Terrain::Sand, true);
    b.creatures(Cr::RockCrab, t(381, 212), 7, 6);
    b.blob(t(350, 292), 8, 5, Terrain::Sand, true);
    b.creatures(Cr::RockCrab, t(350, 292), 6, 6);
    b.label("Boulder crab beach", t(383, 214), LabelKind::Area);

    // North from Skjoldvik to Hrimstead and the Frostjaw peaks.
    b.road(
        &[
            t(400, 230),
            t(402, 214),
            t(418, 204),
            t(426, 197),
            t(426, 188),
        ],
        3,
    );
    // On past the longhall and up to the peaks.
    b.road(&[t(430, 181), t(438, 180), t(440, 168), t(456, 150)], 2);
    b.road(&[t(380, 228), t(380, 220)], 2);
    // East past the slayer caves into the troll highlands.
    b.road(
        &[
            t(434, 275),
            t(470, 280),
            t(500, 292),
            t(512, 300),
            t(540, 292),
            t(568, 282),
        ],
        3,
    );
    // South-west along the shore to the lighthouse.
    b.road(
        &[
            t(398, 300),
            t(372, 306),
            t(340, 312),
            t(305, 318),
            t(290, 316),
            t(281, 306),
            t(277, 300),
        ],
        3,
    );
}

// ---------------------------------------------------------------------- the frozen north

fn snowy_north(b: &mut Builder) {
    // Hrimstead, the snowy village north of the fjord town.
    let c = t(426, 184);
    b.plaza(t(c.x - 4, c.y - 3), t(c.x + 4, c.y + 3));
    b.object(t(c.x, c.y), ObjectKind::Fire);
    b.building(
        t(c.x - 8, c.y - 14),
        t(c.x + 8, c.y - 5),
        Terrain::HouseWall,
        Terrain::WoodFloor,
        &[t(c.x, c.y - 5)],
    );
    b.object(t(c.x + 6, c.y - 12), ObjectKind::CookingRange);
    b.item_spawn(t(c.x - 6, c.y - 12), ItemId::CookedMeat, 1, 150);
    b.shop(
        "Hrimstead Furs and Provisions",
        t(c.x, c.y - 10),
        &[
            (ItemId::LeatherBody, 3),
            (ItemId::LeatherBoots, 3),
            (ItemId::CookedMeat, 15),
            (ItemId::Tinderbox, 5),
            (ItemId::Logs, 30),
            (ItemId::BronzeAxe, 3),
        ],
    );
    for (hc, d) in [
        (t(c.x - 12, c.y + 1), t(c.x - 9, c.y + 1)),
        (t(c.x + 12, c.y + 1), t(c.x + 9, c.y + 1)),
        (t(c.x - 10, c.y + 9), t(c.x - 10, c.y + 7)),
        (t(c.x + 10, c.y + 9), t(c.x + 10, c.y + 7)),
    ] {
        hut(b, hc, d);
    }
    b.npc(NpcKind::Man, t(c.x - 2, c.y + 2));
    b.npc(NpcKind::Woman, t(c.x + 3, c.y - 1));
    b.npc(NpcKind::Man, t(c.x + 2, c.y - 8));
    b.fenced(
        t(c.x + 16, c.y - 6),
        t(c.x + 26, c.y + 2),
        t(c.x + 16, c.y - 2),
        None,
    );
    b.group(NpcKind::Sheep, t(c.x + 21, c.y - 2), 4, 3);
    b.forest(
        t(c.x - 20, c.y - 22),
        t(c.x + 20, c.y - 16),
        25,
        None,
        &[ObjectKind::Tree, ObjectKind::OakTree],
    );
    b.label("Hrimstead", c, LabelKind::Town);

    // Hunters' huts dotted about the snow.
    for (hc, d) in [
        (t(470, 200), t(470, 202)),
        (t(455, 213), t(455, 215)),
        (t(442, 204), t(442, 206)),
    ] {
        hut(b, hc, d);
        b.npc(NpcKind::Man, t(hc.x + 4, hc.y + 3));
    }

    // The Frostjaw peaks: icy crags with ice trolls and ice warriors in the passes.
    let f = t(462, 132);
    for (dx, dy, rx, ry) in [
        (-14, -8, 6, 5),
        (8, -14, 7, 5),
        (16, 6, 5, 7),
        (-4, 14, 6, 4),
        (-20, 10, 4, 5),
    ] {
        b.blob(t(f.x + dx, f.y + dy), rx, ry, Terrain::Rock, false);
    }
    b.road(&[t(456, 150), t(458, 138), t(456, 133)], 3);
    b.creatures(Cr::IceTroll, t(f.x + 2, f.y - 2), 5, 7);
    b.creatures(Cr::IceWarrior, t(f.x - 8, f.y + 4), 5, 6);
    b.creatures(Cr::IceGiant, t(f.x + 10, f.y - 4), 2, 4);
    quarry(
        b,
        t(f.x - 6, f.y - 3),
        6,
        4,
        &[(ObjectKind::IronRock, 4), (ObjectKind::CoalRock, 5)],
    );
    b.item_spawn(t(f.x, f.y + 6), ItemId::BigBones, 1, 200);
    b.label("Frostjaw peaks", f, LabelKind::Area);
}

// ---------------------------------------------------------------------- the troll highlands

fn troll_highlands(b: &mut Builder) {
    // The snow on the highlands thins out westwards instead of stopping on a line.
    for y in 248..=330 {
        for x in 528..=552 {
            let p = t(x, y);
            if b.get(p) == Some(Terrain::Snow)
                && !b.is_reserved(p)
                && (hash(x * 7, y * 5) % 25) as i32 >= x - 528
            {
                b.set(p, Terrain::Grass);
            }
        }
    }
    // The road from Thornhold climbs on north to Grimtop and the keep.
    b.road(&[t(568, 282), t(576, 266), t(584, 258)], 3);
    b.road(&[t(568, 282), t(548, 262), t(548, 248)], 3);

    // Trolls among the crags.
    b.creatures(Cr::Troll, t(560, 284), 6, 9);
    b.creatures(Cr::Troll, t(596, 290), 4, 7);
    b.creatures(Cr::Troll, t(530, 268), 3, 6);
    b.creatures(Cr::IceTroll, t(600, 260), 3, 6);
    b.item_spawn(t(556, 276), ItemId::Bones, 1, 100);
    b.item_spawn(t(590, 286), ItemId::BigBones, 1, 200);
    b.label("Troll highlands", t(562, 286), LabelKind::Area);

    // Grimtop: a ring of crags round a snowy summit, one path up from the south.
    let g = t(584, 244);
    b.ellipse(g, 10, 9, Terrain::Rock);
    b.ellipse(g, 5, 4, Terrain::Snow);
    for y in g.y..=g.y + 12 {
        for x in g.x - 1..=g.x + 1 {
            clear(b, t(x, y), Terrain::DirtPath);
        }
    }
    b.object(t(g.x, g.y - 1), ObjectKind::Fire);
    b.creatures(Cr::Troll, g, 2, 3);
    b.item_spawn(t(g.x + 2, g.y), ItemId::CookedMeat, 1, 150);
    b.label("Grimtop", g, LabelKind::Area);

    // The troll fortress: a crude stone stronghold with a courtyard.
    let (a, c) = (t(534, 226), t(562, 246));
    b.fill_ground(t(a.x + 1, a.y + 1), t(c.x - 1, c.y - 1), Terrain::DirtPath);
    for y in a.y + 1..c.y {
        for x in a.x + 1..c.x {
            clear(b, t(x, y), Terrain::DirtPath);
        }
    }
    b.ring(a, c, Terrain::CastleWall, &|p| {
        (p.x - 548).abs() <= 1 && p.y == 246
    });
    b.tower(a, 3, t(a.x + 2, a.y + 2));
    b.tower(t(c.x, a.y), 3, t(c.x - 2, a.y + 2));
    b.tower(t(a.x, c.y), 3, t(a.x + 2, c.y - 2));
    b.tower(t(c.x, c.y), 3, t(c.x - 2, c.y - 2));
    b.hall(t(541, 228), t(555, 236), &[t(548, 236)]);
    b.creatures(Cr::Troll, t(548, 241), 5, 4);
    b.creatures(Cr::IceTroll, t(548, 232), 3, 3);
    b.item_spawn(t(543, 230), ItemId::BigBones, 1, 150);
    b.item_spawn(t(553, 230), ItemId::Coins, 40, 300);
    b.label("Troll fortress", t(548, 238), LabelKind::Area);
}

// ---------------------------------------------------------------------- Godspire Keep

fn godspire(b: &mut Builder) {
    // The legacy throne keep sits at x 584..600, y 193..207 (door on its west side).
    // Around it: a broken curtain wall, crumbling towers and a paved approach.
    let (a, c) = (t(562, 182), t(612, 218));
    for y in a.y + 1..c.y {
        for x in a.x + 1..c.x {
            clear(b, t(x, y), Terrain::Snow);
        }
    }
    // The approach climbs past the troll fortress and Grimtop and comes in at the
    // south gate, across the courtyard to the paved square before the keep.
    b.road(
        &[
            t(572, 274),
            t(569, 262),
            t(569, 230),
            t(575, 223),
            t(587, 220),
            t(587, 210),
            t(583, 204),
        ],
        3,
    );
    b.plaza(t(566, 196), t(583, 204));
    ruined_ring(b, a, c, &[t(562, 200), t(587, 218)]);
    for p in [a, t(c.x, a.y), t(a.x, c.y), c] {
        b.tower(
            p,
            3,
            t(
                p.x + if p.x == a.x { 2 } else { -2 },
                p.y + if p.y == a.y { 2 } else { -2 },
            ),
        );
    }
    // Inner ruins: fallen walls in the courtyard.
    wall_line(
        b,
        &[t(568, 188), t(578, 188)],
        Terrain::CastleWall,
        &[t(573, 188)],
    );
    wall_line(
        b,
        &[t(568, 212), t(578, 212)],
        Terrain::CastleWall,
        &[t(574, 212)],
    );
    wall_line(
        b,
        &[t(604, 186), t(604, 214)],
        Terrain::CastleWall,
        &[t(604, 192), t(604, 206)],
    );
    // Flagstones inside Warlord Grukk's keep (the walls are the original keep's).
    for y in 196..=204 {
        for x in 590..=598 {
            if b.get(t(x, y)).is_some_and(is_soft) {
                b.set_raw(t(x, y), Terrain::StoneFloor);
            }
        }
    }
    b.creatures(Cr::IceWarrior, t(576, 210), 3, 4);
    b.creatures(Cr::Troll, t(606, 200), 2, 3);
    b.item_spawn(t(570, 192), ItemId::Bones, 1, 100);
    b.label("Godspire Keep", t(574, 200), LabelKind::Area);
}

// ---------------------------------------------------------------------- the coast and isles

fn lighthouse(b: &mut Builder) {
    let c = t(277, 295);
    b.blob(c, 6, 5, Terrain::DarkGrass, true);
    b.tower(c, 4, t(c.x, c.y + 4));
    b.npc(NpcKind::Man, t(c.x, c.y - 1));
    b.item_spawn(t(c.x + 1, c.y + 1), ItemId::Tinderbox, 1, 200);
    b.object(t(c.x - 2, c.y), ObjectKind::Fire);
    b.label("Lighthouse", c, LabelKind::Area);
}

fn dagannoth_isle(b: &mut Builder) {
    let c = t(296, 190);
    for (dx, dy, rx, ry) in [(-8, -8, 4, 3), (6, -10, 3, 3), (-10, 6, 3, 4), (4, 9, 4, 2)] {
        b.blob(t(c.x + dx, c.y + dy), rx, ry, Terrain::Rock, false);
    }
    // The cave mouth in a crag on the west side.
    b.blob(t(286, 188), 4, 4, Terrain::Rock, false);
    for x in 288..=294 {
        clear(b, t(x, 188), Terrain::DirtPath);
    }
    pier(b, t(312, 186), t(322, 187));
    b.road(&[t(312, 186), t(294, 188)], 2);
    b.creatures(Cr::RockCrab, t(304, 196), 4, 5);
    b.creatures(Cr::Dagannoth, t(296, 182), 2, 3);
    b.item_spawn(t(300, 194), ItemId::Bones, 1, 100);
    b.label("Deepfang Isle", t(298, 196), LabelKind::Area);
}

fn kingdom_isles(b: &mut Builder) {
    // The castle in the north of the main isle.
    // The frozen north's snow stops at the sea: the isles stay green.
    for y in 60..=130 {
        for x in 340..=372 {
            if b.get(t(x, y)) == Some(Terrain::Snow) {
                b.set(t(x, y), Terrain::Grass);
            }
        }
    }
    let (a, c) = (t(304, 72), t(332, 90));
    b.fill_ground(t(a.x + 1, a.y + 1), t(c.x - 1, c.y - 1), Terrain::Grass);
    b.town_wall(a, c, &[t(318, 90)]);
    b.hall(t(310, 74), t(326, 83), &[t(318, 83)]);
    b.npc(NpcKind::Guard, t(316, 86));
    b.npc(NpcKind::Guard, t(320, 86));
    b.npc(NpcKind::Man, t(318, 77));
    b.npc(NpcKind::Woman, t(320, 77));
    b.object(t(312, 76), ObjectKind::Altar);
    b.object(t(324, 81), ObjectKind::CookingRange);
    b.item_spawn(t(323, 81), ItemId::Knife, 1, 200);
    b.tower(t(a.x, a.y), 2, t(a.x + 1, a.y + 1));
    b.tower(t(c.x, a.y), 2, t(c.x - 1, a.y + 1));
    // The royal garden, fenced, beside the castle.
    b.fenced(t(334, 76), t(348, 90), t(341, 90), Some(Terrain::DarkGrass));
    for p in [t(337, 79), t(341, 79), t(345, 79)] {
        b.object(p, ObjectKind::FarmingHerbPatch);
    }
    for p in [t(337, 85), t(345, 85)] {
        b.object(p, ObjectKind::OakTree);
    }
    b.npc(NpcKind::Woman, t(341, 83));
    b.label("Royal garden", t(341, 83), LabelKind::Area);

    // The village south of the castle.
    b.street(&[t(318, 90), t(318, 112), t(337, 112)], 3);
    b.street(&[t(298, 102), t(332, 102)], 3);
    for (a, c, d) in [
        (t(300, 94), t(308, 100), t(304, 100)),
        (t(322, 94), t(330, 100), t(326, 100)),
        (t(300, 104), t(308, 110), t(304, 104)),
        (t(322, 104), t(330, 110), t(326, 104)),
    ] {
        cottage(b, a, c, d);
    }
    b.shop(
        "Isles Village Store",
        t(304, 97),
        &[
            (ItemId::SmallFishingNet, 5),
            (ItemId::BronzeAxe, 3),
            (ItemId::BronzePickaxe, 3),
            (ItemId::Tinderbox, 5),
            (ItemId::Shrimps, 10),
        ],
    );
    counter(b, t(304, 97), t(304, 100));
    b.npc(NpcKind::Man, t(312, 102));
    b.npc(NpcKind::Woman, t(326, 107));
    b.fenced(t(290, 86), t(300, 96), t(300, 91), Some(Terrain::Wheat));
    b.forest(
        t(286, 70),
        t(300, 84),
        30,
        None,
        &[ObjectKind::Tree, ObjectKind::OakTree, ObjectKind::Tree],
    );
    quarry(
        b,
        t(343, 99),
        4,
        3,
        &[(ObjectKind::CoalRock, 3), (ObjectKind::IronRock, 2)],
    );
    b.label("Kingdom Isles", t(318, 98), LabelKind::Town);

    // Harbour jetty and the beach with fishing and rock crabs.
    pier(b, t(336, 112), t(338, 124));
    b.blob(t(346, 110), 8, 5, Terrain::Sand, true);
    b.creatures(Cr::RockCrab, t(348, 108), 5, 5);
    for p in [t(352, 116), t(356, 112), t(358, 106), t(330, 118)] {
        shore_spot(b, p);
    }
}

fn frostwyrm_isle(b: &mut Builder) {
    // The ice arena: a ring of icy crags with one way in from the east.
    let c = t(98, 158);
    b.ellipse(c, 12, 10, Terrain::Rock);
    b.ellipse(c, 9, 7, Terrain::StoneFloor);
    for x in c.x + 8..=c.x + 14 {
        for y in c.y - 1..=c.y + 1 {
            clear(b, t(x, y), Terrain::Snow);
        }
    }
    b.creature(Cr::Frostwyrm, t(c.x - 2, c.y));
    b.label("Frostwyrm", t(c.x - 2, c.y), LabelKind::Boss);
    b.label("Frostwyrm Isle", t(112, 150), LabelKind::Area);
    b.creatures(Cr::IceWarrior, t(116, 166), 4, 5);
    b.creatures(Cr::IceWarrior, t(112, 146), 3, 4);
    b.item_spawn(t(118, 158), ItemId::Bones, 1, 120);
    // Fill the little cove at the shore, then run the jetty out from it.
    for y in 159..=162 {
        for x in 120..=129 {
            if b.get(t(x, y)) == Some(Terrain::Water) {
                b.set(t(x, y), Terrain::Snow);
            }
        }
    }
    pier(b, t(124, 160), t(137, 161));
}

// ---------------------------------------------------------------------- dungeons

fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("fremennik");
    b.cave_rock(t(x0, y0), t(x1, y1));

    // ------------------------------------------------ the fjord slayer caves
    // A rocky knoll by the highland road (atlas 2795, 3615) with the cave mouth.
    let mouth = at(2803, 3613);
    b.blob(t(mouth.x + 6, mouth.y + 3), 6, 4, Terrain::Rock, false);
    for x in mouth.x - 1..=mouth.x + 2 {
        clear(b, t(x, mouth.y), Terrain::DirtPath);
    }
    let entry = t(872, 1074);
    b.cave_room(entry, 6, 4);
    let crawl = t(902, 1092);
    b.cave_room(crawl, 11, 7);
    let banshee = t(866, 1118);
    b.cave_room(banshee, 11, 8);
    let blood = t(906, 1148);
    b.cave_room(blood, 13, 9);
    let garg = t(878, 1194);
    b.cave_room(garg, 16, 11);
    b.cave_tunnel(&[entry, t(890, 1080), crawl], 3);
    b.cave_tunnel(&[crawl, t(885, 1105), banshee], 3);
    b.cave_tunnel(&[banshee, t(880, 1135), blood], 3);
    b.cave_tunnel(&[blood, t(898, 1172), garg], 3);
    b.creatures(Cr::Turoth, crawl, 8, 8);
    b.creatures(Cr::Banshee, banshee, 8, 8);
    b.creatures(Cr::Bloodveld, blood, 7, 9);
    b.creatures(Cr::Gargoyle, garg, 7, 11);
    b.item_spawn(t(entry.x + 3, entry.y + 2), ItemId::Tinderbox, 1, 300);
    b.item_spawn(t(blood.x - 6, blood.y + 3), ItemId::Bones, 1, 100);
    b.item_spawn(t(garg.x + 8, garg.y - 2), ItemId::DeathRune, 3, 400);
    b.link(
        "Fremennik: fjord slayer caves",
        TransportKind::CaveEntrance,
        mouth,
        t(mouth.x - 1, mouth.y),
        "Fjord cave entrance",
        TransportKind::CaveExit,
        t(entry.x - 2, entry.y),
        t(entry.x, entry.y),
        "Fjord cave exit",
    );
    b.region("Fjord slayer caves", entry);

    // ------------------------------------------------ the War of the Gods
    let top = t(996, 1070);
    b.cave_room(top, 5, 3);
    let hall = t(996, 1132);
    b.cave_room(hall, 22, 11);
    b.cave_tunnel(&[top, t(990, 1090), t(1000, 1108), hall], 3);
    // Pillars down the great hall.
    for dx in [-14, -7, 7, 14] {
        for dy in [-5, 5] {
            b.set(t(hall.x + dx, hall.y + dy), Terrain::CaveWall);
        }
    }
    let sky = t(956, 1132);
    let seraph = t(1036, 1132);
    let ash = t(996, 1190);
    b.cave_room(sky, 10, 10);
    b.cave_room(seraph, 10, 10);
    b.cave_room(ash, 15, 12);
    b.cave_tunnel(&[t(hall.x - 20, hall.y), sky], 3);
    b.cave_tunnel(&[t(hall.x + 20, hall.y), seraph], 3);
    b.cave_tunnel(&[t(hall.x, hall.y + 10), t(hall.x + 4, 1160), ash], 3);
    // Followers of each general camp by their door in the great hall.
    b.creatures(Cr::Gargoyle, t(hall.x - 15, hall.y), 2, 3);
    b.creatures(Cr::Paladin, t(hall.x + 15, hall.y), 2, 3);
    b.creatures(Cr::GreaterDemon, t(hall.x, hall.y + 7), 2, 3);
    b.object(t(hall.x, hall.y - 8), ObjectKind::Altar);
    // The generals.
    b.creature(Cr::Skywarden, sky);
    b.creatures(Cr::Gargoyle, sky, 3, 6);
    b.label("Skywarden Aeryth", sky, LabelKind::Boss);
    b.creature(Cr::SeraphCommander, seraph);
    b.creatures(Cr::Paladin, seraph, 3, 6);
    b.label("Seraph Commander", seraph, LabelKind::Boss);
    b.creature(Cr::AshGeneral, ash);
    b.creatures(Cr::GreaterDemon, ash, 2, 8);
    b.creatures(Cr::Hellhound, ash, 2, 8);
    b.label("The Ash General", ash, LabelKind::Boss);
    b.item_spawn(t(top.x + 3, top.y), ItemId::BloodRune, 2, 400);
    b.link(
        "Fremennik: War of the Gods",
        TransportKind::CaveEntrance,
        t(572, 192),
        t(572, 193),
        "Godspire crevasse",
        TransportKind::LadderUp,
        t(top.x, top.y - 2),
        top,
        "Rope to Godspire Keep",
    );
    b.region("War of the Gods", hall);
    b.label("War of the Gods", t(572, 194), LabelKind::Dungeon);

    // ------------------------------------------------ the Dagannoth caves
    let d0 = t(1076, 1072);
    b.cave_room(d0, 6, 4);
    let d1 = t(1100, 1094);
    b.cave_room(d1, 9, 7);
    let d2 = t(1068, 1118);
    b.cave_room(d2, 10, 7);
    let d3 = t(1100, 1144);
    b.cave_room(d3, 9, 8);
    let lair = t(1084, 1196);
    b.cave_room(lair, 17, 13);
    b.cave_tunnel(&[d0, d1], 3);
    b.cave_tunnel(&[d1, t(1085, 1104), d2], 3);
    b.cave_tunnel(&[d2, t(1082, 1134), d3], 3);
    b.cave_tunnel(&[d3, t(1098, 1168), t(1084, 1180), lair], 3);
    // Tide pools.
    b.ellipse(t(d2.x - 5, d2.y + 2), 2, 2, Terrain::Water);
    b.ellipse(t(lair.x + 10, lair.y + 6), 3, 2, Terrain::Water);
    b.ellipse(t(lair.x - 11, lair.y - 5), 2, 2, Terrain::Water);
    b.creatures(Cr::Dagannoth, d1, 4, 6);
    b.creatures(Cr::Dagannoth, d2, 5, 7);
    b.creatures(Cr::Dagannoth, d3, 5, 6);
    b.creatures(Cr::Dagannoth, t(lair.x, lair.y - 8), 4, 6);
    b.creature(Cr::Tidewrath, t(lair.x, lair.y + 3));
    b.label("Tidewrath", t(lair.x, lair.y + 3), LabelKind::Boss);
    b.item_spawn(t(d1.x + 4, d1.y), ItemId::Bones, 1, 100);
    b.item_spawn(t(d3.x - 3, d3.y + 2), ItemId::RawShrimps, 1, 150);
    b.link(
        "Fremennik: Deepfang caves",
        TransportKind::CaveEntrance,
        t(289, 188),
        t(290, 188),
        "Deepfang cave",
        TransportKind::CaveExit,
        t(d0.x - 2, d0.y),
        d0,
        "Deepfang cave exit",
    );
    b.region("Deepfang caves", d2);
    b.label("Deepfang caves", t(290, 186), LabelKind::Dungeon);
    b.label("Fjord slayer caves", mouth, LabelKind::Dungeon);
    smooth_caves(b, x0, y0, x1, y1);
}
