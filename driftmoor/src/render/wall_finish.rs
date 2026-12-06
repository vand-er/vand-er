//! What a house wall is made of (#295): the trim each kingdom's `WallFinish` lays over the
//! plain wall, in its look's `trim` colour. An oak frame, corner stones, a stone footing,
//! log courses, a painted band, tarred boards, stone courses, woven stakes or rubble.
//! Each piece stands a little proud of both faces of the wall, so it shows inside and out.

use crate::render::lit::LitBatch;
use crate::render::palette::{StyleLook, WallFinish};
use macroquad::prelude::*;

/// How far trim stands proud of each face of the wall.
const PROUD: f32 = 0.03;

/// One run of wall to finish: its foot's middle, its length along the run and thickness
/// across it, its height, which way it runs, and which of its two ends (low, high) are a
/// building's corner rather than the wall carrying straight on.
pub(crate) struct Run {
    pub foot: Vec3,
    pub len: f32,
    pub thick: f32,
    pub high: f32,
    pub along_x: bool,
    pub corners: [bool; 2],
}

impl Run {
    /// A piece of trim: `from..to` along the run (0 at its middle), `low..high` up it.
    fn piece(&self, lit: &mut LitBatch, from: f32, to: f32, low: f32, high: f32, c: Color) {
        let (mid, len, thick) = ((from + to) * 0.5, to - from, self.thick + 2.0 * PROUD);
        let (offset, size) = if self.along_x {
            (vec3(mid, low, 0.0), vec3(len, high - low, thick))
        } else {
            (vec3(0.0, low, mid), vec3(thick, high - low, len))
        };
        lit.block(self.foot + offset, size, c);
    }

    /// A band the whole length of the run, `low..high` up it.
    fn band(&self, lit: &mut LitBatch, low: f32, high: f32, c: Color) {
        let h = self.len * 0.5;
        self.piece(lit, -h, h, low, high, c);
    }

    /// A post `w` wide at each corner end of the run (or at both ends, `every_end`).
    fn posts(
        &self,
        lit: &mut LitBatch,
        w: f32,
        every_end: bool,
        rows: &[(f32, f32, f32)],
        c: Color,
    ) {
        let h = self.len * 0.5;
        for (end, corner) in [(-1.0, self.corners[0]), (1.0, self.corners[1])] {
            if !(corner || every_end) {
                continue;
            }
            for &(low, high, scale) in rows {
                let w = w * scale;
                let (from, to) = if end < 0.0 { (-h, -h + w) } else { (h - w, h) };
                self.piece(lit, from, to, low, high, c);
            }
        }
    }
}

/// Lays `look`'s wall finish over the run of wall `run`.
pub(crate) fn draw(lit: &mut LitBatch, look: &StyleLook, run: &Run) {
    let c = look.trim;
    let top = run.high;
    let full = [(0.0, top, 1.0)];
    let groove = |lit: &mut LitBatch, every: f32, thin: f32| {
        let mut y = every;
        while y < top - 0.1 {
            run.band(lit, y, y + thin, c);
            y += every;
        }
    };
    match look.finish {
        WallFinish::TimberFrame => {
            // Sill, middle rail and wall plate, and a post at each end (close studding).
            run.band(lit, 0.0, 0.14, c);
            run.band(lit, top * 0.5 - 0.05, top * 0.5 + 0.05, c);
            run.band(lit, top - 0.1, top, c);
            run.posts(lit, 0.12, true, &full, c);
        }
        WallFinish::Quoined => {
            // Dressed corner stones, long and short in turn, on a low footing.
            run.band(lit, 0.0, 0.2, c);
            let rows: Vec<_> = (0..4)
                .map(|k| {
                    let low = 0.2 + k as f32 * (top - 0.2) / 4.0;
                    let scale = if k % 2 == 0 { 1.0 } else { 0.55 };
                    (low + 0.03, low + (top - 0.2) / 4.0 - 0.03, scale)
                })
                .collect();
            run.posts(lit, 0.42, false, &rows, c);
        }
        WallFinish::Cob => run.band(lit, 0.0, 0.5, c),
        WallFinish::Logs => {
            groove(lit, 0.36, 0.06);
            // The log ends crossing at each corner.
            run.posts(lit, 0.16, false, &full, c);
        }
        WallFinish::Mudbrick => {
            run.band(lit, 0.0, 0.16, c);
            run.band(lit, top - 0.42, top - 0.26, c);
        }
        WallFinish::Weatherboard => {
            run.band(lit, 0.0, 0.12, c);
            groove(lit, 0.22, 0.035);
            run.posts(lit, 0.1, false, &full, c);
        }
        WallFinish::Ashlar => {
            run.band(lit, 0.0, 0.25, c);
            groove(lit, 0.42, 0.03);
        }
        WallFinish::Wattle => {
            // A stake every hand's breadth, and the rail they are woven to.
            let h = run.len * 0.5;
            let mut a = -h + 0.06;
            while a < h - 0.02 {
                run.piece(lit, a - 0.035, a + 0.035, 0.0, top, c);
                a += 0.25;
            }
            run.band(lit, top - 0.12, top, c);
        }
        WallFinish::Rubble => {
            run.band(lit, 0.0, 0.55, c);
            run.band(lit, top * 0.6, top * 0.6 + 0.1, c);
            run.posts(lit, 0.3, false, &full, c);
        }
    }
}
