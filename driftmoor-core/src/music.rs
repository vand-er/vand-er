//! Music: one original track per kingdom, plus the open moor, the caves, the Blightlands
//! and the boss arenas. A track unlocks the first time the player walks into its area and
//! stays in the music list after that. The tunes are written here as notes; the game's
//! synth (`driftmoor/src/audio/music.rs`) plays them.
//!
//! OSRS: most areas have their own track that unlocks on entry ("You have unlocked a new
//! music track: ..."), a few are unlocked from the start, and the Music tab lists them with
//! a count. In Area mode the track follows the player; picking one from the list plays it
//! instead until Area mode is switched back on.
//! https://oldschool.runescape.wiki/w/Music (the local wiki copy holds no pages yet)

use crate::types::TilePos;
use crate::world::World;
use crate::worldgen::Realm;
use serde::{Deserialize, Serialize};

/// A tune. `lead` and `bass` are notes like `F#4` or `Bb2`, with `:n` for a note `n`
/// beats long (default 1) and `-` for a rest; `|` marks bars and is ignored. The bass and
/// the drums repeat under the lead, which sets the track's length.
#[derive(Debug, Clone, Copy)]
pub struct Track {
    pub name: &'static str,
    /// Seconds per beat.
    pub beat: f32,
    pub lead: &'static str,
    pub bass: &'static str,
    /// How much of a square wave is in the lead (0 = pure sine, 1 = square).
    pub lead_tone: f32,
    /// One character per half beat: `x` a low drum, `o` a light tap, `.` nothing.
    pub drums: &'static str,
    /// Unlocked from the start, without visiting anywhere.
    pub starter: bool,
}

/// Index into `TRACKS`.
pub type TrackId = usize;

/// The open moor, between the named places.
pub const MOOR: TrackId = 0;
pub const CAVES: TrackId = 10;
pub const BLIGHT: TrackId = 9;
pub const ARENA: TrackId = 11;

/// Every track, in the order the music list shows them.
pub const TRACKS: &[Track] = &[
    Track {
        name: "Morning on the Moor",
        beat: 0.30,
        lead: "G4 B4 A4 G4 E4:2 D4:2 | C4 E4 D4 B3 A3:2 G3:2 | B3 D4 G4 F#4 E4 F#4 G4:2 | \
               A4 G4 E4 C4 D4:3 - | G4 B4 A4 G4 E4:2 C4:2 | D4 F#4 A4 F#4 E4:2 D4:2 | \
               B3 C4 D4 E4 F#4 A4 G4:2 | D4 B3 A3 F#3 G3:3 -",
        bass: "G2:4 C3:4 | C3:4 G2:4 | G2:4 C3:4 | C3:2 A2:2 D3:4 | G2:4 C3:4 | D3:4 A2:4 | \
               G2:4 C3:2 D3:2 | D3:4 G2:4",
        lead_tone: 0.22,
        drums: "",
        starter: true,
    },
    // A waltz for the mill towns around Millbrook and Ashford.
    Track {
        name: "Millstone Waltz",
        beat: 0.36,
        lead: "D4:2 F#4 | A4:2 F#4 | G4 F#4 E4 | D4:3 | E4:2 F#4 | G4:2 B4 | A4 G4 F#4 | E4:3 | \
               D4:2 F#4 | A4:2 D5 | C#5 B4 A4 | B4:3 | G4 A4 B4 | A4 F#4 E4 | D4:2 E4 | D4:3",
        bass: "D3 A3 A3 | D3 A3 A3 | G2 D3 D3 | D3 A3 A3 | A2 E3 E3 | G2 D3 D3 | D3 A3 A3 | \
               A2 E3 E3 | D3 A3 A3 | D3 A3 A3 | A2 E3 E3 | G2 D3 D3 | G2 D3 D3 | D3 A3 A3 | \
               A2 E3 E3 | D3 A3:2",
        lead_tone: 0.15,
        drums: "",
        starter: false,
    },
    Track {
        name: "Whitehold Bells",
        beat: 0.42,
        lead: "C5 E5 G5:2 | F5 E5 D5:2 | E5 C5 A4 B4 | C5:2 G4:2 | A4 C5 F5:2 | E5 D5 C5:2 | \
               D5 B4 G4 B4 | C5:4",
        bass: "C3:2 G2:2 | F2:2 G2:2 | A2:2 E2:2 | C3:2 G2:2 | F2:2 A2:2 | C3:2 F2:2 | \
               G2:2 G2:2 | C3:4",
        lead_tone: 0.0,
        drums: "",
        starter: false,
    },
    Track {
        name: "Orchard Road",
        beat: 0.30,
        lead: "D4 G4 G4 A4 | B4:2 A4 G4 | E4 G4 A4 B4 | A4:4 | B4 D5 D5 B4 | C5:2 B4 A4 | \
               G4 A4 B4 F#4 | G4:4",
        bass: "G2 D3 G2 D3 | G2 D3 G2 D3 | C3 G2 C3 G2 | D3 A2 D3 A2 | G2 D3 G2 D3 | \
               A2 E3 D3 F#2 | C3 D3 D3 D2 | G2 D3 G2:2",
        lead_tone: 0.3,
        drums: "o.o.o.o.",
        starter: false,
    },
    Track {
        name: "Saltwind",
        beat: 0.40,
        lead: "D4 F4 A4:2 | G4 F4 E4 C4 | D4 E4 F4 G4 | A4:3 - | C5 A4 G4 E4 | F4 G4 A4:2 | \
               G4 E4 C4 E4 | D4:3 -",
        bass: "D2:2 A2:2 | C3:2 C2:2 | Bb2:2 F2:2 | A2:4 | C3:2 G2:2 | F2:2 D3:2 | C3:2 C2:2 | D2:4",
        lead_tone: 0.4,
        drums: "x.......x...o...",
        starter: false,
    },
    Track {
        name: "Heat Shimmer",
        beat: 0.34,
        lead: "A4 Bb4 C#5 D5 | E5:2 D5 C#5 | D5 C#5 Bb4 A4 | A4:4 | E5 F5 E5 D5 | C#5 D5 Bb4:2 | \
               A4 Bb4 G4 Bb4 | A4:4",
        bass: "A2:2 E3:2",
        lead_tone: 0.25,
        drums: "x...o.x.o...o.o.",
        starter: false,
    },
    Track {
        name: "Canopy Drums",
        beat: 0.28,
        lead: "G4 A4 C5 A4 | G4 E4 D4:2 | E4 G4 A4 C5 | D5:2 C5:2 | E5 D5 C5 A4 | C5 A4 G4:2 | \
               A4 G4 E4 D4 | C4:4",
        bass: "C3 - G2 - | A2 - E2 -",
        lead_tone: 0.0,
        drums: "x.oxx.o.",
        starter: false,
    },
    Track {
        name: "Fog on the Fen",
        beat: 0.50,
        lead: "E4:2 G4 F#4 | E4 B3 E4:2 | C4:2 B3 A3 | B3:4 | E4 F#4 G4 A4 | B4:2 A4 G4 | \
               F#4 E4 D#4 F#4 | E4:4",
        bass: "E2:4 | E2:4 | A2:4 | B2:4 | C3:4 | G2:4 | B2:4 | E2:4",
        lead_tone: 0.0,
        drums: "",
        starter: false,
    },
    Track {
        name: "Glasswood",
        beat: 0.36,
        lead: "E5 C#5 A4 C#5 | D#5:2 E5:2 | F#5 E5 C#5 B4 | A4:4 | C#5 E5 A5 G#5 | F#5:2 D#5:2 | \
               E5 C#5 B4 G#4 | A4:4",
        bass: "A2:2 E3:2 | B2:2 F#3:2",
        lead_tone: 0.05,
        drums: "",
        starter: false,
    },
    Track {
        name: "Ashen Reach",
        beat: 0.38,
        lead: "C4 Eb4 G4 Ab4 | G4:2 Eb4:2 | F4 Eb4 D4 B3 | C4:4 | G4 Ab4 Bb4 C5 | Ab4:2 G4:2 | \
               F4 D4 Eb4 B3 | C4:4",
        bass: "C2:2 C2 G2 | Ab2:2 Ab2 Eb2 | F2:2 G2:2 | C2:4",
        lead_tone: 0.6,
        drums: "x...x.o.",
        starter: false,
    },
    Track {
        name: "Lamplight Below",
        beat: 0.55,
        lead: "D4 - A4 - | F4:2 E4 - | D4 C4 D4 - | A3:4 | Bb3 - D4 - | G4:2 F4 E4 | \
               F4 E4 C#4 E4 | D4:4",
        bass: "D2:4 | D2:4 | Bb1:4 | A1:4 | G1:4 | G1:4 | A1:4 | D2:4",
        lead_tone: 0.0,
        drums: "",
        starter: false,
    },
    Track {
        name: "Iron Ring",
        beat: 0.24,
        lead: "E4 E4 G4 E4 | A4 G4 F#4 D4 | E4 E4 G4 B4 | C5:2 B4:2 | E4 E4 G4 E4 | A4 G4 F#4 D4 | \
               E4 F#4 G4 F#4 | E4:4",
        bass: "E2 E2 E3 E2 | D2 D2 D3 D2 | C2 C2 C3 C2 | B1 B1 B2 B1",
        lead_tone: 0.7,
        drums: "x.x.o.x.",
        starter: false,
    },
];

/// The track for a kingdom's named places.
fn realm_track(realm: Realm) -> TrackId {
    match realm {
        Realm::Misthalin => 1,
        Realm::Asgarnia => 2,
        Realm::Kandarin => 3,
        Realm::Fremennik => 4,
        Realm::Desert => 5,
        Realm::Karamja => 6,
        Realm::Morytania => 7,
        Realm::Tirannwn => 8,
        Realm::Wilderness => BLIGHT,
        Realm::Underworld => CAVES,
    }
}

/// The track that belongs where `pos` is: a boss arena, the Blightlands, underground, the
/// smallest named place on the surface that a kingdom named, or else the open moor.
pub fn track_at(world: &World, pos: TilePos) -> TrackId {
    // Upstairs plays what the building plays.
    let pos = crate::floors::ground_of(pos);
    if crate::arenas::arena_at(pos).is_some() {
        return ARENA;
    }
    if world.is_blightlands(pos) {
        return BLIGHT;
    }
    if pos.y >= crate::worldgen::DUNGEON_Y {
        return CAVES;
    }
    world
        .region_names
        .iter()
        .filter(|r| r.contains(pos) && r.pos.y < crate::worldgen::DUNGEON_Y)
        .filter_map(|r| r.realm.map(|realm| (r, realm)))
        .min_by_key(|(r, _)| (r.reach, pos.manhattan_distance(r.pos)))
        .map_or(MOOR, |(_, realm)| realm_track(realm))
}

/// A note: frequency in Hz (0 for a rest) and length in beats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub freq: f32,
    pub beats: f32,
}

/// Reads one voice of a tune (see `Track`).
pub fn parse(voice: &str) -> Result<Vec<Note>, String> {
    voice
        .split_whitespace()
        .filter(|t| *t != "|")
        .map(|token| {
            let (pitch, beats) = match token.split_once(':') {
                Some((p, n)) => (
                    p,
                    n.parse::<f32>()
                        .map_err(|_| format!("bad length in {token:?}"))?,
                ),
                None => (token, 1.0),
            };
            let freq = if pitch == "-" { 0.0 } else { pitch_hz(pitch)? };
            Ok(Note { freq, beats })
        })
        .collect()
}

/// `A4` is 440 Hz; `#` raises and `b` lowers a semitone.
fn pitch_hz(pitch: &str) -> Result<f32, String> {
    let mut chars = pitch.chars();
    let step = match chars.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => return Err(format!("bad note {pitch:?}")),
    };
    let rest = chars.as_str();
    let (shift, octave) = match rest.strip_prefix('#') {
        Some(o) => (1, o),
        None => match rest.strip_prefix('b') {
            Some(o) => (-1, o),
            None => (0, rest),
        },
    };
    let octave: i32 = octave
        .parse()
        .map_err(|_| format!("bad octave in {pitch:?}"))?;
    let midi = 12 * (octave + 1) + step + shift;
    Ok(440.0 * 2f32.powf((midi - 69) as f32 / 12.0))
}

/// How many beats a voice lasts.
pub fn beats(notes: &[Note]) -> f32 {
    notes.iter().map(|n| n.beats).sum()
}

/// Which tracks the player has heard, by name (so the list can grow or reorder). Saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicLog {
    unlocked: Vec<String>,
}

impl MusicLog {
    pub fn is_unlocked(&self, t: TrackId) -> bool {
        TRACKS[t].starter || self.unlocked.iter().any(|n| n == TRACKS[t].name)
    }

    /// Unlocks a track; true if it was new.
    pub fn unlock(&mut self, t: TrackId) -> bool {
        if self.is_unlocked(t) {
            return false;
        }
        self.unlocked.push(TRACKS[t].name.to_string());
        true
    }

    /// Tracks unlocked so far (out of `TRACKS.len()`).
    pub fn count(&self) -> usize {
        (0..TRACKS.len()).filter(|&t| self.is_unlocked(t)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_read_as_pitches_and_lengths() {
        let n = parse("A4 C#5:2 | - Bb2:0.5").unwrap();
        assert_eq!(n.len(), 4);
        assert!((n[0].freq - 440.0).abs() < 0.01);
        assert!((n[1].freq - 554.37).abs() < 0.05);
        assert_eq!(n[1].beats, 2.0);
        assert_eq!(n[2].freq, 0.0);
        assert!((n[3].freq - 116.54).abs() < 0.05);
        assert_eq!(beats(&n), 4.5);
        assert!(parse("H4").is_err());
        assert!(parse("C").is_err());
        assert!(parse("C4:x").is_err());
    }

    #[test]
    fn every_track_reads_and_its_bass_and_drums_fit_under_the_lead() {
        let mut names = std::collections::HashSet::new();
        for t in TRACKS {
            assert!(names.insert(t.name), "{} is listed twice", t.name);
            let lead = beats(&parse(t.lead).unwrap());
            let bass = beats(&parse(t.bass).unwrap());
            assert!(lead >= 32.0, "{} is only {lead} beats", t.name);
            assert_eq!(
                lead % bass,
                0.0,
                "{}: bass {bass} under lead {lead}",
                t.name
            );
            let halves = t.drums.len() as f32 / 2.0;
            assert!(
                t.drums.is_empty() || lead % halves == 0.0,
                "{}: drums don't loop under the lead",
                t.name
            );
            assert!(t.drums.chars().all(|c| "xo.".contains(c)));
        }
        assert!(TRACKS.len() >= 10 && TRACKS.len() <= 15);
    }

    #[test]
    fn the_moor_is_unlocked_from_the_start_and_tracks_unlock_once() {
        let mut log = MusicLog::default();
        assert!(log.is_unlocked(MOOR));
        assert_eq!(log.count(), 1);
        assert!(log.unlock(CAVES));
        assert!(!log.unlock(CAVES));
        assert!(!log.unlock(MOOR));
        assert_eq!(log.count(), 2);
    }

    #[test]
    fn places_play_their_kingdoms_track() {
        let world = World::new();
        let at = |name: &str| {
            let r = world.region_names.iter().find(|r| r.name == name).unwrap();
            track_at(&world, r.pos)
        };
        assert_eq!(TRACKS[at("Millbrook")].name, "Millstone Waltz");
        assert_eq!(TRACKS[at("Whitehold")].name, "Whitehold Bells");
        assert_eq!(TRACKS[at("Sandport")].name, "Heat Shimmer");
        assert_eq!(TRACKS[at("Skjoldvik")].name, "Saltwind");
        assert_eq!(at("Deephammer"), CAVES);
        // Every track can be heard somewhere: each has at least one named place or rule.
        let mut heard = vec![false; TRACKS.len()];
        heard[MOOR] = true;
        heard[ARENA] = crate::arenas::ARENAS
            .iter()
            .any(|a| track_at(&world, a.centre()) == ARENA);
        for r in &world.region_names {
            heard[track_at(&world, r.pos)] = true;
        }
        for (t, h) in heard.iter().enumerate() {
            assert!(h, "nowhere plays {}", TRACKS[t].name);
        }
    }
}
