//! Map icons: banks, shops, altars, anvils, furnaces, ranges, transport, dungeon
//! entrances and quest starts, for the minimap and the world map (with its Key and search).
//! https://oldschool.runescape.wiki/w/Map_icons

use crate::combat::NpcKind;
use crate::quests::{QuestId, QuestLog, QuestStatus};
use crate::types::{SURFACE_H, TilePos};
use crate::world::{ObjectKind, TransportKind, World};

/// The kinds of icon, each one line in the world map's Key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Bank,
    Shop,
    Altar,
    Anvil,
    Furnace,
    Range,
    Transport,
    Dungeon,
    Quest,
    /// A well or fountain. Last, so the hidden-kinds bits saved before it keep their meaning.
    Water,
}

impl IconKind {
    pub const ALL: [IconKind; 10] = [
        IconKind::Bank,
        IconKind::Shop,
        IconKind::Altar,
        IconKind::Anvil,
        IconKind::Furnace,
        IconKind::Range,
        IconKind::Transport,
        IconKind::Dungeon,
        IconKind::Quest,
        IconKind::Water,
    ];

    /// Its line in the Key.
    pub fn label(self) -> &'static str {
        match self {
            IconKind::Bank => "Bank",
            IconKind::Shop => "Shop",
            IconKind::Altar => "Altar",
            IconKind::Anvil => "Anvil",
            IconKind::Furnace => "Furnace",
            IconKind::Range => "Cooking range",
            IconKind::Transport => "Transport",
            IconKind::Dungeon => "Dungeon entrance",
            IconKind::Quest => "Quest start",
            IconKind::Water => "Water source",
        }
    }

    /// The bit for this kind in a hidden-kinds mask.
    pub fn bit(self) -> u16 {
        1 << (self as u16)
    }

    /// Icons of one kind closer than this (in tiles) are drawn as one.
    fn merge_reach(self) -> i32 {
        match self {
            IconKind::Bank => 8,
            IconKind::Range => 16,
            IconKind::Shop | IconKind::Transport | IconKind::Dungeon | IconKind::Quest => 0,
            _ => 4,
        }
    }
}

/// One icon on the maps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapIcon {
    pub pos: TilePos,
    pub kind: IconKind,
    /// What hovering it says: the shop's name, or a station and where it goes.
    pub name: String,
    /// For quest starts: how far along the quest is.
    pub quest: Option<QuestStatus>,
}

/// Who starts each quest.
pub const QUEST_STARTERS: [(QuestId, NpcKind); 7] = [
    (QuestId::HarvestFeast, NpcKind::Cook),
    (QuestId::Wyrmbane, NpcKind::Guildmaster),
    (QuestId::NightWatch, NpcKind::Corwin),
    (QuestId::WoolForTheWeaver, NpcKind::Ada),
    (QuestId::StarCrossedLetters, NpcKind::Tomas),
    (QuestId::TheSealedLetter, NpcKind::Aldwin),
    (QuestId::GoblinTruce, NpcKind::Grubfoot),
];

/// The icon an object gets, if any (transport is placed from `World::stations`).
fn object_icon(kind: ObjectKind) -> Option<IconKind> {
    Some(match kind {
        ObjectKind::BankBooth => IconKind::Bank,
        ObjectKind::Altar | ObjectKind::AirRunebindingAltar => IconKind::Altar,
        ObjectKind::Anvil => IconKind::Anvil,
        ObjectKind::Furnace => IconKind::Furnace,
        ObjectKind::CookingRange => IconKind::Range,
        ObjectKind::EmberPitEntrance => IconKind::Dungeon,
        ObjectKind::Well | ObjectKind::Fountain(_) => IconKind::Water,
        _ => return None,
    })
}

/// Caves and trapdoors are dungeon entrances; ladders and stairs (house cellars and the
/// ways back up) get no icon; every other station is transport.
fn station_icon(kind: TransportKind) -> Option<IconKind> {
    use TransportKind::*;
    match kind {
        Trapdoor | CaveEntrance => Some(IconKind::Dungeon),
        LadderDown | LadderUp | StairsDown | StairsUp | CaveExit => None,
        _ => Some(IconKind::Transport),
    }
}

/// Every fixed icon in the world (all but quest starts), merged where several of one kind
/// stand together. Underground icons are kept: the minimap shows them there.
pub fn world_icons(world: &World) -> Vec<MapIcon> {
    let mut icons: Vec<MapIcon> = Vec::new();
    let mut push = |pos: TilePos, kind: IconKind, name: String| {
        let r = kind.merge_reach();
        let near = |i: &MapIcon| {
            i.kind == kind && (i.pos.x - pos.x).abs().max((i.pos.y - pos.y).abs()) <= r
        };
        if !icons.iter().any(near) {
            icons.push(MapIcon {
                pos,
                kind,
                name,
                quest: None,
            });
        }
    };
    for o in &world.objects {
        if let Some(kind) = object_icon(o.kind) {
            push(o.pos, kind, o.kind.name().to_string());
        }
    }
    for shop in &world.shops {
        push(shop.keeper, IconKind::Shop, shop.store.name.clone());
    }
    for (si, s) in world.stations.iter().enumerate() {
        let Some(obj) = world.objects.iter().find(|o| o.id == s.object_id) else {
            continue;
        };
        let ObjectKind::Transport(t) = obj.kind else {
            continue;
        };
        let Some(kind) = station_icon(t) else {
            continue;
        };
        let to: Vec<&str> = crate::rules::transport::destinations(&world.stations, si)
            .into_iter()
            .map(|d| world.stations[d].name)
            .collect();
        let name = if to.is_empty() || to.len() > 4 {
            format!("{} ({})", s.name, t.name())
        } else {
            format!("{}: to {}", t.name(), to.join(", "))
        };
        push(s.pos, kind, name);
    }
    icons
}

/// A quest-start icon over each quest giver among `npcs` (kind, where it stands), with the
/// quest's progress.
pub fn quest_icons(
    npcs: impl Iterator<Item = (NpcKind, TilePos)> + Clone,
    quests: &QuestLog,
) -> Vec<MapIcon> {
    QUEST_STARTERS
        .iter()
        .filter_map(|&(q, kind)| {
            let (_, pos) = npcs.clone().find(|(k, _)| *k == kind)?;
            Some(MapIcon {
                pos,
                kind: IconKind::Quest,
                name: q.name().to_string(),
                quest: Some(quests.status(q)),
            })
        })
        .collect()
}

/// Places, shops and stations whose name contains `query` (any case), on the surface:
/// labels first, then icons. At most `max` results.
pub fn search(world: &World, icons: &[MapIcon], query: &str, max: usize) -> Vec<(String, TilePos)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let hit = |name: &str| name.to_lowercase().contains(&q);
    let mut out: Vec<(String, TilePos)> = Vec::new();
    let labels = (world.labels.iter()).map(|l| (l.name.to_string(), l.pos));
    let icons = icons.iter().map(|i| (i.name.clone(), i.pos));
    for (name, pos) in labels.chain(icons) {
        if out.len() >= max {
            break;
        }
        if pos.y < SURFACE_H && hit(&name) && !out.iter().any(|(n, _)| *n == name) {
            out.push((name, pos));
        }
    }
    out
}
