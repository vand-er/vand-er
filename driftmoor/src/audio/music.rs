//! Plays the music tracks of `driftmoor_core::music`: a small synth turns each tune into a
//! looping sound at start-up, and `MusicPlayer` fades from one track to the next.

use driftmoor_core::music::{self, Note, TRACKS, Track, TrackId};
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};
use std::f32::consts::TAU;

const RATE: u32 = 22050;
/// Full-volume level of the music.
const MUSIC_VOLUME: f32 = 0.22;
/// Seconds for one track to fade out while the next fades in.
pub(crate) const FADE_SECS: f32 = 2.5;

/// The samples of one pass through `track` (it loops without a seam).
pub(crate) fn render(track: &Track) -> Vec<f32> {
    let lead = music::parse(track.lead).expect("tune");
    let bass = music::parse(track.bass).expect("tune");
    let len = (music::beats(&lead) * track.beat * RATE as f32) as usize;

    // The lead: a sine with some square in it and a slightly detuned twin for warmth,
    // plucked, with a soft echo that wraps round so the loop stays seamless.
    let tone = track.lead_tone;
    let mut top = vec![0.0; len];
    voice(&mut top, &lead, track.beat, 0.6, |ph| {
        let s = (TAU * ph).sin();
        let sq = if s >= 0.0 { 0.7 } else { -0.7 };
        let twin = (TAU * ph * 1.003).sin();
        (s * (1.0 - tone) + sq * tone) * 0.8 + twin * 0.2
    });
    let echo = |delay_beats: f32| (delay_beats * track.beat * RATE as f32) as usize;
    let (d1, d2) = (echo(0.75), echo(1.5));
    let mut out: Vec<f32> = (0..len)
        .map(|i| {
            top[i] + 0.25 * top[(i + len - d1 % len) % len] + 0.1 * top[(i + len - d2 % len) % len]
        })
        .collect();

    // The bass: a round sine with a little triangle, held longer.
    let mut low = vec![0.0; len];
    voice(&mut low, &bass, track.beat, 0.35, |ph| {
        let tri = 4.0 * (ph.fract() - 0.5).abs() - 1.0;
        (TAU * ph).sin() * 0.75 + tri * 0.25
    });
    for (o, b) in out.iter_mut().zip(&low) {
        *o += b * 0.8;
    }

    drums(&mut out, track);

    // Every track peaks at the same level.
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    out.iter_mut().for_each(|s| *s *= 0.8 / peak);
    out
}

/// Plays `notes` over and over into `out`. `shape` bends the pluck: lower holds the note.
fn voice(out: &mut [f32], notes: &[Note], beat: f32, shape: f32, wave: impl Fn(f32) -> f32) {
    let attack = (0.012 * RATE as f32) as usize;
    let release = (0.02 * RATE as f32) as usize;
    let mut start = 0usize;
    'outer: loop {
        for n in notes {
            let count = (n.beats * beat * RATE as f32) as usize;
            if n.freq > 0.0 {
                for i in 0..count {
                    let Some(o) = out.get_mut(start + i) else {
                        break 'outer;
                    };
                    let x = i as f32 / count as f32;
                    let mut env = (1.0 - x).powf(shape);
                    if i < attack {
                        env *= i as f32 / attack as f32;
                    }
                    if count - i < release {
                        env *= (count - i) as f32 / release as f32;
                    }
                    *o += wave(n.freq * i as f32 / RATE as f32) * env * 0.35;
                }
            }
            start += count;
            if start >= out.len() {
                break 'outer;
            }
        }
    }
}

/// The track's drum line, one step per half beat: `x` a falling thump, `o` a noise tap.
fn drums(out: &mut [f32], track: &Track) {
    if track.drums.is_empty() {
        return;
    }
    let step = (track.beat * 0.5 * RATE as f32) as usize;
    let mut seed = 0x9e37_79b9u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let pattern: Vec<char> = track.drums.chars().collect();
    let len = out.len();
    for (k, start) in (0..len).step_by(step).enumerate() {
        match pattern[k % pattern.len()] {
            'x' => {
                let mut phase = 0.0;
                for i in 0..(0.18 * RATE as f32) as usize {
                    let t = i as f32 / RATE as f32;
                    phase += (45.0 + 70.0 * (-t * 30.0).exp()) / RATE as f32;
                    out[(start + i) % len] += (TAU * phase).sin() * (-t * 22.0).exp() * 0.45;
                }
            }
            'o' => {
                let mut last = 0.0;
                for i in 0..(0.05 * RATE as f32) as usize {
                    let t = i as f32 / RATE as f32;
                    let n = noise();
                    out[(start + i) % len] += (n - last) * (-t * 70.0).exp() * 0.08;
                    last = n;
                }
            }
            _ => {}
        }
    }
}

/// Moves each track's fade level a step toward 1 for `current` and 0 for the rest.
pub(crate) fn fade(levels: &mut [f32], current: Option<TrackId>, dt: f32) {
    let step = dt / FADE_SECS;
    for (t, level) in levels.iter_mut().enumerate() {
        let target = if Some(t) == current { 1.0 } else { 0.0 };
        *level = if *level < target {
            (*level + step).min(target)
        } else {
            (*level - step).max(target)
        };
    }
}

/// Which track is playing, and the fade between tracks.
pub struct MusicPlayer {
    sounds: Vec<Option<Sound>>,
    levels: Vec<f32>,
    /// The volume each sound was last set to, or None while it is stopped.
    applied: Vec<Option<f32>>,
    current: Option<TrackId>,
    enabled: bool,
}

impl MusicPlayer {
    pub async fn load() -> Self {
        let mut sounds = Vec::with_capacity(TRACKS.len());
        for t in TRACKS {
            let wav = super::build_wav_mono_16bit(RATE, &render(t));
            sounds.push(load_sound_from_bytes(&wav).await.ok());
        }
        Self::with(sounds)
    }

    /// A player with no sounds, for headless runs.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn silent() -> Self {
        Self::with(TRACKS.iter().map(|_| None).collect())
    }

    fn with(sounds: Vec<Option<Sound>>) -> Self {
        Self {
            levels: vec![0.0; sounds.len()],
            applied: vec![None; sounds.len()],
            sounds,
            current: None,
            enabled: true,
        }
    }

    /// Fades over to `t`.
    pub fn play(&mut self, t: TrackId) {
        self.current = Some(t);
    }

    /// Music on or off (off is at once, not faded).
    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.levels.iter_mut().for_each(|l| *l = 0.0);
        }
    }

    /// Once a frame: moves the fades on and sets the sounds to match. `gain` is the music
    /// volume setting (0..=1).
    pub fn update(&mut self, dt: f32, gain: f32) {
        let current = self.current.filter(|_| self.enabled);
        fade(&mut self.levels, current, dt);
        for t in 0..self.sounds.len() {
            let Some(sound) = &self.sounds[t] else {
                continue;
            };
            let volume = MUSIC_VOLUME * gain * self.levels[t];
            match self.applied[t] {
                None if self.levels[t] > 0.0 => {
                    play_sound(
                        sound,
                        PlaySoundParams {
                            looped: true,
                            volume,
                        },
                    );
                    self.applied[t] = Some(volume);
                }
                Some(_) if self.levels[t] <= 0.0 => {
                    stop_sound(sound);
                    self.applied[t] = None;
                }
                Some(v) if v != volume => {
                    macroquad::audio::set_sound_volume(sound, volume);
                    self.applied[t] = Some(volume);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_track_fades_in_as_the_old_one_fades_out() {
        let mut levels = vec![0.0; 3];
        levels[0] = 1.0;
        fade(&mut levels, Some(2), FADE_SECS / 2.0);
        assert!((levels[0] - 0.5).abs() < 1e-5 && (levels[2] - 0.5).abs() < 1e-5);
        fade(&mut levels, Some(2), FADE_SECS);
        assert_eq!(levels, vec![0.0, 0.0, 1.0]);
        fade(&mut levels, None, FADE_SECS * 2.0);
        assert_eq!(levels, vec![0.0; 3]);
    }

    #[test]
    fn every_track_renders_a_whole_loop_of_sound() {
        for t in TRACKS {
            let s = render(t);
            let secs = s.len() as f32 / RATE as f32;
            let want = music::beats(&music::parse(t.lead).unwrap()) * t.beat;
            assert!((secs - want).abs() < 0.01, "{}: {secs}s", t.name);
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((peak - 0.8).abs() < 1e-3, "{}: peak {peak}", t.name);
            // It loops: the jump from the last sample to the first is no bigger than the
            // jumps inside the track (no click at the seam).
            let inside = s
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max);
            assert!((s[0] - s[s.len() - 1]).abs() <= inside, "{}", t.name);
            assert_eq!(s, render(t), "{} renders the same every time", t.name);
        }
    }
}
