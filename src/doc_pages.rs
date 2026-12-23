//! Compiles every Rust snippet in the README and the docs site as a doctest.
//!
//! Only built by `cargo test --doc`. A snippet that needs a crate we do not
//! depend on opts out with a `rust ignore` fence.
#![cfg(all(
    feature = "builtin-themes",
    feature = "gradients",
    feature = "ratatui",
    feature = "cli",
    feature = "crossterm",
    feature = "owo-colors",
    feature = "css",
    feature = "syntect",
    feature = "egui",
    feature = "iced",
    feature = "global-state",
    feature = "discovery",
    feature = "widgets",
))]

macro_rules! pages {
    ($($name:ident => $path:literal),* $(,)?) => {
        $(#[doc = include_str!(concat!("../", $path))] struct $name;)*
    };
}

pages! {
    Readme => "README.md",
    Introduction => "docs/getting-started/index.md",
    Installation => "docs/getting-started/installation.md",
    QuickStart => "docs/getting-started/quick-start.md",
    Builder => "docs/guide/builder.md",
    Cli => "docs/guide/cli.md",
    ColorManipulation => "docs/guide/color-manipulation.md",
    Crossterm => "docs/guide/crossterm.md",
    Css => "docs/guide/css.md",
    CustomThemes => "docs/guide/custom-themes.md",
    Derivation => "docs/guide/derivation.md",
    Egui => "docs/guide/egui.md",
    Gradients => "docs/guide/gradients.md",
    Iced => "docs/guide/iced.md",
    OwoColors => "docs/guide/owo-colors.md",
    Ratatui => "docs/guide/ratatui.md",
    Styles => "docs/guide/styles.md",
    Syntect => "docs/guide/syntect.md",
    TerminalColors => "docs/guide/terminal-colors.md",
    ThemeSelectorPage => "docs/guide/theme-selector.md",
    Themes => "docs/guide/themes.md",
    Tokens => "docs/guide/tokens.md",
    ApiReference => "docs/reference/api.md",
    ErrorReference => "docs/reference/errors.md",
    FeatureReference => "docs/reference/features.md",
    TokenReference => "docs/reference/tokens.md",
    ThemeGallery => "docs/themes/index.md",
    CommunityThemes => "docs/themes/community.md",
    SilkCircuitThemes => "docs/themes/silkcircuit.md",
}
