//! What a character looks like under their armour: build, skin, hair, beard and the
//! colours of their clothes. Chosen on the creator screen when a character is made,
//! changed later at the tailor, and kept with the save.
//!
//! In OSRS a new player picks their look at character creation, and a makeover changes it
//! afterwards, free of charge, at any of the makeover NPCs
//! (https://oldschool.runescape.wiki/w/Makeover). The options and the tailor are our own.
//!
//! Every choice is a small index; `driftmoor/src/render/palette.rs` holds the colours
//! and `driftmoor/src/assets/appearance.rs` the shapes. The counts below are the one
//! place each list's length is set.

use serde::{Deserialize, Serialize};

/// How many of each choice there are.
pub const SKIN_TONES: u8 = 7;
pub const HAIR_STYLES: u8 = 7;
pub const HAIR_COLOURS: u8 = 9;
pub const BEARDS: u8 = 5;
pub const TOP_COLOURS: u8 = 10;
pub const BOTTOM_COLOURS: u8 = 8;
pub const SHOE_COLOURS: u8 = 5;

/// The body's build: shoulders and chest, and how the tunic hangs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Build {
    /// Square shoulders and a belted tunic.
    #[default]
    Broad,
    /// A narrower chest and a tunic that flares below the belt.
    Slight,
}

/// A character's look. Each field is an index into its list (see the counts above).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub build: Build,
    pub skin: u8,
    pub hair_style: u8,
    pub hair: u8,
    pub beard: u8,
    pub top: u8,
    pub bottoms: u8,
    pub shoes: u8,
}

/// The look every character had before appearances were saved: a green tunic, brown
/// trousers, short brown hair.
impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            build: Build::Broad,
            skin: 2,
            hair_style: 0,
            hair: 2,
            beard: 0,
            top: 0,
            bottoms: 0,
            shoes: 0,
        }
    }
}

/// One row of the creator screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Build,
    Skin,
    HairStyle,
    Hair,
    Beard,
    Top,
    Bottoms,
    Shoes,
}

impl Part {
    pub const ALL: [Part; 8] = [
        Part::Build,
        Part::Skin,
        Part::HairStyle,
        Part::Hair,
        Part::Beard,
        Part::Top,
        Part::Bottoms,
        Part::Shoes,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Part::Build => "Build",
            Part::Skin => "Skin",
            Part::HairStyle => "Hair",
            Part::Hair => "Hair colour",
            Part::Beard => "Beard",
            Part::Top => "Tunic",
            Part::Bottoms => "Trousers",
            Part::Shoes => "Boots",
        }
    }

    /// How many choices the row cycles through.
    pub fn count(self) -> u8 {
        match self {
            Part::Build => 2,
            Part::Skin => SKIN_TONES,
            Part::HairStyle => HAIR_STYLES,
            Part::Hair => HAIR_COLOURS,
            Part::Beard => BEARDS,
            Part::Top => TOP_COLOURS,
            Part::Bottoms => BOTTOM_COLOURS,
            Part::Shoes => SHOE_COLOURS,
        }
    }
}

/// Names for the shapes; colours are shown, not named.
pub const HAIR_STYLE_NAMES: [&str; HAIR_STYLES as usize] = [
    "Cropped", "Bald", "Long", "Topknot", "Crest", "Braid", "Shaggy",
];
pub const BEARD_NAMES: [&str; BEARDS as usize] = ["None", "Stubble", "Moustache", "Full", "Long"];

impl Appearance {
    pub fn get(&self, part: Part) -> u8 {
        match part {
            Part::Build => self.build as u8,
            Part::Skin => self.skin,
            Part::HairStyle => self.hair_style,
            Part::Hair => self.hair,
            Part::Beard => self.beard,
            Part::Top => self.top,
            Part::Bottoms => self.bottoms,
            Part::Shoes => self.shoes,
        }
    }

    fn set(&mut self, part: Part, v: u8) {
        match part {
            Part::Build => self.build = if v == 0 { Build::Broad } else { Build::Slight },
            Part::Skin => self.skin = v,
            Part::HairStyle => self.hair_style = v,
            Part::Hair => self.hair = v,
            Part::Beard => self.beard = v,
            Part::Top => self.top = v,
            Part::Bottoms => self.bottoms = v,
            Part::Shoes => self.shoes = v,
        }
    }

    /// Steps one row forward (`step` 1) or back (-1), wrapping round at either end.
    pub fn cycle(&mut self, part: Part, step: i32) {
        let n = part.count() as i32;
        let v = (self.get(part) as i32 + step).rem_euclid(n);
        self.set(part, v as u8);
    }

    /// The same look with any index past the end of its list wrapped back into it (a
    /// hand-edited save, or one from a game with longer lists).
    pub fn normalised(mut self) -> Self {
        for part in Part::ALL {
            self.set(part, self.get(part) % part.count());
        }
        self
    }

    /// The text shown for a row's current choice.
    pub fn choice_name(&self, part: Part) -> String {
        let v = self.get(part);
        match part {
            Part::Build => ["Broad", "Slight"][v as usize % 2].to_string(),
            Part::HairStyle => HAIR_STYLE_NAMES[(v % HAIR_STYLES) as usize].to_string(),
            Part::Beard => BEARD_NAMES[(v % BEARDS) as usize].to_string(),
            _ => format!("{} of {}", v % part.count() + 1, part.count()),
        }
    }

    /// A look picked from `seed`: the same seed always gives the same look.
    pub fn from_seed(seed: u64) -> Self {
        // SplitMix64: one well-mixed number per row.
        let mut s = seed;
        let mut next = |n: u8| {
            s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = s;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) % n as u64) as u8
        };
        let mut a = Appearance::default();
        for part in Part::ALL {
            let v = next(part.count());
            a.set(part, v);
        }
        a
    }

    /// A bot's look under its gear, the same every time for the same name. In OSRS
    /// every player has made their own character, so no two look alike
    /// (https://oldschool.runescape.wiki/w/Character_creation). Every row is picked from
    /// the name, then shaded towards a believable crowd: about half the bots shave, and
    /// grey or white hair is rare (`BOT_HAIR_WEIGHTS`). Bots keep their own clothes
    /// colours, so `top` and `bottoms` go unused.
    pub fn for_bot(name: &str) -> Self {
        // FNV-1a: a fixed hash, so a bot's look doesn't move when the roster is reordered.
        let h = name.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3)
        });
        let mut a = Appearance::from_seed(h);
        let pick = Appearance::from_seed(h ^ 0x5EED_0F_B075);
        a.skin = pick.skin;
        let total: u32 = BOT_HAIR_WEIGHTS.iter().sum();
        let mut r = ((h >> 24) % total as u64) as u32;
        for (i, w) in BOT_HAIR_WEIGHTS.iter().enumerate() {
            if r < *w {
                a.hair = i as u8;
                break;
            }
            r -= w;
        }
        if (h >> 40) % 3 == 0 {
            a.beard = 0;
        }
        a
    }
}

/// How often each hair colour turns up among the bots: black and browns the most, then
/// auburn, ginger and straw, and ash, grey and white the least.
const BOT_HAIR_WEIGHTS: [u32; HAIR_COLOURS as usize] = [4, 5, 5, 3, 3, 3, 2, 1, 1];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_wraps_both_ways() {
        for part in Part::ALL {
            let mut a = Appearance::default();
            for _ in 0..part.count() {
                a.cycle(part, 1);
            }
            assert_eq!(a, Appearance::default(), "{part:?} forward");
            a.cycle(part, -1);
            assert_eq!(
                a.get(part),
                (Appearance::default().get(part) + part.count() - 1) % part.count()
            );
            a.cycle(part, 1);
            assert_eq!(a, Appearance::default(), "{part:?} back");
        }
    }

    #[test]
    fn out_of_range_choices_are_wrapped() {
        let a = Appearance {
            skin: SKIN_TONES + 1,
            beard: 200,
            ..Appearance::default()
        }
        .normalised();
        assert_eq!(a.skin, 1);
        assert!(a.beard < BEARDS);
    }

    #[test]
    fn a_seed_always_gives_the_same_look_and_seeds_differ() {
        assert_eq!(Appearance::from_seed(7), Appearance::from_seed(7));
        let looks: std::collections::HashSet<_> = (0..24)
            .map(|s| format!("{:?}", Appearance::from_seed(s)))
            .collect();
        assert!(looks.len() >= 20);
        for s in 0..100 {
            assert_eq!(
                Appearance::from_seed(s),
                Appearance::from_seed(s).normalised()
            );
        }
    }

    #[test]
    fn missing_fields_load_as_the_old_look() {
        let a: Appearance = serde_json::from_str(r#"{ "hair_style": 3 }"#).unwrap();
        assert_eq!(a.hair_style, 3);
        assert_eq!(a.top, Appearance::default().top);
    }

    #[test]
    fn no_two_bots_share_a_face() {
        let bots = crate::bots::SimBot::spawn_mmo_population();
        let faces: std::collections::HashSet<_> = bots
            .iter()
            .map(|b| {
                let a = b.appearance;
                (a.build, a.skin, a.hair_style, a.hair, a.beard)
            })
            .collect();
        assert_eq!(faces.len(), bots.len());
        // A spread, not one face recoloured: most skins, styles and colours turn up.
        let count = |f: fn(&Appearance) -> u8| {
            bots.iter()
                .map(|b| f(&b.appearance))
                .collect::<std::collections::HashSet<_>>()
                .len()
        };
        assert!(count(|a| a.skin) >= 5, "skins");
        assert!(count(|a| a.hair_style) >= 5, "hair styles");
        assert!(count(|a| a.hair) >= 6, "hair colours");
        let grey = bots.iter().filter(|b| b.appearance.hair >= 7).count();
        assert!(grey <= 6, "{grey} of 24 gone grey");
        let shaven = bots.iter().filter(|b| b.appearance.beard == 0).count();
        assert!((6..=18).contains(&shaven), "{shaven} of 24 shave");
        let slight = bots
            .iter()
            .filter(|b| b.appearance.build == Build::Slight)
            .count();
        assert!((4..=20).contains(&slight), "{slight} of 24 slight");
        assert_eq!(
            Appearance::for_bot("GoblinBane"),
            Appearance::for_bot("GoblinBane")
        );
    }
}
