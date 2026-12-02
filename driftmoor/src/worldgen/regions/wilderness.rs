//! The Blightlands: the lawless wilds north of the ditch (PvP, levels 1-56).
//!
//! Everything here is laid out in tile coordinates (the Blightlands span tiles
//! x 628..985, y 4..375; the ditch is row 376). The wilderness level at row `y` is
//! about `(376 - y) * 56 / 359 + 1`, so each place sits at a level that suits its
//! monsters: dark warriors and chaos druids just past the ditch, then the undead,
//! bandits and giants, then dragons and demons, and the worst of it in the far north.
//!
//! Three original sites are kept as they were (and are reserved): the Vyrnax lair
//! (x 670..692, y 98..118), the Demons (x 895..917, y 77..91) and the Pker fields
//! (x 766..818, y 350..362). The obelisk spots of `transport.rs` are left open.

use crate::combat::NpcKind;
use crate::creatures::Cr;
use crate::types::{ItemId, TilePos};
use crate::world::{ObjectKind, Terrain, TransportKind};
use crate::worldgen::{Builder, LabelKind, dungeon_area, hash};

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

pub fn build(b: &mut Builder) {
    ashwatch_refuge(b);
    duskguard_fort(b);
    temple_of_ruin(b);
    gravefield(b);
    brigands_hollow(b);
    barrow_and_giants(b);
    dragon_fields(b);
    bonewatch_and_dwarves(b);
    silkmother_nest(b);
    bone_lord_keep(b);
    cinder_isle(b);
    cinder_maze(b);
    ursok_cave(b);
    demonic_ruins(b);
    rimefrost_plateau(b);
    agility_course(b);
    spellward_bastion(b);
    blightforge_yard(b);
    scorpion_pit(b);
    rogues_keep(b);
    riftspawn_arena(b);
    obelisk_circles(b);
    tracks(b);
    dungeons(b);
}

// ---------------------------------------------------------------- helpers

/// A ring of broken walls: every few tiles a gap, so ruins never trap anyone.
fn ruin_ring(b: &mut Builder, a: TilePos, c: TilePos, wall: Terrain, seed: i32) {
    b.ring(a, c, wall, &|p| {
        hash(p.x * 3 + seed, p.y * 5 - seed) % 4 == 0
    });
}

/// Knock holes in a building's walls (every few tiles), leaving a ruin.
fn breach(b: &mut Builder, a: TilePos, c: TilePos, floor: Terrain, seed: i32) {
    let mut edge = Vec::new();
    for x in a.x..=c.x {
        edge.push(t(x, a.y));
        edge.push(t(x, c.y));
    }
    for y in a.y..=c.y {
        edge.push(t(a.x, y));
        edge.push(t(c.x, y));
    }
    for p in edge {
        if hash(p.x * 3 + seed, p.y * 5 - seed) % 4 == 0 {
            b.set(p, floor);
        }
    }
}

/// A rocky hollow: a ring of rock around open ground, entered from the south.
fn rock_hollow(b: &mut Builder, c: TilePos, rx: i32, ry: i32, floor: Terrain) {
    b.ellipse(c, rx, ry, Terrain::Rock);
    b.ellipse(c, rx - 3, ry - 3, floor);
    for y in c.y + ry - 4..=c.y + ry + 1 {
        for x in c.x - 1..=c.x + 1 {
            b.set(t(x, y), floor);
        }
    }
}

/// A cave mouth: a rocky knoll with the entrance on its south face.
fn cave_mouth(b: &mut Builder, entrance: TilePos) {
    b.ellipse(t(entrance.x, entrance.y - 4), 5, 3, Terrain::Rock);
    for y in entrance.y..=entrance.y + 2 {
        for x in entrance.x - 1..=entrance.x + 1 {
            b.set(t(x, y), Terrain::DirtPath);
        }
    }
}

/// Rows of headstones (single rock tiles with walkable gaps between them).
fn headstones(b: &mut Builder, a: TilePos, c: TilePos) {
    for y in (a.y..=c.y).step_by(3) {
        for x in (a.x..=c.x).step_by(3) {
            if hash(x, y * 7) % 5 != 0 {
                b.block(t(x, y), Terrain::Rock);
            }
        }
    }
}

// ---------------------------------------------------------------- low levels (1-20)

/// Ashwatch Refuge: the walled enclave with a bank and a pool, atlas (3150, 3635).
fn ashwatch_refuge(b: &mut Builder) {
    let (a, c) = (t(758, 266), t(790, 292));
    b.fill_ground(a, c, Terrain::Grass);
    b.town_wall(a, c, &[t(774, 292), t(758, 279), t(790, 279), t(774, 266)]);
    b.street(&[t(759, 279), t(789, 279)], 3);
    b.street(&[t(774, 267), t(774, 291)], 3);
    // The bank, north-west, opening onto the cross street.
    b.bank(t(760, 268), t(771, 275));
    b.plaza(t(761, 276), t(771, 277));
    // The pool of refreshment, north-east.
    b.plaza(t(777, 268), t(789, 276));
    b.ellipse(t(783, 272), 4, 2, Terrain::Water);
    // Provisions shop, south-west.
    b.house(t(760, 283), t(771, 290), t(765, 283));
    b.shop(
        "Ashwatch Provisions",
        t(765, 287),
        &[
            (ItemId::Shrimps, 20),
            (ItemId::CookedMeat, 15),
            (ItemId::Kebab, 10),
            (ItemId::Antipoison, 5),
            (ItemId::AttackPotion, 3),
            (ItemId::VialOfWater, 10),
            (ItemId::Tinderbox, 3),
        ],
    );
    // The watch house: a mess hall with a range, south-east.
    b.hall(t(777, 283), t(789, 290), &[t(783, 283)]);
    b.object(t(787, 285), ObjectKind::CookingRange);
    b.npc(NpcKind::Cook, t(786, 287));
    b.item_spawn(t(779, 285), ItemId::Knife, 1, 100);
    for p in [
        t(772, 289),
        t(776, 289),
        t(760, 278),
        t(788, 281),
        t(776, 268),
    ] {
        b.npc(NpcKind::Guard, p);
    }
    b.group(NpcKind::Man, t(774, 279), 3, 6);
    b.group(NpcKind::Woman, t(774, 279), 2, 6);
    b.label("Ashwatch Refuge", t(774, 279), LabelKind::Town);
}

/// Duskguard Fort: the dark warriors' stronghold west of the refuge.
fn duskguard_fort(b: &mut Builder) {
    let (a, c) = (t(684, 276), t(710, 300));
    b.town_wall(a, c, &[t(697, 300), t(710, 288), t(697, 276)]);
    for (corner, door) in [
        (t(686, 278), t(688, 280)),
        (t(708, 278), t(706, 280)),
        (t(686, 298), t(688, 296)),
        (t(708, 298), t(706, 296)),
    ] {
        b.tower(corner, 3, door);
    }
    // The keep in the courtyard.
    b.hall(t(691, 282), t(703, 292), &[t(697, 292)]);
    b.building(
        t(691, 282),
        t(697, 287),
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(694, 287)],
    );
    // The yard is trodden earth; laid after the towers and keep, whose walls
    // would not stand on a path.
    b.fill_ground(t(685, 277), t(709, 299), Terrain::DirtPath);
    b.item_spawn(t(694, 284), ItemId::BronzeFullHelm, 1, 150);
    b.creatures(Cr::DarkWarrior, t(697, 288), 4, 5);
    b.creatures(Cr::DarkWarrior, t(697, 296), 5, 9);
    b.label("Duskguard Fort", t(697, 288), LabelKind::Area);
}

/// The Temple of Ruin: a dark altar tended by chaos druids.
fn temple_of_ruin(b: &mut Builder) {
    b.ellipse_ground(t(860, 286), 16, 12, Terrain::DarkGrass);
    b.hall(t(850, 276), t(870, 292), &[t(860, 292)]);
    b.object(t(860, 279), ObjectKind::Altar);
    for p in [t(854, 282), t(866, 282), t(854, 287), t(866, 287)] {
        b.block(p, Terrain::Rock);
    }
    b.item_spawn(t(858, 280), ItemId::Beer, 1, 120);
    b.item_spawn(t(862, 280), ItemId::Bones, 1, 60);
    b.creatures(Cr::ChaosDruid, t(860, 285), 3, 4);
    b.creatures(Cr::ChaosDruid, t(860, 296), 5, 9);
    b.label("Temple of Ruin", t(860, 284), LabelKind::Area);
}

/// The Gravefield: an old burial ground of zombies, skeletons and ghosts.
fn gravefield(b: &mut Builder) {
    let (a, c) = (t(792, 238), t(818, 262));
    b.fenced(a, c, t(805, 262), Some(Terrain::DarkGrass));
    headstones(b, t(795, 251), t(816, 259));
    headstones(b, t(795, 241), t(803, 248));
    // A crumbling chapel in the north-east corner.
    b.hall(t(806, 240), t(816, 248), &[t(811, 248)]);
    breach(b, t(806, 240), t(816, 248), Terrain::StoneFloor, 11);
    b.item_spawn(t(800, 254), ItemId::Bones, 1, 40);
    b.item_spawn(t(810, 256), ItemId::Bones, 1, 40);
    b.item_spawn(t(811, 244), ItemId::Bones, 2, 60);
    b.creatures(Cr::Zombie, t(805, 254), 5, 9);
    b.creatures(Cr::Skeleton, t(800, 245), 4, 5);
    b.creatures(Cr::Ghost, t(811, 244), 4, 4);
    b.label("the Gravefield", t(805, 250), LabelKind::Area);
}

/// A sunken barrow just past the ditch, and the hill giants' hollow in the east.
fn barrow_and_giants(b: &mut Builder) {
    ruin_ring(b, t(872, 328), t(890, 340), Terrain::CastleWall, 3);
    b.creatures(Cr::Zombie, t(881, 334), 4, 6);
    b.label("Sunken Barrow", t(881, 334), LabelKind::Area);

    for (cx, cy, rx, ry) in [
        (896, 256, 4, 3),
        (914, 258, 5, 3),
        (906, 274, 4, 2),
        (918, 270, 3, 3),
    ] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.creatures(Cr::HillGiant, t(905, 265), 8, 9);
    b.item_spawn(t(904, 264), ItemId::BigBones, 1, 80);
    b.label("Giants' Hollow", t(905, 265), LabelKind::Area);
}

/// Brigand's Hollow: the bandits' palisaded camp and their overpriced store.
fn brigands_hollow(b: &mut Builder) {
    let (a, c) = (t(684, 226), t(720, 254));
    let gates = [t(702, 254), t(720, 240), t(684, 240), t(702, 226)];
    b.ring(a, c, Terrain::Fence, &|p| {
        gates
            .iter()
            .any(|g| (g.x - p.x).abs() <= 1 && (g.y - p.y).abs() <= 1)
    });
    // Huts and the store.
    b.house(t(686, 228), t(696, 236), t(691, 236));
    b.house(t(706, 228), t(718, 236), t(712, 236));
    b.house(t(686, 244), t(696, 252), t(691, 244));
    b.house(t(708, 246), t(718, 252), t(713, 246));
    b.fill_ground(t(685, 227), t(719, 253), Terrain::DirtPath);
    b.shop(
        "Brigand's Bargains (no haggling)",
        t(712, 232),
        &[
            (ItemId::Tinderbox, 1),
            (ItemId::Knife, 1),
            (ItemId::BronzeAxe, 1),
            (ItemId::BronzePickaxe, 1),
            (ItemId::Spade, 1),
            (ItemId::Hammer, 1),
            (ItemId::VialOfWater, 2),
            (ItemId::Shrimps, 4),
            (ItemId::Beer, 6),
        ],
    );
    b.item_spawn(t(689, 231), ItemId::Knife, 1, 100);
    b.item_spawn(t(693, 249), ItemId::Coins, 15, 150);
    b.creatures(Cr::Bandit, t(702, 240), 8, 10);
    b.creatures(Cr::Bandit, t(691, 248), 2, 2);
    b.label("Brigand's Hollow", t(702, 240), LabelKind::Town);
}

// ---------------------------------------------------------------- mid levels (20-40)

/// Green dragons: the western fields under the peaks and the eastern fields.
fn dragon_fields(b: &mut Builder) {
    for (c, name) in [
        (t(654, 238), "Wyrmfield West"),
        (t(958, 246), "Wyrmfield East"),
    ] {
        b.ellipse_ground(c, 16, 12, Terrain::DarkGrass);
        b.blob(t(c.x - 6, c.y - 6), 3, 2, Terrain::Rock, false);
        b.blob(t(c.x + 7, c.y + 4), 2, 3, Terrain::Rock, false);
        b.creatures(Cr::GreenDragon, c, 5, 10);
        b.creatures(Cr::BabyDragon, c, 2, 8);
        b.label(name, c, LabelKind::Area);
    }
}

/// Bonewatch ruins (skeletons) and Cinderhammer Camp (chaos dwarves).
fn bonewatch_and_dwarves(b: &mut Builder) {
    ruin_ring(b, t(730, 192), t(750, 208), Terrain::CastleWall, 5);
    ruin_ring(b, t(735, 196), t(745, 204), Terrain::CastleWall, 9);
    b.item_spawn(t(740, 200), ItemId::Bones, 1, 50);
    b.creatures(Cr::Skeleton, t(740, 200), 7, 9);
    b.label("Bonewatch Ruins", t(740, 200), LabelKind::Area);

    b.fenced(
        t(782, 176),
        t(802, 192),
        t(792, 192),
        None,
    );
    b.house(t(784, 178), t(792, 184), t(788, 184));
    b.fill_ground(t(783, 177), t(801, 191), Terrain::DirtPath);
    b.object(t(796, 180), ObjectKind::Furnace);
    b.object(t(798, 184), ObjectKind::Anvil);
    b.item_spawn(t(786, 181), ItemId::Hammer, 1, 120);
    b.item_spawn(t(797, 187), ItemId::Coal, 1, 60);
    b.creatures(Cr::ChaosDwarf, t(792, 186), 6, 7);
    b.label("Cinderhammer Camp", t(792, 184), LabelKind::Area);
}

/// The Silkmother's nest: a webbed hollow in the east.
fn silkmother_nest(b: &mut Builder) {
    let c = t(928, 200);
    rock_hollow(b, c, 15, 12, Terrain::DarkGrass);
    for p in [t(921, 196), t(935, 195), t(924, 204), t(933, 205)] {
        b.object(p, ObjectKind::Tree);
    }
    b.creature(Cr::Silkmother, t(928, 198));
    b.creatures(Cr::GiantSpider, c, 6, 7);
    b.label("Silkmother's Nest", t(928, 206), LabelKind::Area);
    b.label("Silkmother", t(928, 198), LabelKind::Boss);
}

/// Varkath's Keep: the ruined castle of the Bone Lord.
fn bone_lord_keep(b: &mut Builder) {
    let (a, c) = (t(842, 156), t(870, 180));
    b.hall(a, c, &[t(856, 180)]);
    breach(b, a, c, Terrain::DirtPath, 21);
    // The throne hall.
    b.hall(t(848, 160), t(864, 172), &[t(856, 172)]);
    for p in [t(851, 163), t(861, 163), t(851, 169), t(861, 169)] {
        b.block(p, Terrain::Rock);
    }
    b.creature(Cr::BoneLord, t(856, 165));
    b.creatures(Cr::Skeleton, t(856, 176), 6, 10);
    b.item_spawn(t(845, 177), ItemId::Bones, 1, 50);
    b.label("Varkath's Keep", t(856, 176), LabelKind::Area);
    b.label("Bone Lord Varkath", t(856, 165), LabelKind::Boss);
}

/// Cinder Isle: lava dragons on an island ringed with lava.
fn cinder_isle(b: &mut Builder) {
    let c = t(832, 128);
    b.ellipse(c, 18, 13, Terrain::Lava);
    b.ellipse(c, 10, 7, Terrain::BlightAsh);
    b.blob(t(829, 126), 2, 2, Terrain::Rock, false);
    b.creatures(Cr::LavaDragon, c, 5, 7);
    b.label("Cinder Isle", c, LabelKind::Area);
}

// ---------------------------------------------------------------- high levels (40-56)

/// The Cinder Maze: walls of rock and lava east of the Vyrnax lair.
fn cinder_maze(b: &mut Builder) {
    const OX: i32 = 696;
    const OY: i32 = 82;
    const NX: i32 = 12;
    const NY: i32 = 8;
    const P: i32 = 6;
    let idx = |i: i32, j: i32| (j * NX + i) as usize;
    let mut east = vec![false; (NX * NY) as usize];
    let mut south = vec![false; (NX * NY) as usize];
    let mut seen = vec![false; (NX * NY) as usize];
    let mut stack = vec![(0, 4)];
    seen[idx(0, 4)] = true;
    let mut step = 0;
    while let Some(&(i, j)) = stack.last() {
        let opts: Vec<(i32, i32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .map(|(di, dj)| (i + di, j + dj))
            .filter(|&(ni, nj)| ni >= 0 && nj >= 0 && ni < NX && nj < NY && !seen[idx(ni, nj)])
            .collect();
        if opts.is_empty() {
            stack.pop();
            continue;
        }
        step += 1;
        let (ni, nj) = opts[hash(i * 31 + step, j * 17 + 7) as usize % opts.len()];
        match (ni - i, nj - j) {
            (1, _) => east[idx(i, j)] = true,
            (-1, _) => east[idx(ni, nj)] = true,
            (_, 1) => south[idx(i, j)] = true,
            _ => south[idx(ni, nj)] = true,
        }
        seen[idx(ni, nj)] = true;
        stack.push((ni, nj));
    }
    // A few extra openings so the maze has loops.
    for j in 0..NY {
        for i in 0..NX {
            if i + 1 < NX && hash(i * 7 + 101, j * 13) % 7 == 0 {
                east[idx(i, j)] = true;
            }
            if j + 1 < NY && hash(i * 11, j * 5 + 303) % 7 == 0 {
                south[idx(i, j)] = true;
            }
        }
    }
    let (w, h) = (NX * P + 2, NY * P + 2);
    for ly in 0..h {
        for lx in 0..w {
            let (wx, wy) = (lx % P < 2, ly % P < 2);
            let (ci, cj) = (lx / P, ly / P);
            let open = match (wx, wy) {
                (false, false) => true,
                (true, true) => false,
                // Upright wall between cell ci-1 and ci.
                (true, false) => {
                    (ci > 0 && ci < NX && east[idx(ci - 1, cj)])
                        || (ci == 0 && cj == 4)
                        || (ci == NX && cj == 2)
                }
                // Level wall between cell cj-1 and cj.
                (false, true) => {
                    (cj > 0 && cj < NY && south[idx(ci, cj - 1)])
                        || (cj == NY && ci == 5)
                        || (cj == 0 && ci == 8)
                }
            };
            let p = t(OX + lx, OY + ly);
            let wall = if open {
                Terrain::BlightAsh
            } else if (wx && wy) || ci == 0 || cj == 0 || ci == NX || cj == NY {
                Terrain::Rock
            } else if hash(ci * 5 + wx as i32, cj * 9 + wy as i32) % 2 == 0 {
                Terrain::Lava
            } else {
                Terrain::Rock
            };
            b.set(p, wall);
        }
    }
    // The lair's rock ring, opening only into the maze.
    b.ring(t(668, 96), t(694, 120), Terrain::Rock, &|p| {
        p.x == 694 && (107..=112).contains(&p.y)
    });
    b.creatures(Cr::BlackDemon, t(745, 106), 5, 24);
    b.creatures(Cr::Skeleton, t(715, 100), 6, 16);
    b.creatures(Cr::Skeleton, t(750, 120), 3, 10);
    b.item_spawn(t(765, 85), ItemId::FireRune, 10, 100);
    b.item_spawn(t(700, 86), ItemId::DeathRune, 2, 200);
    b.label("the Cinder Maze", t(732, 106), LabelKind::Area);
}

/// Ursok's den: the great bear's cave in the north-east.
fn ursok_cave(b: &mut Builder) {
    let c = t(936, 126);
    rock_hollow(b, c, 14, 11, Terrain::CaveFloor);
    b.blob(t(931, 122), 2, 1, Terrain::Rock, false);
    b.creature(Cr::UrsokTheAncient, t(936, 122));
    b.creatures(Cr::Bear, c, 4, 6);
    b.item_spawn(t(940, 129), ItemId::BigBones, 1, 80);
    b.label("Ursok's Den", t(936, 134), LabelKind::Area);
    b.label("Ursok the Ancient", t(936, 122), LabelKind::Boss);
}

/// The demonic ruins around the old Demons site: greater demons among broken walls.
fn demonic_ruins(b: &mut Builder) {
    ruin_ring(b, t(888, 70), t(926, 98), Terrain::CastleWall, 17);
    ruin_ring(b, t(891, 73), t(921, 95), Terrain::CastleWall, 29);
    for p in [t(889, 100), t(924, 102), t(886, 84), t(928, 92)] {
        b.block(p, Terrain::Rock);
    }
    b.creatures(Cr::GreaterDemon, t(906, 96), 3, 4);
    b.creatures(Cr::GreaterDemon, t(892, 84), 2, 3);
    b.creatures(Cr::GreaterDemon, t(922, 84), 2, 3);
    b.label("the Demonic Ruins", t(906, 96), LabelKind::Area);
}

/// The Rimefrost Plateau: ice giants in the cold north-west.
fn rimefrost_plateau(b: &mut Builder) {
    b.ellipse_ground(t(645, 74), 18, 20, Terrain::Snow);
    for (cx, cy, rx, ry) in [(640, 62, 3, 2), (652, 80, 3, 3), (636, 84, 2, 2)] {
        b.blob(t(cx, cy), rx, ry, Terrain::Rock, false);
    }
    b.creatures(Cr::IceGiant, t(645, 74), 7, 12);
    b.label("Rimefrost Plateau", t(645, 74), LabelKind::Area);
}

/// The Blightlands agility course: log balances over channels of lava.
fn agility_course(b: &mut Builder) {
    let (a, c) = (t(664, 22), t(700, 50));
    b.fill_ground(t(665, 23), t(699, 49), Terrain::DirtPath);
    b.town_wall(a, c, &[t(682, 50)]);
    for (y, logs) in [(44, [670, 690]), (38, [676, 694]), (32, [668, 686])] {
        for x in 665..=699 {
            b.set(t(x, y), Terrain::Lava);
        }
        for lx in logs {
            b.set(t(lx, y), Terrain::DirtPath);
            b.object(t(lx, y), ObjectKind::AgilityLogBalance);
        }
    }
    // A pond with two more logs at the far end.
    b.fill(t(670, 25), t(694, 27), Terrain::Water);
    for lx in [674, 688] {
        b.fill(t(lx, 25), t(lx, 27), Terrain::DirtPath);
        b.object(t(lx, 26), ObjectKind::AgilityLogBalance);
    }
    b.item_spawn(t(696, 23), ItemId::Coins, 20, 200);
    b.label("Blightlands Agility Course", t(682, 47), LabelKind::Area);
}

/// The Spellward Bastion: a walled arena held by dark wizards, with a rune trader.
fn spellward_bastion(b: &mut Builder) {
    let c = t(756, 44);
    b.tower(c, 14, t(756, 58));
    b.set(t(755, 58), Terrain::StoneFloor);
    b.set(t(757, 58), Terrain::StoneFloor);
    b.ellipse(c, 6, 5, Terrain::Sand);
    b.house(t(750, 32), t(762, 38), t(756, 38));
    b.shop(
        "The Warded Satchel",
        t(756, 35),
        &[
            (ItemId::AirRune, 500),
            (ItemId::MindRune, 300),
            (ItemId::WaterRune, 300),
            (ItemId::EarthRune, 300),
            (ItemId::FireRune, 300),
            (ItemId::DeathRune, 60),
            (ItemId::BloodRune, 30),
        ],
    );
    b.item_spawn(t(752, 34), ItemId::DeathRune, 3, 150);
    b.item_spawn(t(760, 34), ItemId::MindRune, 10, 80);
    b.group(NpcKind::DarkWizard, c, 8, 8);
    b.label("Spellward Bastion", c, LabelKind::Area);
}

/// The Blightforge yard: a walled resource area thick with coal and iron.
fn blightforge_yard(b: &mut Builder) {
    let (a, c) = (t(806, 24), t(834, 48));
    b.fill_ground(t(807, 25), t(833, 47), Terrain::DirtPath);
    b.town_wall(a, c, &[t(820, 48)]);
    for (x, y) in [(813, 30), (827, 30), (813, 39), (827, 39)] {
        b.mine(
            t(x, y),
            &[(ObjectKind::CoalRock, 7), (ObjectKind::IronRock, 4)],
        );
    }
    b.object(t(816, 45), ObjectKind::Furnace);
    b.object(t(824, 45), ObjectKind::Anvil);
    b.item_spawn(t(822, 44), ItemId::Hammer, 1, 120);
    b.label("Blightforge Yard", t(820, 44), LabelKind::Area);
}

/// The Stingqueen's pit.
fn scorpion_pit(b: &mut Builder) {
    let c = t(858, 36);
    rock_hollow(b, c, 12, 9, Terrain::Sand);
    b.creature(Cr::Stingqueen, t(858, 34));
    b.creatures(Cr::KingScorpion, c, 4, 5);
    b.creatures(Cr::Scorpion, c, 3, 5);
    b.label("the Scorpion Pit", t(858, 42), LabelKind::Area);
    b.label("Stingqueen", t(858, 34), LabelKind::Boss);
}

/// Rogues' Keep: a thieves' stronghold with chests worth lifting.
fn rogues_keep(b: &mut Builder) {
    b.hall(t(880, 30), t(908, 54), &[t(894, 54)]);
    b.building(
        t(880, 30),
        t(894, 42),
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(887, 42)],
    );
    b.building(
        t(894, 30),
        t(908, 42),
        Terrain::CastleWall,
        Terrain::StoneFloor,
        &[t(901, 42)],
    );
    b.object(t(898, 33), ObjectKind::SilkStall);
    b.object(t(904, 33), ObjectKind::SilkStall);
    b.item_spawn(t(884, 33), ItemId::Coins, 40, 150);
    b.item_spawn(t(890, 33), ItemId::Knife, 1, 100);
    b.creatures(Cr::Thief, t(894, 48), 6, 5);
    b.creatures(Cr::Thief, t(887, 36), 2, 3);
    b.label("Rogues' Keep", t(894, 48), LabelKind::Area);
}

/// The Riftspawn's arena, a lava-rimmed bowl east of Rogues' Keep.
fn riftspawn_arena(b: &mut Builder) {
    let c = t(945, 42);
    b.ellipse(c, 12, 9, Terrain::Lava);
    b.ellipse(c, 9, 6, Terrain::StoneFloor);
    // A stone causeway through the lava from the southern track.
    b.fill(t(944, 48), t(946, 52), Terrain::StoneFloor);
    b.creature(Cr::Riftspawn, c);
    b.label("Rift Arena", t(945, 48), LabelKind::Area);
    b.label("Riftspawn", c, LabelKind::Boss);
}

/// Each obelisk of `transport.rs` stands in a small paved circle with four pillars.
fn obelisk_circles(b: &mut Builder) {
    for p in [
        t(796, 296),
        t(853, 258),
        t(700, 206),
        t(756, 156),
        t(656, 99),
        t(917, 59),
    ] {
        b.fill(t(p.x - 2, p.y - 2), t(p.x + 2, p.y + 2), Terrain::BlightAsh);
        b.plaza(t(p.x - 2, p.y - 2), t(p.x + 2, p.y + 2));
        for (dx, dy) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
            b.block(t(p.x + dx, p.y + dy), Terrain::Rock);
        }
        b.protect(p);
    }
}

/// Tracks between the main places (dirt paths over the ash).
fn tracks(b: &mut Builder) {
    let paths: &[&[(i32, i32)]] = &[
        // Edgemere over the ditch to the refuge's south gate.
        &[(744, 375), (748, 330), (766, 306), (774, 294)],
        // Refuge west to Duskguard Fort; the fort south to the ditch track.
        &[(757, 279), (730, 284), (712, 288)],
        &[(697, 302), (720, 330), (746, 345)],
        &[(702, 256), (697, 274)],
        // Refuge north to Brigand's Hollow and the Gravefield.
        &[(774, 264), (750, 250), (722, 240)],
        &[(774, 264), (790, 264), (805, 264)],
        // Brigand's west gate to the western dragons.
        &[(682, 240), (668, 238)],
        // Refuge east to the Temple of Ruin, then the caves and the hill giants.
        &[(792, 279), (830, 286), (860, 294)],
        &[(830, 286), (836, 251)],
        &[(860, 295), (874, 296), (881, 250)],
        &[(881, 248), (900, 262)],
        // Ashford's north gate over the ditch, past the Sunken Barrow to the temple track.
        &[(886, 376), (893, 345), (893, 318), (874, 297)],
        // The northern spine: up past the dwarves to the forge yard.
        &[(786, 262), (786, 230), (792, 194)],
        &[
            (792, 194),
            (778, 192),
            (778, 170),
            (790, 150),
            (800, 110),
            (800, 70),
            (820, 50),
        ],
        // West: Brigand's Hollow north past the ruins to the maze.
        &[(703, 224), (712, 200), (729, 170), (729, 133)],
        // East: the spider nest, the eastern dragons, the Bone Lord, the isle, Ursok, the ruins.
        &[(881, 248), (900, 236), (928, 214)],
        &[(928, 222), (950, 240)],
        &[(900, 236), (868, 190), (856, 182)],
        &[(856, 182), (838, 184), (832, 160), (832, 134)],
        &[(832, 150), (900, 148), (936, 146), (936, 139)],
        &[(900, 148), (906, 100)],
        &[(906, 100), (900, 70), (894, 56)],
        // The far north: the keep, the pit, the arena, the yard.
        &[(880, 57), (858, 56), (858, 47)],
        &[(858, 56), (834, 52), (820, 50)],
        &[(908, 58), (945, 58), (945, 47)],
        // The bastion, the agility course and the maze's north gate.
        &[(800, 70), (756, 62), (756, 60)],
        &[(756, 62), (700, 58), (682, 52)],
        &[(748, 81), (748, 64)],
    ];
    for path in paths {
        let pts: Vec<TilePos> = path.iter().map(|&(x, y)| t(x, y)).collect();
        b.road(&pts, 2);
    }
}

// ---------------------------------------------------------------- dungeons

fn dungeons(b: &mut Builder) {
    let (x0, y0, x1, y1) = dungeon_area("wilderness");
    b.cave_rock(t(x0, y0), t(x1, y1));
    cave_mouth(b, t(881, 244));
    cave_mouth(b, t(836, 247));

    // The Blightlands slayer cave.
    b.cave_room(t(1145, 1205), 7, 5);
    b.cave_tunnel(&[t(1145, 1205), t(1152, 1160)], 3);
    b.cave_room(t(1152, 1160), 15, 10);
    b.cave_tunnel(&[t(1152, 1160), t(1205, 1190)], 3);
    b.cave_room(t(1205, 1190), 15, 11);
    b.cave_tunnel(&[t(1152, 1160), t(1170, 1100)], 3);
    b.cave_room(t(1170, 1100), 16, 11);
    b.cave_tunnel(&[t(1170, 1100), t(1250, 1110)], 3);
    b.cave_room(t(1250, 1110), 18, 13);
    b.cave_tunnel(&[t(1250, 1110), t(1265, 1185)], 3);
    b.cave_tunnel(&[t(1205, 1190), t(1265, 1185)], 3);
    b.cave_room(t(1265, 1185), 13, 10);
    b.link(
        "wilderness: Blightlands slayer cave",
        TransportKind::CaveEntrance,
        t(881, 244),
        t(881, 245),
        "Slayer cave entrance",
        TransportKind::CaveExit,
        t(1145, 1208),
        t(1145, 1207),
        "Slayer cave exit",
    );
    b.creatures(Cr::Hellhound, t(1152, 1160), 6, 10);
    b.creatures(Cr::GreaterDemon, t(1205, 1190), 6, 10);
    b.creatures(Cr::Nechryael, t(1170, 1100), 6, 11);
    b.creatures(Cr::AbyssalDemon, t(1250, 1110), 8, 12);
    b.creatures(Cr::Hellhound, t(1265, 1185), 3, 8);
    b.creatures(Cr::GreaterDemon, t(1265, 1185), 3, 8);
    b.item_spawn(t(1150, 1203), ItemId::Bones, 1, 50);
    b.item_spawn(t(1252, 1112), ItemId::BloodRune, 3, 200);
    b.region("Blightlands slayer cave", t(1200, 1150));

    // The Colossus cavern.
    b.cave_room(t(1330, 1209), 6, 5);
    b.cave_tunnel(&[t(1330, 1209), t(1340, 1150), t(1355, 1110)], 3);
    b.cave_room(t(1355, 1110), 26, 20);
    b.link(
        "wilderness: Colossus cavern",
        TransportKind::CaveEntrance,
        t(836, 247),
        t(836, 248),
        "Colossus cavern entrance",
        TransportKind::CaveExit,
        t(1330, 1212),
        t(1330, 1211),
        "Colossus cavern exit",
    );
    b.creature(Cr::SpiritColossus, t(1355, 1105));
    b.region("Colossus cavern", t(1355, 1120));
    b.label("Spirit Colossus", t(1355, 1105), LabelKind::Boss);

    // Surface entrances.
    b.label("Blightlands slayer cave", t(881, 241), LabelKind::Dungeon);
    b.label("Colossus cavern", t(836, 244), LabelKind::Dungeon);
}
