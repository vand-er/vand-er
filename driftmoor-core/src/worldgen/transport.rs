//! Getting around: ships, spirit trees, fairy rings, gliders, canoes, magic carpets,
//! minecarts, balloons, the Blightlands obelisks and the levers.
//!
//! Each network is a list of stops given in atlas coordinates. Each stop is placed on
//! the nearest free tile, with a free tile beside it to arrive on. Kingdom passes
//! handle their own ladders and dungeon entrances with `Builder::link`.

use super::{Builder, at};
use crate::types::TilePos;
use crate::world::TransportKind as K;

/// Find a free spot near `p` for a transport object, plus a free tile beside it.
pub fn near(b: &Builder, p: TilePos) -> Option<(TilePos, TilePos)> {
    for r in 0i32..40 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let s = TilePos::new(p.x + dx, p.y + dy);
                if !b.walkable(s) || b.is_reserved(s) {
                    continue;
                }
                for (ax, ay) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let a = TilePos::new(s.x + ax, s.y + ay);
                    // The arrival tile needs a way onward too.
                    let onward = [(0, 1), (1, 0), (0, -1), (-1, 0)]
                        .iter()
                        .filter(|(ox, oy)| {
                            let o = TilePos::new(a.x + ox, a.y + oy);
                            o != s && b.walkable(o)
                        })
                        .count();
                    if b.walkable(a) && onward >= 1 {
                        return Some((s, a));
                    }
                }
            }
        }
    }
    None
}

/// Place one stop of a network near an atlas position.
pub fn stop(
    b: &mut Builder,
    kind: K,
    ax: i32,
    ay: i32,
    name: &'static str,
    network: &'static str,
    cost: u32,
) {
    if let Some((s, a)) = near(b, at(ax, ay)) {
        b.station(kind, s, a, name, network, cost);
    }
}

type Stop = (i32, i32, &'static str);

const SHIP_PAIRS: &[(&str, Stop, Stop, u32)] = &[
    (
        "Ship: Saltmouth - Palmreach",
        (3030, 3214, "Saltmouth docks"),
        (2974, 3150, "Palmreach jetty"),
        30,
    ), // world-4: at the pier end
    // world-2: the Holy Isle landing sits at the end of its new jetty.
    (
        "Ship: Saltmouth - the Holy Isle",
        (3048, 3232, "Saltmouth pier"),
        (2838, 3330, "Holy Isle landing"),
        0,
    ),
    (
        "Ship: Ardenmoor - Brimharbour",
        (2682, 3272, "Ardenmoor harbour"),
        (2774, 3239, "Brimharbour docks"),
        30,
    ), // world-4: at the pier end
    (
        "Ship: Skjoldvik - Deepfang Isle",
        (2621, 3684, "Skjoldvik west pier"),
        (2546, 3758, "Deepfang Isle shore"),
        0,
    ),
    (
        "Ship: Skjoldvik - the Kingdom Isles",
        (2630, 3694, "Skjoldvik north pier"),
        (2582, 3846, "Kingdom Isles harbour"),
        0,
    ),
    // world-2: the Frostwyrm Isle stop moved onto the isle's jetty.
    (
        "Ship: Skjoldvik - Frostwyrm Isle",
        (2640, 3676, "Skjoldvik ice pier"),
        (2324, 3790, "Frostwyrm Isle beach"),
        0,
    ),
    (
        "Barge: the holy river - Fossil Isle",
        (3398, 3448, "Holy river barge"),
        (3724, 3802, "Fossil Isle quay"),
        0,
    ),
    (
        "Ship: Ghostharbour - Corsair Isle",
        (3702, 3488, "Ghostharbour docks"),
        (3684, 2952, "Corsair Isle harbour"),
        50,
    ),
    (
        "Ferry: elven swamp - the Serpent's Shrine",
        (2214, 3058, "Swamp jetty"),
        (2196, 2992, "Shrine landing"),
        0,
    ),
];

const CHARTER: &[Stop] = &[
    (3036, 3194, "Saltmouth"),
    (2794, 3414, "Hearthcoast"),
    (2757, 3242, "Brimharbour"), // world-4: at the pier end
    (2672, 3146, "Khazmouth"),
    (3704, 3504, "Ghostharbour"),
    (3672, 2930, "Corsair Isle"),
    (2973, 3151, "Palmreach"), // world-4: at the pier end
];

const SPIRIT_TREES: &[Stop] = &[
    (2542, 3170, "Gnome village"),
    (2461, 3444, "Gnome stronghold"),
    (3185, 3508, "Trading Post"),
    (2488, 2900, "Ogre hills"),
    (2557, 3259, "Battlefield"),
    (3060, 3258, "Fenwick fields"),
];

const FAIRY_RINGS: &[Stop] = &[
    (3201, 3169, "Ring of the castle swamp"),
    (2996, 3114, "Ring of the mudflats"),
    (2571, 2956, "Ring of the ogre hills"),
    (2213, 3099, "Ring of the elven swamp"),
    (2412, 3436, "Ring of the gnome woods"),
    (2655, 3420, "Ring of the fishing lake"),
    (2780, 3613, "Ring of the troll highlands"),
    (3469, 3431, "Ring of the haunted swamp"),
    (3423, 3016, "Ring of the desert river"),
    (2801, 3003, "Ring of the jungle"),
    (2513, 3884, "Ring of the kingdom isles"),
    (3764, 3879, "Ring of the fossil isle"),
];

const GLIDERS: &[Stop] = &[
    (2464, 3501, "Gnome stronghold"),
    (2848, 3497, "White wolf summit"),
    (3321, 3427, "Dig site"),
    (3284, 3213, "Sandport"),
    (2895, 2975, "Jungle isle"),
    (2544, 2970, "Ogre hills"),
    (2712, 2804, "Monkey atoll"),
];

const CANOES: &[Stop] = &[
    (3243, 3237, "Castle river landing"),
    (3243, 3330, "Spring meadow"),
    (3112, 3410, "Raiders' ford"),
    (3131, 3508, "Edgemere bank"),
];

const CARPETS: &[Stop] = &[
    (3308, 3108, "The desert pass"),
    (3350, 2942, "Dunerest"),
    (3468, 3110, "Ruins of Kaldur"),
    (3401, 2916, "Wellspring"),
    (3285, 2813, "Sunhollow"),
];

const MINECARTS: &[Stop] = &[
    (3020, 3458, "Ice mountain"),
    (2875, 3480, "White wolf foot"),
    (3140, 3504, "Trading Post"),
    (2810, 3700, "Troll highlands"),
];

const BALLOONS: &[Stop] = &[
    (2808, 3356, "Holy Isle"),
    (2940, 3420, "Druidmere"),
    (2924, 3303, "Crafters' Guild"),
    (3298, 3481, "Ashford"),
    (2462, 3108, "Castle of war"),
    (2480, 3490, "Gnome stronghold"),
];

const OBELISKS: &[Stop] = &[
    (3156, 3620, "Obelisk (level 13)"),
    (3227, 3667, "Obelisk (level 19)"),
    (3035, 3732, "Obelisk (level 27)"),
    (3106, 3794, "Obelisk (level 35)"),
    (2980, 3866, "Obelisk (level 44)"),
    (3307, 3916, "Obelisk (level 50)"),
];

const LEVERS: &[Stop] = &[
    (3090, 3475, "Edgemere lever"),
    (2561, 3311, "Ardenmoor lever"),
    // Each town lever only goes here and back (`rules::transport::destinations`).
    (3154, 3924, crate::rules::transport::KEEP_LEVER),
];

pub fn build(b: &mut Builder) {
    for &(net, (ax, ay, an), (bx, by, bn), cost) in SHIP_PAIRS {
        stop(b, K::Gangplank, ax, ay, an, net, cost);
        stop(b, K::Gangplank, bx, by, bn, net, cost);
    }
    let networks: [(&[Stop], K, &'static str, u32); 10] = [
        (CHARTER, K::Gangplank, "Charter ships", 200),
        (SPIRIT_TREES, K::SpiritTree, "Spirit trees", 0),
        (FAIRY_RINGS, K::FairyRing, "Fairy rings", 0),
        (GLIDERS, K::Glider, "Treetop gliders", 50),
        (CANOES, K::Canoe, "Canoes", 0),
        (CARPETS, K::Carpet, "Magic carpets", 200),
        (MINECARTS, K::Minecart, "Minecarts", 20),
        (BALLOONS, K::Balloon, "Balloons", 100),
        (OBELISKS, K::Obelisk, "Obelisks", 0),
        (LEVERS, K::Lever, "Levers", 0),
    ];
    for (stops, kind, net, cost) in networks {
        for &(x, y, name) in stops {
            stop(b, kind, x, y, name, net, cost);
        }
    }
    // The wizards' portal: a standing stone by Tidewatch Tower opens onto the
    // Shimmering Glade under the mountains.
    let tower = near(b, at(3109, 3160));
    let glade = near(b, TilePos::new(1345, 1300));
    if let (Some((ta, tb)), Some((ga, gb))) = (tower, glade) {
        b.link(
            "Wizards' portal",
            K::Portal,
            ta,
            tb,
            "Tidewatch portal",
            K::Portal,
            ga,
            gb,
            "Shimmering Glade portal",
        );
    }
}
