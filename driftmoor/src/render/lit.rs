//! Flat-shaded, lit low-poly shapes: every model in the world (walls, scenery, creatures,
//! characters) is built from these boxes, spheres, cylinders and cones, shaded per face from
//! one fixed light, and gathered into a few large meshes instead of one draw call per shape.
//!
//! OSRS bakes a fixed directional light into its flat-shaded models, so a box shows a light
//! top and two different sides without any outline.
//! https://oldschool.runescape.wiki/w/Graphics_settings

use crate::render::palette as pal;
use macroquad::prelude::*;

/// Where the light comes from (towards the light). From above, a little east and north, so
/// with the default camera (south-east of the player) the top is brightest, the east face a
/// step darker and the south face darker again: three tones on every box.
pub(crate) const LIGHT: Vec3 = vec3(0.4, 0.85, -0.35);

/// The darkest a face gets (facing straight away from the light).
const AMBIENT: f32 = 0.55;

/// How bright a face with normal `n` is drawn: a wrapped Lambert term, so faces turned away
/// from the light still keep their own tone instead of all going one flat dark.
pub(crate) fn brightness(n: Vec3) -> f32 {
    let d = n.normalize_or_zero().dot(LIGHT.normalize());
    (AMBIENT + (1.0 - AMBIENT) * (0.5 + 0.5 * d) * 1.12).min(1.0)
}

/// `c` lit as a face with normal `n` (alpha untouched).
pub(crate) fn shade(c: Color, n: Vec3) -> Color {
    let k = brightness(n);
    // palette: computed (lighting)
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

/// Facets around a sphere or cylinder: few enough to read as chunky, cut stone.
const SIDES: usize = 8;
/// Rings of facets from pole to pole on a sphere.
const RINGS: usize = 5;

/// Macroquad cuts a draw call at 5,000 indices and 10,000 vertices: flush before that.
const MAX_INDICES: usize = 4800;
const MAX_VERTICES: usize = 9000;

/// Faces of a box that can be left out when something always covers them (a wall's side
/// against the next wall, the underside of anything on the ground).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Faces(u8);

impl Faces {
    pub(crate) const ALL: Faces = Faces(0b11_1111);
    pub(crate) const POS_X: Faces = Faces(1);
    pub(crate) const NEG_X: Faces = Faces(2);
    pub(crate) const TOP: Faces = Faces(4);
    pub(crate) const BOTTOM: Faces = Faces(8);
    pub(crate) const POS_Z: Faces = Faces(16);
    pub(crate) const NEG_Z: Faces = Faces(32);

    pub(crate) fn without(self, f: Faces) -> Faces {
        Faces(self.0 & !f.0)
    }

    pub(crate) fn has(self, f: Faces) -> bool {
        self.0 & f.0 != 0
    }

    /// The side facing the tile offset (dx, dz): +x, -x, +z or -z.
    pub(crate) fn side(dx: i32, dz: i32) -> Faces {
        match (dx.signum(), dz.signum()) {
            (1, _) => Faces::POS_X,
            (-1, _) => Faces::NEG_X,
            (_, 1) => Faces::POS_Z,
            _ => Faces::NEG_Z,
        }
    }
}

/// Lit faces gathered into meshes. Shapes are placed in `frame` (a model matrix; identity
/// for world coordinates), tinted for fades and hit flashes, then faded into `fog`.
pub(crate) struct LitBatch {
    v: Vec<Vertex>,
    i: Vec<u16>,
    /// The frame shapes are placed in.
    pub(crate) frame: Mat4,
    /// Opacity multiplier (corpses fading out).
    pub(crate) alpha: f32,
    /// 0..1 towards the red hit flash.
    pub(crate) flash: f32,
    /// The colour distant shapes fade into, and how far (0 = none).
    pub(crate) fog: Color,
    pub(crate) fog_amount: f32,
    /// Faces added (for tests).
    faces: usize,
}

impl Default for LitBatch {
    fn default() -> Self {
        Self::new()
    }
}

impl LitBatch {
    pub(crate) fn new() -> Self {
        Self::tinted(1.0, 0.0)
    }

    /// A batch whose shapes are faded to `alpha` and flashed `flash` of the way to red.
    pub(crate) fn tinted(alpha: f32, flash: f32) -> Self {
        Self {
            v: Vec::with_capacity(MAX_VERTICES),
            i: Vec::with_capacity(MAX_INDICES),
            frame: Mat4::IDENTITY,
            alpha,
            flash,
            fog: BLANK,
            fog_amount: 0.0,
            faces: 0,
        }
    }

    /// Faces added so far.
    #[cfg(test)]
    pub(crate) fn faces(&self) -> usize {
        self.faces
    }

    /// The final colour of a face of colour `c` facing world normal `n`.
    fn face_color(&self, c: Color, n: Vec3) -> Color {
        let f = self.flash;
        let c = shade(c, n);
        let flash = pal::FX_HIT_FLASH;
        // palette: computed (the hit flash blended in)
        let c = Color::new(
            c.r + (flash.r - c.r) * f,
            c.g + (flash.g - c.g) * f,
            c.b + (flash.b - c.b) * f,
            c.a * self.alpha,
        );
        let t = self.fog_amount;
        if t <= 0.0 {
            return c;
        }
        let g = self.fog;
        // palette: computed (fog blended in)
        Color::new(
            c.r + (g.r - c.r) * t,
            c.g + (g.g - c.g) * t,
            c.b + (g.b - c.b) * t,
            c.a,
        )
    }

    /// Room for `verts` more vertices and `idx` more indices, flushing if needed.
    fn reserve(&mut self, verts: usize, idx: usize) {
        if self.v.len() + verts > MAX_VERTICES || self.i.len() + idx > MAX_INDICES {
            self.flush();
        }
    }

    /// A flat polygon (a quad or triangle, points in order) in world space, lit by `n`.
    fn poly(&mut self, pts: &[Vec3], n: Vec3, c: Color) {
        let col = self.face_color(c, n);
        self.reserve(pts.len(), (pts.len() - 2) * 3);
        let base = self.v.len() as u16;
        for p in pts {
            self.v.push(Vertex::new2(*p, Vec2::ZERO, col));
        }
        for k in 1..pts.len() as u16 - 1 {
            self.i.extend_from_slice(&[base, base + k, base + k + 1]);
        }
        self.faces += 1;
    }

    /// A flat polygon in world space (points in order), lit as facing away from `inside`
    /// (a point within the solid it bounds). For shapes that are not boxes: roofs.
    pub(crate) fn face_out(&mut self, pts: &[Vec3], inside: Vec3, c: Color) {
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        if n.length_squared() < 1e-12 {
            return;
        }
        let mid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
        let n = if n.dot(mid - inside) < 0.0 { -n } else { n };
        self.poly(pts, n, c);
    }

    /// A flat polygon given in the batch's frame; its normal is worked out from the points.
    fn local_poly(&mut self, pts: &[Vec3], c: Color) {
        let m = self.frame;
        let w: Vec<Vec3> = pts.iter().map(|p| m.transform_point3(*p)).collect();
        let n = (w[1] - w[0]).cross(w[2] - w[0]);
        // Degenerate (a cone's tip): use the other diagonal.
        let n = if n.length_squared() < 1e-12 && w.len() > 3 {
            (w[2] - w[0]).cross(w[3] - w[0])
        } else {
            n
        };
        if n.length_squared() < 1e-12 {
            return;
        }
        self.poly(&w, n, c);
    }

    /// A flat (or nearly flat) four-sided face through `pts` in order, in the batch's
    /// frame, lit by the normal its points make: a sloped deck, a ramp's side.
    pub(crate) fn quad(&mut self, pts: [Vec3; 4], color: Color) {
        self.local_poly(&pts, color);
    }

    /// A box of `size` centred at `center`, in the batch's frame.
    pub(crate) fn cube(&mut self, center: Vec3, size: Vec3, color: Color) {
        let m = self.frame;
        self.cube_in(&m, center, size, color);
    }

    /// A box standing on `base` (the centre of its bottom face), without its underside.
    pub(crate) fn block(&mut self, base: Vec3, size: Vec3, color: Color) {
        let m = self.frame;
        let center = base + vec3(0.0, size.y * 0.5, 0.0);
        self.cube_faces_in(&m, center, size, color, Faces::ALL.without(Faces::BOTTOM));
    }

    /// A box of `size` centred at `center` in the frame `m`.
    pub(crate) fn cube_in(&mut self, m: &Mat4, center: Vec3, size: Vec3, color: Color) {
        self.cube_faces_in(m, center, size, color, Faces::ALL);
    }

    /// A box of `size` centred at `center` in the frame `m`, drawing only `faces`.
    pub(crate) fn cube_faces_in(
        &mut self,
        m: &Mat4,
        center: Vec3,
        size: Vec3,
        color: Color,
        faces: Faces,
    ) {
        let o = m.transform_point3(center);
        let ex = m.transform_vector3(vec3(size.x * 0.5, 0.0, 0.0));
        let ey = m.transform_vector3(vec3(0.0, size.y * 0.5, 0.0));
        let ez = m.transform_vector3(vec3(0.0, 0.0, size.z * 0.5));
        for (f, n, a, b) in [
            (Faces::POS_X, ex, ey, ez),
            (Faces::NEG_X, -ex, ez, ey),
            (Faces::TOP, ey, ez, ex),
            (Faces::BOTTOM, -ey, ex, ez),
            (Faces::POS_Z, ez, ex, ey),
            (Faces::NEG_Z, -ez, ey, ex),
        ] {
            if !faces.has(f) {
                continue;
            }
            let fc = o + n;
            let pts = [fc - a - b, fc + a - b, fc + a + b, fc - a + b];
            self.poly(&pts, n, color);
        }
    }

    /// A box of thickness `w` from `a` to `b` in the frame `m`.
    pub(crate) fn rod_in(&mut self, m: &Mat4, a: Vec3, b: Vec3, w: f32, color: Color) {
        let d = b - a;
        let len = d.length();
        if len < 1e-4 {
            return;
        }
        let y = d / len;
        let x = if y.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let z = x.cross(y).normalize();
        let x = y.cross(z);
        let frame =
            *m * Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), a.extend(1.0));
        self.cube_in(&frame, vec3(0.0, len * 0.5, 0.0), vec3(w, len, w), color);
    }

    /// A faceted ball of radius `r` centred at `center`, in the batch's frame.
    pub(crate) fn sphere(&mut self, center: Vec3, r: f32, color: Color) {
        self.ellipsoid(center, Vec3::splat(r), color);
    }

    /// A faceted ball stretched to radii `r` (x, y, z), in the batch's frame.
    pub(crate) fn ellipsoid(&mut self, center: Vec3, r: Vec3, color: Color) {
        self.ellipsoid_n(center, r, SIDES, RINGS, color);
    }

    /// A coarser or finer ball: `sides` facets round and `rings` bands from top to
    /// bottom (at least 3 and 2). Foliage uses 6 x 4 lumps to stay chunky and cheap.
    pub(crate) fn ellipsoid_n(
        &mut self,
        center: Vec3,
        r: Vec3,
        sides: usize,
        rings: usize,
        color: Color,
    ) {
        let at = |ring: usize, side: usize| {
            let lat = std::f32::consts::PI * ring as f32 / rings as f32;
            // Every other ring is turned half a facet, so the ball reads as cut stone.
            let off = if ring % 2 == 1 { 0.5 } else { 0.0 };
            let lon = std::f32::consts::TAU * (side as f32 + off) / sides as f32;
            center + vec3(lat.sin() * lon.cos(), lat.cos(), lat.sin() * lon.sin()) * r
        };
        for ring in 0..rings {
            for side in 0..sides {
                let (a, b) = (at(ring, side), at(ring, side + 1));
                let (c, d) = (at(ring + 1, side + 1), at(ring + 1, side));
                if ring == 0 {
                    self.local_poly(&[a, c, d], color);
                } else if ring == rings - 1 {
                    self.local_poly(&[a, b, d], color);
                } else {
                    self.local_poly(&[a, b, c], color);
                    self.local_poly(&[a, c, d], color);
                }
            }
        }
    }

    /// A faceted cylinder standing on `base`, from radius `r_bottom` to `r_top` over
    /// `height` (a cone when `r_top` is 0), with a top cap, in the batch's frame.
    pub(crate) fn cylinder(
        &mut self,
        base: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        color: Color,
    ) {
        self.cylinder_sides(base, r_bottom, r_top, height, color, SIDES);
    }

    /// A cone of radius `r` and `height` standing on `base`, in the batch's frame.
    pub(crate) fn cone(&mut self, base: Vec3, r: f32, height: f32, color: Color) {
        self.cylinder_sides(base, r, 0.0, height, color, SIDES);
    }

    /// A cylinder (or cone) with `sides` facets.
    pub(crate) fn cylinder_sides(
        &mut self,
        base: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        color: Color,
        sides: usize,
    ) {
        let ring = |r: f32, y: f32, k: usize| {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            base + vec3(a.cos() * r, y, a.sin() * r)
        };
        for k in 0..sides {
            let (b0, b1) = (ring(r_bottom, 0.0, k), ring(r_bottom, 0.0, k + 1));
            let (t0, t1) = (ring(r_top, height, k), ring(r_top, height, k + 1));
            if r_top <= 1e-4 {
                self.local_poly(&[b0, t0, b1], color);
            } else {
                self.local_poly(&[b0, t0, t1, b1], color);
            }
        }
        if r_top > 1e-4 {
            let cap: Vec<Vec3> = (0..sides).rev().map(|k| ring(r_top, height, k)).collect();
            self.local_poly(&cap, color);
        }
    }

    /// Draws everything gathered so far.
    pub(crate) fn flush(&mut self) {
        if self.i.is_empty() {
            return;
        }
        let mesh = Mesh {
            vertices: std::mem::take(&mut self.v),
            indices: std::mem::take(&mut self.i),
            texture: None,
        };
        draw_mesh(&mesh);
        self.v = Vec::with_capacity(MAX_VERTICES);
        self.i = Vec::with_capacity(MAX_INDICES);
    }

    /// The faces gathered but not yet drawn, as (world points, colour) triangles. For tests.
    #[cfg(test)]
    pub(crate) fn triangles(&self) -> Vec<([Vec3; 3], Color)> {
        self.i
            .chunks(3)
            .map(|t| {
                let p = |k: usize| self.v[t[k] as usize].position;
                let c = self.v[t[0] as usize].color;
                // palette: computed (read back from the mesh)
                ([p(0), p(1), p(2)], Color::from_rgba(c[0], c[1], c[2], c[3]))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_has_a_light_top_and_two_different_sides() {
        let top = brightness(Vec3::Y);
        let east = brightness(Vec3::X);
        let south = brightness(Vec3::Z);
        let under = brightness(-Vec3::Y);
        assert!(top > east && east > south, "{top} {east} {south}");
        assert!(south - under > 0.05, "the underside is darkest");
        assert!(
            east - south > 0.08,
            "the two faces the camera sees differ clearly"
        );
        for n in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
            assert!((AMBIENT..=1.0).contains(&brightness(n)));
        }
    }

    #[test]
    fn faces_point_outwards_and_are_shaded_by_their_normal() {
        let mut b = LitBatch::new();
        b.sphere(vec3(3.0, 1.0, 2.0), 0.5, WHITE);
        b.cylinder(vec3(0.0, 0.0, 0.0), 0.5, 0.3, 1.0, WHITE);
        b.cone(vec3(5.0, 0.0, 0.0), 0.5, 1.0, WHITE);
        b.cube(vec3(-3.0, 0.5, 0.0), Vec3::ONE, WHITE);
        // Each triangle's winding normal points away from its shape's middle, and its
        // colour is the brightness for that normal.
        let middles = [
            vec3(3.0, 1.0, 2.0),
            vec3(0.0, 0.5, 0.0),
            vec3(5.0, 0.3, 0.0),
            vec3(-3.0, 0.5, 0.0),
        ];
        for (pts, col) in b.triangles() {
            let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
            if n.length_squared() < 1e-10 {
                continue;
            }
            let centre = (pts[0] + pts[1] + pts[2]) / 3.0;
            let mid = *middles
                .iter()
                .min_by(|a, b| a.distance(centre).total_cmp(&b.distance(centre)))
                .unwrap();
            assert!(n.dot(centre - mid) > 0.0, "face at {centre} faces inwards");
            let k = brightness(n);
            assert!((col.r - k).abs() < 0.01, "shade {} vs {k}", col.r);
        }
    }

    #[test]
    fn hidden_faces_are_left_out_and_big_scenes_split_into_draw_sized_meshes() {
        let mut b = LitBatch::new();
        b.cube_faces_in(
            &Mat4::IDENTITY,
            Vec3::ZERO,
            Vec3::ONE,
            WHITE,
            Faces::ALL.without(Faces::BOTTOM).without(Faces::side(1, 0)),
        );
        assert_eq!(b.faces(), 4);
        assert_eq!(b.triangles().len(), 8);
        b.block(Vec3::ZERO, Vec3::ONE, WHITE);
        assert_eq!(b.faces(), 9, "a block on the ground has no underside");
        assert!(b.i.len() <= MAX_INDICES && b.v.len() <= MAX_VERTICES);
    }

    #[test]
    fn fog_and_flash_tint_after_lighting() {
        let mut b = LitBatch::tinted(0.5, 0.0);
        b.fog = BLACK;
        b.fog_amount = 1.0;
        let c = b.face_color(WHITE, Vec3::Y);
        assert!(
            c.r < 0.01 && (c.a - 0.5).abs() < 1e-4,
            "fully fogged, half faded"
        );
        let red = LitBatch::tinted(1.0, 1.0).face_color(WHITE, Vec3::Y);
        assert!(red.r > 0.9 && red.g < 0.2);
    }
}
