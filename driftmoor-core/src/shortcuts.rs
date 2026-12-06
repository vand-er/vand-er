//! Agility shortcuts that cross the land's height: footholds up and over a rock ridge, a
//! narrow ledge round a rock face, a cleft to squeeze through a cave wall.
//!
//! In OSRS a shortcut is an object at each end of an obstacle. It needs an Agility level
//! (and says so when you lack it), moves you to the far side over a few ticks with its own
//! animation, and may give a little Agility XP; it saves a walk round.
//! https://oldschool.runescape.wiki/w/Shortcuts
//!
//! Ours are placed by world generation from `SPOTS`: each names its two ends, and `fit`
//! checks the terrain still matches (and slides along the obstacle a few tiles when it
//! doesn't), so the same world always gets the same shortcuts and nothing is saved.

use crate::types::TilePos;
use crate::world::Terrain;

/// What the shortcut crosses, which sets the animation and the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKind {
    /// Up one side of a rock ridge and down the other; the ends sit at different heights.
    Climb,
    /// Edging sideways along a ledge on a rock face, back to the stone.
    Ledge,
    /// Crawling through a crack in a cave wall.
    Squeeze,
}

/// Game ticks a crossing takes, during which the player can't act.
pub const CROSSING_TICKS: u8 = 4;

/// The most impassable tiles one shortcut spans.
pub const MAX_GAP: i32 = 3;

impl ShortcutKind {
    pub fn name(self) -> &'static str {
        match self {
            ShortcutKind::Climb => "Craggy footholds",
            ShortcutKind::Ledge => "Narrow ledge",
            ShortcutKind::Squeeze => "Rock cleft",
        }
    }

    pub fn action(self) -> &'static str {
        match self {
            ShortcutKind::Climb => "Clamber",
            ShortcutKind::Ledge => "Sidle-along",
            ShortcutKind::Squeeze => "Squeeze-through",
        }
    }

    /// The terrain this kind of shortcut gets you past.
    pub fn crosses(self, t: Terrain) -> bool {
        match self {
            ShortcutKind::Climb | ShortcutKind::Ledge => t == Terrain::Rock,
            ShortcutKind::Squeeze => t == Terrain::CaveWall,
        }
    }

    /// The chat line for a player below the level.
    pub fn too_low(self, level: u32) -> String {
        let what = match self {
            ShortcutKind::Climb => "clamber over these rocks",
            ShortcutKind::Ledge => "edge along this ledge",
            ShortcutKind::Squeeze => "squeeze through this cleft",
        };
        format!("You need an Agility level of {level} to {what}.")
    }

    /// The chat line once across.
    pub fn crossed(self) -> &'static str {
        match self {
            ShortcutKind::Climb => "You find your footing and clamber over the rocks.",
            ShortcutKind::Ledge => "You press your back to the stone and edge along the ledge.",
            ShortcutKind::Squeeze => "You squeeze through the narrow cleft.",
        }
    }
}

/// One placed shortcut: its two ends (walkable tiles in line, with the obstacle between).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub kind: ShortcutKind,
    /// Agility level needed to use it.
    pub level: u32,
    /// Agility XP for a crossing, in tenths.
    pub xp_tenths: u32,
    pub ends: [TilePos; 2],
}

impl Shortcut {
    /// The end across from `end` (the end nearer to it, if it isn't one).
    pub fn other_end(&self, end: TilePos) -> TilePos {
        let [a, b] = self.ends;
        if a.chebyshev_distance(end) <= b.chebyshev_distance(end) {
            b
        } else {
            a
        }
    }

    /// The tiles the obstacle covers, from `ends[0]` towards `ends[1]`.
    pub fn gap(&self) -> impl Iterator<Item = TilePos> {
        let [a, b] = self.ends;
        let (dx, dy) = ((b.x - a.x).signum(), (b.y - a.y).signum());
        let n = (b.x - a.x).abs().max((b.y - a.y).abs());
        (1..n).map(move |i| TilePos::new(a.x + dx * i, a.y + dy * i))
    }
}

/// A shortcut as listed for world generation.
pub struct Spot {
    pub kind: ShortcutKind,
    pub level: u32,
    pub xp_tenths: u32,
    pub a: (i32, i32),
    pub b: (i32, i32),
}

const fn spot(
    kind: ShortcutKind,
    level: u32,
    xp_tenths: u32,
    a: (i32, i32),
    b: (i32, i32),
) -> Spot {
    Spot {
        kind,
        level,
        xp_tenths,
        a,
        b,
    }
}

/// Every shortcut in the world. Levels and XP follow the OSRS spread: low ones near the
/// towns give a point or two, the long climbs ask more and give more.
/// https://oldschool.runescape.wiki/w/Shortcuts#List_of_shortcuts
pub const SPOTS: &[Spot] = &[
    // Through the wall between the two halves of the Ashford sewers.
    spot(ShortcutKind::Squeeze, 8, 15, (146, 1082), (150, 1082)),
    // Over the ridge north of the Frostwyrm crossing, dropping to the shore.
    spot(ShortcutKind::Climb, 18, 40, (85, 158), (89, 158)),
    // Round the crag on the troll highlands road.
    spot(ShortcutKind::Ledge, 26, 55, (565, 265), (569, 265)),
    // From the Falls of Baxa shore up the cliff to the plateau.
    spot(ShortcutKind::Climb, 34, 90, (292, 408), (296, 408)),
    // Along the rock wall west of Grukgar.
    spot(ShortcutKind::Ledge, 41, 95, (249, 783), (252, 783)),
    // Down the escarpment south of Grukgar.
    spot(ShortcutKind::Climb, 49, 120, (256, 804), (256, 807)),
    // Into the far chamber of the hole under the park.
    spot(ShortcutKind::Squeeze, 57, 100, (460, 1163), (460, 1167)),
];

/// Whether a shortcut of `kind` can run from `a` to `b`: both ends free walkable dry
/// land, in a straight line along a row or column, with 1 to `MAX_GAP` tiles between that
/// are all the kind's obstacle.
pub fn fits(
    kind: ShortcutKind,
    a: TilePos,
    b: TilePos,
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
    free: &impl Fn(TilePos) -> bool,
) -> bool {
    let end_ok =
        |p: TilePos| terrain(p).is_some_and(|t| t.is_walkable() && t != Terrain::Water) && free(p);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let n = dx.abs().max(dy.abs());
    if (dx != 0 && dy != 0) || !(2..=MAX_GAP + 1).contains(&n) || !end_ok(a) || !end_ok(b) {
        return false;
    }
    let s = Shortcut {
        kind,
        level: 0,
        xp_tenths: 0,
        ends: [a, b],
    };
    s.gap().all(|p| terrain(p).is_some_and(|t| kind.crosses(t)))
}

/// Where `spot` goes: its listed ends if the terrain fits, else the nearest parallel
/// crossing up to 3 tiles along the obstacle. None if nothing fits.
pub fn fit(
    spot: &Spot,
    terrain: &impl Fn(TilePos) -> Option<Terrain>,
    free: &impl Fn(TilePos) -> bool,
) -> Option<[TilePos; 2]> {
    let (a, b) = (
        TilePos::new(spot.a.0, spot.a.1),
        TilePos::new(spot.b.0, spot.b.1),
    );
    // Slide across the line of travel: along x for a north-south crossing, along y otherwise.
    let (sx, sy) = if a.x == b.x { (1, 0) } else { (0, 1) };
    [0, 1, -1, 2, -2, 3, -3].into_iter().find_map(|k| {
        let (a, b) = (
            TilePos::new(a.x + sx * k, a.y + sy * k),
            TilePos::new(b.x + sx * k, b.y + sy * k),
        );
        fits(spot.kind, a, b, terrain, free).then_some([a, b])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(row: &'static str) -> impl Fn(TilePos) -> Option<Terrain> {
        move |p: TilePos| {
            if p.y != 0 {
                return Some(Terrain::Grass);
            }
            row.chars().nth(p.x as usize).map(|c| match c {
                '#' => Terrain::Rock,
                'X' => Terrain::CaveWall,
                '~' => Terrain::Water,
                _ => Terrain::Grass,
            })
        }
    }

    #[test]
    fn a_climb_needs_rock_between_two_dry_ends() {
        let free = |_| true;
        let t = strip(".##.");
        assert!(fits(
            ShortcutKind::Climb,
            TilePos::new(0, 0),
            TilePos::new(3, 0),
            &t,
            &free
        ));
        assert!(!fits(
            ShortcutKind::Squeeze,
            TilePos::new(0, 0),
            TilePos::new(3, 0),
            &t,
            &free
        ));
        let t = strip(".#~.");
        assert!(!fits(
            ShortcutKind::Climb,
            TilePos::new(0, 0),
            TilePos::new(3, 0),
            &t,
            &free
        ));
        let t = strip(".####.");
        assert!(!fits(
            ShortcutKind::Climb,
            TilePos::new(0, 0),
            TilePos::new(5, 0),
            &t,
            &free
        ));
        let t = strip("~##.");
        assert!(!fits(
            ShortcutKind::Climb,
            TilePos::new(0, 0),
            TilePos::new(3, 0),
            &t,
            &free
        ));
    }

    #[test]
    fn the_far_end_is_across_from_either_side() {
        let s = Shortcut {
            kind: ShortcutKind::Climb,
            level: 1,
            xp_tenths: 0,
            ends: [TilePos::new(0, 0), TilePos::new(3, 0)],
        };
        assert_eq!(s.other_end(TilePos::new(-1, 1)), TilePos::new(3, 0));
        assert_eq!(s.other_end(TilePos::new(3, 0)), TilePos::new(0, 0));
        assert_eq!(
            s.gap().collect::<Vec<_>>(),
            [TilePos::new(1, 0), TilePos::new(2, 0)]
        );
    }
}
