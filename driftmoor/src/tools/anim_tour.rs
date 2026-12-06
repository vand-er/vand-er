//! The animation part of the visual tour (`DRIFTMOOR_TOUR=dir`, optionally with
//! `DRIFTMOOR_TOUR_ONLY=anim:`): poses the player (and some NPCs) mid-action and
//! freezes the animation clock so each screenshot shows a chosen moment.

use crate::GameState;
use crate::assets::anim::{self, Act, Element, Swing};
use crate::combat::NpcKind;
use crate::types::{EquipSlot, ItemId, ItemStack, Skill, TilePos};
use crate::world::ObjectKind;

/// `action@seconds` (no time = let it run).
pub const STEPS: &[&str] = &[
    "idle@0.5",
    "walk",
    "run",
    "chop@0.25",
    "chop@0.75",
    "mine@0.4",
    "mine@0.73",
    "fish@0.5",
    "fish@1.2",
    "cook@0.8",
    "firemake@0.8",
    "firemake@2.0",
    "smelt@0.5",
    "smith@0.2",
    "smith@0.42",
    "fletch@0.5",
    "craft@0.5",
    "herblore@0.3",
    "construct@0.35",
    "slash@0.2",
    "slash@0.36",
    "stab@0.2",
    "stab@0.36",
    "crush@0.25",
    "crush@0.4",
    "lash@0.36",
    "punch@0.36",
    "guard@1.0",
    "ranged@0.35",
    "ranged@0.55",
    "cast@0.3",
    "cast@0.45",
    "teleport@0.6",
    "eat@0.6",
    "drink@0.6",
    "bury@0.6",
    "pray@0.6",
    "prayaltar@0.8",
    "pickup@0.45",
    "drop@0.45",
    "talk@0.5",
    "bank@0.3",
    "agility@0.8",
    "climb@0.4",
    "clamber@0.8",
    "sidle@0.8",
    "squeeze@0.8",
    "board@0.45",
    "thieve@0.45",
    "farm@1.3",
    "laytrap@0.5",
    "dig@0.6",
    "runebind@0.9",
    "push@0.45",
    "loot@0.7",
    "read@0.5",
    "rub@0.5",
    "equip@0.45",
    "death@0.6",
    "death@1.5",
    "hurt",
    "npc-attack",
    "npc-death",
    "npc-flinch",
    "creature-attack",
    "bots",
    "bodies",
    "bodies-attack",
    "bodies-close",
    "armour",
    "armour-back",
    "armour-close",
    "crowd",
    "crowd-close",
];

fn parse(step: &str) -> (&str, Option<f32>) {
    match step.split_once('@') {
        Some((n, t)) => (n, t.parse().ok()),
        None => (step, None),
    }
}

fn wield(g: &mut GameState, id: Option<ItemId>) {
    match id {
        Some(id) => {
            g.equipment.worn.insert(
                EquipSlot::Weapon,
                ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                },
            );
        }
        None => {
            g.equipment.worn.remove(&EquipSlot::Weapon);
        }
    }
}

/// Stands the player next to the nearest object matching `want`; returns its tile.
fn beside(g: &mut GameState, want: impl Fn(ObjectKind) -> bool) -> Option<TilePos> {
    let home = g.world.anchor("Millbrook start");
    let obj = g
        .world
        .objects
        .iter()
        .filter(|o| want(o.kind) && o.depleted_ticks == 0 && o.pos.y < crate::worldgen::DUNGEON_Y)
        .min_by_key(|o| o.pos.manhattan_distance(home))?
        .pos;
    let spot = [(-1, 0), (0, 1), (1, 0), (0, -1), (-1, 1), (1, 1)]
        .iter()
        .map(|(dx, dy)| TilePos::new(obj.x + dx, obj.y + dy))
        .find(|p| g.world.is_tile_walkable(*p))?;
    g.teleport_player(spot);
    Some(obj)
}

/// Stands the player next to an NPC of `kind`; returns its index.
fn beside_npc(g: &mut GameState, kind: NpcKind) -> Option<usize> {
    let idx = g.npcs.iter().position(|n| n.kind == kind && n.is_alive())?;
    let p = g.npcs[idx].pos;
    let spot = [(-1, 0), (0, 1), (1, 0), (0, -1)]
        .iter()
        .map(|(dx, dy)| TilePos::new(p.x + dx, p.y + dy))
        .find(|t| g.world.is_tile_walkable(*t))?;
    g.teleport_player(spot);
    g.npcs[idx].frozen_ticks = 250;
    Some(idx)
}

pub fn setup(g: &mut GameState, step: &str) {
    let (name, t) = parse(step);
    // An open field near Millbrook, away from the crowd at the castle.
    let home = g.world.anchor("Millbrook open field");
    g.ui.world_map = None;
    g.cam_dist = 7.0;
    g.cam_dist_target = 7.0;
    g.cam_pitch = 0.8;
    g.teleport_player(home);
    g.player_hp = g.skills.get_level(Skill::Hitpoints).max(10) * 10;
    g.action = anim::ActionState::default();
    g.player_hitsplats.clear();
    wield(g, Some(ItemId::BronzeSword));
    g.equipment.worn.insert(
        EquipSlot::Shield,
        ItemStack {
            id: ItemId::WoodenShield,
            amount: 1,
            noted: false,
        },
    );
    let hold = 250;
    let mut target = None;
    let act = match name {
        "idle" => Act::None,
        "walk" | "run" => {
            g.running = name == "run";
            g.run_energy = crate::rules::energy::MAX;
            g.player_path = g
                .world
                .find_path(home, TilePos::new(home.x + 9, home.y), false);
            Act::None
        }
        "chop" => {
            target = beside(g, |k| matches!(k, ObjectKind::Tree | ObjectKind::OakTree));
            Act::Chop
        }
        "mine" => {
            target = beside(g, |k| {
                matches!(k, ObjectKind::CopperRock | ObjectKind::TinRock)
            });
            Act::Mine
        }
        "fish" => {
            target = beside(g, |k| k == ObjectKind::FishingSpotNet);
            Act::Fish
        }
        "cook" => {
            target = beside(g, |k| k == ObjectKind::CookingRange);
            Act::Cook
        }
        "firemake" => {
            target = Some(g.player_pos);
            Act::Firemake
        }
        "smelt" => {
            target = beside(g, |k| k == ObjectKind::Furnace);
            Act::Smelt
        }
        "smith" => {
            target = beside(g, |k| k == ObjectKind::Anvil);
            Act::Smith
        }
        "fletch" => Act::Fletch,
        "craft" => Act::Craft,
        "herblore" => Act::Herblore,
        "construct" => Act::Construct,
        "slash" | "stab" | "crush" | "lash" | "punch" | "guard" | "ranged" => {
            let (weapon, act) = match name {
                "slash" | "guard" => (Some(ItemId::IronScimitar), Act::Melee(Swing::Slash)),
                "stab" => (Some(ItemId::VenomfangDagger), Act::Melee(Swing::Stab)),
                "crush" => (Some(ItemId::UlrichsFlail), Act::Melee(Swing::Crush)),
                "lash" => (Some(ItemId::VoidlashWhip), Act::Melee(Swing::Lash)),
                "punch" => (None, Act::Melee(Swing::Punch)),
                _ => (Some(ItemId::Shortbow), Act::Ranged),
            };
            wield(g, weapon);
            if let Some(i) = beside_npc(g, NpcKind::Goblin) {
                target = Some(g.npcs[i].pos);
            }
            act
        }
        "cast" => {
            if let Some(i) = beside_npc(g, NpcKind::Goblin) {
                target = Some(g.npcs[i].pos);
            }
            Act::Cast(Element::Fire)
        }
        "teleport" => Act::Teleport,
        "eat" => Act::Eat,
        "drink" => Act::Drink,
        "bury" => Act::Bury,
        "pray" => Act::Pray,
        "prayaltar" => {
            target = beside(g, |k| k == ObjectKind::Altar);
            Act::PrayAltar
        }
        "pickup" => Act::Pickup,
        "drop" => Act::Drop,
        "talk" => {
            if let Some(i) = beside_npc(g, NpcKind::Man) {
                target = Some(g.npcs[i].pos);
            }
            Act::Talk
        }
        "bank" => {
            target = beside(g, |k| k == ObjectKind::BankBooth);
            Act::Bank
        }
        "agility" => {
            target = Some(g.player_pos);
            Act::Agility
        }
        "climb" => Act::Climb,
        "clamber" => Act::Clamber,
        "sidle" => Act::Sidle,
        "squeeze" => Act::Squeeze,
        "board" => Act::Board,
        "thieve" => {
            target = beside(g, |k| k == ObjectKind::SilkStall);
            Act::Thieve
        }
        "farm" => {
            target = beside(g, |k| k == ObjectKind::FarmingHerbPatch);
            Act::Farm
        }
        "laytrap" => Act::LayTrap,
        "dig" => Act::Dig,
        "runebind" => {
            target = beside(g, |k| k == ObjectKind::AirRunebindingAltar);
            Act::Runebind
        }
        "push" => {
            target = beside(g, |k| {
                matches!(k, ObjectKind::GateClosed | ObjectKind::GateOpen)
            });
            Act::Push
        }
        "loot" => {
            target = beside(g, |k| k == ObjectKind::CryptChest);
            Act::Loot
        }
        "read" => Act::Read,
        "rub" => Act::Rub,
        "equip" => Act::Equip,
        "death" => {
            target = Some(g.player_pos);
            Act::Death
        }
        "npc-attack" | "npc-death" | "npc-flinch" => {
            if let Some(i) = beside_npc(g, NpcKind::Goblin) {
                g.npcs[i].target_player = name == "npc-attack";
                target = Some(g.npcs[i].pos);
            }
            Act::None
        }
        "creature-attack" => {
            if let Some(i) = beside_npc(g, NpcKind::Cow) {
                g.npcs[i].target_player = true;
            }
            Act::None
        }
        "bodies" | "bodies-attack" | "bodies-close" => {
            line_up_bodies(g);
            Act::None
        }
        "armour" | "armour-back" | "armour-close" => {
            line_up_armour(g);
            Act::None
        }
        "crowd" | "crowd-close" => {
            line_up_crowd(g);
            Act::None
        }
        "bots" => {
            if let Some(b) = g
                .bots
                .iter()
                .find(|b| b.target_obj_id.is_some() || b.target_npc_id.is_some())
            {
                let p = TilePos::new(b.pos.x + 2, b.pos.y + 1);
                if g.world.is_tile_walkable(p) {
                    g.teleport_player(p);
                }
            }
            Act::None
        }
        _ => Act::None,
    };
    // Something to face, so untargeted poses are seen side-on too.
    let face = target.unwrap_or(TilePos::new(g.player_pos.x + 1, g.player_pos.y));
    let target = if target.is_none() && !matches!(act, Act::Teleport | Act::Climb | Act::Board) {
        Some(face)
    } else {
        target
    };
    // Look from the side (a little in front) of the line to the target.
    let d = (face.x - g.player_pos.x, face.y - g.player_pos.y);
    if d != (0, 0) {
        g.cam_yaw = (d.0 as f32).atan2(-(d.1 as f32)) + 0.25;
    }
    if name.starts_with("armour") {
        g.cam_yaw = match name {
            "armour-back" => std::f32::consts::PI + 0.35,
            _ => 0.35,
        };
        g.cam_dist = if name == "armour-close" { 4.5 } else { 8.0 };
        g.cam_dist_target = g.cam_dist;
        g.cam_pitch = if name == "armour-close" { 0.3 } else { 0.5 };
    }
    if name.starts_with("crowd") {
        // Square on to the two rows, the player off to one side.
        g.cam_yaw = 0.35;
        g.cam_dist = if name == "crowd-close" { 8.0 } else { 14.0 };
        g.cam_dist_target = g.cam_dist;
        g.cam_pitch = if name == "crowd-close" { 0.6 } else { 0.45 };
    }
    if name.starts_with("bodies") {
        // Face the row square on, from a little above.
        g.cam_yaw = std::f32::consts::PI + 0.2;
        g.cam_dist = 9.0;
        g.cam_dist_target = 9.0;
        g.cam_pitch = 0.55;
        if name == "bodies-close" {
            g.cam_dist = 5.5;
            g.cam_dist_target = 5.5;
            g.cam_pitch = 0.3;
        }
    }
    if act != Act::None {
        g.action.play(act, target, hold);
        if act.carries_player() {
            g.action.from = Some(TilePos::new(g.player_pos.x - 2, g.player_pos.y));
        }
    }
    anim::freeze_time(t);
}

/// Ids for the NPCs the "bodies" step lines up (well clear of the world's own).
const BODY_IDS: usize = 90_000;

/// Lines up one of each humanoid body (a goblin, skeletons, giants, the plain humanoid
/// rig) in front of the player, so their silhouettes can be compared side by side.
fn line_up_bodies(g: &mut GameState) {
    use crate::creatures::Cr;
    // A row across the view, the player a few tiles back from it.
    let row = [
        (NpcKind::Creature(Cr::Barbarian), -5),
        (NpcKind::Goblin, -3),
        (NpcKind::Creature(Cr::Skeleton), -2),
        (NpcKind::Creature(Cr::HillGiant), 0),
        (NpcKind::Goblin, 2),
        (NpcKind::Creature(Cr::Skeleton), 3),
        (NpcKind::Creature(Cr::Ogre), 5),
    ];
    let open = |g: &GameState, c: TilePos| {
        (-6..=6)
            .all(|dy| (0..=5).all(|dx| g.world.is_tile_walkable(TilePos::new(c.x + dx, c.y + dy))))
    };
    let start = g.player_pos;
    let spot = (0..20)
        .flat_map(|r| {
            (-r..=r).flat_map(move |dx| {
                (-r..=r).map(move |dy| TilePos::new(start.x + dx, start.y + dy))
            })
        })
        .find(|c| open(g, *c))
        .unwrap_or(start);
    g.teleport_player(spot);
    let p = g.player_pos;
    g.npcs
        .retain(|n| n.id < BODY_IDS && n.pos.chebyshev_distance(p) > 10);
    for (i, (kind, dy)) in row.into_iter().enumerate() {
        let mut n = crate::combat::Npc::new(BODY_IDS + i, kind, TilePos::new(p.x + 3, p.y + dy));
        n.frozen_ticks = 250;
        g.npcs.push(n);
    }
}

/// Per-frame upkeep for steps that need something to keep happening.
pub fn every_frame(g: &mut GameState, step: &str, frame: u32) {
    let (name, _) = parse(step);
    let near = |g: &GameState, kind: NpcKind| {
        g.npcs
            .iter()
            .position(|n| n.kind == kind && n.pos.chebyshev_distance(g.player_pos) <= 1)
    };
    g.player_hp = g.player_hp.max(50);
    match name {
        "hurt" => g.player_hitsplats.push(crate::types::HitSplat::new(
            3,
            crate::types::SplatKind::Damage,
        )),
        "npc-flinch" => {
            if let Some(i) = near(g, NpcKind::Goblin) {
                g.npcs[i].hitsplats.push(crate::types::HitSplat::new(
                    2,
                    crate::types::SplatKind::Damage,
                ));
            }
        }
        "npc-attack" | "creature-attack" => {
            let kind = if name == "npc-attack" {
                NpcKind::Goblin
            } else {
                NpcKind::Cow
            };
            if let Some(i) = near(g, kind) {
                g.npcs[i].target_player = true;
                g.npcs[i].attack_cooldown = g.npcs[i].kind.stats().attack_speed;
            }
        }
        "bodies" | "bodies-attack" | "bodies-close" => {
            // Turned to face the player (and the camera behind them).
            for n in g.npcs.iter_mut().filter(|n| n.id >= BODY_IDS) {
                n.target_player = true;
                if name == "bodies-attack" {
                    n.attack_cooldown = n.kind.stats().attack_speed;
                }
            }
        }
        "armour" | "armour-back" | "armour-close" => hold_armour_row(g, frame),
        "crowd" | "crowd-close" => hold_crowd(g, frame),
        "npc-death" if frame == 14 => {
            if let Some(i) = near(g, NpcKind::Goblin) {
                g.npcs[i].die();
            }
        }
        _ => {}
    }
}

/// The bots the "armour" step lines up beside the player, by name: a spread of gear
/// from a bronze-clad beginner to a gilded fighter in a cape.
const ARMOUR_ROW: [(&str, i32); 6] = [
    ("Moorlord_Aldric", -5),
    ("xX_SlayerGod_Xx", -3),
    ("GoblinBane", -1),
    ("CowhideKing", 2),
    ("wc_lvl_78_plz", 4),
    ("MageBanker", 6),
];

/// Dresses the player in one of everything that shows (helm, body, legs, cape, gloves,
/// boots, amulet) and stands a row of bots in their own gear beside them.
fn line_up_armour(g: &mut GameState) {
    use ItemId as I;
    for (slot, id) in [
        (EquipSlot::Head, I::StarmetalFullHelmG),
        (EquipSlot::Body, I::StarmetalPlatebodyG),
        (EquipSlot::Legs, I::StarmetalPlatelegsG),
        (EquipSlot::Cape, I::EmberCape),
        (EquipSlot::Hands, I::LeatherGloves),
        (EquipSlot::Feet, I::LeatherBoots),
        (EquipSlot::Neck, I::AmberAmulet),
        (EquipSlot::Weapon, I::StarmetalScimitar),
        (EquipSlot::Shield, I::StarmetalKiteshield),
    ] {
        g.equipment.worn.insert(
            slot,
            ItemStack {
                id,
                amount: 1,
                noted: false,
            },
        );
    }
    let open = |g: &GameState, c: TilePos| {
        (-6..=7)
            .all(|dy| (-1..=5).all(|dx| g.world.is_tile_walkable(TilePos::new(c.x + dx, c.y + dy))))
    };
    let start = g.player_pos;
    let spot = (0..20)
        .flat_map(|r| {
            (-r..=r).flat_map(move |dx| {
                (-r..=r).map(move |dy| TilePos::new(start.x + dx, start.y + dy))
            })
        })
        .find(|c| open(g, *c))
        .unwrap_or(start);
    g.teleport_player(spot);
    let p = g.player_pos;
    g.npcs.retain(|n| n.pos.chebyshev_distance(p) > 10);
    hold_armour_row(g, 0);
}

/// The "crowd" step: every bot in the world, in three staggered rows of eight in front
/// of the player, so their faces, hair and builds can be compared side by side.
fn line_up_crowd(g: &mut GameState) {
    let open = |g: &GameState, c: TilePos| {
        (-9..=9)
            .all(|dy| (-1..=8).all(|dx| g.world.is_tile_walkable(TilePos::new(c.x + dx, c.y + dy))))
    };
    let start = g.player_pos;
    let spot = (0..30)
        .flat_map(|r| {
            (-r..=r).flat_map(move |dx| {
                (-r..=r).map(move |dy| TilePos::new(start.x + dx, start.y + dy))
            })
        })
        .find(|c| open(g, *c))
        .unwrap_or(start);
    g.teleport_player(spot);
    g.npcs.retain(|n| n.pos.chebyshev_distance(spot) > 14);
    hold_crowd(g, 0);
}

/// Keeps the crowd in its rows, idle. As with the armour row, for the first frames each
/// bot seems to have just stepped east, so they all turn the same way.
fn hold_crowd(g: &mut GameState, frame: u32) {
    let p = g.player_pos;
    for (i, b) in g.bots.iter_mut().enumerate() {
        let (row, col) = ((i / 8) as i32, (i % 8) as i32);
        let at = TilePos::new(p.x + 2 + row * 2, p.y - 8 + col * 2 + row % 2);
        b.pos = at;
        b.prev_pos = if frame < 10 {
            TilePos::new(at.x - 1, at.y)
        } else {
            at
        };
        b.path.clear();
        b.target_npc_id = None;
        b.target_obj_id = None;
        b.overhead_text = None;
        b.dying_ticks = 0;
    }
}

/// Keeps the "armour" row standing still in its places. For the first frames each bot
/// seems to have just stepped east, so they all turn to face the same way as the player.
fn hold_armour_row(g: &mut GameState, frame: u32) {
    let p = g.player_pos;
    for (name, dy) in ARMOUR_ROW {
        if let Some(b) = g.bots.iter_mut().find(|b| b.name == name) {
            let at = TilePos::new(p.x, p.y + dy);
            b.pos = at;
            b.prev_pos = if frame < 10 {
                TilePos::new(at.x - 1, at.y)
            } else {
                at
            };
            b.path.clear();
            b.target_npc_id = None;
            b.target_obj_id = None;
            b.overhead_text = None;
        }
    }
}
