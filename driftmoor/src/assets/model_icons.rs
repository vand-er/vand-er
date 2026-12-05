//! Inventory icons rendered from the items' own ground models (#231).
//!
//! In OSRS every inventory sprite is made from the item's dropped model, so the icon and the
//! thing on the floor always match: <https://oldschool.runescape.wiki/w/Item> (the local wiki
//! copy has no pages yet). Driftmoor does the same at start-up: each model from
//! `item_models` is drawn on the CPU into the 24x24 icon grid at a fixed pose for its kind
//! (blades corner to corner, armour laid flat with the neck up, helms seen from the front),
//! with its own light from the top-left, and then gets the same dark 1px outline and drop
//! shadow as the painted icons (`icons::finish`). Nothing is random, so every start draws
//! the same pixels. An item whose model would come out as a speck keeps its painted icon.

use super::icons::{Canvas, GRID};
use super::item_models::{self, Part, Tri};
use crate::types::{EquipSlot, ItemId};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// Subsamples per pixel along each axis.
const SS: usize = 4;
/// A pixel is drawn when at least this many of its `SS * SS` subsamples are covered, so
/// thin blades and rods still read as a 1px line without stair-step specks.
const COVER: usize = 3;
/// The model fits in the cell minus this border: 1px for the outline at the top-left,
/// 3 at the bottom-right for the outline and the shadow.
const PAD_LO: f32 = 1.0;
const PAD_HI: f32 = 3.0;
/// Pixels per model unit for every coin pile, so bigger stacks draw bigger.
const COIN_SCALE: f32 = 54.0;
/// Fewer opaque pixels than this and the painted icon is used instead.
pub(super) const MIN_PIXELS: usize = 30;

/// How an icon looks at its model: turn about the vertical, then tilt towards the viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    yaw: f32,
    /// 0 looks at the model from the side, a right angle straight down.
    pitch: f32,
}

/// Models lie on the ground with long items along +X. The pose turns that into the usual
/// inventory picture for the item's kind.
pub(super) fn pose(id: ItemId) -> Pose {
    match id.def().equip_slot {
        // Helms stand upright: seen from the front, turned a little, from just above.
        Some(EquipSlot::Head) => Pose {
            yaw: -FRAC_PI_2 + 0.5,
            pitch: 0.45,
        },
        // Body armour, legs, capes and shields lie flat with the neck or waist (+X) up.
        Some(EquipSlot::Body | EquipSlot::Legs | EquipSlot::Cape | EquipSlot::Shield) => Pose {
            yaw: FRAC_PI_2,
            pitch: 1.35,
        },
        // Everything else lies at a slant, long things running corner to corner.
        _ => Pose {
            yaw: FRAC_PI_4,
            pitch: 0.95,
        },
    }
}

/// Coins are seen from a little lower than other things so the stacks show their height.
const COIN_POSE: Pose = Pose {
    yaw: 0.3,
    pitch: 0.75,
};

/// Where the icon light comes from, in view space (x right, y up, z towards the viewer):
/// the top-left and a little in front, as in the painted icons.
const ICON_LIGHT: Vec3 = vec3(-0.45, 0.75, 0.5);

/// Brightness of a face with view-space normal `n`: a wrapped Lambert term like the
/// world's, with a deeper range so small icons keep three clear tones.
fn icon_brightness(n: Vec3) -> f32 {
    let d = n.normalize_or_zero().dot(ICON_LIGHT.normalize());
    0.5 + 0.62 * (0.5 + 0.5 * d)
}

fn view(pose: Pose) -> Quat {
    Quat::from_rotation_x(pose.pitch) * Quat::from_rotation_y(pose.yaw)
}

/// Draws `id`'s model into `k`. False (and `k` untouched) when it would be too small to
/// read, so the caller paints the 2D icon instead.
pub(super) fn paint_item(k: &mut Canvas, id: ItemId) -> bool {
    let px = render(&item_models::item_model(id), pose(id), None);
    if count(&px) < MIN_PIXELS {
        return false;
    }
    blit(k, &px);
    true
}

/// Draws the coin pile for `tier` (see `icons::COIN_TIERS`) at one shared scale.
pub(super) fn paint_coins(k: &mut Canvas, tier: usize) {
    let px = render(&item_models::coin_pile(tier), COIN_POSE, Some(COIN_SCALE));
    blit(k, &px);
}

type Pixels = [[Option<[f32; 3]>; GRID]; GRID];

fn count(px: &Pixels) -> usize {
    px.iter().flatten().filter(|p| p.is_some()).count()
}

fn blit(k: &mut Canvas, px: &Pixels) {
    for (y, row) in px.iter().enumerate() {
        for (x, p) in row.iter().enumerate() {
            if let Some(col) = p {
                k.set(x as i32, y as i32, *col);
            }
        }
    }
}

/// Renders the parts into a grid of lit pixels: orthographic, the model fitted to the cell
/// (or at `scale` pixels per unit), z-buffered, `SS`x`SS` subsamples a pixel.
fn render(parts: &[Part], pose: Pose, scale: Option<f32>) -> Pixels {
    let rot = view(pose);
    // View space: x right, y up, z towards the viewer.
    let tris: Vec<([Vec3; 3], [f32; 3])> = item_models::triangles(parts)
        .iter()
        .map(|t: &Tri| {
            let lit = icon_brightness(rot * t.n);
            let c = [t.color.r * lit, t.color.g * lit, t.color.b * lit];
            (t.p.map(|p| rot * p), c.map(|v| v.min(1.0)))
        })
        .collect();
    let mut lo = Vec2::splat(f32::MAX);
    let mut hi = Vec2::splat(f32::MIN);
    for (p, _) in &tris {
        for v in p {
            lo = lo.min(vec2(v.x, -v.y));
            hi = hi.max(vec2(v.x, -v.y));
        }
    }
    let room = GRID as f32 - PAD_LO - PAD_HI;
    let size = (hi - lo).max(Vec2::splat(1e-4));
    let scale = scale.unwrap_or(room / size.max_element());
    // Centre the model in the room left for it.
    let centre = vec2(PAD_LO + room / 2.0, PAD_LO + room / 2.0);
    let mid = (lo + hi) / 2.0;
    let to_px = |v: Vec3| (vec2(v.x, -v.y) - mid) * scale + centre;

    const S: usize = GRID * SS;
    let mut depth = vec![f32::MIN; S * S];
    let mut colour = vec![[0.0f32; 3]; S * S];
    for (p, c) in &tris {
        let a = to_px(p[0]) * SS as f32;
        let b = to_px(p[1]) * SS as f32;
        let d = to_px(p[2]) * SS as f32;
        let area = edge(a, b, d);
        if area.abs() < 1e-6 {
            continue;
        }
        let (x0, x1) = (a.x.min(b.x).min(d.x), a.x.max(b.x).max(d.x));
        let (y0, y1) = (a.y.min(b.y).min(d.y), a.y.max(b.y).max(d.y));
        let xs = (x0.floor().max(0.0) as usize)..(x1.ceil().min(S as f32) as usize);
        let ys = (y0.floor().max(0.0) as usize)..(y1.ceil().min(S as f32) as usize);
        for sy in ys {
            for sx in xs.clone() {
                let q = vec2(sx as f32 + 0.5, sy as f32 + 0.5);
                let (w0, w1, w2) = (
                    edge(b, d, q) / area,
                    edge(d, a, q) / area,
                    edge(a, b, q) / area,
                );
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * p[0].z + w1 * p[1].z + w2 * p[2].z;
                let i = sy * S + sx;
                if z > depth[i] {
                    depth[i] = z;
                    colour[i] = *c;
                }
            }
        }
    }

    let mut out: Pixels = [[None; GRID]; GRID];
    for (y, row) in out.iter_mut().enumerate() {
        for (x, px) in row.iter_mut().enumerate() {
            let mut sum = [0.0f32; 3];
            let mut n = 0;
            for sy in y * SS..(y + 1) * SS {
                for sx in x * SS..(x + 1) * SS {
                    let i = sy * S + sx;
                    if depth[i] > f32::MIN {
                        n += 1;
                        for ch in 0..3 {
                            sum[ch] += colour[i][ch];
                        }
                    }
                }
            }
            if n >= COVER {
                *px = Some(sum.map(|v| v / n as f32));
            }
        }
    }
    out
}

/// Twice the signed area of the triangle (a, b, q).
fn edge(a: Vec2, b: Vec2, q: Vec2) -> f32 {
    (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::icons::COIN_TIERS;
    use crate::assets::item_models::all_items;

    #[test]
    fn every_item_renders_from_its_model() {
        let small: Vec<ItemId> = all_items()
            .into_iter()
            .filter(|&id| count(&render(&item_models::item_model(id), pose(id), None)) < MIN_PIXELS)
            .collect();
        assert!(
            small.is_empty(),
            "these fall back to painted icons: {small:?}"
        );
    }

    #[test]
    fn rendering_is_deterministic_and_fits_the_cell() {
        for id in all_items() {
            let a = render(&item_models::item_model(id), pose(id), None);
            let b = render(&item_models::item_model(id), pose(id), None);
            assert_eq!(a, b, "{id:?} draws differently twice");
            // The outline and shadow need the edge rows free.
            for i in 0..GRID {
                assert!(
                    a[0][i].is_none() && a[i][0].is_none(),
                    "{id:?} touches the top-left"
                );
                for j in GRID - 2..GRID {
                    assert!(
                        a[j][i].is_none() && a[i][j].is_none(),
                        "{id:?} leaves no room for the shadow"
                    );
                }
            }
        }
    }

    #[test]
    fn coin_icons_grow_with_the_stack() {
        let sizes: Vec<usize> = (0..COIN_TIERS.len())
            .map(|t| {
                count(&render(
                    &item_models::coin_pile(t),
                    COIN_POSE,
                    Some(COIN_SCALE),
                ))
            })
            .collect();
        // Loose coins spread out (tiers 0-4), then stacks start small and grow (5 on);
        // the first stacks pile coins on top of each other, so they cover less than five
        // loose ones.
        let (loose, stacks) = sizes.split_at(5);
        assert!(loose.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
        assert!(stacks.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
        assert_eq!(sizes.iter().max(), sizes.last(), "{sizes:?}");
        assert!(sizes[0] >= 12, "one coin is still visible: {sizes:?}");
    }

    /// The opaque pixels' spread across the cell: (along x, along y, along x - y, along x + y).
    fn spread(id: ItemId) -> [f32; 4] {
        let px = render(&item_models::item_model(id), pose(id), None);
        let mut lo = [f32::MAX; 4];
        let mut hi = [f32::MIN; 4];
        for y in 0..GRID {
            for x in 0..GRID {
                if px[y][x].is_some() {
                    let (x, y) = (x as f32, y as f32);
                    for (k, v) in [x, y, x - y, x + y].into_iter().enumerate() {
                        lo[k] = lo[k].min(v);
                        hi[k] = hi[k].max(v);
                    }
                }
            }
        }
        [0, 1, 2, 3].map(|k| hi[k] - lo[k])
    }

    #[test]
    fn swords_run_corner_to_corner_and_legs_stand_up() {
        // Bottom-left to top-right: long along x - y, narrow along x + y.
        let [_, _, along, across] = spread(ItemId::BronzeSword);
        assert!(
            along > across * 2.0,
            "the sword lies on the diagonal: {along} by {across}"
        );
        let [w, h, ..] = spread(ItemId::BronzePlatelegs);
        assert!(
            h > w,
            "platelegs stand with the waist up: {w} wide, {h} tall"
        );
    }
}
