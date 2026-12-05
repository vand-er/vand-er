//! All on-screen text goes through here, so it is always drawn crisp.
//!
//! OSRS draws its interface in a few bitmap fonts at fixed sizes (Plain 11, Plain 12,
//! Bold 12, Quill 8) and never scales them: hierarchy comes from picking a size and bold,
//! not from in-between sizes. https://oldschool.runescape.wiki/w/Fonts
//!
//! Driftmoor uses macroquad's built-in ProggyClean. Its outlines sit on a 128-unit grid
//! in a 2048-unit em, so one font pixel is one screen pixel at 16 px (and two at 32 px).
//! Any other size, or a fractional position, gets anti-aliased into a smear. So callers
//! still pass the size they mean, and this module maps it to a native face:
//!
//! | asked for | drawn as |
//! | --- | --- |
//! | up to 16 | 16 px |
//! | 17 to 23 | 16 px bold (drawn twice, one pixel apart) |
//! | 24 and up | the nearest multiple of 16 (24-39 -> 32, 64 -> 64) |
//!
//! and every position is rounded to a whole pixel.

use macroquad::prelude::*;
use std::borrow::Cow;

/// The font's native pixel size: one font pixel per screen pixel.
pub const NATIVE: f32 = 16.0;

/// The size and weight text is actually drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub px: u16,
    pub bold: bool,
}

/// The native face for a requested size (see the table at the top).
pub fn face(size: f32) -> Face {
    Face {
        px: snap_size(size) as u16,
        bold: size > NATIVE && size < 24.0,
    }
}

/// The nearest whole multiple of the native size, and never less than it.
pub fn snap_size(size: f32) -> f32 {
    ((size / NATIVE).round().max(1.0)) * NATIVE
}

/// The left edge that centres something `w` wide on `cx`, on a whole pixel.
pub fn centred_x(cx: f32, w: f32) -> f32 {
    (cx - w / 2.0).round()
}

/// How wide `s` is when drawn at `size`.
pub fn measure(s: &str, size: f32) -> f32 {
    measure_face(s, face(size))
}

/// How wide `s` is when drawn with `bold` at `size`.
pub fn measure_bold(s: &str, size: f32) -> f32 {
    measure_face(
        s,
        Face {
            bold: true,
            ..face(size)
        },
    )
}

fn measure_face(s: &str, f: Face) -> f32 {
    let w = measure_text(s, None, f.px, 1.0).width;
    // Bold is drawn twice, one pixel apart.
    if f.bold && !s.is_empty() { w + 1.0 } else { w }
}

/// Text with its baseline at `y`, snapped to a native face and whole pixels.
pub fn text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_face(s, x, y, face(size), col);
}

/// Text in the bold of its native size, whatever size was asked for.
pub fn bold(s: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_face(
        s,
        x,
        y,
        Face {
            bold: true,
            ..face(size)
        },
        col,
    );
}

fn draw_face(s: &str, x: f32, y: f32, f: Face, col: Color) {
    let (x, y) = (x.round(), y.round());
    let params = TextParams {
        font_size: f.px,
        font_scale: 1.0,
        color: col,
        ..Default::default()
    };
    draw_text_ex(s, x, y, params.clone());
    if f.bold {
        draw_text_ex(s, x + 1.0, y, params);
    }
}

/// Text with a dark one-pixel shadow below and right, readable over any background.
/// The shadow fades with the text.
pub fn shadow_text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    text(
        s,
        x + 1.0,
        y + 1.0,
        size,
        Color::new(0.0, 0.0, 0.0, 0.8 * col.a),
    );
    text(s, x, y, size, col);
}

/// Text with an opaque black shadow (fading only with the text), for labels over the
/// busy 3D world and over item icons.
pub fn hard_shadow_text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    text(s, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, col.a));
    text(s, x, y, size, col);
}

/// Hard-shadowed text centred on `cx`.
pub fn centred_hard_shadow(s: &str, cx: f32, y: f32, size: f32, col: Color) {
    hard_shadow_text(s, centred_x(cx, measure(s, size)), y, size, col);
}

/// Plain text centred on `cx`.
pub fn centred(s: &str, cx: f32, y: f32, size: f32, col: Color) {
    text(s, centred_x(cx, measure(s, size)), y, size, col);
}

/// Shadowed text centred on `cx`.
pub fn centred_shadow(s: &str, cx: f32, y: f32, size: f32, col: Color) {
    shadow_text(s, centred_x(cx, measure(s, size)), y, size, col);
}

/// `s` cut short with ".." so it fits in `max_w` at `size` (all of it if it fits).
/// Text can't shrink below the native size, so long labels are cut instead.
pub fn fit(s: &str, size: f32, max_w: f32) -> Cow<'_, str> {
    if measure(s, size) <= max_w {
        return Cow::Borrowed(s);
    }
    let mut cut = s;
    while let Some((i, _)) = cut.char_indices().last() {
        cut = &cut[..i];
        let candidate = format!("{}..", cut.trim_end());
        if measure(&candidate, size) <= max_w {
            return Cow::Owned(candidate);
        }
    }
    Cow::Borrowed("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_and_middle_sizes_draw_at_the_native_size() {
        for size in [
            9.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 20.0, 22.0, 23.0,
        ] {
            assert_eq!(snap_size(size), 16.0, "size {size}");
        }
    }

    #[test]
    fn large_sizes_draw_at_twice_native() {
        for size in [24.0, 26.0, 28.0, 30.0, 32.0, 39.0] {
            assert_eq!(snap_size(size), 32.0, "size {size}");
        }
        assert_eq!(snap_size(64.0), 64.0);
    }

    #[test]
    fn snapped_sizes_are_always_whole_multiples_of_native() {
        for tenth in 0..1000 {
            let s = snap_size(tenth as f32 / 10.0);
            assert!(s >= NATIVE, "{s}");
            assert_eq!(s % NATIVE, 0.0, "{s}");
        }
    }

    #[test]
    fn in_between_sizes_keep_their_weight_as_bold() {
        assert_eq!(
            face(15.0),
            Face {
                px: 16,
                bold: false
            }
        );
        assert_eq!(
            face(16.0),
            Face {
                px: 16,
                bold: false
            }
        );
        assert_eq!(face(18.0), Face { px: 16, bold: true });
        assert_eq!(face(22.0), Face { px: 16, bold: true });
        assert_eq!(
            face(24.0),
            Face {
                px: 32,
                bold: false
            }
        );
    }

    #[test]
    fn centring_lands_on_whole_pixels() {
        for cx in [100.0, 100.5, 101.25] {
            for w in [7.0, 14.0, 21.0, 63.0, 64.0] {
                let x = centred_x(cx, w);
                assert_eq!(x, x.round(), "cx {cx} w {w}");
                assert!((x + w / 2.0 - cx).abs() <= 0.5, "cx {cx} w {w} x {x}");
            }
        }
    }

    #[test]
    fn rounding_is_idempotent() {
        for v in [0.0, 0.4, 0.5, 1.49, 7.5, 123.75, -3.5] {
            let once = centred_x(v, 0.0);
            assert_eq!(centred_x(once, 0.0), once);
        }
        for size in [11.0, 16.0, 20.0, 28.0] {
            assert_eq!(snap_size(snap_size(size)), snap_size(size));
        }
    }

    /// Every piece of text goes through this module; a raw macroquad text call elsewhere
    /// would bring back off-native sizes and fractional positions.
    #[test]
    fn no_raw_text_calls_outside_this_module() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        // demo.rs rasterises captions into its own pixel font: those lines carry this mark.
        const EXEMPT: &str = "// raw font: demo pixel captions";
        let mut offenders = Vec::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let rel = path
                    .strip_prefix(&src)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel == "render/text.rs" {
                    continue;
                }
                let body = std::fs::read_to_string(&path).unwrap();
                for (i, line) in body.lines().enumerate() {
                    let raw = [
                        "draw_text(",
                        "draw_text_ex(",
                        "measure_text(",
                        "draw_multiline_text(",
                        "measure_multiline_text(",
                        "get_text_center(",
                    ];
                    let exempt = rel == "tools/demo.rs" && line.contains(EXEMPT);
                    if !exempt && raw.iter().any(|call| line.contains(call)) {
                        offenders.push(format!("{rel}:{}: {}", i + 1, line.trim()));
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "draw text through render::text instead:\n{}",
            offenders.join("\n")
        );
    }
}
