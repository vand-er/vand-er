//! Screenshots: F8 saves the screen as a PNG, and Settings > Media can take one on its own
//! at a level-up, a finished quest or a boss kill. The desktop build writes them to
//! `<data folder>/screenshots`; the browser build downloads them.
//! https://github.com/runelite/runelite/wiki/Screenshot

use macroquad::prelude::*;

/// Saves the current frame; returns the chat line that says where it went.
pub(crate) fn take(profile: &str, tag: &str) -> String {
    let shot = get_screen_data();
    let (w, h) = (shot.width as u32, shot.height as u32);
    // The screen comes bottom row first; a PNG starts at the top. Alpha is dropped.
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in (0..h).rev() {
        let row = (y * w * 4) as usize;
        for px in shot.bytes[row..row + (w * 4) as usize].chunks_exact(4) {
            rgb.extend_from_slice(&px[..3]);
        }
    }
    let mut png = Vec::new();
    let encoded = {
        use image::ImageEncoder;
        image::codecs::png::PngEncoder::new(&mut png).write_image(
            &rgb,
            w,
            h,
            image::ColorType::Rgb8,
        )
    };
    if let Err(e) = encoded {
        return format!("The screenshot couldn't be saved: {e}");
    }
    let name = file_name(profile, tag, macroquad::miniquad::date::now());
    store(&name, &png)
}

/// `<name> 2026-12-05 14.03.22 <tag>.png` (UTC), safe on every file system.
pub(crate) fn file_name(profile: &str, tag: &str, unix_secs: f64) -> String {
    let secs = unix_secs.max(0.0) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil_from_days(days);
    let (hh, mm, ss) = (rest / 3600, rest / 60 % 60, rest % 60);
    let tag = if tag.is_empty() {
        String::new()
    } else {
        format!(" {tag}")
    };
    let safe: String = profile
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .collect();
    format!("{safe} {y:04}-{m:02}-{d:02} {hh:02}.{mm:02}.{ss:02}{tag}.png")
}

/// Days since 1970-01-01 to (year, month, day), from Howard Hinnant's date algorithms.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(not(target_arch = "wasm32"))]
fn store(name: &str, png: &[u8]) -> String {
    let dir = crate::save::data_dir().join("screenshots");
    let path = dir.join(name);
    match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, png)) {
        Ok(()) => format!("Screenshot saved: {}", path.display()),
        Err(e) => format!("The screenshot couldn't be saved: {e}"),
    }
}

#[cfg(target_arch = "wasm32")]
fn store(name: &str, png: &[u8]) -> String {
    unsafe extern "C" {
        fn dm_download(name: *const u8, name_len: usize, data: *const u8, data_len: usize);
    }
    unsafe { dm_download(name.as_ptr(), name.len(), png.as_ptr(), png.len()) };
    format!("Screenshot downloaded: {name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_carry_the_character_date_and_reason() {
        // 2026-12-05 14:03:22 UTC.
        let t = 1_796_479_402.0;
        assert_eq!(
            file_name("Rowan", "Level up", t),
            "Rowan 2026-12-05 14.03.22 Level up.png"
        );
        assert_eq!(file_name("a/b", "", 0.0), "ab 1970-01-01 00.00.00.png");
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
