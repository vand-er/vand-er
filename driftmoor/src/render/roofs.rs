//! A roof on every building (`World::buildings`): gabled or hipped over timber houses,
//! covered the way their kingdom roofs houses (tiles, slate, steep thatch, low turf, heavy
//! flags; flat in the desert), flat stone roofs behind a parapet over halls and banks, and
//! a spire on each small tower. Its shape and colours come from `palette::building_roof` (the building's
//! `RoofStyle` and `Style`). Whether one is drawn is `Building::roof_shown`: not while the
//! player is inside it or it stands between the camera and the player, and none with
//! "Hide roofs" on. https://oldschool.runescape.wiki/w/Settings

use crate::render::lit::LitBatch;
use crate::render::palette::{self as pal, RoofColours, RoofKind, RoofLook};
use crate::render::sight::Sight;
use crate::render::terrain::fog_amount;
use crate::types::TilePos;
use crate::world::World;
use driftmoor_core::buildings::Building;
use driftmoor_core::roofs::{Roof, RoofStyle};
use macroquad::prelude::*;

/// A timber wall's top (with its eave) and a stone wall's, above the ground: roofs sit on
/// them (see `render::walls`).
const TIMBER_TOP: f32 = 2.02;
const STONE_TOP: f32 = 2.2;
/// A small tower's ring wall top (`terrain::CASTLE_TOWER`).
const TOWER_TOP: f32 = 3.4;

/// The building's roof's footprint on the ground (x, z), from its walls' outer edges.
fn footprint(building: &Building) -> (Vec2, Vec2) {
    let (lo, hi) = building.ground_rect();
    (Vec2::from(lo), Vec2::from(hi))
}

/// The height the roof starts at: its walls' top over the highest corner under it.
fn eave_height(world: &World, roof: &Roof) -> f32 {
    let ground = [
        (roof.min.x, roof.min.y),
        (roof.max.x, roof.min.y),
        (roof.min.x, roof.max.y),
        (roof.max.x, roof.max.y),
    ]
    .into_iter()
    .flat_map(|(x, y)| world.heights.tile_corners(x, y))
    .fold(f32::MIN, f32::max);
    ground
        + match roof.style {
            RoofStyle::Gable => TIMBER_TOP,
            RoofStyle::Flat => STONE_TOP,
            RoofStyle::Spire => TOWER_TOP,
            RoofStyle::Keep => crate::render::keeps::KEEP_WALL,
        }
}

/// How high a roof rises above its eaves (`width` across its span): thatch steepest, turf
/// lowest.
fn rise(style: RoofStyle, kind: RoofKind, width: f32) -> f32 {
    match (style, kind) {
        (RoofStyle::Spire, _) => width * 0.8 + 0.8,
        (RoofStyle::Flat | RoofStyle::Keep, _) | (_, RoofKind::Flat) => 0.5,
        (_, RoofKind::Thatch) => (width * 0.6).min(3.2),
        (_, RoofKind::Slate) => (width * 0.45).min(2.6),
        (_, RoofKind::Tiled) => (width * 0.42).min(2.4),
        (_, RoofKind::Turf) => (width * 0.3).min(1.8),
        (_, RoofKind::Flags) => (width * 0.22).min(1.3),
    }
}

/// How far a gable's eaves reach past its walls.
fn overhang(kind: RoofKind) -> f32 {
    match kind {
        RoofKind::Thatch => 0.3,
        RoofKind::Turf => 0.25,
        RoofKind::Slate | RoofKind::Tiled => 0.18,
        RoofKind::Flags => 0.15,
        RoofKind::Flat => 0.0,
    }
}

/// Draws the roofs within `view_r` of the player, fading into `fog`.
pub(crate) fn draw_roofs(
    world: &World,
    player: TilePos,
    hide_all: bool,
    sight: &Sight,
    view_r: i32,
    fog: Color,
) {
    if hide_all {
        return;
    }
    let mut lit = LitBatch::new();
    lit.fog = fog;
    let me = vec2(player.x as f32 + 0.5, player.y as f32 + 0.5);
    for building in world.buildings.iter() {
        if !crate::worldgen::same_area(building.min, player) {
            continue;
        }
        let (lo, hi) = footprint(building);
        let nearest = me.clamp(lo, hi);
        let dist = nearest.distance(me);
        if dist > view_r as f32 {
            continue;
        }
        let roof = building.roof();
        let look = pal::building_roof(building);
        let base = eave_height(world, &roof);
        let top = base + rise(roof.style, look.kind, (hi - lo).min_element());
        if !building.roof_shown(player, hide_all, &sight.0, top) {
            continue;
        }
        lit.fog_amount = fog_amount(dist, view_r as f32);
        draw_roof(&mut lit, roof.style, &look, lo, hi, base);
    }
    lit.flush();
}

/// One roof over the ground rectangle `lo..hi`, its eaves at height `y`.
fn draw_roof(lit: &mut LitBatch, style: RoofStyle, look: &RoofLook, lo: Vec2, hi: Vec2, y: f32) {
    let (kind, c) = (look.kind, &look.colours);
    let width = (hi - lo).min_element();
    let rise = rise(style, kind, width);
    match style {
        RoofStyle::Gable if kind != RoofKind::Flat => {
            let o = Vec2::splat(overhang(kind));
            if look.hipped {
                hipped(lit, lo - o, hi + o, y, rise, c);
            } else {
                gable(lit, lo - o, hi + o, y, rise, overhang(kind), c);
            }
        }
        RoofStyle::Gable | RoofStyle::Flat => flat(lit, lo, hi, y, c),
        // The keep's own crenellated walls ring it: just the roof inside them.
        RoofStyle::Keep => {
            let (lo, hi) = (lo + Vec2::ONE, hi - Vec2::ONE);
            let mid = (lo + hi) * 0.5;
            let size = hi - lo;
            lit.block(
                vec3(mid.x, y - 0.1, mid.y),
                vec3(size.x, 0.12, size.y),
                c.cover,
            );
        }
        RoofStyle::Spire => {
            let mid = (lo + hi) * 0.5;
            let r = width * 0.5 + 0.35;
            lit.cylinder(vec3(mid.x, y, mid.y), r, r, 0.12, c.ridge);
            lit.cone(vec3(mid.x, y + 0.12, mid.y), r, rise, c.cover);
        }
    }
}

/// A gabled roof over `lo..hi`: two slopes meeting at a ridge along the longer side,
/// `rise` above the eaves, closed at the ends by plastered gables.
fn gable(lit: &mut LitBatch, lo: Vec2, hi: Vec2, y: f32, rise: f32, over: f32, c: &RoofColours) {
    let size = hi - lo;
    let along_x = size.x >= size.y;
    // Corners in (along, across) terms, turned into world points.
    let (a0, a1, b0, b1) = if along_x {
        (lo.x, hi.x, lo.y, hi.y)
    } else {
        (lo.y, hi.y, lo.x, hi.x)
    };
    let at = |a: f32, b: f32, h: f32| {
        if along_x {
            vec3(a, h, b)
        } else {
            vec3(b, h, a)
        }
    };
    let mid = (b0 + b1) * 0.5;
    let ridge = y + rise;
    let inside = at((a0 + a1) * 0.5, mid, y + rise * 0.3);
    let thick = 0.12;
    for b in [b0, b1] {
        // Each slope is a slab: its top face, and its underside a little lower.
        lit.face_out(
            &[
                at(a0, b, y),
                at(a1, b, y),
                at(a1, mid, ridge),
                at(a0, mid, ridge),
            ],
            inside,
            c.cover,
        );
        lit.face_out(
            &[
                at(a0, b, y - thick),
                at(a1, b, y - thick),
                at(a1, mid, ridge - thick),
                at(a0, mid, ridge - thick),
            ],
            vec3(inside.x, ridge + 1.0, inside.z),
            c.cover,
        );
        // The slope's lower edge.
        for a in [a0, a1] {
            let end = [
                at(a, b, y),
                at(a, b, y - thick),
                at(a, mid, ridge - thick),
                at(a, mid, ridge),
            ];
            lit.face_out(&end, inside, c.cover);
        }
        lit.face_out(
            &[
                at(a0, b, y),
                at(a1, b, y),
                at(a1, b, y - thick),
                at(a0, b, y - thick),
            ],
            inside,
            c.cover,
        );
    }
    // The gable ends, set back under the overhang to the walls' line.
    let inset = over * 0.8;
    for a in [a0 + inset, a1 - inset] {
        lit.face_out(
            &[
                at(a, b0 + inset, y),
                at(a, b1 - inset, y),
                at(a, mid, ridge - thick),
            ],
            inside,
            c.ends,
        );
    }
    // A ridge along the top.
    let (r0, r1) = (at(a0 - 0.04, mid, ridge), at(a1 + 0.04, mid, ridge));
    lit.rod_in(&Mat4::IDENTITY, r0, r1, 0.2, c.ridge);
}

/// A hipped roof over `lo..hi`: slopes down on all four sides from a ridge along the longer
/// side (a point over a square), `rise` above the eaves, every hip at the same pitch.
fn hipped(lit: &mut LitBatch, lo: Vec2, hi: Vec2, y: f32, rise: f32, c: &RoofColours) {
    let size = hi - lo;
    let along_x = size.x >= size.y;
    let (a0, a1, b0, b1) = if along_x {
        (lo.x, hi.x, lo.y, hi.y)
    } else {
        (lo.y, hi.y, lo.x, hi.x)
    };
    let at = |a: f32, b: f32, h: f32| {
        if along_x {
            vec3(a, h, b)
        } else {
            vec3(b, h, a)
        }
    };
    let mid = (b0 + b1) * 0.5;
    let half = (b1 - b0) * 0.5;
    // The ridge's ends, set in from each end as far as the roof is half wide.
    let (r0, r1) = (a0 + half, (a1 - half).max(a0 + half));
    let ridge = y + rise;
    let inside = at((a0 + a1) * 0.5, mid, y + rise * 0.3);
    let thick = 0.12;
    let slopes = |h: f32| {
        [
            vec![
                at(a0, b0, y + h),
                at(a1, b0, y + h),
                at(r1, mid, ridge + h),
                at(r0, mid, ridge + h),
            ],
            vec![
                at(a0, b1, y + h),
                at(a1, b1, y + h),
                at(r1, mid, ridge + h),
                at(r0, mid, ridge + h),
            ],
            vec![at(a0, b0, y + h), at(a0, b1, y + h), at(r0, mid, ridge + h)],
            vec![at(a1, b0, y + h), at(a1, b1, y + h), at(r1, mid, ridge + h)],
        ]
    };
    for face in slopes(0.0) {
        lit.face_out(&face, inside, c.cover);
    }
    // The underside, seen under the eaves.
    for face in slopes(-thick) {
        lit.face_out(&face, vec3(inside.x, ridge + 1.0, inside.z), c.cover);
    }
    // The eaves' edge all round.
    let corners = [at(a0, b0, y), at(a1, b0, y), at(a1, b1, y), at(a0, b1, y)];
    for k in 0..4 {
        let (p, q) = (corners[k], corners[(k + 1) % 4]);
        let down = vec3(0.0, thick, 0.0);
        lit.face_out(&[p, q, q - down, p - down], inside, c.cover);
    }
    // The ridge, and a hip from each corner up to it.
    let (top0, top1) = (at(r0, mid, ridge), at(r1, mid, ridge));
    lit.rod_in(&Mat4::IDENTITY, top0, top1, 0.2, c.ridge);
    for (k, corner) in corners.into_iter().enumerate() {
        let end = if k == 0 || k == 3 { top0 } else { top1 };
        lit.rod_in(&Mat4::IDENTITY, corner, end, 0.14, c.ridge);
    }
}

/// A flat stone roof over `lo..hi` at height `y`, ringed by a parapet with a merlon on
/// every other tile.
fn flat(lit: &mut LitBatch, lo: Vec2, hi: Vec2, y: f32, c: &RoofColours) {
    let size = hi - lo;
    let mid = (lo + hi) * 0.5;
    lit.block(
        vec3(mid.x, y - 0.1, mid.y),
        vec3(size.x, 0.12, size.y),
        c.cover,
    );
    const WALL: f32 = 0.22;
    const LOW: f32 = 0.3;
    for (from, to) in [
        (vec2(lo.x, lo.y), vec2(hi.x, lo.y)),
        (vec2(lo.x, hi.y), vec2(hi.x, hi.y)),
        (vec2(lo.x, lo.y), vec2(lo.x, hi.y)),
        (vec2(hi.x, lo.y), vec2(hi.x, hi.y)),
    ] {
        let along = to - from;
        let len = along.length();
        let dir = along / len;
        let size = |l: f32, h: f32| {
            if dir.x.abs() > 0.5 {
                vec3(l + WALL, h, WALL)
            } else {
                vec3(WALL, h, l + WALL)
            }
        };
        let c_mid = (from + to) * 0.5;
        lit.block(vec3(c_mid.x, y, c_mid.y), size(len, LOW), c.ridge);
        let mut k = 0.5;
        while k < len {
            let p = from + dir * k;
            lit.block(vec3(p.x, y + LOW, p.y), size(0.5 - WALL, 0.25), c.ridge);
            k += 2.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_house_roof_is_a_closed_gable_over_its_walls() {
        let mut lit = LitBatch::new();
        let house = Building::new(
            TilePos::new(10, 10),
            TilePos::new(15, 13),
            RoofStyle::Gable,
            Vec::new(),
        );
        let roof = house.roof();
        let (lo, hi) = footprint(&house);
        let look = pal::StyleLook {
            roof_kind: RoofKind::Thatch,
            ..pal::style_look(driftmoor_core::worldgen::style::Style::Heartland)
        };
        let look = pal::roof_look(roof.style, look);
        draw_roof(&mut lit, roof.style, &look, lo, hi, 2.0);
        let tris = lit.triangles();
        let ys = tris.iter().flat_map(|(t, _)| t.iter().map(|p| p.y));
        let top = ys.fold(f32::MIN, f32::max);
        assert!(
            top > 2.0 + 1.5,
            "a steep thatch rises well above its eaves: {top}"
        );
        // The eaves reach past every wall.
        let xs: Vec<f32> = tris
            .iter()
            .flat_map(|(t, _)| t.iter().map(|p| p.x))
            .collect();
        let zs: Vec<f32> = tris
            .iter()
            .flat_map(|(t, _)| t.iter().map(|p| p.z))
            .collect();
        assert!(xs.iter().cloned().fold(f32::MAX, f32::min) < 10.0);
        assert!(xs.iter().cloned().fold(f32::MIN, f32::max) > 16.0);
        assert!(zs.iter().cloned().fold(f32::MAX, f32::min) < 10.0);
        assert!(zs.iter().cloned().fold(f32::MIN, f32::max) > 14.0);
    }
}
