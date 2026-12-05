//! Chat effects: public chat can start with a colour and/or a motion, as in
//! `red:wave:hello`. The overhead text then shows in that colour and moves; the chat box
//! shows the words without the prefixes. Colour comes first when both are used.
//! https://oldschool.runescape.wiki/w/Chat#Chat_effects

/// The colour of overhead chat (yellow when none is given).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatColour {
    Yellow,
    Red,
    Green,
    Cyan,
    Purple,
    White,
    /// Red and yellow by turns.
    Flash1,
    /// Cyan and blue by turns.
    Flash2,
    /// Dark and light green by turns.
    Flash3,
    /// Red, yellow, green and cyan, blending.
    Glow1,
    /// Red, purple and blue, blending.
    Glow2,
    /// White, green and cyan, blending.
    Glow3,
}

/// How overhead chat moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatMotion {
    None,
    /// Letters bob up and down in a wave.
    Wave,
    /// Letters circle.
    Wave2,
    /// The line jumps, then settles.
    Shake,
    /// The line runs right to left.
    Scroll,
    /// The line drops in from above.
    Slide,
}

const COLOURS: [(&str, ChatColour); 12] = [
    ("yellow", ChatColour::Yellow),
    ("red", ChatColour::Red),
    ("green", ChatColour::Green),
    ("cyan", ChatColour::Cyan),
    ("purple", ChatColour::Purple),
    ("white", ChatColour::White),
    ("flash1", ChatColour::Flash1),
    ("flash2", ChatColour::Flash2),
    ("flash3", ChatColour::Flash3),
    ("glow1", ChatColour::Glow1),
    ("glow2", ChatColour::Glow2),
    ("glow3", ChatColour::Glow3),
];

const MOTIONS: [(&str, ChatMotion); 5] = [
    ("wave", ChatMotion::Wave),
    ("wave2", ChatMotion::Wave2),
    ("shake", ChatMotion::Shake),
    ("scroll", ChatMotion::Scroll),
    ("slide", ChatMotion::Slide),
];

/// A chat line split into its effects and its words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Styled<'a> {
    pub colour: ChatColour,
    pub motion: ChatMotion,
    pub text: &'a str,
}

/// Reads up to two prefixes: a colour, then a motion (either may be left out).
pub fn parse(line: &str) -> Styled<'_> {
    let mut out = Styled {
        colour: ChatColour::Yellow,
        motion: ChatMotion::None,
        text: line,
    };
    let take = |rest: &str| -> Option<(String, usize)> {
        let i = rest.find(':')?;
        Some((rest[..i].to_ascii_lowercase(), i + 1))
    };
    if let Some((word, len)) = take(out.text)
        && let Some(&(_, c)) = COLOURS.iter().find(|(n, _)| *n == word)
    {
        out.colour = c;
        out.text = &out.text[len..];
    }
    if let Some((word, len)) = take(out.text)
        && let Some(&(_, m)) = MOTIONS.iter().find(|(n, _)| *n == word)
    {
        out.motion = m;
        out.text = &out.text[len..];
    }
    out
}

/// The words of a chat line without its effect prefixes.
pub fn strip(line: &str) -> &str {
    parse(line).text
}

/// The colour (red, green, blue in 0..1) at `t` seconds since the line was said.
pub fn colour_at(c: ChatColour, t: f32) -> (f32, f32, f32) {
    const YELLOW: (f32, f32, f32) = (1.0, 1.0, 0.0);
    let flash = |a, b| if (t * 2.5) as i64 % 2 == 0 { a } else { b };
    let blend = |stops: &[(f32, f32, f32)]| {
        let f = (t * 0.8).rem_euclid(stops.len() as f32);
        let (i, k) = (f as usize, f.fract());
        let (a, b) = (stops[i], stops[(i + 1) % stops.len()]);
        (
            a.0 + (b.0 - a.0) * k,
            a.1 + (b.1 - a.1) * k,
            a.2 + (b.2 - a.2) * k,
        )
    };
    match c {
        ChatColour::Yellow => YELLOW,
        ChatColour::Red => (1.0, 0.0, 0.0),
        ChatColour::Green => (0.0, 1.0, 0.0),
        ChatColour::Cyan => (0.0, 1.0, 1.0),
        ChatColour::Purple => (1.0, 0.0, 1.0),
        ChatColour::White => (1.0, 1.0, 1.0),
        ChatColour::Flash1 => flash((1.0, 0.0, 0.0), YELLOW),
        ChatColour::Flash2 => flash((0.0, 1.0, 1.0), (0.0, 0.0, 1.0)),
        ChatColour::Flash3 => flash((0.0, 0.69, 0.0), (0.5, 1.0, 0.5)),
        ChatColour::Glow1 => blend(&[(1.0, 0.0, 0.0), YELLOW, (0.0, 1.0, 0.0), (0.0, 1.0, 1.0)]),
        ChatColour::Glow2 => blend(&[(1.0, 0.0, 0.0), (1.0, 0.0, 1.0), (0.0, 0.0, 1.0)]),
        ChatColour::Glow3 => blend(&[(1.0, 1.0, 1.0), (0.0, 1.0, 0.0), (0.0, 1.0, 1.0)]),
    }
}

/// Where letter `i` of a line `width` pixels wide sits, in pixels from its plain place,
/// `t` seconds after it was said.
pub fn offset_at(m: ChatMotion, i: usize, width: f32, t: f32) -> (f32, f32) {
    let phase = t * 8.0 + i as f32 * 0.6;
    match m {
        ChatMotion::None => (0.0, 0.0),
        ChatMotion::Wave => (0.0, phase.sin() * 3.0),
        ChatMotion::Wave2 => (phase.cos() * 2.5, phase.sin() * 3.0),
        ChatMotion::Shake => {
            let fade = (1.0 - t / 1.2).max(0.0);
            (0.0, (t * 40.0).sin() * 4.0 * fade)
        }
        ChatMotion::Scroll => {
            // Runs from one width right of its place to one width left, then repeats.
            let f = (t / 2.5).fract();
            (width * (1.0 - 2.0 * f), 0.0)
        }
        ChatMotion::Slide => (0.0, -20.0 * (1.0 - (t / 0.4).min(1.0))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_are_read_colour_first() {
        let s = parse("Red:wave:hello there");
        assert_eq!(
            (s.colour, s.motion, s.text),
            (ChatColour::Red, ChatMotion::Wave, "hello there")
        );
        let s = parse("glow2:hi");
        assert_eq!(
            (s.colour, s.motion, s.text),
            (ChatColour::Glow2, ChatMotion::None, "hi")
        );
        let s = parse("scroll:selling logs");
        assert_eq!(
            (s.colour, s.motion, s.text),
            (ChatColour::Yellow, ChatMotion::Scroll, "selling logs")
        );
        // A motion can't come before a colour, and other words stay.
        assert_eq!(parse("wave:red:hi").text, "red:hi");
        assert_eq!(strip("note: bring food"), "note: bring food");
        assert_eq!(strip("time 3:15"), "time 3:15");
    }

    #[test]
    fn flashing_and_glowing_colours_change() {
        assert_ne!(
            colour_at(ChatColour::Flash1, 0.0),
            colour_at(ChatColour::Flash1, 0.5)
        );
        assert_ne!(
            colour_at(ChatColour::Glow1, 0.0),
            colour_at(ChatColour::Glow1, 0.6)
        );
        assert_eq!(offset_at(ChatMotion::Slide, 0, 50.0, 1.0), (0.0, 0.0));
        assert_eq!(offset_at(ChatMotion::Shake, 3, 50.0, 2.0).1, 0.0);
    }
}
