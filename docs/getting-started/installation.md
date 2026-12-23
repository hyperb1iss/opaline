# Installation

## Add to Your Project

```bash
cargo add opaline
```

This enables the default features: `builtin-themes`, `gradients`, and `ratatui`.

## Feature Flags

Every adapter is a feature flag. Add the ones you need to the defaults, or turn the defaults off when you aren't drawing with Ratatui:

```bash
# Ratatui app with the theme picker widget
cargo add opaline --features widgets

# Command-line tool, no Ratatui types
cargo add opaline --no-default-features --features builtin-themes,gradients,cli

# egui app
cargo add opaline --no-default-features --features builtin-themes,egui
```

| Feature          | Default | Description                                         |
| ---------------- | ------- | --------------------------------------------------- |
| `builtin-themes` | yes     | 39 embedded TOML themes via `include_str!`          |
| `gradients`      | yes     | Multi-stop gradient support                         |
| `ratatui`        | yes     | `From` impls for `ratatui::style::{Color, Style}`   |
| `cli`            | no      | `colored` crate adapter for ANSI terminal output    |
| `crossterm`      | no      | Direct crossterm `Color`/`ContentStyle` adapter     |
| `owo-colors`     | no      | Zero-allocation terminal coloring via `owo-colors`  |
| `css`            | no      | CSS custom properties + classes generation          |
| `syntect`        | no      | Syntax highlighting theme generation                |
| `egui`           | no      | `Color32`/`Visuals` adapter for egui                |
| `iced`           | no      | `Color`/`Palette`/`Custom` adapter for iced         |
| `global-state`   | no      | Process-wide `current()`/`set_theme()` singleton    |
| `discovery`      | no      | Load user themes from the platform config directory |
| `widgets`        | no      | Theme selector widget with live preview             |

See [Feature Flags](../reference/features) for what each one pulls in and which APIs need two features together.

## Requirements

- **Rust 1.88+** (edition 2024). The `egui` feature follows egui itself and needs Rust 1.95+
- **Ratatui 0.30** for the `ratatui` feature. It converts into the `ratatui-core` 0.1 types that Ratatui 0.30 re-exports, so an app on 0.29 or older won't accept them

## Verify Installation

```rust
use opaline::Theme;

fn main() {
    let theme = Theme::default();
    println!("Loaded: {} ({})", theme.meta.name, theme.meta.variant);
}
```

This prints `Loaded: SilkCircuit Neon (Dark)`.
