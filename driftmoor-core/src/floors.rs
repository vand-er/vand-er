//! Upper floors of buildings: OSRS's height levels (planes) 1 to 3.
//!
//! OSRS keeps four planes (0-3) on the same x/y grid; stairs and ladders move you one
//! plane up or down at the same or an adjacent tile, and a ladder or staircase on a
//! middle floor offers both Climb-up and Climb-down.
//! https://oldschool.runescape.wiki/w/Staircase
//! https://oldschool.runescape.wiki/w/Ladder
//!
//! Driftmoor's tiles stay 2D: each upper floor is a rectangle in the underground band
//! (`at`) that stands for the building's footprint on the surface (`ground_min` to
//! `ground_max`), one-to-one. `ground_of` maps a floor tile to the surface tile under
//! it, so the renderer draws the floor over its building at `plane * FLOOR_HEIGHT`,
//! music and place names follow the building, and each floor is its own part of the
//! map (`worldgen::area_id`). The floors are a fixed table so that position-only
//! helpers (`area_id`, `ground_of`) need no world.

use crate::types::TilePos;

/// How far above the ground one plane is drawn, in tiles (walls are 2.2 high).
pub const FLOOR_HEIGHT: f32 = 3.0;

/// The footprint a floor covers inside its rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// The whole rectangle; its outer ring is the wall.
    Rect,
    /// The circle that fills the (square) rectangle, like `Builder::tower`.
    Round,
}

/// One storey above the ground floor of a building.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpperFloor {
    /// The building's name (the same for each of its floors).
    pub building: &'static str,
    /// What the corner of the screen says up here.
    pub name: &'static str,
    /// 1 to 3.
    pub plane: u8,
    pub ground_min: TilePos,
    pub ground_max: TilePos,
    /// The floor's north-west tile in the underground band (stands for `ground_min`).
    pub at: TilePos,
    pub shape: Shape,
}

const fn t(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y)
}

/// Every upper floor in the world. Their rectangles lie in the free strip at the top
/// of Morytania's underground block (y 1240..1275), well apart.
pub const FLOORS: &[UpperFloor] = &[
    UpperFloor {
        building: "Tower of Torment",
        name: "Tower of Torment, first floor",
        plane: 1,
        ground_min: t(1005, 349),
        ground_max: t(1027, 371),
        at: t(290, 1242),
        shape: Shape::Round,
    },
    UpperFloor {
        building: "Tower of Torment",
        name: "Tower of Torment, second floor",
        plane: 2,
        ground_min: t(1005, 349),
        ground_max: t(1027, 371),
        at: t(325, 1242),
        shape: Shape::Round,
    },
    UpperFloor {
        building: "Tower of Torment",
        name: "Tower of Torment, top floor",
        plane: 3,
        ground_min: t(1005, 349),
        ground_max: t(1027, 371),
        at: t(360, 1242),
        shape: Shape::Round,
    },
    UpperFloor {
        building: "Millbrook Castle",
        name: "Millbrook Castle, first floor",
        plane: 1,
        ground_min: t(830, 609),
        ground_max: t(846, 627),
        at: t(395, 1242),
        shape: Shape::Rect,
    },
    UpperFloor {
        building: "Millbrook Castle",
        name: "Millbrook Castle, second floor",
        plane: 2,
        ground_min: t(830, 609),
        ground_max: t(846, 627),
        at: t(425, 1242),
        shape: Shape::Rect,
    },
];

impl UpperFloor {
    /// The floor's south-east tile in the band.
    pub const fn at_max(&self) -> TilePos {
        TilePos::new(
            self.at.x + self.ground_max.x - self.ground_min.x,
            self.at.y + self.ground_max.y - self.ground_min.y,
        )
    }
    /// Is `p` (a band tile) inside this floor's rectangle?
    pub fn contains(&self, p: TilePos) -> bool {
        let m = self.at_max();
        (self.at.x..=m.x).contains(&p.x) && (self.at.y..=m.y).contains(&p.y)
    }
    /// Is surface tile `g` under this floor's rectangle?
    pub fn covers(&self, g: TilePos) -> bool {
        (self.ground_min.x..=self.ground_max.x).contains(&g.x)
            && (self.ground_min.y..=self.ground_max.y).contains(&g.y)
    }
    /// The surface tile under band tile `p`.
    pub fn to_ground(&self, p: TilePos) -> TilePos {
        TilePos::new(
            p.x - self.at.x + self.ground_min.x,
            p.y - self.at.y + self.ground_min.y,
        )
    }
    /// The band tile above surface tile `g`.
    pub fn from_ground(&self, g: TilePos) -> TilePos {
        TilePos::new(
            g.x - self.ground_min.x + self.at.x,
            g.y - self.ground_min.y + self.at.y,
        )
    }
    /// How far the band rectangle sits from the footprint, in tiles (band - ground).
    pub fn offset(&self) -> (i32, i32) {
        (self.at.x - self.ground_min.x, self.at.y - self.ground_min.y)
    }
    /// Is surface tile `g` part of the room (not its wall, not outside)?
    pub fn inside(&self, g: TilePos) -> bool {
        match self.shape {
            Shape::Rect => {
                g.x > self.ground_min.x
                    && g.x < self.ground_max.x
                    && g.y > self.ground_min.y
                    && g.y < self.ground_max.y
            }
            Shape::Round => {
                let r = (self.ground_max.x - self.ground_min.x) as f32 / 2.0;
                let cx = self.ground_min.x as f32 + r;
                let cy = self.ground_min.y as f32 + r;
                let d = ((g.x as f32 - cx).powi(2) + (g.y as f32 - cy).powi(2)).sqrt();
                d < r - 0.5
            }
        }
    }
}

/// The upper floor `p` is on, with its index in `FLOORS`.
pub fn floor_at(p: TilePos) -> Option<(usize, &'static UpperFloor)> {
    FLOORS.iter().enumerate().find(|(_, f)| f.contains(p))
}

/// The plane `p` is on: 0 on the ground (or underground), 1 to 3 upstairs.
pub fn plane(p: TilePos) -> u8 {
    floor_at(p).map_or(0, |(_, f)| f.plane)
}

/// The surface tile under `p` when it is upstairs; `p` itself anywhere else.
pub fn ground_of(p: TilePos) -> TilePos {
    floor_at(p).map_or(p, |(_, f)| f.to_ground(p))
}

/// The tile at surface position `g` on `plane` of `building` (`plane` 0 is `g` itself).
pub fn on_plane(building: &str, g: TilePos, plane: u8) -> Option<TilePos> {
    if plane == 0 {
        return Some(g);
    }
    FLOORS
        .iter()
        .find(|f| f.building == building && f.plane == plane && f.covers(g))
        .map(|f| f.from_ground(g))
}

/// A staircase or ladder between planes: where each way leads (`None` if it doesn't go
/// that way). A middle-floor one goes both ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Climb {
    pub object_id: usize,
    pub pos: TilePos,
    pub up: Option<TilePos>,
    pub down: Option<TilePos>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_sit_in_the_band_apart_and_map_one_to_one() {
        for (i, f) in FLOORS.iter().enumerate() {
            assert!(
                f.at.y >= crate::worldgen::DUNGEON_Y,
                "{} is not in the band",
                f.name
            );
            assert!(
                (1..=3).contains(&f.plane),
                "{} has plane {}",
                f.name,
                f.plane
            );
            let m = f.at_max();
            assert!(crate::types::in_map(m.x, m.y));
            for g in FLOORS.iter().skip(i + 1) {
                let apart = m.x + 2 < g.at.x
                    || g.at_max().x + 2 < f.at.x
                    || m.y + 2 < g.at.y
                    || g.at_max().y + 2 < f.at.y;
                assert!(apart, "{} and {} overlap", f.name, g.name);
            }
            let p = TilePos::new(f.at.x + 3, f.at.y + 5);
            assert_eq!(f.from_ground(f.to_ground(p)), p);
            assert_eq!(
                ground_of(p),
                TilePos::new(f.ground_min.x + 3, f.ground_min.y + 5)
            );
            assert_eq!(plane(p), f.plane);
            assert_eq!(on_plane(f.building, ground_of(p), f.plane), Some(p));
        }
        // Each building's floors stack one plane at a time from the first floor.
        for f in FLOORS {
            for k in 1..f.plane {
                assert!(
                    FLOORS
                        .iter()
                        .any(|g| g.building == f.building && g.plane == k),
                    "{} has no plane {k}",
                    f.building
                );
            }
        }
        assert_eq!(plane(TilePos::new(840, 615)), 0);
        assert_eq!(ground_of(TilePos::new(840, 615)), TilePos::new(840, 615));
    }
}
