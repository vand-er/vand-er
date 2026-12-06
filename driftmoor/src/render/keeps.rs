//! Castle keeps (`RoofStyle::Keep`): the tile walls on a keep's rim stand taller than
//! town walls, a square tower rises on each corner, and each gateway in the walls gets
//! a gatehouse (a tower either side and a lintel over the gap). The flat roof itself is
//! drawn by `render::roofs`, at `KEEP_WALL`.
//! https://oldschool.runescape.wiki/w/Lumbridge_Castle

use crate::render::lit::LitBatch;
use crate::types::TilePos;
use crate::world::{Terrain, World};
use driftmoor_core::roofs::{Roof, RoofStyle};
use macroquad::prelude::*;

/// How tall a keep's walls stand (its roof sits on them).
pub(crate) const KEEP_WALL: f32 = 3.2;
/// A corner tower's top.
const KEEP_TOWER: f32 = 4.6;
/// A gatehouse tower's top.
const GATE_TOWER: f32 = 4.1;
/// How far above the ground a gateway's lintel starts.
const LINTEL: f32 = 2.5;

/// What a tile of a keep's rim is part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Wall,
    /// A corner tower (the corner tile and the rim tiles beside it).
    Tower,
    /// A gatehouse tower: a rim wall beside a gap in the rim.
    Gate,
}

/// The keeps in the world (few, so a short scan; cached for the shared world template).
fn keeps(world: &World) -> std::borrow::Cow<'static, [Roof]> {
    static CACHE: std::sync::OnceLock<(usize, Vec<Roof>)> = std::sync::OnceLock::new();
    let key = std::sync::Arc::as_ptr(&world.roofs) as usize;
    let scan = || -> Vec<Roof> {
        world
            .roofs
            .iter()
            .filter(|r| r.style == RoofStyle::Keep)
            .copied()
            .collect()
    };
    let (k, list) = CACHE.get_or_init(|| (key, scan()));
    if *k == key {
        std::borrow::Cow::Borrowed(list.as_slice())
    } else {
        std::borrow::Cow::Owned(scan())
    }
}

/// The keep whose rim the castle wall on `pos` stands on.
pub(crate) fn keep_at(world: &World, pos: TilePos) -> Option<Roof> {
    keeps(world).iter().find(|k| k.on_rim(pos)).copied()
}

/// The steps along the rim at `pos` (both ways along x on the north and south rims,
/// along y on the east and west).
fn along(keep: &Roof, pos: TilePos) -> Vec<(i32, i32)> {
    let mut dirs = Vec::new();
    if pos.y == keep.min.y || pos.y == keep.max.y {
        dirs.extend([(1, 0), (-1, 0)]);
    }
    if pos.x == keep.min.x || pos.x == keep.max.x {
        dirs.extend([(0, 1), (0, -1)]);
    }
    dirs
}

fn is_wall(world: &World, p: TilePos) -> bool {
    world.get_terrain(p) == Terrain::CastleWall
}

/// What the wall on `pos` (on `keep`'s rim) is part of.
pub(crate) fn part(world: &World, keep: &Roof, pos: TilePos) -> Part {
    let near_corner = [keep.min.x, keep.max.x]
        .iter()
        .any(|&cx| (pos.x - cx).abs() <= 1)
        && [keep.min.y, keep.max.y]
            .iter()
            .any(|&cy| (pos.y - cy).abs() <= 1);
    if near_corner {
        return Part::Tower;
    }
    let gap = along(keep, pos).into_iter().any(|(dx, dy)| {
        let q = TilePos::new(pos.x + dx, pos.y + dy);
        keep.on_rim(q) && !is_wall(world, q) && world.is_tile_walkable(q)
    });
    if gap { Part::Gate } else { Part::Wall }
}

/// How tall the castle wall on `pos` stands, if it is part of a keep.
pub(crate) fn wall_height(world: &World, pos: TilePos) -> Option<f32> {
    let keep = keep_at(world, pos)?;
    Some(match part(world, &keep, pos) {
        Part::Wall => KEEP_WALL,
        Part::Tower => KEEP_TOWER,
        Part::Gate => GATE_TOWER,
    })
}

/// The extra masonry on a keep's wall tile `pos` (drawn after the wall block itself,
/// whose top is `top`): a corner tower's broad body and battlements, a gatehouse
/// tower's buttress, and the lintel over the gateway beside it.
pub(crate) fn draw_extras(world: &World, pos: TilePos, top: f32, col: Color, lit: &mut LitBatch) {
    let Some(keep) = keep_at(world, pos) else {
        return;
    };
    let ground = world.height_at(pos.x as f32 + 0.5, pos.y as f32 + 0.5);
    let centre = vec2(pos.x as f32 + 0.5, pos.y as f32 + 0.5);
    // palette: computed (dressed stone a shade darker than the wall, for the trim)
    let trim = Color::new(col.r * 0.82, col.g * 0.82, col.b * 0.82, 1.0);
    match part(world, &keep, pos) {
        Part::Wall => {}
        Part::Tower if keep.is_corner(pos) => {
            // A square tower over the corner, standing a little proud of the walls.
            let w = 3.4;
            let lo = ground - 0.3;
            lit.block(vec3(centre.x, lo, centre.y), vec3(w, top - lo, w), col);
            // A string course under the battlements, and a merlon at each corner and
            // in the middle of each side.
            lit.block(
                vec3(centre.x, top - 0.25, centre.y),
                vec3(w + 0.16, 0.18, w + 0.16),
                trim,
            );
            let r = w / 2.0 - 0.25;
            for (dx, dy) in [
                (-1.0, -1.0),
                (0.0, -1.0),
                (1.0, -1.0),
                (-1.0, 0.0),
                (1.0, 0.0),
                (-1.0, 1.0),
                (0.0, 1.0),
                (1.0, 1.0),
            ] {
                let p = centre + vec2(dx, dy) * r;
                lit.block(vec3(p.x, top, p.y), vec3(0.5, 0.42, 0.5), col);
            }
        }
        Part::Tower => {}
        Part::Gate => {
            // A buttress, so the gatehouse towers read wider than the wall.
            let lo = ground - 0.3;
            lit.block(vec3(centre.x, lo, centre.y), vec3(1.5, top - lo, 1.5), col);
            lit.block(
                vec3(centre.x, top - 0.22, centre.y),
                vec3(1.62, 0.16, 1.62),
                trim,
            );
            // The lintel over the gateway, from the flank on its low side.
            for (dx, dy) in along(&keep, pos) {
                if dx < 0 || dy < 0 {
                    continue;
                }
                let mut n = 0;
                let mut q = TilePos::new(pos.x + dx, pos.y + dy);
                while keep.on_rim(q) && !is_wall(world, q) && n < 8 {
                    n += 1;
                    q = TilePos::new(q.x + dx, q.y + dy);
                }
                if n == 0 || !is_wall(world, q) {
                    continue;
                }
                let span = n as f32;
                let mid = centre + vec2(dx as f32, dy as f32) * (span + 1.0) / 2.0;
                let size = if dx != 0 {
                    vec2(span, 1.1)
                } else {
                    vec2(1.1, span)
                };
                let base = ground + LINTEL;
                let h = ground + KEEP_WALL - base;
                lit.block(vec3(mid.x, base, mid.y), vec3(size.x, h, size.y), col);
                lit.block(
                    vec3(mid.x, base - 0.12, mid.y),
                    vec3(size.x, 0.14, size.y),
                    trim,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Millbrook Castle is a keep: its walls stand taller than a town wall, its corners
    /// carry towers, and the walls beside its east gate are a gatehouse.
    #[test]
    fn millbrook_castle_is_a_keep_with_towers_and_a_gatehouse() {
        let world = World::new();
        let keep = world
            .roofs
            .iter()
            .find(|r| r.style == RoofStyle::Keep && r.covers(TilePos::new(838, 618)))
            .copied()
            .expect("Millbrook Castle has a keep roof");
        assert_eq!(keep_at(&world, keep.min), Some(keep));
        assert_eq!(part(&world, &keep, keep.min), Part::Tower);
        assert_eq!(
            wall_height(&world, TilePos::new(838, keep.min.y)),
            Some(KEEP_WALL)
        );
        assert!(KEEP_WALL >= 3.0);
        let gate: Vec<TilePos> = (keep.min.y..=keep.max.y)
            .map(|y| TilePos::new(keep.max.x, y))
            .filter(|&p| is_wall(&world, p) && part(&world, &keep, p) == Part::Gate)
            .collect();
        assert_eq!(
            gate.len(),
            2,
            "two gatehouse towers flank the gate: {gate:?}"
        );
        // Keep walls are drawn taller than ordinary ones, and nothing off the rim is.
        assert_eq!(keep_at(&world, TilePos::new(838, 618)), None);
    }
}
