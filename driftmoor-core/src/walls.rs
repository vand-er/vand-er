//! Walls on tile edges, and the doors in them.
//!
//! A wall sits on the border between two tiles and blocks movement (and sight) across that
//! border only: both tiles stay standable, so a building keeps every tile inside its walls.
//! A diagonal step is allowed only when both ways around the corner are open, which is how
//! the corner of two walls (a pillar) stops anyone cutting it.
//! https://oldschool.runescape.wiki/w/Pathfinding
//!
//! Each tile keeps 16 bits: the low four are walls on its north, east, south and west
//! edges, the next four closed doors on those edges, and bits 8-9 what its walls are made
//! of (`Material`, for drawing). Both tiles beside an edge carry the bit, so either side
//! can be asked. Doors are objects (`ObjectKind::Door`) on the
//! tile inside the doorway, facing out through one edge; `World::rebuild_blocked` copies
//! their state into the door bits. Characters never open doors by themselves: the player
//! clicks a closed door to open it.
//! https://oldschool.runescape.wiki/w/Door

use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map, tile_index};
use crate::world::World;

/// One edge of a tile. North is toward smaller y.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    N,
    E,
    S,
    W,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::N, Side::E, Side::S, Side::W];

    /// The wall bit for this edge.
    pub const fn bit(self) -> u16 {
        match self {
            Side::N => 1,
            Side::E => 2,
            Side::S => 4,
            Side::W => 8,
        }
    }

    /// The closed-door bit for this edge.
    pub const fn door_bit(self) -> u16 {
        self.bit() << 4
    }

    /// The step (dx, dy) that crosses this edge.
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Side::N => (0, -1),
            Side::E => (1, 0),
            Side::S => (0, 1),
            Side::W => (-1, 0),
        }
    }

    pub const fn opposite(self) -> Side {
        match self {
            Side::N => Side::S,
            Side::E => Side::W,
            Side::S => Side::N,
            Side::W => Side::E,
        }
    }

    /// The edge crossed by a cardinal step from `a` to `b`, if they are cardinal neighbours.
    pub fn between(a: TilePos, b: TilePos) -> Option<Side> {
        Side::ALL
            .into_iter()
            .find(|s| s.delta() == (b.x - a.x, b.y - a.y))
    }

    /// The tile across this edge from `p`.
    pub fn beyond(self, p: TilePos) -> TilePos {
        let (dx, dy) = self.delta();
        TilePos::new(p.x + dx, p.y + dy)
    }
}

/// A door's state. Bank doors stand open for good, so no one can lock others out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoorState {
    Closed,
    Open,
    /// Open, and can't be closed.
    Fixed,
}

/// Ticks an opened door stays open before it swings shut on its own (300 seconds).
/// https://oldschool.runescape.wiki/w/Door
pub const DOOR_RESET_TICKS: u32 = 500;

/// Every wall bit (no doors).
pub const WALLS: u16 = 0x0F;
/// Walls and closed doors.
pub const WALLS_AND_DOORS: u16 = 0xFF;
const MATERIAL_SHIFT: u16 = 8;

/// What a wall is built of: decides only how it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Stone = 0,
    Timber = 1,
    Fence = 2,
}

impl Material {
    /// The material of the walls on a tile's edges (from its edge bits).
    pub fn of(edges: u16) -> Material {
        match (edges >> MATERIAL_SHIFT) & 3 {
            1 => Material::Timber,
            2 => Material::Fence,
            _ => Material::Stone,
        }
    }
}

/// A fresh, wall-less edge grid for the whole map.
pub fn empty_grid() -> Vec<u16> {
    vec![0; (MAP_WIDTH * MAP_HEIGHT) as usize]
}

/// Put a wall of `material` on the edge `side` of `p`, on both tiles beside it.
pub fn set_wall(grid: &mut [u16], p: TilePos, side: Side, material: Material) {
    set_edge(grid, p, side, true, Side::bit);
    for t in [p, side.beyond(p)] {
        if in_map(t.x, t.y) && !grid.is_empty() {
            let cell = &mut grid[tile_index(t.x, t.y)];
            *cell = (*cell & !(3 << MATERIAL_SHIFT)) | ((material as u16) << MATERIAL_SHIFT);
        }
    }
}

/// Set (`on`) or clear `bits(side)` on the edge `side` of `p`, on both tiles beside it.
pub fn set_edge(grid: &mut [u16], p: TilePos, side: Side, on: bool, bits: fn(Side) -> u16) {
    let q = side.beyond(p);
    for (t, s) in [(p, side), (q, side.opposite())] {
        if in_map(t.x, t.y) && !grid.is_empty() {
            let cell = &mut grid[tile_index(t.x, t.y)];
            if on {
                *cell |= bits(s);
            } else {
                *cell &= !bits(s);
            }
        }
    }
}

/// Is the edge between cardinal neighbours `a` and `b` shut (by `mask`: walls, or walls
/// and closed doors)?
pub(crate) fn shut(grid: &[u16], a: TilePos, b: TilePos, mask: u16) -> bool {
    if grid.is_empty() || !in_map(a.x, a.y) {
        return false;
    }
    let Some(side) = Side::between(a, b) else {
        return false;
    };
    grid[tile_index(a.x, a.y)] & mask & (side.bit() | side.door_bit()) != 0
}

/// Can something get from `a` to the neighbouring `b` without crossing a wall (`mask`)?
/// A diagonal needs both ways around the corner open. Tiles themselves aren't checked.
fn edges_open(grid: &[u16], a: TilePos, b: TilePos, mask: u16) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx == 0 || dy == 0 {
        return !shut(grid, a, b, mask);
    }
    let (via_x, via_y) = (TilePos::new(a.x + dx, a.y), TilePos::new(a.x, a.y + dy));
    !shut(grid, a, via_x, mask)
        && !shut(grid, via_x, b, mask)
        && !shut(grid, a, via_y, mask)
        && !shut(grid, via_y, b, mask)
}

impl World {
    /// Is there a wall or a closed door on the edge between cardinal neighbours `a`, `b`?
    pub fn wall_between(&self, a: TilePos, b: TilePos) -> bool {
        shut(&self.walls, a, b, WALLS_AND_DOORS)
    }

    /// The wall and door bits of tile `p`.
    pub fn edges_at(&self, p: TilePos) -> u16 {
        if in_map(p.x, p.y) && !self.walls.is_empty() {
            self.walls[tile_index(p.x, p.y)]
        } else {
            0
        }
    }

    /// Can a step from `a` to the neighbouring `b` cross the edges between them (walls and
    /// closed doors)? Diagonals need both ways around the corner open.
    pub fn edges_open(&self, a: TilePos, b: TilePos) -> bool {
        edges_open(&self.walls, a, b, WALLS_AND_DOORS)
    }

    /// Like `edges_open`, but closed doors count as open.
    pub fn edges_open_but_doors(&self, a: TilePos, b: TilePos) -> bool {
        edges_open(&self.walls, a, b, WALLS)
    }

    /// Like `can_step`, but a closed door counts as open (it can be opened): for checking
    /// that a place can be reached at all.
    pub fn can_step_opening_doors(&self, from: TilePos, to: TilePos) -> bool {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        self.is_tile_walkable(to)
            && edges_open(&self.walls, from, to, WALLS)
            && (dx == 0
                || dy == 0
                || (self.is_tile_walkable(TilePos::new(from.x + dx, from.y))
                    && self.is_tile_walkable(TilePos::new(from.x, from.y + dy))))
    }

    /// Can someone on `from` touch something on `to` (a tile it stands on or beside, with
    /// no wall between)? This is how close you must be to use an object or take an item.
    pub fn touches(&self, from: TilePos, to: TilePos) -> bool {
        from == to || (from.is_adjacent(to) && self.edges_open(from, to))
    }

    /// Does a line of sight from `a` pass to the neighbouring `b`? Walls and closed doors
    /// stop it; a diagonal gets through when either way around the corner is open.
    /// https://oldschool.runescape.wiki/w/Line_of_sight
    pub fn sight_crosses(&self, a: TilePos, b: TilePos) -> bool {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        if dx == 0 || dy == 0 {
            return !self.wall_between(a, b);
        }
        let (via_x, via_y) = (TilePos::new(a.x + dx, a.y), TilePos::new(a.x, a.y + dy));
        (!self.wall_between(a, via_x) && !self.wall_between(via_x, b))
            || (!self.wall_between(a, via_y) && !self.wall_between(via_y, b))
    }

    /// Melee and talking reach: directly beside, with no wall or closed door between.
    /// https://oldschool.runescape.wiki/w/Attack_range
    pub fn melee_reach(&self, from: TilePos, to: TilePos) -> bool {
        from.is_cardinal_to(to) && !self.wall_between(from, to)
    }

    /// Copy every door object's state into the door bits.
    pub(crate) fn rebuild_doors(&mut self) {
        if self.walls.is_empty() {
            return;
        }
        let doors: Vec<(TilePos, Side, bool)> = self
            .objects
            .iter()
            .filter_map(|o| match o.kind {
                crate::world::ObjectKind::Door(side, state) => {
                    Some((o.pos, side, state == DoorState::Closed))
                }
                _ => None,
            })
            .collect();
        for (p, side, closed) in doors {
            set_edge(&mut self.walls, p, side, closed, Side::door_bit);
        }
    }

    /// Swing shut the opened doors whose time is up (see `DOOR_RESET_TICKS`).
    pub(crate) fn tick_doors(&mut self) {
        let mut shut_now = Vec::new();
        self.door_ttl.retain(|&id, left| {
            *left = left.saturating_sub(1);
            if *left == 0 {
                shut_now.push(id);
            }
            *left > 0
        });
        for id in shut_now {
            if let Some(o) = self.objects.iter_mut().find(|o| o.id == id)
                && let crate::world::ObjectKind::Door(side, DoorState::Open) = o.kind
            {
                o.kind = crate::world::ObjectKind::Door(side, DoorState::Closed);
            }
        }
    }

    /// Open or close the door `id`. Opening starts its timer to swing shut again; a fixed
    /// door won't close. Returns the new state, or None when it isn't a door or can't move.
    pub fn toggle_door(&mut self, id: usize) -> Option<DoorState> {
        let o = self.objects.iter_mut().find(|o| o.id == id)?;
        let crate::world::ObjectKind::Door(side, state) = o.kind else {
            return None;
        };
        let next = match state {
            DoorState::Closed => DoorState::Open,
            DoorState::Open => DoorState::Closed,
            DoorState::Fixed => return None,
        };
        o.kind = crate::world::ObjectKind::Door(side, next);
        let pos = o.pos;
        if next == DoorState::Open {
            self.door_ttl.insert(id, DOOR_RESET_TICKS);
        } else {
            self.door_ttl.remove(&id);
        }
        set_edge(
            &mut self.walls,
            pos,
            side,
            next == DoorState::Closed,
            Side::door_bit,
        );
        Some(next)
    }

    /// The player's route to where `obj` can be used (see `can_use_object`); when it
    /// can't be reached, toward the nearest reachable tile, as `player_path` does.
    pub fn player_path_to_object(
        &self,
        start: TilePos,
        obj: &crate::world::WorldObject,
    ) -> std::collections::VecDeque<TilePos> {
        self.player_search(start, obj.pos, |p| self.can_use_object(p, obj), true)
    }

    /// The door object on the edge between cardinal neighbours `a` and `b`, if any.
    pub fn door_between(&self, a: TilePos, b: TilePos) -> Option<&crate::world::WorldObject> {
        let side = Side::between(a, b)?;
        self.objects.iter().find(|o| match o.kind {
            crate::world::ObjectKind::Door(s, _) => {
                (o.pos == a && s == side) || (o.pos == b && s == side.opposite())
            }
            _ => false,
        })
    }

    /// Can the player on `from` work the object `obj` from there? Beside it with no wall
    /// between; a door from either side of its doorway.
    pub fn can_use_object(&self, from: TilePos, obj: &crate::world::WorldObject) -> bool {
        if let crate::world::ObjectKind::Door(side, _) = obj.kind {
            return from == obj.pos || from == side.beyond(obj.pos);
        }
        self.touches(from, obj.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_with(walls: &[(TilePos, Side)]) -> Vec<u16> {
        let mut g = empty_grid();
        for &(p, s) in walls {
            set_wall(&mut g, p, s, Material::Timber);
        }
        g
    }

    #[test]
    fn a_wall_remembers_its_material_on_both_sides() {
        let p = TilePos::new(10, 10);
        let g = grid_with(&[(p, Side::E)]);
        assert_eq!(Material::of(g[tile_index(10, 10)]), Material::Timber);
        assert_eq!(Material::of(g[tile_index(11, 10)]), Material::Timber);
        assert_eq!(Material::of(g[tile_index(12, 10)]), Material::Stone);
    }

    #[test]
    fn a_wall_blocks_its_edge_from_both_sides() {
        let p = TilePos::new(10, 10);
        let g = grid_with(&[(p, Side::N)]);
        let north = TilePos::new(10, 9);
        assert!(shut(&g, p, north, WALLS));
        assert!(shut(&g, north, p, WALLS));
        assert!(!shut(&g, p, TilePos::new(11, 10), WALLS));
    }

    #[test]
    fn a_corner_blocks_the_diagonal_past_it() {
        // A wall along the north edge of (10,10): stepping diagonally from (10,10) to
        // (11,9) would cut through it.
        let p = TilePos::new(10, 10);
        let g = grid_with(&[(p, Side::N), (TilePos::new(11, 10), Side::N)]);
        assert!(!edges_open(&g, p, TilePos::new(11, 9), WALLS));
        // Along the wall is fine.
        assert!(edges_open(&g, p, TilePos::new(11, 10), WALLS));
        // The end of a wall alone (one edge) still stops the diagonal past its end.
        let g = grid_with(&[(p, Side::N)]);
        assert!(!edges_open(&g, p, TilePos::new(11, 9), WALLS));
    }

    #[test]
    fn closed_doors_block_only_when_doors_count() {
        let p = TilePos::new(10, 10);
        let mut g = empty_grid();
        set_edge(&mut g, p, Side::S, true, Side::door_bit);
        let south = TilePos::new(10, 11);
        assert!(shut(&g, south, p, WALLS_AND_DOORS));
        assert!(!shut(&g, south, p, WALLS));
        set_edge(&mut g, p, Side::S, false, Side::door_bit);
        assert!(!shut(&g, south, p, WALLS_AND_DOORS));
    }
}
