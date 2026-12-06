//! The music player: every track with how many are unlocked, the one playing, Area or
//! Manual mode and the mute button. Tracks unlock by walking into their areas
//! (`driftmoor_core::music`); a click on an unlocked one plays it.

use super::*;
use driftmoor_core::music::TRACKS;

/// A track's name before it is unlocked.
const LOCKED: Color = Color::new(0.82, 0.38, 0.3, 1.0);
/// An unlocked track's name.
const UNLOCKED: Color = Color::new(0.6, 0.84, 0.42, 1.0);
const ROW_H: f32 = 19.0;

/// The music player.
pub(super) fn draw(_ui: &mut UiState, v: &HudView, input: &Input, action: &mut Option<Command>) {
    let music_muted = v.settings.music_muted;
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let (px, py) = panel_origin();
    let pw = PANEL_INNER_W;
    text("Music", px, py + 16.0, 19.0, HIGHLIGHT);
    let count = format!("Unlocked {} / {}", v.music.count(), TRACKS.len());
    text(
        &count,
        px + pw - crate::render::text::measure(&count, 15.0),
        py + 16.0,
        15.0,
        BRASS,
    );
    let playing = match v.music_track {
        _ if music_muted => "(off)",
        Some(t) => TRACKS[t].name,
        None => "",
    };
    text("Playing:", px, py + 42.0, 15.0, BRASS);
    text(playing, px + 64.0, py + 42.0, 15.0, INK);

    // The list: green once unlocked, red until then, the playing track marked.
    let top = py + 52.0;
    frame::slate(px - 2.0, top, pw + 4.0, ROW_H * TRACKS.len() as f32 + 6.0);
    for (t, track) in TRACKS.iter().enumerate() {
        let y = top + 3.0 + t as f32 * ROW_H;
        let row = Rect::new(px, y, pw, ROW_H);
        let unlocked = v.music.is_unlocked(t);
        let hover = unlocked && row.contains(mouse);
        if hover {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
        }
        let now = Some(t) == v.music_track && !music_muted;
        let colour = if !unlocked {
            LOCKED
        } else if now || hover {
            HIGHLIGHT
        } else {
            UNLOCKED
        };
        if now {
            text(">", px + 4.0, y + 14.0, 15.0, HIGHLIGHT);
        }
        text(track.name, px + 16.0, y + 14.0, 15.0, colour);
        if left_clicked && hover {
            *action = Some(Command::PlayTrack(Some(t)));
        }
    }

    // Area mode follows the player; Manual keeps playing the track picked above.
    let by = top + ROW_H * TRACKS.len() as f32 + 14.0;
    let half = (pw - 6.0) / 2.0;
    let area = Rect::new(px, by, half, 30.0);
    let r = frame::button(
        area.x,
        area.y,
        area.w,
        area.h,
        !v.music_manual,
        area.contains(mouse),
    );
    centered(
        if v.music_manual { "Manual" } else { "Area" },
        r.x + r.w / 2.0,
        r.y + 20.0,
        16.0,
        INK,
    );
    if left_clicked && r.contains(mouse) && v.music_manual {
        *action = Some(Command::PlayTrack(None));
    }
    let mute = Rect::new(px + half + 6.0, by, half, 30.0);
    let r = frame::button(
        mute.x,
        mute.y,
        mute.w,
        mute.h,
        !music_muted,
        mute.contains(mouse),
    );
    centered(
        if music_muted {
            "Music off (M)"
        } else {
            "Music on (M)"
        },
        r.x + r.w / 2.0,
        r.y + 20.0,
        16.0,
        INK,
    );
    if left_clicked && r.contains(mouse) {
        *action = Some(Command::ToggleMuteMusic);
    }
}
