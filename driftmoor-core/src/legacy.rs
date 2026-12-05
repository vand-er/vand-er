//! Driftmoor began as a small 128x160 map. Its towns now sit inside a much larger
//! continent. Each original area (a "site") moves as one rigid block to its new
//! place, so everything inside it (buildings, NPCs, quest spots, objects) keeps its
//! layout.
//!
//! Code that names a fixed spot from the original map writes `legacy(x, y)`, which
//! returns the spot's position in the new world.

use crate::types::TilePos;

/// A rectangle of the original map (inclusive) and how far it moved.
pub struct Site {
    pub name: &'static str,
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub dx: i32,
    pub dy: i32,
}

impl Site {
    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
}

/// First match wins, so overlapping rectangles are resolved by order.
pub const SITES: &[Site] = &[
    Site {
        name: "Throne keep",
        x0: 108,
        y0: 9,
        x1: 124,
        y1: 23,
        dx: 476,
        dy: 184,
    },
    Site {
        name: "Vyrnax lair",
        x0: 85,
        y0: 0,
        x1: 107,
        y1: 20,
        dx: 585,
        dy: 98,
    },
    Site {
        name: "Demons",
        x0: 58,
        y0: 0,
        x1: 80,
        y1: 14,
        dx: 837,
        dy: 77,
    },
    Site {
        name: "Banner arena",
        x0: 6,
        y0: 6,
        x1: 30,
        y1: 26,
        dx: 206,
        dy: 704,
    },
    Site {
        name: "Pker fields",
        x0: 30,
        y0: 13,
        x1: 82,
        y1: 25,
        dx: 736,
        dy: 337,
    },
    Site {
        name: "Edgemere",
        x0: 18,
        y0: 27,
        x1: 40,
        y1: 48,
        dx: 715,
        dy: 363,
    },
    Site {
        name: "Trading Post",
        x0: 54,
        y0: 29,
        x1: 80,
        y1: 51,
        dx: 729,
        dy: 360,
    },
    Site {
        name: "Raiders",
        x0: 20,
        y0: 50,
        x1: 38,
        y1: 69,
        dx: 709,
        dy: 396,
    },
    Site {
        name: "Ashford",
        x0: 74,
        y0: 50,
        x1: 107,
        y1: 77,
        dx: 752,
        dy: 386,
    },
    Site {
        name: "SE mine",
        x0: 86,
        y0: 78,
        x1: 93,
        y1: 83,
        dx: 812,
        dy: 418,
    },
    Site {
        name: "Cow field",
        x0: 56,
        y0: 80,
        x1: 78,
        y1: 98,
        dx: 810,
        dy: 481,
    },
    Site {
        name: "Millbrook",
        x0: 13,
        y0: 94,
        x1: 43,
        y1: 118,
        dx: 814,
        dy: 511,
    },
    Site {
        name: "Chapel",
        x0: 26,
        y0: 119,
        x1: 43,
        y1: 127,
        dx: 814,
        dy: 511,
    },
    Site {
        name: "Farm strip",
        x0: 49,
        y0: 92,
        x1: 62,
        y1: 118,
        dx: 821,
        dy: 503,
    },
    Site {
        name: "Wheat",
        x0: 66,
        y0: 108,
        x1: 90,
        y1: 126,
        dx: 723,
        dy: 435,
    },
    Site {
        name: "Fenwick",
        x0: 0,
        y0: 115,
        x1: 25,
        y1: 145,
        dx: 732,
        dy: 471,
    },
    Site {
        name: "Tidewatch",
        x0: 4,
        y0: 146,
        x1: 16,
        y1: 156,
        dx: 749,
        dy: 514,
    },
    Site {
        name: "Marsh",
        x0: 26,
        y0: 128,
        x1: 46,
        y1: 159,
        dx: 799,
        dy: 515,
    },
    Site {
        name: "Dunerest",
        x0: 104,
        y0: 148,
        x1: 123,
        y1: 157,
        dx: 844,
        dy: 664,
    },
    Site {
        name: "Crypts",
        x0: 100,
        y0: 117,
        x1: 117,
        y1: 131,
        dx: 1016,
        dy: 437,
    },
    Site {
        name: "Ember Pits",
        x0: 100,
        y0: 132,
        x1: 117,
        y1: 147,
        dx: 450,
        dy: 533,
    },
];

/// The site an original-map position belongs to, if any.
pub const fn site_of(x: i32, y: i32) -> Option<&'static Site> {
    let mut i = 0;
    while i < SITES.len() {
        if SITES[i].contains(x, y) {
            return Some(&SITES[i]);
        }
        i += 1;
    }
    None
}

/// Where a spot of the original map is now. Panics for a spot outside every site
/// (a bug: every original spot that code refers to belongs to a site).
pub const fn legacy(x: i32, y: i32) -> TilePos {
    match site_of(x, y) {
        Some(s) => TilePos::new(x + s.dx, y + s.dy),
        None => panic!("legacy(): original-map position outside every site"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_do_not_overlap_in_the_new_world() {
        for (i, a) in SITES.iter().enumerate() {
            for b in &SITES[i + 1..] {
                if a.dx == b.dx && a.dy == b.dy {
                    continue;
                }
                let (ax0, ax1, ay0, ay1) = (a.x0 + a.dx, a.x1 + a.dx, a.y0 + a.dy, a.y1 + a.dy);
                let (bx0, bx1, by0, by1) = (b.x0 + b.dx, b.x1 + b.dx, b.y0 + b.dy, b.y1 + b.dy);
                let overlap = ax0 <= bx1 && bx0 <= ax1 && ay0 <= by1 && by0 <= ay1;
                assert!(
                    !overlap,
                    "sites {} and {} overlap after moving",
                    a.name, b.name
                );
            }
        }
    }
}
