# Theme System

Opaline's theme system is built around a **three-layer resolution pipeline** that transforms raw hex colors into fully composed styles.

## The Resolution Pipeline

```mermaid
graph TD
    TOML["TOML File"] --> Parse["ThemeFile (serde)"]
    Parse --> Resolve["Resolver"]
    Resolve --> Palette["Palette<br/>Raw hex → OpalineColor"]
    Resolve --> Tokens["Tokens<br/>Semantic names → colors"]
    Resolve --> Styles["Styles<br/>fg + bg + modifiers"]
    Resolve --> Gradients["Gradients<br/>Multi-stop interpolation"]
    Palette --> Theme["Theme"]
    Tokens --> Theme
    Styles --> Theme
    Gradients --> Theme

    style TOML fill:#e135ff,color:#fff
    style Theme fill:#80ffea,color:#121218
```

### Layer 1: Palette

Raw named colors. These are the building blocks: hex values with human-readable names.

```toml
[palette]
purple = "#e135ff"
cyan = "#80ffea"
coral = "#ff6ac1"
bg_dark = "#121218"
```

### Layer 2: Tokens

Semantic references that point to palette colors. This is where meaning lives:

```toml
[tokens]
"accent.primary" = "purple"      # resolves to #e135ff
"accent.secondary" = "cyan"      # resolves to #80ffea
"bg.base" = "bg_dark"            # resolves to #121218
```

A token can also point to another token or hold a hex value directly. The resolver follows chains and rejects cycles.

### Layer 3: Styles

Composed styles that combine a foreground color, background color, and text modifiers:

```toml
[styles]
keyword = { fg = "accent.primary", bold = true }
selected = { fg = "accent.secondary", bg = "bg.highlight" }
error_style = { fg = "error" }
```

Style colors usually name tokens, which name palette colors. Change the palette and everything downstream updates.

## Theme Structure

A theme file has a required `[meta]` section and up to four more:

```toml
[meta]
name = "My Theme"
author = "me"
variant = "dark"        # "dark" or "light"
version = "1.0"
description = "What it looks like"

[palette]
# Raw hex colors...

[tokens]
# Semantic token mappings...

[styles]
# Composed style definitions...

[gradients]
# Named gradient stop lists...
```

## Loading Themes

```rust no_run
use opaline::{OpalineError, Theme, load_by_name, load_from_file, load_from_str};

fn main() -> Result<(), OpalineError> {
    // Default (SilkCircuit Neon)
    let theme = Theme::default();

    // Another builtin, by id
    let theme = load_by_name("dracula").expect("builtin theme");

    // A file
    let theme = load_from_file("path/to/theme.toml")?;

    // A TOML string
    let theme = load_from_str("[meta]\nname = \"Tiny\"", None)?;

    Ok(())
}
```

Each call parses and resolves the whole theme, so load once and keep the `Theme`.

To remember the user's theme between runs, save `theme.id()`. Builtins and files have one (`dracula`, or `my-theme` for `my_theme.toml`); give a theme you build yourself one with `with_id()`.

## Strict Resolution

If a token names a palette color that doesn't exist, or a style names an unknown token, loading fails with an error that says which one:

```rust
use opaline::{OpalineError, load_from_str};

let broken = r#"
[meta]
name = "Broken"

[tokens]
"accent.primary" = "nonexistent"
"#;

let error = load_from_str(broken, None).unwrap_err();
assert!(matches!(error, OpalineError::UnresolvedToken { .. }));
assert_eq!(
    error.to_string(),
    "unresolved token 'accent.primary' references 'nonexistent'",
);
```

Circular references fail too, with the chain spelled out: `circular token reference 'a': a → b → a`.

Leaving a token out altogether is allowed. `theme.color()` returns neutral gray for it. See [Validation](./custom-themes#validation) for how to spot gaps.

## Variant Helpers

`variant` says whether a theme is dark or light. Every builtin sets it, and a file that doesn't counts as dark:

```rust
use opaline::{Theme, load_by_name};

assert!(Theme::default().is_dark());

let latte = load_by_name("catppuccin-latte").expect("builtin theme");
assert!(latte.is_light());
```

This is useful for adapting UI elements that need variant-aware rendering (like borders or shadows).
