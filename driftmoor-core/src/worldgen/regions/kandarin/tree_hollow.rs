//! Tree Hollow, the town whose counterpart is Tree Gnome Village.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    let c = p(300, 656);
    // Three hedge rings, each with its gap on a different side, and baffles between.
    let rings = [(13, p(300, 643)), (16, p(300, 672)), (19, p(319, 656))];
    for (h, gap) in rings {
        b.ring(p(c.x - h, c.y - h), p(c.x + h, c.y + h), T::Fence, &|q| {
            (q.x - gap.x).abs() <= 1 && (q.y - gap.y).abs() <= 1
        });
    }
    for y in 658..=660 {
        b.block(p(317, y), T::Fence);
        b.block(p(318, y), T::Fence);
    }
    for x in 302..=303 {
        b.block(p(x, 670), T::Fence);
        b.block(p(x, 671), T::Fence);
    }
    b.road(&[p(320, 656), p(363, 656)], 2);
    // The village inside.
    hut(b, p(292, 649), 3, T::HouseWall, p(292, 652));
    hut(b, p(308, 649), 3, T::HouseWall, p(308, 652));
    hut(b, p(292, 663), 3, T::HouseWall, p(292, 660));
    hut(b, p(300, 664), 2, T::HouseWall, p(300, 662));
    b.creatures(Cr::Gnome, c, 6, 7);
    b.creatures(Cr::Gnome, p(300, 640), 2, 1);
    b.label("Tree Hollow", p(300, 652), L::Town);
}
