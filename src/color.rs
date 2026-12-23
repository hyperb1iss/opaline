use std::fmt;
use std::str::FromStr;

/// Error returned when parsing a hex color string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ColorParseError {
    #[error("invalid hex color length {0} (expected 7, e.g. #rrggbb)")]
    InvalidLength(usize),

    #[error("invalid hex character in color: {0}")]
    InvalidHex(String),
}

/// An RGB color with 8-bit channels.
///
/// The fundamental color primitive in opaline. Constructed from hex strings
/// (`#rrggbb`), direct RGB values, or resolved from theme tokens.
///
/// A color can also stand for the terminal's own default, so a theme can leave
/// a transparent background alone. See
/// [`terminal_default()`](Self::terminal_default).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct OpalineColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    // Always written: formats without field names, such as bincode, count on it.
    #[serde(default)]
    terminal_default: bool,
}

impl OpalineColor {
    /// Neutral gray, used as a fallback when a token cannot be resolved.
    pub const FALLBACK: Self = Self::new(128, 128, 128);

    /// Pure black.
    pub const BLACK: Self = Self::new(0, 0, 0);

    /// Pure white.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// Create a color from RGB components.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self {
            r,
            g,
            b,
            terminal_default: false,
        }
    }

    /// The terminal's own foreground or background, whichever this color is
    /// used for. Theme files write it as `terminal(bg0)`.
    ///
    /// The ratatui, crossterm, `colored`, and owo-colors adapters leave the
    /// color to the terminal, which keeps a transparent or blurred window
    /// showing through. Everything that needs a real color uses `fallback`:
    /// color math, contrast, gradients, and the CSS, syntect, egui, and iced
    /// adapters.
    ///
    /// ```rust
    /// use opaline::{OpalineColor, Theme};
    ///
    /// // Let any theme's main background show the terminal through.
    /// let mut theme = Theme::default();
    /// let base = OpalineColor::terminal_default(theme.color("bg.base"));
    /// theme.register_token("bg.base", base);
    /// ```
    #[must_use]
    pub const fn terminal_default(fallback: Self) -> Self {
        Self {
            terminal_default: true,
            ..fallback
        }
    }

    /// Whether terminal adapters leave this color to the terminal.
    pub const fn is_terminal_default(self) -> bool {
        self.terminal_default
    }

    /// The plain RGB color, without the terminal default.
    #[must_use]
    pub const fn to_rgb(self) -> Self {
        Self::new(self.r, self.g, self.b)
    }

    /// Parse a hex color string like `#rrggbb`.
    pub fn from_hex(hex: &str) -> Result<Self, ColorParseError> {
        let hex = hex.trim();
        // The byte-index slices below are only valid on ASCII input; a
        // multibyte character would otherwise panic at a char boundary.
        if !hex.is_ascii() {
            return Err(ColorParseError::InvalidHex(hex.to_string()));
        }
        if hex.len() != 7 || !hex.starts_with('#') {
            return Err(ColorParseError::InvalidLength(hex.len()));
        }

        let r = u8::from_str_radix(&hex[1..3], 16)
            .map_err(|_| ColorParseError::InvalidHex(hex.to_string()))?;
        let g = u8::from_str_radix(&hex[3..5], 16)
            .map_err(|_| ColorParseError::InvalidHex(hex.to_string()))?;
        let b = u8::from_str_radix(&hex[5..7], 16)
            .map_err(|_| ColorParseError::InvalidHex(hex.to_string()))?;

        Ok(Self::new(r, g, b))
    }

    /// Format as a `#rrggbb` hex string.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Return as an `(r, g, b)` tuple.
    pub const fn to_rgb_tuple(self) -> (u8, u8, u8) {
        (self.r, self.g, self.b)
    }

    /// Linearly interpolate between `self` and `other` by factor `t` (clamped to `[0.0, 1.0]`).
    #[must_use]
    #[allow(
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        clippy::as_conversions
    )]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix =
            |a: u8, b: u8| -> u8 { f32::from(a).mul_add(1.0 - t, f32::from(b) * t).round() as u8 };
        Self::new(
            mix(self.r, other.r),
            mix(self.g, other.g),
            mix(self.b, other.b),
        )
    }

    /// Darken by mixing toward black. `amount` 0.0 = unchanged, 1.0 = pure black.
    #[must_use]
    pub fn darken(self, amount: f32) -> Self {
        self.lerp(Self::BLACK, amount)
    }

    /// Lighten by mixing toward white. `amount` 0.0 = unchanged, 1.0 = pure white.
    #[must_use]
    pub fn lighten(self, amount: f32) -> Self {
        self.lerp(Self::WHITE, amount)
    }

    /// Desaturate by mixing toward the luminance-equivalent gray.
    /// `amount` 0.0 = unchanged, 1.0 = fully desaturated.
    #[must_use]
    #[allow(
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        clippy::as_conversions
    )]
    pub fn desaturate(self, amount: f32) -> Self {
        let lum = f32::from(self.r)
            .mul_add(
                0.299,
                f32::from(self.g).mul_add(0.587, f32::from(self.b) * 0.114),
            )
            .round() as u8;
        self.lerp(Self::new(lum, lum, lum), amount)
    }

    /// Relative luminance as WCAG 2 defines it: 0.0 for black, 1.0 for white.
    pub fn luminance(self) -> f32 {
        let linear = |channel: u8| {
            let c = f32::from(channel) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        linear(self.r).mul_add(
            0.2126,
            linear(self.g).mul_add(0.7152, linear(self.b) * 0.0722),
        )
    }

    /// WCAG 2 contrast ratio between two colors, from 1.0 (identical) to 21.0
    /// (black on white). Body text wants 4.5 or more; large text wants 3.0.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Shift toward white or black just far enough to reach `min_ratio`
    /// against `background`. A color that already passes comes back unchanged,
    /// except that a terminal default becomes its fallback.
    ///
    /// Moves toward whichever extreme contrasts more with the background, and
    /// returns that extreme when even it falls short of `min_ratio`.
    ///
    /// ```rust
    /// use opaline::Theme;
    ///
    /// let theme = Theme::default();
    /// let bg = theme.color("bg.selection");
    /// let hint = theme.color("text.dim").ensure_contrast(bg, 4.5);
    /// assert!(hint.contrast_ratio(bg) >= 4.5);
    /// ```
    #[must_use]
    pub fn ensure_contrast(self, background: Self, min_ratio: f32) -> Self {
        if self.contrast_ratio(background) >= min_ratio {
            return self.to_rgb();
        }
        let target =
            if Self::WHITE.contrast_ratio(background) >= Self::BLACK.contrast_ratio(background) {
                Self::WHITE
            } else {
                Self::BLACK
            };

        // Eight halvings resolve to one 8-bit channel step.
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        for _ in 0..8 {
            let mid = f32::midpoint(low, high);
            if self.lerp(target, mid).contrast_ratio(background) >= min_ratio {
                high = mid;
            } else {
                low = mid;
            }
        }
        self.lerp(target, high)
    }
}

impl Default for OpalineColor {
    fn default() -> Self {
        Self::FALLBACK
    }
}

impl fmt::Display for OpalineColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl FromStr for OpalineColor {
    type Err = ColorParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex(s)
    }
}

// ── From conversions ────────────────────────────────────────────────────

impl From<(u8, u8, u8)> for OpalineColor {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self::new(r, g, b)
    }
}

impl From<OpalineColor> for (u8, u8, u8) {
    fn from(c: OpalineColor) -> Self {
        (c.r, c.g, c.b)
    }
}

impl From<[u8; 3]> for OpalineColor {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self::new(r, g, b)
    }
}

impl From<OpalineColor> for [u8; 3] {
    fn from(c: OpalineColor) -> Self {
        [c.r, c.g, c.b]
    }
}

/// Construct from packed `0xRRGGBB` (upper 8 bits ignored).
#[allow(clippy::cast_possible_truncation, clippy::as_conversions)]
impl From<u32> for OpalineColor {
    fn from(packed: u32) -> Self {
        Self::new(
            ((packed >> 16) & 0xFF) as u8,
            ((packed >> 8) & 0xFF) as u8,
            (packed & 0xFF) as u8,
        )
    }
}
