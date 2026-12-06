//! The collision grid: walls on tile edges, the doors in them, and the objects that
//! block a tile.
//!
//! A wall sits on the border between two tiles and blocks movement (and sight) across that
//! border only: both tiles stay standable, so a building keeps every tile inside its walls.
//! A diagonal step is allowed only when both ways around the corner are open, which is how
//! the corner of two walls (a pillar) stops anyone cutting it.
//! https://oldschool.runescape.wiki/w/Pathfinding
//!
//! `World::collision` keeps 16 bits per tile, after RuneLite's `CollisionDataFlag`: the
//! low four are walls on its north, east, south and west edges, the next four closed doors
//! on those edges, bits 8-9 what its walls are made of (`Material`), bit 10
//! (`OBJECT`) an object that blocks movement on the tile and bit 11 (`OBJECT_SIGHT`) one
//! that blocks line of sight. Both tiles beside an edge carry an edge's bit, so either
//! side can be asked. Terrain is not in the grid: it is one lookup already.
//!
//! The grid is built once with the world (`World::rebuild_collision`) and then kept up as
//! objects change: `World::refresh_tile` after an object appears, goes, moves or changes
//! kind (`place_object`, `remove_object`, `set_object_kind`, fires, fishing spots), and
//! the door bits as a door opens or swings shut. Nothing rebuilds it every tick.
//!
//! Doors are objects (`ObjectKind::Door`) on the tile inside the doorway, facing out
//! through one edge. Characters never open doors by themselves: the player clicks a
//! closed door to open it.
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
/// Every closed-door bit.
pub const DOORS: u16 = 0xF0;
/// Walls and closed doors.
pub const WALLS_AND_DOORS: u16 = 0xFF;
const MATERIAL_SHIFT: u16 = 8;
/// An object on the tile blocks movement (a tree, a rock, a closed gate...).
pub const OBJECT: u16 = 1 << 10;
/// An object on the tile blocks line of sight.
pub const OBJECT_SIGHT: u16 = 1 << 11;

/// What a wall is built of: how it is drawn, and whether it stops sight (a fence doesn't).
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
        shut(&self.collision, a, b, WALLS_AND_DOORS)
    }

    /// The wall and door bits of tile `p`.
    pub fn edges_at(&self, p: TilePos) -> u16 {
        if in_map(p.x, p.y) && !self.collision.is_empty() {
            self.collision[tile_index(p.x, p.y)]
        } else {
            0
        }
    }

    /// Can a step from `a` to the neighbouring `b` cross the edges between them (walls and
    /// closed doors)? Diagonals need both ways around the corner open.
    pub fn edges_open(&self, a: TilePos, b: TilePos) -> bool {
        edges_open(&self.collision, a, b, WALLS_AND_DOORS)
    }

    /// Like `edges_open`, but closed doors count as open.
    pub fn edges_open_but_doors(&self, a: TilePos, b: TilePos) -> bool {
        edges_open(&self.collision, a, b, WALLS)
    }

    /// Like `can_step`, but a closed door counts as open (it can be opened): for checking
    /// that a place can be reached at all.
    pub fn can_step_opening_doors(&self, from: TilePos, to: TilePos) -> bool {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        self.is_tile_walkable(to)
            && edges_open(&self.collision, from, to, WALLS)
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
    /// stop it, fences don't (you see and shoot over them, as over a fence tile before);
    /// a diagonal gets through when either way around the corner is open.
    /// https://oldschool.runescape.wiki/w/Line_of_sight
    pub fn sight_crosses(&self, a: TilePos, b: TilePos) -> bool {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        if dx == 0 || dy == 0 {
            return !self.sight_shut(a, b);
        }
        let (via_x, via_y) = (TilePos::new(a.x + dx, a.y), TilePos::new(a.x, a.y + dy));
        (!self.sight_shut(a, via_x) && !self.sight_shut(via_x, b))
            || (!self.sight_shut(a, via_y) && !self.sight_shut(via_y, b))
    }

    /// Is the edge between cardinal neighbours `a` and `b` closed to sight: a closed door,
    /// or a wall that isn't a fence?
    fn sight_shut(&self, a: TilePos, b: TilePos) -> bool {
        let Some(side) = Side::between(a, b) else {
            return false;
        };
        let (ea, eb) = (self.edges_at(a), self.edges_at(b));
        let fence = Material::of(ea) == Material::Fence && Material::of(eb) == Material::Fence;
        ea & side.door_bit() != 0 || (ea & side.bit() != 0 && !fence)
    }

    /// Melee and talking reach: directly beside, with no wall or closed door between.
    /// https://oldschool.runescape.wiki/w/Attack_range
    pub fn melee_reach(&self, from: TilePos, to: TilePos) -> bool {
        from.is_cardinal_to(to) && !self.wall_between(from, to)
    }

    /// Copy every door object's state into the door bits.
    fn rebuild_doors(&mut self) {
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
            set_edge(&mut self.collision, p, side, closed, Side::door_bit);
        }
    }

    /// Build the whole collision grid's object and door bits from the objects (once, when
    /// the world is made; afterwards `refresh_tile` keeps it up).
    pub fn rebuild_collision(&mut self) {
        let n = (MAP_WIDTH * MAP_HEIGHT) as usize;
        if self.collision.len() != n {
            self.collision = empty_grid();
        }
        for cell in self.collision.iter_mut() {
            *cell &= !(OBJECT | OBJECT_SIGHT | DOORS);
        }
        for o in &self.objects {
            if in_map(o.pos.x, o.pos.y) {
                let cell = &mut self.collision[tile_index(o.pos.x, o.pos.y)];
                *cell |= object_bits(o.kind);
            }
        }
        self.rebuild_doors();
    }

    /// Work out tile `p`'s object bits again from the objects on it. Call it whenever an
    /// object on `p` appears, goes or changes kind (and for both tiles when one moves).
    pub fn refresh_tile(&mut self, p: TilePos) {
        if !in_map(p.x, p.y) || self.collision.is_empty() {
            return;
        }
        let bits = (self.objects.iter())
            .filter(|o| o.pos == p)
            .fold(0, |b, o| b | object_bits(o.kind));
        let cell = &mut self.collision[tile_index(p.x, p.y)];
        *cell = (*cell & !(OBJECT | OBJECT_SIGHT)) | bits;
    }

    /// Change object `id` into `kind` (a gate swinging, a trap springing), keeping the
    /// collision grid right.
    pub fn set_object_kind(&mut self, id: usize, kind: crate::world::ObjectKind) {
        let Some(o) = self.objects.iter_mut().find(|o| o.id == id) else {
            return;
        };
        o.kind = kind;
        let pos = o.pos;
        self.refresh_tile(pos);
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
                let pos = o.pos;
                set_edge(&mut self.collision, pos, side, true, Side::door_bit);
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
            &mut self.collision,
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

/// The collision bits an object of `kind` puts on its tile.
fn object_bits(kind: crate::world::ObjectKind) -> u16 {
    (if kind.blocks_movement() { OBJECT } else { 0 })
        | (if kind.blocks_sight() { OBJECT_SIGHT } else { 0 })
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
