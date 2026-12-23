//! What a terminal can show, and how a theme color looks there.
//!
//! The terminal adapters emit 24-bit color until the app says otherwise. Call
//! [`set_color_depth()`] once at startup and every color, style, and gradient
//! they produce fits the terminal:
//!
//! ```rust
//! use opaline::ColorDepth;
//!
//! opaline::set_color_depth(ColorDepth::detect());
//! ```

use std::sync::atomic::{AtomicU8, Ordering};

use crate::color::OpalineColor;

/// How many colors the terminal can show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColorDepth {
    /// 24-bit RGB.
    #[default]
    TrueColor,
    /// The xterm 256-color palette.
    Ansi256,
    /// The 16 colors the user's terminal scheme defines.
    Ansi16,
    /// No color at all. Modifiers such as bold and reversed still apply.
    NoColor,
}

/// `TERM` values of terminals that show 24-bit color. SSH passes `TERM` along
/// but usually drops `COLORTERM`, so the name is all there is to go by.
const TRUECOLOR_TERMS: [&str; 6] = ["alacritty", "direct", "foot", "ghostty", "kitty", "wezterm"];

impl ColorDepth {
    /// Read the depth from the environment. `NO_COLOR` and `TERM=dumb` win,
    /// then `COLORTERM`, then the rest of `TERM`.
    ///
    /// It doesn't check whether output goes to a terminal at all.
    pub fn detect() -> Self {
        Self::from_env(|name| std::env::var(name).ok())
    }

    /// [`detect()`](Self::detect) with your own variable lookup, for tests or
    /// for a client whose environment arrives some other way.
    ///
    /// ```rust
    /// use opaline::ColorDepth;
    ///
    /// let ssh = |name: &str| (name == "TERM").then(|| "xterm-256color".to_string());
    /// assert_eq!(ColorDepth::from_env(ssh), ColorDepth::Ansi256);
    /// ```
    pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Self {
        let var = |name| var(name).filter(|value| !value.is_empty());

        let term = var("TERM");
        let term = term.as_deref();

        if var("NO_COLOR").is_some() || term == Some("dumb") {
            return Self::NoColor;
        }
        // GNU Screen inherits these variables from the terminal around it, but
        // only shows 24-bit color from 5.0 on. tmux uses the same TERM.
        let in_screen = term.is_some_and(|term| term.starts_with("screen"))
            && var("TERM_PROGRAM").as_deref() != Some("tmux");
        // Windows Terminal sets WT_SESSION and no COLORTERM.
        let truecolor = var("COLORTERM").is_some_and(|value| promises_truecolor(&value))
            || var("WT_SESSION").is_some()
            || term.is_some_and(|term| TRUECOLOR_TERMS.iter().any(|name| term.contains(name)));

        match term {
            _ if truecolor && !in_screen => Self::TrueColor,
            Some(term) if term.contains("256color") => Self::Ansi256,
            // The Windows console has shown 24-bit color since 2017 and sets
            // no variables to say so.
            None if cfg!(windows) => Self::TrueColor,
            _ => Self::Ansi16,
        }
    }
}

/// Whether a `COLORTERM` value means 24-bit color.
pub(crate) fn promises_truecolor(colorterm: &str) -> bool {
    matches!(colorterm, "truecolor" | "24bit")
}

static COLOR_DEPTH: AtomicU8 = AtomicU8::new(0);

/// Set the depth the ratatui, crossterm, `colored`, and owo-colors adapters
/// convert colors to, for the whole process. The default is
/// [`ColorDepth::TrueColor`].
///
/// It applies to colors converted afterwards, so call it before you build
/// styles you keep.
pub fn set_color_depth(depth: ColorDepth) {
    let code = match depth {
        ColorDepth::TrueColor => 0,
        ColorDepth::Ansi256 => 1,
        ColorDepth::Ansi16 => 2,
        ColorDepth::NoColor => 3,
    };
    COLOR_DEPTH.store(code, Ordering::Relaxed);
}

/// The depth set by [`set_color_depth()`].
pub fn color_depth() -> ColorDepth {
    match COLOR_DEPTH.load(Ordering::Relaxed) {
        1 => ColorDepth::Ansi256,
        2 => ColorDepth::Ansi16,
        3 => ColorDepth::NoColor,
        _ => ColorDepth::TrueColor,
    }
}

/// A color as a terminal takes it. The adapters turn this into their own type;
/// match on it to support a backend Opaline has no adapter for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerminalColor {
    /// The terminal's own foreground or background.
    Default,
    /// One of the 16 scheme colors: 0 to 7 normal, 8 to 15 bright.
    Ansi(u8),
    /// An entry in the xterm 256-color palette.
    Indexed(u8),
    /// 24-bit red, green, and blue.
    Rgb(u8, u8, u8),
}

impl OpalineColor {
    /// This color as a terminal with the given depth can show it.
    ///
    /// ```rust
    /// use opaline::{ColorDepth, OpalineColor, TerminalColor};
    ///
    /// let purple = OpalineColor::new(225, 53, 255);
    /// let at = |depth| purple.at_depth(depth);
    /// assert_eq!(at(ColorDepth::TrueColor), TerminalColor::Rgb(225, 53, 255));
    /// assert_eq!(at(ColorDepth::Ansi256), TerminalColor::Indexed(171));
    /// assert_eq!(at(ColorDepth::Ansi16), TerminalColor::Ansi(13)); // bright magenta
    /// assert_eq!(at(ColorDepth::NoColor), TerminalColor::Default);
    /// ```
    pub fn at_depth(self, depth: ColorDepth) -> TerminalColor {
        match depth {
            _ if self.is_terminal_default() => TerminalColor::Default,
            ColorDepth::TrueColor => TerminalColor::Rgb(self.r, self.g, self.b),
            ColorDepth::Ansi256 => TerminalColor::Indexed(nearest_256(self)),
            ColorDepth::Ansi16 => TerminalColor::Ansi(nearest_16(self)),
            ColorDepth::NoColor => TerminalColor::Default,
        }
    }
}

/// The nearest entry in the 6x6x6 color cube or the 24-step gray ramp. Skips
/// entries 0 to 15, which every terminal scheme redefines.
fn nearest_256(c: OpalineColor) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let level = |channel: u8| match channel {
        0..=47 => 0,
        48..=114 => 1,
        _ => (channel - 35) / 40,
    };
    let (r, g, b) = (level(c.r), level(c.g), level(c.b));
    let value = |level: u8| LEVELS[usize::from(level)];
    let cube = OpalineColor::new(value(r), value(g), value(b));

    let mean = (u16::from(c.r) + u16::from(c.g) + u16::from(c.b)) / 3;
    // Steps of 10 from 8 to 238.
    let step = u8::try_from(mean.saturating_sub(3) / 10).map_or(23, |step| step.min(23));
    let shade = 8 + 10 * step;
    let gray = OpalineColor::new(shade, shade, shade);

    if distance(c, gray) < distance(c, cube) {
        232 + step
    } else {
        16 + 36 * r + 6 * g + b
    }
}

fn distance(a: OpalineColor, b: OpalineColor) -> u32 {
    let square = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
    square(a.r, b.r) + square(a.g, b.g) + square(a.b, b.b)
}

/// The scheme color with the same hue, or a gray for dark and washed-out
/// colors.
///
/// Matching by hue instead of by distance keeps meaning intact. The nearest of
/// the 16 to a pastel red is gray, and what "red" looks like is up to the
/// user's scheme anyway.
fn nearest_16(c: OpalineColor) -> u8 {
    let max = c.r.max(c.g).max(c.b);
    let chroma = max - c.r.min(c.g).min(c.b);

    // Theme backgrounds sit below this, tinted or not. Bright black starts late
    // because accent text is hard to read on it.
    if max < 84 {
        return 0;
    }
    if max < 104 || chroma < max / 4 {
        return match max {
            0..=159 => 8,
            160..=231 => 7,
            _ => 15,
        };
    }

    // Boundaries fitted to the builtin themes: orange warnings come out yellow
    // and most yellow-green successes green. Gruvbox's stay yellow, because
    // Dracula's yellow is greener than Gruvbox's green.
    let normal = match hue(c, max, chroma) {
        19..66 => 3,
        66..166 => 2,
        166..200 => 6,
        200..255 => 4,
        255..335 => 5,
        _ => 1,
    };
    // Normal blue is close to unreadable on black, so prefer bright early.
    let bright = if normal == 4 { 160 } else { 216 };
    if max >= bright { normal + 8 } else { normal }
}

/// Hue in degrees, 0 to 359. `chroma` must not be zero.
fn hue(c: OpalineColor, max: u8, chroma: u8) -> i32 {
    let (r, g, b) = (i32::from(c.r), i32::from(c.g), i32::from(c.b));
    let turn = |from: i32, to: i32| 60 * (from - to) / i32::from(chroma);
    let degrees = if max == c.r {
        turn(g, b)
    } else if max == c.g {
        turn(b, r) + 120
    } else {
        turn(r, g) + 240
    };
    degrees.rem_euclid(360)
}
