# Feature Flags

Every adapter and optional API sits behind a Cargo feature, so you only compile what you use.

## Default Features

These are enabled by default with `opaline = "0.4"`:

| Feature          | Description                                                                    | Dependencies                |
| ---------------- | ------------------------------------------------------------------------------ | --------------------------- |
| `builtin-themes` | 39 embedded TOML themes via `include_str!`                                     | None                        |
| `gradients`      | Multi-stop gradient support (`Gradient` type)                                  | `unicode-segmentation 1.12` |
| `ratatui`        | `From` impls, inherent `span()`/`line()`/`text()`/`gradient_text()` on `Theme` | `ratatui-core 0.1`          |

## Optional Features

These must be explicitly enabled:

| Feature        | Description                                                                        | Dependencies                                                                                                    |
| -------------- | ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `cli`          | `colored` crate adapter: `ThemeCliExt`, `ColoredExt`, `gradient_string`            | `colored 3`                                                                                                     |
| `crossterm`    | Direct crossterm adapter: `Color`, `ContentStyle`, gradient helpers                | `crossterm 0.29`                                                                                                |
| `owo-colors`   | Zero-allocation terminal coloring: `Style` conversion, `OwoThemeExt`               | `owo-colors 4`                                                                                                  |
| `css`          | CSS custom properties + classes generation from tokens/styles/gradients            | None                                                                                                            |
| `syntect`      | Syntax highlighting theme generation: `Color`, `StyleModifier`, `Theme`            | `syntect 5`                                                                                                     |
| `egui`         | Immediate-mode GUI adapter: `Color32`, `Visuals` from theme tokens                 | `egui 0.38`                                                                                                     |
| `iced`         | iced GUI adapter: `Color`, `Palette`, `Custom` theme from theme tokens             | `iced_core 0.14`                                                                                                |
| `global-state` | Process-wide theme singleton: `current()`, `set_theme()`                           | `parking_lot 0.12`                                                                                              |
| `discovery`    | User themes from the platform config directory: `app_theme_dirs()`, `theme_dirs()` | `dirs 7`                                                                                                        |
| `widgets`      | Theme selector widget with live preview                                            | `ratatui 0.30`, `crossterm 0.29`, `unicode-width 0.2` (enables `ratatui`, `global-state`, and `builtin-themes`) |

## Configuration Examples

Pick the line that matches your app:

```toml
[dependencies]
# Ratatui app: the defaults
opaline = "0.4"

# Ratatui app with the theme picker, listing the user's own themes too
opaline = { version = "0.4", features = ["widgets", "discovery"] }

# Command-line tool, no Ratatui types
opaline = { version = "0.4", default-features = false, features = ["builtin-themes", "gradients", "cli"] }

# GUI app
opaline = { version = "0.4", default-features = false, features = ["builtin-themes", "egui"] }

# CSS for a web frontend
opaline = { version = "0.4", default-features = false, features = ["builtin-themes", "gradients", "css"] }

# Core only: bring your own TOML
opaline = { version = "0.4", default-features = false }
```

Adding features without `default-features = false` keeps the Ratatui types in your build.

## Feature Interactions

Some features gate additional API when combined:

| Combination                                     | Unlocks                                                                                                  |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `ratatui` + `gradients`                         | `theme.gradient_text()`, `gradient_spans()`, `gradient_line()`, `gradient_bar()`, `gradient_text_line()` |
| `cli` + `gradients`                             | `gradient_string()` (colored crate), `theme.cli_gradient()`                                              |
| `crossterm` + `gradients`                       | `gradient_styled()`, `gradient_bar()`                                                                    |
| `owo-colors` + `gradients`                      | `gradient_string()` (owo-colors)                                                                         |
| `css` + `gradients`                             | Gradient CSS custom properties as `linear-gradient()`                                                    |
| `global-state` + `builtin-themes`               | `load_theme_by_name()`, `load_theme_by_name_with()`                                                      |
| `builtin-themes` + `discovery`                  | `list_available_themes_for_app()`, `list_available_themes_in_dirs()`                                     |
| `global-state` + `builtin-themes` + `discovery` | `load_theme_by_name_for_app()`, `load_theme_by_name_for_app_with()`, `load_theme_by_name_in_dirs()`      |
| `widgets` + `discovery`                         | The theme picker lists themes from the shared user directory                                             |

## Without Default Features

With `default-features = false`, you get:

- `OpalineColor`, `OpalineStyle`, `OpalineError`
- `Theme`, `ThemeBuilder`
- `load_from_str(toml, None)`, `load_from_file(path)`
- Schema types (`ThemeFile`, `ThemeMeta`, `StyleDef`)
- Resolver pipeline

What changes:

- `Theme::default()` is an empty theme named "Fallback": every color is neutral gray, every style is empty
- A theme's `[gradients]` section is ignored, and its stops aren't checked
- No Ratatui conversions or `Theme` text methods
