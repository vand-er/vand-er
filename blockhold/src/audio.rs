//! Procedural retro sound effects, synthesised into in-memory WAV buffers at startup.

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

pub struct SoundBank {
    pop: Option<Sound>,
    hit: Option<Sound>,
    dig: Option<Sound>,
    explode: Option<Sound>,
    eat: Option<Sound>,
}

impl SoundBank {
    pub async fn init() -> Self {
        // Audio is optional: on a machine without a sound device the game still runs silently.
        async fn load(bytes: Vec<u8>) -> Option<Sound> {
            load_sound_from_bytes(&bytes).await.ok()
        }
        Self {
            pop: load(synth_wav(0.07, 420.0, 760.0, false, 0.35)).await,
            hit: load(synth_wav(0.14, 210.0, 75.0, true, 0.45)).await,
            dig: load(synth_wav(0.06, 160.0, 110.0, true, 0.25)).await,
            explode: load(synth_wav(0.55, 110.0, 28.0, true, 0.75)).await,
            eat: load(synth_wav(0.12, 300.0, 520.0, true, 0.35)).await,
        }
    }

    fn play(sound: &Option<Sound>) {
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.6,
                },
            );
        }
    }

    pub fn play_pop(&self) {
        Self::play(&self.pop);
    }
    pub fn play_hit(&self) {
        Self::play(&self.hit);
    }
    pub fn play_dig(&self) {
        Self::play(&self.dig);
    }
    pub fn play_explode(&self) {
        Self::play(&self.explode);
    }
    pub fn play_eat(&self) {
        Self::play(&self.eat);
    }
}

/// Square wave sweeping from `start_freq` to `end_freq`, optionally mixed with white noise,
/// with a decaying envelope. Returns a complete 16-bit mono PCM WAV file.
fn synth_wav(
    duration: f32,
    start_freq: f32,
    end_freq: f32,
    noise_mix: bool,
    volume: f32,
) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let num_samples = (sample_rate as f32 * duration) as usize;
    let data_size = (num_samples * 2) as u32;

    let mut buf = Vec::with_capacity(44 + data_size as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_size).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_size.to_le_bytes());

    let mut phase = 0.0f32;
    let mut rng: u32 = 0x1234_5678;
    for i in 0..num_samples {
        let t = i as f32 / num_samples as f32;
        let freq = start_freq + (end_freq - start_freq) * t;
        phase += freq / sample_rate as f32;

        let sq = if phase.fract() < 0.5 { 1.0 } else { -1.0 };
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = ((rng >> 16) as f32 / 32768.0) - 1.0;

        let raw = if noise_mix {
            sq * 0.45 + white * 0.55
        } else {
            sq
        };
        let env = (1.0 - t).powf(1.4);
        let sample = (raw * env * volume * 32767.0).clamp(-32767.0, 32767.0) as i16;
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    buf
}
