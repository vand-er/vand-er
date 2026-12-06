//! Roofs over buildings. World generation records one per building (`Builder::building`,
//! `Builder::tower`); the renderer draws them and hides the one over the player, or all of
//! them with the "Hide roofs" setting. Roofs are drawing only: they never block anything.
//! https://oldschool.runescape.wiki/w/Settings ("Hide roofs": selectively or always)

use crate::types::TilePos;

/// How a roof is built. Its colours (and a house roof's covering: tiles, slate, thatch,
/// turf or flat, by region) come from the renderer's palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoofStyle {
    /// A gable over a timber house, covered the way its region roofs houses.
    Gable,
    /// A flat stone roof behind a low parapet, over a stone hall or bank.
    Flat,
    /// A cone over a small round tower.
    Spire,
    /// A castle keep: a flat stone roof on tall crenellated walls (tile walls round the
    /// rectangle), with a tower on each corner and a gatehouse over each gateway in the
    /// walls. https://oldschool.runescape.wiki/w/Lumbridge_Castle
    Keep,
}

/// One building's roof, over the tiles `min..=max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roof {
    pub min: TilePos,
    pub max: TilePos,
    pub style: RoofStyle,
}

impl Roof {
    /// The roof over the rectangle from `a` to `b` (either corners).
    pub fn new(a: TilePos, b: TilePos, style: RoofStyle) -> Self {
        Roof {
            min: TilePos::new(a.x.min(b.x), a.y.min(b.y)),
            max: TilePos::new(a.x.max(b.x), a.y.max(b.y)),
            style,
        }
    }

    /// Whether `p` stands under this roof (a spire covers its tower's round floor).
    pub fn covers(&self, p: TilePos) -> bool {
        let inside =
            (self.min.x..=self.max.x).contains(&p.x) && (self.min.y..=self.max.y).contains(&p.y);
        if !inside || self.style != RoofStyle::Spire {
            return inside;
        }
        let r = (self.max.x - self.min.x) as f32 / 2.0;
        let (cx, cy) = (self.min.x as f32 + r, self.min.y as f32 + r);
        ((p.x as f32 - cx).powi(2) + (p.y as f32 - cy).powi(2)).sqrt() < r + 0.5
    }

    /// Whether `p` lies on the roof's rim: the ring of tiles its walls stand on.
    pub fn on_rim(&self, p: TilePos) -> bool {
        let inside =
            (self.min.x..=self.max.x).contains(&p.x) && (self.min.y..=self.max.y).contains(&p.y);
        inside && (p.x == self.min.x || p.x == self.max.x || p.y == self.min.y || p.y == self.max.y)
    }

    /// Whether `p` is one of the roof's four corner tiles.
    pub fn is_corner(&self, p: TilePos) -> bool {
        (p.x == self.min.x || p.x == self.max.x) && (p.y == self.min.y || p.y == self.max.y)
    }

    /// Whether this roof lies wholly over `other`'s rectangle.
    pub fn contains(&self, other: &Roof) -> bool {
        self.min.x <= other.min.x
            && self.min.y <= other.min.y
            && self.max.x >= other.max.x
            && self.max.y >= other.max.y
    }

    /// Whether the roof is drawn for a player on `player`: hidden while they stand under
    /// it (selective), or always when `hide_all` (the "Hide roofs" setting) is on.
    pub fn shown(&self, player: TilePos, hide_all: bool) -> bool {
        !hide_all && !self.covers(player)
    }
}

/// The style of roof a building with walls of `material` gets (None for pens).
pub fn style_for(material: crate::walls::Material) -> Option<RoofStyle> {
    use crate::walls::Material;
    match material {
        Material::Timber => Some(RoofStyle::Gable),
        Material::Stone => Some(RoofStyle::Flat),
        Material::Fence => None,
    }
}

/// Add `roof` to `roofs`, keeping one roof per building: a room inside a roofed hall
/// shares the hall's roof, and a hall built round earlier rooms takes their place.
pub fn add(roofs: &mut Vec<Roof>, roof: Roof) {
    if roofs.iter().any(|r| r.contains(&roof)) {
        return;
    }
    roofs.retain(|r| !roof.contains(r));
    roofs.push(roof);
}

/// The biggest floor (in tiles) a house built of tile walls can have and still be roofed.
const MAX_TILE_HOUSE: usize = 300;

/// Roofs for the older houses built of tile walls (`Terrain::HouseWall` round a wooden or
/// stone floor), which `Builder::building` did not record: each room of floor (not already
/// under a roof in `roofs`) that fills a rectangle walled on most of its border gets a
/// roof over it and its walls. Round huts and open yards are left as they are.
pub fn tile_houses(
    tiles: &[crate::world::Terrain],
    width: i32,
    height: i32,
    roofs: &[Roof],
) -> Vec<Roof> {
    use crate::world::Terrain;
    let at = |x: i32, y: i32| {
        (x >= 0 && y >= 0 && x < width && y < height).then(|| tiles[(y * width + x) as usize])
    };
    let wall = |x: i32, y: i32| at(x, y) == Some(Terrain::HouseWall);
    // A doorway: a gap of up to three tiles in a straight run of wall, which a room stops
    // at (else a house would join the paving its door opens onto).
    let doorway = |x: i32, y: i32| {
        [(1, 0), (0, 1)].iter().any(|&(dx, dy)| {
            let near = |sign: i32| (1..=3).find(|&k| wall(x + sign * k * dx, y + sign * k * dy));
            let (Some(a), Some(b)) = (near(-1), near(1)) else {
                return false;
            };
            wall(x - (a + 1) * dx, y - (a + 1) * dy) || wall(x + (b + 1) * dx, y + (b + 1) * dy)
        })
    };
    let floor = |i: usize| {
        let (x, y) = (i as i32 % width, i as i32 / width);
        matches!(
            tiles[i],
            Terrain::WoodFloor | Terrain::StoneFloor | Terrain::DirtPath
        ) && !doorway(x, y)
    };
    let built = |i: &&usize| matches!(tiles[**i], Terrain::WoodFloor | Terrain::StoneFloor);
    let mut seen = vec![false; tiles.len()];
    let mut found = Vec::new();
    for start in 0..tiles.len() {
        if seen[start] || !floor(start) {
            continue;
        }
        // The room: the floor joined to this tile (a road may cross an old house's floor).
        let mut room = vec![start];
        seen[start] = true;
        let mut k = 0;
        while k < room.len() {
            let i = room[k] as i32;
            k += 1;
            let (x, y) = (i % width, i / width);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if at(x + dx, y + dy).is_some() {
                    let j = ((y + dy) * width + x + dx) as usize;
                    if !seen[j] && floor(j) {
                        seen[j] = true;
                        room.push(j);
                    }
                }
            }
        }
        if room.len() > MAX_TILE_HOUSE
            || room.len() < 4
            || room.iter().filter(built).count() * 2 < room.len()
        {
            continue;
        }
        let pos = |i: &usize| TilePos::new(*i as i32 % width, *i as i32 / width);
        let tiles_in: Vec<TilePos> = room.iter().map(pos).collect();
        // Its rectangle, without the doorways (a row or column of one or two tiles).
        let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for p in &tiles_in {
            (x0, x1, y0, y1) = (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y));
        }
        let row = |y: i32| tiles_in.iter().filter(|p| p.y == y).count();
        let col = |x: i32| tiles_in.iter().filter(|p| p.x == x).count();
        if y1 > y0 + 1 && row(y0) <= 2 {
            y0 += 1;
        }
        if y1 > y0 + 1 && row(y1) <= 2 {
            y1 -= 1;
        }
        if x1 > x0 + 1 && col(x0) <= 2 {
            x0 += 1;
        }
        if x1 > x0 + 1 && col(x1) <= 2 {
            x1 -= 1;
        }
        let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize;
        let inside = tiles_in
            .iter()
            .filter(|p| (x0..=x1).contains(&p.x) && (y0..=y1).contains(&p.y))
            .count();
        // Walls on most of the ring round it.
        let ring: Vec<(i32, i32)> = (x0 - 1..=x1 + 1)
            .flat_map(|x| [(x, y0 - 1), (x, y1 + 1)])
            .chain((y0..=y1).flat_map(|y| [(x0 - 1, y), (x1 + 1, y)]))
            .collect();
        let walls = ring
            .iter()
            .filter(|&&(x, y)| at(x, y) == Some(Terrain::HouseWall))
            .count();
        if inside * 10 < area * 9 || walls * 10 < ring.len() * 7 {
            continue;
        }
        let roof = Roof::new(
            TilePos::new(x0 - 1, y0 - 1),
            TilePos::new(x1 + 1, y1 + 1),
            RoofStyle::Gable,
        );
        let centre = TilePos::new((x0 + x1) / 2, (y0 + y1) / 2);
        if roofs
            .iter()
            .chain(found.iter())
            .any(|r: &Roof| r.covers(centre))
        {
            continue;
        }
        found.push(roof);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roof_hides_while_you_stand_under_it_or_always_when_set() {
        let roof = Roof::new(TilePos::new(14, 10), TilePos::new(10, 13), RoofStyle::Gable);
        assert!(roof.covers(TilePos::new(10, 10)) && roof.covers(TilePos::new(14, 13)));
        assert!(!roof.covers(TilePos::new(15, 12)) && !roof.covers(TilePos::new(12, 9)));
        assert!(roof.shown(TilePos::new(12, 15), false));
        assert!(!roof.shown(TilePos::new(12, 12), false));
        assert!(!roof.shown(TilePos::new(12, 15), true));
    }

    #[test]
    fn a_spire_covers_its_round_floor_not_the_corners() {
        let roof = Roof::new(TilePos::new(7, 7), TilePos::new(13, 13), RoofStyle::Spire);
        assert!(roof.covers(TilePos::new(10, 10)) && roof.covers(TilePos::new(10, 7)));
        assert!(!roof.covers(TilePos::new(7, 7)));
    }

    #[test]
    fn rooms_share_their_halls_roof() {
        let mut roofs = Vec::new();
        let room = Roof::new(TilePos::new(2, 2), TilePos::new(5, 5), RoofStyle::Flat);
        let hall = Roof::new(TilePos::new(0, 0), TilePos::new(9, 9), RoofStyle::Flat);
        add(&mut roofs, room);
        add(&mut roofs, hall);
        add(
            &mut roofs,
            Roof::new(TilePos::new(6, 6), TilePos::new(9, 9), RoofStyle::Flat),
        );
        assert_eq!(roofs, vec![hall]);
    }

    #[test]
    fn an_old_tile_walled_house_gets_a_roof_and_a_yard_does_not() {
        use crate::world::Terrain;
        let (w, h) = (30, 20);
        let mut tiles = vec![Terrain::Grass; (w * h) as usize];
        let mut set = |x: i32, y: i32, t: Terrain| tiles[(y * w + x) as usize] = t;
        // A house: walls from (2, 2) to (9, 7), a wooden floor inside, a doorway south.
        for y in 2..=7 {
            for x in 2..=9 {
                let edge = x == 2 || x == 9 || y == 2 || y == 7;
                set(
                    x,
                    y,
                    if edge {
                        Terrain::HouseWall
                    } else {
                        Terrain::WoodFloor
                    },
                );
            }
        }
        set(5, 7, Terrain::WoodFloor);
        // A wooden deck with no walls round it.
        for y in 10..=14 {
            for x in 2..=8 {
                set(x, y, Terrain::WoodFloor);
            }
        }
        // A stone-floored house whose three-wide doorway opens onto paving.
        for y in 0..h {
            for x in 12..w {
                set(x, y, Terrain::StoneFloor);
            }
        }
        for y in 2..=7 {
            for x in 14..=22 {
                if x == 14 || x == 22 || y == 2 || (y == 7 && !(17..=19).contains(&x)) {
                    set(x, y, Terrain::HouseWall);
                }
            }
        }
        let found = tile_houses(&tiles, w, h, &[]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(
            (found[1].min, found[1].max),
            (TilePos::new(14, 2), TilePos::new(22, 7))
        );
        assert_eq!(
            (found[0].min, found[0].max),
            (TilePos::new(2, 2), TilePos::new(9, 7))
        );
        // A house already roofed is not roofed twice.
        assert!(tile_houses(&tiles, w, h, &found).is_empty());
    }
}
