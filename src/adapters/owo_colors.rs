//! owo-colors adapter — zero-allocation terminal coloring.
//!
//! Provides conversion from [`OpalineStyle`] to [`owo_colors::Style`] and
//! an extension trait for applying theme colors to any displayable type.
//!
//! ```rust,ignore
//! use opaline::adapters::owo_colors::OwoThemeExt;
//!
//! let theme = Theme::default();
//! println!("{}", "hello".style(theme.owo_style("keyword")));
//! ```

use owo_colors::{AnsiColors, DynColors, Style};

use crate::color::OpalineColor;
use crate::style::OpalineStyle;
use crate::terminal::{TerminalColor, color_depth};
use crate::theme::Theme;
#[cfg(feature = "gradients")]
use unicode_segmentation::UnicodeSegmentation;

// ═══════════════════════════════════════════════════════════════════════════════
// Style conversion
// ═══════════════════════════════════════════════════════════════════════════════

impl From<OpalineStyle> for Style {
    fn from(s: OpalineStyle) -> Self {
        build_owo_style(&s)
    }
}

impl From<&OpalineStyle> for Style {
    fn from(s: &OpalineStyle) -> Self {
        build_owo_style(s)
    }
}

const ANSI: [AnsiColors; 16] = [
    AnsiColors::Black,
    AnsiColors::Red,
    AnsiColors::Green,
    AnsiColors::Yellow,
    AnsiColors::Blue,
    AnsiColors::Magenta,
    AnsiColors::Cyan,
    AnsiColors::White,
    AnsiColors::BrightBlack,
    AnsiColors::BrightRed,
    AnsiColors::BrightGreen,
    AnsiColors::BrightYellow,
    AnsiColors::BrightBlue,
    AnsiColors::BrightMagenta,
    AnsiColors::BrightCyan,
    AnsiColors::BrightWhite,
];

/// The owo-colors equivalent, or `None` to leave the terminal's default alone.
fn ansi(c: OpalineColor) -> Option<DynColors> {
    match c.at_depth(color_depth()) {
        TerminalColor::Default => None,
        TerminalColor::Ansi(n) => Some(DynColors::Ansi(ANSI[usize::from(n % 16)])),
        TerminalColor::Indexed(n) => Some(DynColors::Xterm(n.into())),
        TerminalColor::Rgb(r, g, b) => Some(DynColors::Rgb(r, g, b)),
    }
}

fn with_fg(style: Style, c: OpalineColor) -> Style {
    ansi(c).map_or(style, |color| style.color(color))
}

fn with_bg(style: Style, c: OpalineColor) -> Style {
    ansi(c).map_or(style, |color| style.on_color(color))
}

fn build_owo_style(s: &OpalineStyle) -> Style {
    let mut style = Style::new();

    if let Some(fg) = s.fg {
        style = with_fg(style, fg);
    }
    if let Some(bg) = s.bg {
        style = with_bg(style, bg);
    }
    if s.bold {
        style = style.bold();
    }
    if s.dim {
        style = style.dimmed();
    }
    if s.italic {
        style = style.italic();
    }
    if s.underline {
        style = style.underline();
    }
    if s.slow_blink {
        style = style.blink();
    }
    if s.rapid_blink {
        style = style.blink_fast();
    }
    if s.reversed {
        style = style.reversed();
    }
    if s.hidden {
        style = style.hidden();
    }
    if s.crossed_out {
        style = style.strikethrough();
    }

    style
}

// ═══════════════════════════════════════════════════════════════════════════════
// Theme extension
// ═══════════════════════════════════════════════════════════════════════════════

/// Extension trait for themed owo-colors output on [`Theme`].
pub trait OwoThemeExt {
    /// Build an [`owo_colors::Style`] from a named theme style.
    fn owo_style(&self, style_name: &str) -> Style;

    /// Build an [`owo_colors::Style`] with a token color as foreground.
    fn owo_fg(&self, token: &str) -> Style;

    /// Build an [`owo_colors::Style`] with a token color as background.
    fn owo_bg(&self, token: &str) -> Style;
}

impl OwoThemeExt for Theme {
    fn owo_style(&self, style_name: &str) -> Style {
        Style::from(self.style(style_name))
    }

    fn owo_fg(&self, token: &str) -> Style {
        with_fg(Style::new(), self.color(token))
    }

    fn owo_bg(&self, token: &str) -> Style {
        with_bg(Style::new(), self.color(token))
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Gradient helpers
// ═══════════════════════════════════════════════════════════════════════════════

/// Render a string with per-character gradient coloring as an ANSI string.
///
/// Uses owo-colors for zero-allocation formatting of each character.
#[cfg(feature = "gradients")]
pub fn gradient_string(text: &str, gradient: &crate::gradient::Gradient) -> String {
    use owo_colors::OwoColorize as _;
    use std::fmt::Write as _;

    let graphemes: Vec<&str> = text.graphemes(true).collect();
    if graphemes.is_empty() {
        return String::new();
    }

    let colors = gradient.generate(graphemes.len());
    let mut result = String::with_capacity(text.len() * 20);

    for (grapheme, color) in graphemes.into_iter().zip(colors) {
        let _ = write!(result, "{}", grapheme.style(with_fg(Style::new(), color)));
    }

    result
}
