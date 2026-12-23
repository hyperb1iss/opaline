# ThemeBuilder

`ThemeBuilder` lets you construct themes programmatically without TOML files. This is useful for:

- Testing (build minimal themes for unit tests)
- Dynamic themes (generate themes at runtime)
- Embedded themes (themes defined in Rust code)

The builder takes finished colors. It does no name resolution and no validation, so a token you leave out reads as neutral gray, the same as in a loaded theme.

## Basic Usage

```rust
use opaline::{OpalineColor, OpalineStyle, Theme, ThemeVariant};

let purple = OpalineColor::new(225, 53, 255);
let cyan = OpalineColor::new(128, 255, 234);
let night = OpalineColor::new(18, 18, 24);

let theme = Theme::builder("My Theme")
    .author("me")
    .variant(ThemeVariant::Dark)
    .version("1.0")
    .description("A custom dark theme")
    // Semantic tokens
    .token("accent.primary", purple)
    .token("accent.secondary", cyan)
    .token("bg.base", night)
    // Composed styles
    .style("keyword", OpalineStyle::fg(purple).bold())
    .style("selected", OpalineStyle::fg(cyan).with_bg(night.lighten(0.1)))
    .build();

assert_eq!(theme.meta.name, "My Theme");
assert!(theme.is_dark());
assert_eq!(theme.color("accent.primary"), purple);
```

## With Gradients

```rust
use opaline::{Theme, OpalineColor, Gradient};

let theme = Theme::builder("Gradient Theme")
    .token("accent.primary", OpalineColor::new(225, 53, 255))
    .token("accent.secondary", OpalineColor::new(128, 255, 234))
    .gradient("primary", Gradient::new(vec![
        OpalineColor::new(225, 53, 255),
        OpalineColor::new(128, 255, 234),
    ]))
    .gradient("aurora", Gradient::new(vec![
        OpalineColor::new(225, 53, 255),
        OpalineColor::new(128, 255, 234),
        OpalineColor::new(80, 250, 123),
        OpalineColor::new(255, 106, 193),
    ]))
    .build();

assert!(theme.has_gradient("primary"));
assert!(theme.has_gradient("aurora"));
```

## Builder API

All builder methods return `Self` for chaining:

| Method                      | Description                                   |
| --------------------------- | --------------------------------------------- |
| `Theme::builder(name)`      | Start building with a theme name              |
| `.author(author)`           | Set the theme author                          |
| `.variant(variant)`         | Set dark/light variant                        |
| `.version(version)`         | Set theme version string                      |
| `.description(desc)`        | Set theme description                         |
| `.palette(name, color)`     | Add a named color, read back with `color()`   |
| `.token(name, color)`       | Add a semantic token                          |
| `.style(name, style)`       | Add a composed style                          |
| `.gradient(name, gradient)` | Add a gradient (requires `gradients` feature) |
| `.build()`                  | Consume the builder and produce a `Theme`     |

## Testing Pattern

A tiny theme with colors you picked makes render tests exact, and it won't shift when a builtin is retuned:

```rust
use opaline::{OpalineColor, OpalineStyle, Theme};

fn test_theme() -> Theme {
    let red = OpalineColor::new(255, 0, 0);
    Theme::builder("Test")
        .token("accent.primary", red)
        .style("keyword", OpalineStyle::fg(red).bold())
        .build()
}

let keyword = test_theme().style("keyword");
assert_eq!(keyword.fg, Some(OpalineColor::new(255, 0, 0)));
assert!(keyword.bold);
```
