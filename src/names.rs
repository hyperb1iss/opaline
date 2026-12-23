//! String constants for the standard theme contract.
//!
//! Every builtin theme defines these tokens, styles, and gradients.
//! Use these instead of raw strings for autocomplete and typo prevention.
//!
//! ```rust
//! use opaline::{Theme, names::tokens, names::styles};
//!
//! let theme = Theme::default();
//! let accent = theme.color(tokens::ACCENT_PRIMARY);
//! let kw = theme.style(styles::KEYWORD);
//! ```
//!
//! Each module also has an `ALL` list, for checking a hand-written theme
//! against the contract:
//!
//! ```rust
//! use opaline::{Theme, names::tokens};
//!
//! let theme = Theme::builder("Sketch").build();
//! assert_eq!(theme.missing_tokens(tokens::ALL).len(), 28);
//! ```

/// Defines the name constants and the `ALL` list from one source.
macro_rules! contract {
    ($($name:ident = $value:literal,)+) => {
        $(pub const $name: &str = $value;)+

        /// Every name in this module, in declaration order.
        pub const ALL: &[&str] = &[$($name),+];
    };
}

/// Semantic color token names (28 required).
///
/// `BG_BASE` is the canvas an app paints first and always matches the source
/// theme's editor background. `BG_PANEL` is for sidebars and secondary panes,
/// `BG_ELEVATED` for popups, and `BG_HIGHLIGHT` for the row under the cursor
/// on any of them. `BG_ACTIVE` and `BG_SELECTION` mark pressed rows and
/// selected text.
pub mod tokens {
    contract! {
        TEXT_PRIMARY = "text.primary",
        TEXT_SECONDARY = "text.secondary",
        TEXT_MUTED = "text.muted",
        TEXT_DIM = "text.dim",

        BG_BASE = "bg.base",
        BG_PANEL = "bg.panel",
        BG_CODE = "bg.code",
        BG_HIGHLIGHT = "bg.highlight",
        BG_ELEVATED = "bg.elevated",
        BG_ACTIVE = "bg.active",
        BG_SELECTION = "bg.selection",

        ACCENT_PRIMARY = "accent.primary",
        ACCENT_SECONDARY = "accent.secondary",
        ACCENT_TERTIARY = "accent.tertiary",
        ACCENT_DEEP = "accent.deep",

        SUCCESS = "success",
        ERROR = "error",
        WARNING = "warning",
        INFO = "info",

        BORDER_FOCUSED = "border.focused",
        BORDER_UNFOCUSED = "border.unfocused",
        CODE_KEYWORD = "code.keyword",
        CODE_FUNCTION = "code.function",
        CODE_STRING = "code.string",
        CODE_NUMBER = "code.number",
        CODE_COMMENT = "code.comment",
        CODE_TYPE = "code.type",
        CODE_LINE_NUMBER = "code.line_number",
    }
}

/// Named style constants (14 required).
pub mod styles {
    contract! {
        KEYWORD = "keyword",
        LINE_NUMBER = "line_number",
        CURSOR_LINE = "cursor_line",
        SELECTED = "selected",
        ACTIVE_SELECTED = "active_selected",
        FOCUSED_BORDER = "focused_border",
        UNFOCUSED_BORDER = "unfocused_border",
        SUCCESS_STYLE = "success_style",
        ERROR_STYLE = "error_style",
        WARNING_STYLE = "warning_style",
        INFO_STYLE = "info_style",
        DIMMED = "dimmed",
        MUTED = "muted",
        INLINE_CODE = "inline_code",
    }
}

/// Named gradient constants (5 required).
pub mod gradients {
    contract! {
        PRIMARY = "primary",
        WARM = "warm",
        SUCCESS_GRADIENT = "success_gradient",
        ERROR_GRADIENT = "error_gradient",
        AURORA = "aurora",
    }
}
