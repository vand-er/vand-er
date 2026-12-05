use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};
use std::f32::consts::PI;

/// All sounds are optional: without an audio device (or in headless tests) the game runs silently.
pub struct SoundBank {
    pub hit_dmg: Option<Sound>,
    pub hit_zero: Option<Sound>,
    pub chop_mine: Option<Sound>,
    pub level_up: Option<Sound>,
    pub coin_jingle: Option<Sound>,
    pub alert: Option<Sound>,
    pub reward: Option<Sound>,
    pub bgm_theme: Option<Sound>,
    /// The music gain last applied (0..=1), so it is only set when it changes.
    music_gain: std::cell::Cell<f32>,
}

/// Full-volume levels of the music and the sound effects.
const MUSIC_VOLUME: f32 = 0.22;
const SFX_VOLUME: f32 = 0.45;

fn build_wav_mono_16bit(sample_rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let file_len = 36 + data_len;
    let mut buf = Vec::with_capacity((44 + data_len) as usize);

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&file_len.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());

    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let pcm = (clamped * 32767.0) as i16;
        buf.extend_from_slice(&pcm.to_le_bytes());
    }
    buf
}

pub(crate) fn synth_tone_seq(notes: &[(f32, f32)], square_mix: f32) -> Vec<u8> {
    let sr = 22050u32;
    let mut out = Vec::new();
    for &(freq, dur) in notes {
        let count = (sr as f32 * dur) as usize;
        for i in 0..count {
            let t = i as f32 / sr as f32;
            let env = (1.0 - (i as f32 / count as f32)).powf(0.6);
            if freq <= 1.0 {
                out.push(0.0);
            } else {
                let sine = (2.0 * PI * freq * t).sin();
                let sq = if sine >= 0.0 { 0.6 } else { -0.6 };
                let wave = sine * (1.0 - square_mix) + sq * square_mix;
                out.push(wave * env * 0.35);
            }
        }
    }
    build_wav_mono_16bit(sr, &out)
}

impl SoundBank {
    pub async fn load() -> Self {
        let hit_dmg = load_sound_from_bytes(&synth_tone_seq(&[(190.0, 0.06), (110.0, 0.09)], 0.5))
            .await
            .ok();
        let hit_zero = load_sound_from_bytes(&synth_tone_seq(&[(320.0, 0.05), (260.0, 0.05)], 0.2))
            .await
            .ok();
        let chop_mine =
            load_sound_from_bytes(&synth_tone_seq(&[(440.0, 0.04), (220.0, 0.06)], 0.4))
                .await
                .ok();
        let level_up = load_sound_from_bytes(&synth_tone_seq(
            &[
                (523.25, 0.12),
                (659.25, 0.12),
                (783.99, 0.12),
                (1046.50, 0.32),
            ],
            0.35,
        ))
        .await
        .ok();
        let coin_jingle =
            load_sound_from_bytes(&synth_tone_seq(&[(1318.5, 0.06), (1567.98, 0.11)], 0.15))
                .await
                .ok();
        // Three falling notes, soft enough to hear over the music.
        let alert = load_sound_from_bytes(&synth_tone_seq(
            &[(987.77, 0.09), (783.99, 0.09), (659.25, 0.22)],
            0.1,
        ))
        .await
        .ok();

        // A rising fanfare for a chest's loot.
        let reward = load_sound_from_bytes(&synth_tone_seq(
            &[
                (392.0, 0.1),
                (523.25, 0.1),
                (659.25, 0.1),
                (783.99, 0.14),
                (659.25, 0.08),
                (1046.5, 0.42),
            ],
            0.3,
        ))
        .await
        .ok();

        // Original pastoral theme in G major (8 bars, loops)
        const G3: f32 = 196.00;
        const A3: f32 = 220.00;
        const B3: f32 = 246.94;
        const C4: f32 = 261.63;
        const D4: f32 = 293.66;
        const E4: f32 = 329.63;
        const FS4: f32 = 369.99;
        const G4: f32 = 392.00;
        const A4: f32 = 440.00;
        const B4: f32 = 493.88;
        let q = 0.30;
        let theme_notes = [
            (G4, q),
            (B4, q),
            (A4, q),
            (G4, q),
            (E4, q * 2.0),
            (D4, q * 2.0),
            (C4, q),
            (E4, q),
            (D4, q),
            (B3, q),
            (A3, q * 2.0),
            (G3, q * 2.0),
            (B3, q),
            (D4, q),
            (G4, q),
            (FS4, q),
            (E4, q),
            (FS4, q),
            (G4, q * 2.0),
            (A4, q),
            (G4, q),
            (E4, q),
            (C4, q),
            (D4, q * 3.0),
            (0.0, q),
            (G4, q),
            (B4, q),
            (A4, q),
            (G4, q),
            (E4, q * 2.0),
            (C4, q * 2.0),
            (D4, q),
            (FS4, q),
            (A4, q),
            (FS4, q),
            (E4, q * 2.0),
            (D4, q * 2.0),
            (B3, q),
            (C4, q),
            (D4, q),
            (E4, q),
            (FS4, q),
            (A4, q),
            (G4, q * 2.0),
            (D4, q),
            (B3, q),
            (A3, q),
            (FS4 / 2.0, q),
            (G3, q * 3.0),
            (0.0, q * 2.0),
        ];
        let bgm_theme = load_sound_from_bytes(&synth_tone_seq(&theme_notes, 0.22))
            .await
            .ok();

        Self {
            hit_dmg,
            hit_zero,
            chop_mine,
            level_up,
            coin_jingle,
            alert,
            reward,
            bgm_theme,
            music_gain: std::cell::Cell::new(1.0),
        }
    }

    /// A sound bank with no sounds, for headless runs.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn silent() -> Self {
        Self {
            hit_dmg: None,
            hit_zero: None,
            chop_mine: None,
            level_up: None,
            coin_jingle: None,
            alert: None,
            reward: None,
            bgm_theme: None,
            music_gain: std::cell::Cell::new(1.0),
        }
    }

    pub fn start_music(&self) {
        if let Some(theme) = &self.bgm_theme {
            play_sound(
                theme,
                PlaySoundParams {
                    looped: true,
                    volume: MUSIC_VOLUME * self.music_gain.get(),
                },
            );
        }
    }

    pub fn stop_music(&self) {
        if let Some(theme) = &self.bgm_theme {
            macroquad::audio::stop_sound(theme);
        }
    }

    /// Sets the music's volume (0..=1 of full), also for the track already playing.
    pub fn set_music_volume(&self, gain: f32) {
        if gain == self.music_gain.get() {
            return;
        }
        self.music_gain.set(gain);
        if let Some(theme) = &self.bgm_theme {
            macroquad::audio::set_sound_volume(theme, MUSIC_VOLUME * gain);
        }
    }

    /// Plays a sound effect at `gain` (0..=1) of full volume.
    pub fn play(&self, sfx: crate::event::Sfx, gain: f32) {
        use crate::event::Sfx;
        self.play_sfx(
            match sfx {
                Sfx::HitDamage => &self.hit_dmg,
                Sfx::HitZero => &self.hit_zero,
                Sfx::ChopMine => &self.chop_mine,
                Sfx::LevelUp => &self.level_up,
                Sfx::Coins => &self.coin_jingle,
                Sfx::Alert => &self.alert,
                Sfx::Reward => &self.reward,
            },
            gain,
        );
    }

    fn play_sfx(&self, sound: &Option<Sound>, gain: f32) {
        if gain <= 0.0 {
            return;
        }
        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: SFX_VOLUME * gain,
                },
            );
        }
    }
}
