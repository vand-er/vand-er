//! Buildings: what world generation built, recorded as things with a footprint, doors and
//! a style, not just a ring of walls. `World::buildings` keeps the list (shared by every
//! copy of the world, never saved); roofs, doors and terrain fitting work from it.
//!
//! A door is an `ObjectKind::Door` on the tile just inside the doorway, facing out through
//! one edge of the footprint, as in OSRS: a door sits in a wall, a closed one is a
//! boundary until it is clicked open, nobody opens doors by walking into them, and an
//! opened door swings shut again after 300 seconds (`walls::DOOR_RESET_TICKS`).
//! https://oldschool.runescape.wiki/w/Door
//!
//! Build one with `Builder::building` (or its wrappers `house`, `hall`, `bank`), which
//! records it here. Older tile-walled houses, round towers and the castle keep are recorded
//! too, and their doorways get doors that stand open (`DoorState::Fixed`), so no route
//! through them changes.

use crate::roofs::{Roof, RoofStyle};
use crate::types::TilePos;
use crate::walls::Side;
use crate::worldgen::style::Style;

/// A building's doorway: the door object's tile (on the building's rim) and the edge it
/// opens through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Door {
    pub pos: TilePos,
    pub side: Side,
}

impl Door {
    /// The tile outside the doorway, the one the door opens onto.
    pub fn outside(&self) -> TilePos {
        self.side.beyond(self.pos)
    }
}

/// One building: its footprint (the tiles `min..=max`, walls included), its doors (the
/// first is its front door), how it is roofed and its regional style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    pub min: TilePos,
    pub max: TilePos,
    pub doors: Vec<Door>,
    pub roof: RoofStyle,
    /// The style of the kingdom it stands in (`worldgen::style::style_at` its middle).
    pub style: Style,
}

impl Building {
    /// A building over the rectangle from `a` to `b` (either corners), styled like the
    /// place it stands in.
    pub fn new(a: TilePos, b: TilePos, roof: RoofStyle, doors: Vec<Door>) -> Self {
        let min = TilePos::new(a.x.min(b.x), a.y.min(b.y));
        let max = TilePos::new(a.x.max(b.x), a.y.max(b.y));
        let middle = TilePos::new((min.x + max.x) / 2, (min.y + max.y) / 2);
        Building {
            min,
            max,
            doors,
            roof,
            style: crate::worldgen::style::style_at(middle),
        }
    }

    /// The roof over it.
    pub fn roof(&self) -> Roof {
        Roof::new(self.min, self.max, self.roof)
    }

    /// The front door, if it has one.
    pub fn door(&self) -> Option<Door> {
        self.doors.first().copied()
    }

    /// Whether `p` is inside the building (a round tower: inside its ring).
    pub fn covers(&self, p: TilePos) -> bool {
        self.roof().covers(p)
    }

    /// Whether `p` lies in the footprint's rectangle (a round tower's square included).
    pub fn in_square(&self, p: TilePos) -> bool {
        (self.min.x..=self.max.x).contains(&p.x) && (self.min.y..=self.max.y).contains(&p.y)
    }

    /// Whether `p` lies on the footprint's rim, where the walls and doors stand.
    pub fn on_rim(&self, p: TilePos) -> bool {
        if self.roof != RoofStyle::Spire {
            return self.roof().on_rim(p);
        }
        self.covers(p) && Side::ALL.iter().any(|s| !self.covers(s.beyond(p)))
    }

    /// The ground its roof spans, from its walls' outer edges: the corners `[x, y]` in world
    /// units (tile (x, y) spans x..x+1), as `sight::Sight` takes them.
    pub fn ground_rect(&self) -> ([f32; 2], [f32; 2]) {
        (
            [self.min.x as f32, self.min.y as f32],
            [self.max.x as f32 + 1.0, self.max.y as f32 + 1.0],
        )
    }

    /// Whether its roof, `top` high, is drawn for a player on `player` seen along `sight`.
    /// Hidden while they are inside it (OSRS's "selectively" hidden roofs), always with
    /// "Hide roofs" on (`hide_all`, OSRS's "always"), and while it stands between the
    /// camera and the player (Driftmoor's own: OSRS has no such rule).
    /// https://oldschool.runescape.wiki/w/Settings
    pub fn roof_shown(
        &self,
        player: TilePos,
        hide_all: bool,
        sight: &crate::sight::Sight,
        top: f32,
    ) -> bool {
        let (lo, hi) = self.ground_rect();
        !hide_all && !self.covers(player) && !sight.crosses_box(lo, hi, top)
    }

    /// Whether this building's footprint lies wholly over `other`'s.
    fn contains(&self, other: &Building) -> bool {
        self.roof().contains(&other.roof())
    }
}

/// Add `building` to `list`, one record per building: a room built inside a recorded
/// building is part of it (its door is an inner door), and a building put up round
/// earlier ones takes their place (as `roofs::add`).
pub fn add(list: &mut Vec<Building>, building: Building) {
    if list.iter().any(|b| b.contains(&building)) {
        return;
    }
    list.retain(|b| !building.contains(b));
    list.push(building);
}

/// The doorways of `building`, whose walls stand on tile edges or as tiles round its
/// footprint: every rim tile that can be stood on with no wall on an outer edge and a
/// walkable tile beyond it, going round the rim from the north-west corner. `walkable(p)`
/// says whether a tile can be stood on; `walled(p, side)` whether a wall stands on that
/// edge of `p`.
pub fn doorways(
    building: &Building,
    walkable: impl Fn(TilePos) -> bool,
    walled: impl Fn(TilePos, Side) -> bool,
) -> Vec<Door> {
    let (min, max) = (building.min, building.max);
    let rim = (min.x..=max.x)
        .map(|x| TilePos::new(x, min.y))
        .chain((min.y + 1..=max.y).map(|y| TilePos::new(max.x, y)))
        .chain((min.x..max.x).rev().map(|x| TilePos::new(x, max.y)))
        .chain((min.y + 1..max.y).rev().map(|y| TilePos::new(min.x, y)))
        // A round tower's rim lies inside its square.
        .chain(
            (min.y + 1..max.y).flat_map(|y| (min.x + 1..max.x).map(move |x| TilePos::new(x, y))),
        );
    // Each open tile, then runs of them side by side through the same wall.
    let mut runs: Vec<Vec<Door>> = Vec::new();
    for p in rim {
        if !building.on_rim(p) || !walkable(p) {
            continue;
        }
        // A doorway opens through one outer edge (the first open one, at a corner).
        let Some(side) = Side::ALL.into_iter().find(|&side| {
            let out = side.beyond(p);
            !building.covers(out)
                && !walled(p, side)
                && walkable(out)
                && leads_out(building, out, &walkable, &walled)
        }) else {
            continue;
        };
        let door = Door { pos: p, side };
        match runs.last_mut() {
            Some(run)
                if run.last().is_some_and(|d| {
                    d.side == side && (d.pos.x - p.x).abs() + (d.pos.y - p.y).abs() == 1
                }) =>
            {
                run.push(door)
            }
            _ => runs.push(vec![door]),
        }
    }
    // A wide doorway gets one door in its middle; the rest of it stays open.
    runs.into_iter().map(|run| run[run.len() / 2]).collect()
}

/// Whether a walk from `from` (outside `building`) gets out of its square, not stuck in a
/// closed nook between a round tower and its square's corner.
fn leads_out(
    building: &Building,
    from: TilePos,
    walkable: &impl Fn(TilePos) -> bool,
    walled: &impl Fn(TilePos, Side) -> bool,
) -> bool {
    let mut seen = vec![from];
    let mut k = 0;
    while k < seen.len() {
        let p = seen[k];
        k += 1;
        if !building.in_square(p) {
            return true;
        }
        for side in Side::ALL {
            let n = side.beyond(p);
            if !building.covers(n) && !walled(p, side) && walkable(n) && !seen.contains(&n) {
                seen.push(n);
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: i32, y: i32) -> TilePos {
        TilePos::new(x, y)
    }

    #[test]
    fn a_door_opens_onto_the_tile_beyond_its_edge() {
        let d = Door {
            pos: t(5, 7),
            side: Side::S,
        };
        assert_eq!(d.outside(), t(5, 8));
    }

    /// A house over (10, 10)..(15, 13) with its door in the south wall, and a camera
    /// looking at a player on `at` from the default angle (south-east of and above them).
    fn house_and_sight(at: TilePos) -> (Building, crate::sight::Sight) {
        let door = vec![Door {
            pos: t(12, 13),
            side: Side::S,
        }];
        let house = Building::new(t(10, 10), t(15, 13), RoofStyle::Gable, door);
        let feet = [at.x as f32 + 0.5, 0.0, at.y as f32 + 0.5];
        let eye = [feet[0] + 10.0, 13.0, feet[2] + 10.0];
        (house, crate::sight::Sight::new(eye, feet))
    }

    #[test]
    fn walking_inside_hides_the_roof_and_walking_out_shows_it() {
        let top = 4.5;
        // Outside the front door, the camera looking away from the house: shown.
        let (house, sight) = house_and_sight(t(12, 14));
        assert!(house.roof_shown(t(12, 14), false, &sight, top));
        // In the doorway and in the middle of the house: hidden.
        for inside in [t(12, 13), t(12, 11), t(10, 10)] {
            let (house, sight) = house_and_sight(inside);
            assert!(
                !house.roof_shown(inside, false, &sight, top),
                "the roof shows over a player on {inside:?}"
            );
        }
        // Back out: shown again.
        let (house, sight) = house_and_sight(t(13, 15));
        assert!(house.roof_shown(t(13, 15), false, &sight, top));
    }

    #[test]
    fn a_roof_between_the_camera_and_the_player_hides() {
        let top = 4.5;
        // North-west of the house, the camera south-east: the house is in the way.
        let (house, sight) = house_and_sight(t(9, 9));
        assert!(!house.roof_shown(t(9, 9), false, &sight, top));
        // North of it, the camera's line passes east of the house.
        let (house, sight) = house_and_sight(t(17, 8));
        assert!(house.roof_shown(t(17, 8), false, &sight, top));
        // Further north-west, the camera looks down over the roof.
        let (house, sight) = house_and_sight(t(5, 5));
        assert!(house.roof_shown(t(5, 5), false, &sight, top));
    }

    #[test]
    fn hide_roofs_hides_every_roof() {
        let (house, sight) = house_and_sight(t(20, 20));
        assert!(house.roof_shown(t(20, 20), false, &sight, 4.5));
        assert!(!house.roof_shown(t(20, 20), true, &sight, 4.5));
    }

    #[test]
    fn a_room_inside_a_hall_is_part_of_the_hall() {
        let door = |x, y| {
            vec![Door {
                pos: t(x, y),
                side: Side::S,
            }]
        };
        let mut list = Vec::new();
        add(
            &mut list,
            Building::new(t(2, 2), t(5, 5), RoofStyle::Flat, door(3, 5)),
        );
        let hall = Building::new(t(0, 0), t(9, 9), RoofStyle::Flat, door(4, 9));
        add(&mut list, hall.clone());
        add(
            &mut list,
            Building::new(t(6, 6), t(9, 9), RoofStyle::Gable, door(7, 9)),
        );
        assert_eq!(list, vec![hall]);
    }

    #[test]
    fn a_doorway_is_an_open_rim_tile_with_walkable_ground_beyond() {
        // A house from (2, 2) to (6, 5): walls on every outer edge but (4, 5)'s south one,
        // and the west edge of (2, 3), which opens onto water.
        let walkable = |p: TilePos| p.x != 1;
        let walled = |p: TilePos, side: Side| !(p == t(4, 5) && side == Side::S) && p != t(2, 3);
        let house = Building::new(t(2, 2), t(6, 5), RoofStyle::Gable, Vec::new());
        let doors = doorways(&house, walkable, walled);
        assert_eq!(
            doors,
            vec![Door {
                pos: t(4, 5),
                side: Side::S
            }]
        );
    }

    #[test]
    fn a_wide_doorway_gets_one_door_in_its_middle() {
        // A hall from (0, 0) to (8, 4) whose north wall is open from (3, 0) to (5, 0).
        let walled = |p: TilePos, side: Side| !(side == Side::N && (3..=5).contains(&p.x));
        let hall = Building::new(t(0, 0), t(8, 4), RoofStyle::Flat, Vec::new());
        let doors = doorways(&hall, |_| true, walled);
        assert_eq!(
            doors,
            vec![Door {
                pos: t(4, 0),
                side: Side::N
            }]
        );
    }
}
