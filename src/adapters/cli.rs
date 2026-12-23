//! CLI adapter for terminal output via the [`colored`](https://docs.rs/colored) crate.
//!
//! Provides extension traits to apply theme colors and styles to strings as
//! ANSI true-color escape sequences, plus gradient rendering for CLI output.

use colored::{Color, ColoredString, Colorize};

use crate::color::OpalineColor;
#[cfg(feature = "gradients")]
use crate::gradient::Gradient;
use crate::style::OpalineStyle;
use crate::terminal::{ColorDepth, TerminalColor, color_depth, promises_truecolor};
use crate::theme::Theme;
#[cfg(feature = "gradients")]
use unicode_segmentation::UnicodeSegmentation;

const ANSI: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::White,
    Color::BrightBlack,
    Color::BrightRed,
    Color::BrightGreen,
    Color::BrightYellow,
    Color::BrightBlue,
    Color::BrightMagenta,
    Color::BrightCyan,
    Color::BrightWhite,
];

/// The `colored` equivalent, or `None` to leave the terminal's default alone.
fn ansi(color: OpalineColor) -> Option<Color> {
    let depth = match color_depth() {
        // `colored` reads COLORTERM itself, and without it rounds 24-bit color
        // to the nearest of 16. A 256-color code gets through and is closer.
        ColorDepth::TrueColor
            if !std::env::var("COLORTERM").is_ok_and(|value| promises_truecolor(&value)) =>
        {
            ColorDepth::Ansi256
        }
        depth => depth,
    };
    match color.at_depth(depth) {
        TerminalColor::Default => None,
        TerminalColor::Ansi(n) => Some(ANSI[usize::from(n % 16)]),
        TerminalColor::Indexed(n) => Some(Color::AnsiColor(n)),
        TerminalColor::Rgb(r, g, b) => Some(Color::TrueColor { r, g, b }),
    }
}

// ── String coloring ─────────────────────────────────────────────────────

/// Extension trait for applying theme colors to any string-like type.
pub trait ColoredExt {
    /// Apply a theme color as foreground.
    fn theme_fg(self, color: OpalineColor) -> ColoredString;

    /// Apply a theme color as background.
    fn theme_bg(self, color: OpalineColor) -> ColoredString;

    /// Apply a full theme style (fg, bg, modifiers).
    fn theme_style(self, style: &OpalineStyle) -> ColoredString;
}

impl<S: AsRef<str>> ColoredExt for S {
    fn theme_fg(self, color: OpalineColor) -> ColoredString {
        let mut text = ColoredString::from(self.as_ref());
        text.fgcolor = ansi(color);
        text
    }

    fn theme_bg(self, color: OpalineColor) -> ColoredString {
        let mut text = ColoredString::from(self.as_ref());
        text.bgcolor = ansi(color);
        text
    }

    #[allow(clippy::needless_pass_by_value)]
    fn theme_style(self, style: &OpalineStyle) -> ColoredString {
        let mut result: ColoredString = self.as_ref().into();

        result.fgcolor = style.fg.and_then(ansi);
        result.bgcolor = style.bg.and_then(ansi);
        if style.bold {
            result = result.bold();
        }
        if style.dim {
            result = result.dimmed();
        }
        if style.italic {
            result = result.italic();
        }
        if style.underline {
            result = result.underline();
        }
        if style.slow_blink || style.rapid_blink {
            result = result.blink();
        }
        if style.reversed {
            result = result.reversed();
        }
        if style.hidden {
            result = result.hidden();
        }
        if style.crossed_out {
            result = result.strikethrough();
        }

        result
    }
}

// ── Theme extension trait ───────────────────────────────────────────────

/// Convenience methods on `Theme` for direct CLI colored output.
pub trait ThemeCliExt {
    /// Get a token color as an RGB tuple for use with `.truecolor()`.
    ///
    /// These are the raw channels: they ignore the color depth and a terminal
    /// default. [`cli_colored()`](Self::cli_colored) follows both.
    fn cli_rgb(&self, token: &str) -> (u8, u8, u8);

    /// Apply a token color as foreground on text.
    fn cli_colored(&self, token: &str, text: &str) -> ColoredString;

    /// Apply a named gradient across a string, returning ANSI-escaped output.
    #[cfg(feature = "gradients")]
    fn cli_gradient(&self, gradient_name: &str, text: &str) -> String;
}

impl ThemeCliExt for Theme {
    fn cli_rgb(&self, token: &str) -> (u8, u8, u8) {
        self.color(token).into()
    }

    fn cli_colored(&self, token: &str, text: &str) -> ColoredString {
        text.theme_fg(self.color(token))
    }

    #[cfg(feature = "gradients")]
    fn cli_gradient(&self, gradient_name: &str, text: &str) -> String {
        if let Some(gradient) = self.get_gradient(gradient_name) {
            gradient_string(text, gradient)
        } else {
            text.to_string()
        }
    }
}

// ── Gradient rendering ──────────────────────────────────────────────────

/// Render a string with per-character gradient coloring as ANSI escape codes.
#[cfg(feature = "gradients")]
#[allow(clippy::cast_precision_loss, clippy::as_conversions)]
pub fn gradient_string(text: &str, gradient: &Gradient) -> String {
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    if graphemes.is_empty() {
        return String::new();
    }

    let colors = gradient.generate(graphemes.len());
    let mut result = String::new();

    for (grapheme, color) in graphemes.into_iter().zip(colors) {
        result.push_str(&grapheme.theme_fg(color).to_string());
    }

    result
}
