//! The lay of the land: the continent and its islands, seas, rivers, mountain ranges,
//! biomes, the Blightlands, and the trunk roads that link the kingdoms.

use super::{Builder, at, hash, is_soft};
use crate::types::{MAP_WIDTH, SURFACE_H, TilePos};
use crate::world::{ObjectKind, Terrain};

/// The mainland coastline, clockwise from the far south-west (atlas coordinates).
const MAINLAND: &[(i32, i32)] = &[
    // Elven lands, west coast going north
    (2165, 3040),
    (2160, 3150),
    (2165, 3260),
    (2180, 3340),
    // up past the Arandar range to the gnome woods and the Piscatoris cape
    (2230, 3390),
    (2300, 3420),
    (2350, 3450),
    (2380, 3500),
    (2310, 3560),
    (2300, 3640),
    (2330, 3700),
    (2400, 3710),
    // north coast: barbarian outpost, the fjords, the frozen north
    (2470, 3680),
    (2530, 3600),
    (2580, 3610),
    (2620, 3670),
    (2640, 3740),
    (2680, 3800),
    (2720, 3870),
    (2760, 3930),
    (2820, 3975),
    (2950, 3988),
    (3100, 3988),
    (3250, 3988),
    (3395, 3985),
    // east of the Blightlands, then the haunted coast
    (3410, 3900),
    (3425, 3800),
    (3420, 3700),
    (3440, 3640),
    (3500, 3610),
    (3600, 3600),
    (3680, 3590),
    (3720, 3540),
    (3735, 3450),
    (3735, 3350),
    (3715, 3250),
    (3690, 3180),
    (3620, 3150),
    (3560, 3130),
    // the desert's east coast to the bottom of the map
    (3530, 3050),
    (3535, 2950),
    (3525, 2850),
    (3520, 2760),
    (3515, 2690),
    (3160, 2690),
    // the desert's west coast, then the swamp coast heading west
    (3150, 2800),
    (3155, 2950),
    (3200, 3050),
    (3250, 3120),
    (3262, 3150),
    (3240, 3148),
    (3200, 3145),
    (3150, 3150),
    (3100, 3170),
    (3060, 3185),
    // the mudflat point
    (3020, 3175),
    (3005, 3110),
    (2985, 3115),
    (2985, 3190),
    // the west coast of the white kingdom, into the great bay
    (2950, 3195),
    (2910, 3210),
    (2885, 3240),
    (2895, 3300),
    (2890, 3360),
    (2880, 3415),
    (2850, 3422),
    (2800, 3420),
    (2765, 3405),
    // down the bay's west shore to the southern ports
    (2745, 3350),
    (2725, 3290),
    (2705, 3220),
    (2690, 3165),
    (2660, 3135),
    (2620, 3125),
    // the ogre hills
    (2580, 3070),
    (2620, 3020),
    (2640, 2960),
    (2610, 2900),
    (2540, 2860),
    (2470, 2890),
    // the elven south coast
    (2420, 2970),
    (2350, 3000),
    (2270, 3010),
    (2200, 3020),
];

/// The jungle isle south of the bay.
const JUNGLE_ISLE: &[(i32, i32)] = &[
    (2745, 3230),
    (2810, 3245),
    (2870, 3215),
    (2930, 3190),
    (2965, 3160),
    (2955, 3120),
    (2920, 3080),
    (2905, 2990),
    (2890, 2905),
    (2830, 2875),
    (2765, 2895),
    (2740, 2990),
    (2735, 3100),
];

/// The Blightlands, in atlas coordinates.
pub const BLIGHT: (i32, i32, i32, i32) = (2946, 3521, 3392, 3985);

pub fn paint(b: &mut Builder) {
    // ------------------------------------------------------------ land and sea
    b.polygon_atlas(MAINLAND, Terrain::Grass);
    b.polygon_atlas(JUNGLE_ISLE, Terrain::DarkGrass);
    for (cx, cy, rx, ry, t) in [
        (2840, 3275, 26, 22, Terrain::Grass), // the dragon's isle in the bay
        (2836, 3362, 32, 30, Terrain::Grass), // the holy isle
        (2760, 2745, 55, 42, Terrain::DarkGrass), // the monkey atoll
        (3720, 3010, 60, 50, Terrain::Grass), // the pirate isle off the desert
        (3765, 3790, 70, 90, Terrain::Grass), // the fossil isle
        (2530, 3752, 26, 24, Terrain::Snow),  // the dagannoth isle
        (2560, 3875, 46, 34, Terrain::Grass), // the kingdom isles
        (2290, 3790, 34, 28, Terrain::Snow),  // the frostwyrm isle
        (2192, 2985, 16, 14, Terrain::Swamp), // the serpent's shrine
    ] {
        let c = at(cx, cy);
        b.blob(c, rx * 4 / 5, ry * 4 / 5, t, false);
    }

    // ------------------------------------------------------------ biomes
    // The desert, fenced off from the green lands.
    let desert: Vec<TilePos> = [
        (3268, 3330),
        (3400, 3330),
        (3420, 3200),
        (3530, 3150),
        (3530, 2690),
        (3160, 2690),
        (3150, 2800),
        (3155, 2950),
        (3200, 3050),
        (3250, 3120),
        (3262, 3150),
        (3268, 3150),
    ]
    .iter()
    .map(|&(x, y)| at(x, y))
    .collect();
    paint_ground_polygon(b, &desert, Terrain::Sand);
    // The haunted lands east of the holy river: dark grass and two great swamps.
    paint_ground_polygon(b, &haunted_lands(), Terrain::DarkGrass);
    b.blob(at(3460, 3395), 36, 48, Terrain::Swamp, true);
    b.blob(at(3525, 3215), 48, 26, Terrain::Swamp, true);
    // Elven forest west of the Arandar range; the gnome woods; the swamp south of the castle.
    let elven: Vec<TilePos> = [(2160, 3020), (2335, 3020), (2345, 3440), (2160, 3440)]
        .iter()
        .map(|&(x, y)| at(x, y))
        .collect();
    paint_ground_polygon(b, &elven, Terrain::DarkGrass);
    b.blob(at(2215, 3080), 30, 22, Terrain::Swamp, true);
    b.blob(at(2450, 3450), 50, 55, Terrain::DarkGrass, true);
    b.blob(at(3205, 3175), 34, 20, Terrain::Swamp, true);
    b.blob(at(2565, 2925), 30, 22, Terrain::Swamp, true);
    // The frozen north and the troll highlands.
    for y in at(0, 3985).y..=at(0, 3690).y {
        for x in at(2600, 0).x..=at(2945, 0).x {
            let p = TilePos::new(x, y);
            let edge = at(0, 3690).y - y;
            if edge > 24 || hash(x, y) % 24 < edge as u32 {
                b.ground(p, Terrain::Snow);
            }
        }
    }
    for y in at(0, 3760).y..=at(0, 3580).y {
        for x in at(2820, 0).x..=at(2945, 0).x {
            if hash(x * 3, y) % 3 == 0 {
                b.ground(TilePos::new(x, y), Terrain::Snow);
            }
        }
    }

    // ------------------------------------------------------------ the Blightlands
    let (wx0, wy0, wx1, wy1) = BLIGHT;
    let (a, c) = (at(wx0, wy1), at(wx1, wy0));
    for y in a.y..=c.y {
        for x in a.x..=c.x {
            let p = TilePos::new(x, y);
            if b.get(p) != Some(Terrain::Water) {
                b.set(p, Terrain::BlightAsh);
            }
        }
    }
    for x in a.x..=c.x {
        b.set(TilePos::new(x, c.y + 1), Terrain::BlightDitch);
    }
    // Lava fields in the far north.
    for (cx, cy, rx, ry) in [
        (3060, 3860, 18, 14),
        (3200, 3830, 14, 10),
        (3110, 3790, 8, 6),
        (3330, 3900, 10, 8),
    ] {
        b.blob(at(cx, cy), rx, ry, Terrain::Lava, false);
    }

    // ------------------------------------------------------------ rivers and lakes
    // The castle river, from its spring north of the farms to the southern sea.
    b.river_atlas(
        &[
            (3250, 3345),
            (3247, 3300),
            (3245, 3260),
            (3241, 3220),
            (3240, 3180),
            (3240, 3146),
        ],
        4,
    );
    b.blob(at(3250, 3350), 7, 6, Terrain::Water, false);
    // The holy river and its desert course.
    b.river_atlas(
        &[
            (3398, 3600),
            (3404, 3540),
            (3410, 3480),
            (3422, 3400),
            (3436, 3310),
            (3440, 3220),
            (3428, 3120),
            (3420, 3040),
            (3428, 2960),
            (3432, 2890),
            (3455, 2790),
            (3475, 2690),
        ],
        5,
    );
    // The western city's river.
    b.river_atlas(
        &[
            (2588, 3430),
            (2588, 3370),
            (2590, 3320),
            (2586, 3260),
            (2596, 3190),
            (2602, 3128),
        ],
        4,
    );
    // Elven rivers.
    b.river_atlas(
        &[
            (2245, 3420),
            (2258, 3330),
            (2262, 3220),
            (2246, 3110),
            (2238, 3015),
        ],
        3,
    );
    // Lakes: the fishing contest lake, the fjord lake, the gnome lake, the white kingdom pond.
    for (cx, cy, rx, ry) in [
        (2638, 3430, 10, 8),
        (2722, 3700, 14, 10),
        (2420, 3470, 6, 5),
        (2990, 3340, 5, 4),
        (3080, 3330, 4, 4),
    ] {
        b.blob(at(cx, cy), rx, ry, Terrain::Water, false);
    }

    // ------------------------------------------------------------ mountains
    // The white wolf range between the white kingdom and the bay towns (one pass).
    b.ridge(
        &[at(2852, 3428), at(2850, 3500), at(2858, 3580)],
        12,
        &[at(2851, 3492)],
    );
    // The Arandar range between the western kingdom and the elven lands (one pass).
    b.ridge(
        &[
            at(2336, 3030),
            at(2338, 3200),
            at(2342, 3330),
            at(2350, 3445),
        ],
        10,
        &[at(2339, 3290)],
    );
    // The wall of peaks west of the Blightlands.
    b.ridge(&[at(2940, 3522), at(2940, 3985)], 6, &[]);
    // The troll highlands: craggy outcrops.
    for (cx, cy, rx, ry) in [
        (2840, 3620, 10, 8),
        (2880, 3660, 12, 9),
        (2920, 3610, 8, 10),
        (2850, 3720, 14, 10),
        (2930, 3700, 7, 12),
    ] {
        b.blob(at(cx, cy), rx, ry, Terrain::Rock, false);
    }
    // The ice mountain north of the white kingdom.
    b.blob(at(3008, 3486), 12, 10, Terrain::Rock, false);
    b.ellipse_ground(at(3008, 3486), 18, 16, Terrain::Snow);
    // Fjord peaks.
    b.ridge(
        &[at(2765, 3660), at(2785, 3760), at(2830, 3850)],
        9,
        &[at(2785, 3760)],
    );
    // Hills in the ogre lands and the desert.
    for (cx, cy, rx, ry) in [
        (2520, 2960, 6, 5),
        (2600, 2990, 5, 4),
        (3370, 3050, 7, 5),
        (3480, 2800, 8, 6),
        (3250, 2850, 6, 6),
    ] {
        b.blob(at(cx, cy), rx, ry, Terrain::Rock, false);
    }

    // ------------------------------------------------------------ desert fences
    // The border fence with a toll gate, and the pass fence further south.
    let fence_x = at(3268, 0).x;
    for y in at(0, 3330).y..=at(0, 3150).y {
        let gate = at(0, 3227).y;
        if (y - gate).abs() > 1 {
            b.block(TilePos::new(fence_x, y), Terrain::Fence);
        }
    }
    let pass_y = at(0, 3117).y;
    for x in at(3262, 0).x..=at(3426, 0).x {
        let gate = at(3304, 0).x;
        if (x - gate).abs() > 1 {
            b.block(TilePos::new(x, pass_y), Terrain::Fence);
        }
    }

    // ------------------------------------------------------------ trunk roads
    for road in TRUNK_ROADS {
        b.road_atlas(road, 3);
    }
}

/// Roads between the kingdoms' towns (atlas coordinates).
const TRUNK_ROADS: &[&[(i32, i32)]] = &[
    // castle town north to the great city
    &[(3226, 3236), (3232, 3290), (3224, 3350), (3212, 3384)],
    // castle town west to the market village
    &[(3204, 3219), (3150, 3232), (3105, 3245)],
    // market village to the white kingdom's east gate, and to the port
    &[(3080, 3260), (3060, 3300), (3040, 3335), (3008, 3352)],
    &[(3070, 3238), (3040, 3216)],
    // port to the cottages, cottages to the white kingdom
    &[(3020, 3215), (2960, 3214)],
    &[(2960, 3222), (2962, 3280), (2965, 3330)],
    // white kingdom north to the druid village and the warrior town
    &[
        (2950, 3395),
        (2920, 3425),
        (2900, 3445),
        (2898, 3500),
        (2900, 3535),
    ],
    // white kingdom east to the barbarian camp, on to the edge village and the city
    &[
        (3008, 3385),
        (3050, 3410),
        (3082, 3420),
        (3092, 3470),
        (3094, 3486),
    ],
    &[(3085, 3425), (3130, 3430), (3176, 3430)],
    &[(3100, 3490), (3140, 3490), (3165, 3486), (3180, 3468)],
    // the great city east to the holy temple, then the haunted village and the ghost port
    &[
        (3288, 3430),
        (3330, 3448),
        (3380, 3470),
        (3410, 3486),
        (3450, 3488),
        (3490, 3486),
    ],
    &[(3510, 3486), (3600, 3495), (3660, 3492)],
    // haunted village south through the swamp to the bog town and the river town
    &[
        (3488, 3460),
        (3478, 3400),
        (3486, 3330),
        (3489, 3290),
        (3498, 3220),
    ],
    // castle town east through the toll gate to the desert city, and south through the pass
    &[(3240, 3226), (3268, 3227), (3285, 3205), (3293, 3180)],
    &[(3300, 3170), (3304, 3120), (3330, 3040), (3355, 2980)],
    &[(3365, 2965), (3400, 2920), (3428, 2895)],
    &[(3352, 2965), (3320, 2880), (3292, 2790)],
    // over the white wolf pass to the bay towns, the seer village and the knights' castle
    &[
        (2895, 3450),
        (2870, 3480),
        (2851, 3492),
        (2830, 3470),
        (2812, 3442),
    ],
    &[(2800, 3440), (2760, 3460), (2728, 3484), (2757, 3477)],
    // seer village south to the western city, then the walled town
    &[(2715, 3470), (2700, 3420), (2680, 3360), (2665, 3310)],
    &[(2640, 3290), (2620, 3240), (2610, 3150), (2604, 3098)],
    // walled town west to the castle of war
    &[(2580, 3092), (2500, 3090), (2442, 3090)],
    // the western city west through the Arandar pass into the elven lands
    &[
        (2560, 3300),
        (2480, 3298),
        (2400, 3292),
        (2339, 3290),
        (2300, 3260),
        (2290, 3200),
    ],
    // seer village to the gnome stronghold, and north to the fjord town
    &[(2700, 3490), (2600, 3480), (2500, 3460), (2470, 3440)],
    &[(2715, 3500), (2700, 3560), (2672, 3620), (2660, 3655)],
    // warrior town to the troll highlands
    &[(2900, 3545), (2880, 3590), (2870, 3640)],
    // the western city to the witch's harbour and the southern port
    &[(2680, 3290), (2718, 3285)],
    &[(2640, 3260), (2660, 3190), (2665, 3165)],
];

/// The haunted lands east of the holy river, in atlas coordinates.
const HAUNTED_LANDS: [(i32, i32); 5] = [
    (3402, 3600),
    (3740, 3600),
    (3740, 3150),
    (3420, 3170),
    (3430, 3330),
];

fn haunted_lands() -> Vec<TilePos> {
    HAUNTED_LANDS.iter().map(|&(x, y)| at(x, y)).collect()
}

/// Whether `pos` lies in the haunted lands east of the holy river: the dark grass and
/// swamps round the ghost port and the vampire towns. Drawing uses it to wither trees.
pub fn in_haunted_lands(pos: TilePos) -> bool {
    inside_polygon(&haunted_lands(), pos)
}

/// Whether the middle of tile `pos` is inside the polygon `pts` (even-odd rule, the
/// same test `paint_ground_polygon` fills by).
fn inside_polygon(pts: &[TilePos], pos: TilePos) -> bool {
    let (fx, fy) = (pos.x as f32 + 0.5, pos.y as f32 + 0.5);
    let mut inside = false;
    for i in 0..pts.len() {
        let (a, c) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ay, cy) = (a.y as f32, c.y as f32);
        if (ay <= fy && cy > fy) || (cy <= fy && ay > fy) {
            let x = a.x as f32 + (fy - ay) / (cy - ay) * (c.x - a.x) as f32;
            if fx < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Paint ground (not water) inside a polygon.
fn paint_ground_polygon(b: &mut Builder, pts: &[TilePos], t: Terrain) {
    let y0 = pts.iter().map(|p| p.y).min().unwrap().max(0);
    let y1 = pts.iter().map(|p| p.y).max().unwrap().min(SURFACE_H - 1);
    for y in y0..=y1 {
        let fy = y as f32 + 0.5;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..pts.len() {
            let (a, c) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ay, cy) = (a.y as f32, c.y as f32);
            if (ay <= fy && cy > fy) || (cy <= fy && ay > fy) {
                xs.push(a.x as f32 + (fy - ay) / (cy - ay) * (c.x - a.x) as f32);
            }
        }
        xs.sort_by(|a, c| a.partial_cmp(c).unwrap());
        for pair in xs.chunks(2) {
            if let [xa, xb] = pair {
                for x in xa.round() as i32..xb.round() as i32 {
                    b.ground(TilePos::new(x, y), t);
                }
            }
        }
    }
}

/// Final touches: beaches along the coasts, then scattered trees and boulders.
pub fn decorate(b: &mut Builder) {
    // Beaches: land next to the sea becomes sand (not in the north or the Blightlands).
    let mut beach = Vec::new();
    for y in 1..SURFACE_H - 1 {
        for x in 1..MAP_WIDTH - 1 {
            let p = TilePos::new(x, y);
            if matches!(b.get(p), Some(Terrain::Grass | Terrain::DarkGrass)) {
                let near_water = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| b.get(TilePos::new(x + dx, y + dy)) == Some(Terrain::Water));
                if near_water && hash(x, y) % 5 != 0 {
                    beach.push(p);
                }
            }
        }
    }
    for p in beach {
        b.ground(p, Terrain::Sand);
    }
    // Scattered trees and boulders.
    for y in 0..SURFACE_H {
        for x in 0..MAP_WIDTH {
            let p = TilePos::new(x, y);
            let Some(t) = b.get(p) else { continue };
            if !is_soft(t) || b.is_reserved(p) {
                continue;
            }
            let h = hash(x * 5 + 1, y * 3 + 7) % 1000;
            match t {
                Terrain::Grass if h < 10 => {
                    b.scenery(p, ObjectKind::Tree);
                }
                Terrain::Grass if h < 13 => {
                    b.scenery(p, ObjectKind::OakTree);
                }
                Terrain::DarkGrass if h < 55 => {
                    b.scenery(
                        p,
                        if h % 9 == 0 {
                            ObjectKind::OakTree
                        } else {
                            ObjectKind::Tree
                        },
                    );
                }
                Terrain::Swamp if h < 18 => {
                    b.scenery(p, ObjectKind::WillowTree);
                }
                Terrain::Snow if h < 6 => {
                    b.scenery(p, ObjectKind::Tree);
                }
                Terrain::BlightAsh | Terrain::Sand if h < 3 => {
                    b.block(p, Terrain::Rock);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_haunted_lands_lie_east_of_the_holy_river() {
        // The ghost port and the swamp towns are inside; the river towns to the west,
        // the far north and the desert are not.
        assert!(in_haunted_lands(at(3600, 3400)));
        assert!(in_haunted_lands(at(3480, 3220)));
        assert!(!in_haunted_lands(at(3200, 3400)));
        assert!(!in_haunted_lands(at(3600, 3700)));
        assert!(!in_haunted_lands(at(3300, 3000)));
        // The middle of the painted polygon is inside.
        let pts = haunted_lands();
        let mid = TilePos::new(
            pts.iter().map(|p| p.x).sum::<i32>() / pts.len() as i32,
            pts.iter().map(|p| p.y).sum::<i32>() / pts.len() as i32,
        );
        assert!(in_haunted_lands(mid));
    }
}
