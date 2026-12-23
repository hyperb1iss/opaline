# App-Level Derivation

Most apps need tokens beyond what a generic theme provides: sidebar backgrounds, tab states, diff colors. Rather than requiring every theme author to define these, Opaline lets you **derive** them from the tokens every theme has.

## The Pattern

Write one function that adds your tokens to a theme, and pass it to every call that loads one:

```rust
use opaline::{OpalineError, OpalineStyle, Theme, current, load_theme_by_name_with};

fn derive_tokens(theme: &mut Theme) {
    let bg = theme.color("bg.base");
    let accent = theme.color("accent.primary");

    theme.register_default_token("sidebar.bg", bg.lerp(accent, 0.05));
    theme.register_default_token("sidebar.hover", bg.lerp(accent, 0.12));
    theme.register_default_token("tab.active", accent);

    theme.register_default_style("sidebar_item", OpalineStyle::fg(accent).bold());
}

fn main() -> Result<(), OpalineError> {
    load_theme_by_name_with("catppuccin-mocha", derive_tokens)?;

    let hover = current().color("sidebar.hover");
    Ok(())
}
```

The theme becomes the active global theme once your function has run, and `sidebar.bg` reads like any other token.

Mixing from `bg.base` with `lerp()` holds up in dark and light themes. A fixed `accent.darken(0.8)` looks right on a dark theme and leaves a near-black sidebar in a light one.

## Default or Forced

| Method                                                 | When the theme already has the name |
| ------------------------------------------------------ | ----------------------------------- |
| `register_default_token()`, `register_default_style()` | Keeps the theme's value             |
| `register_token()`, `register_style()`                 | Overwrites it                       |

```rust
use opaline::{OpalineColor, Theme};

let mut theme = Theme::default();
let accent = theme.color("accent.primary");

// Already defined by the theme, so nothing changes
theme.register_default_token("accent.primary", OpalineColor::WHITE);
assert_eq!(theme.color("accent.primary"), accent);

// Forced
theme.register_token("accent.primary", OpalineColor::WHITE);
assert_eq!(theme.color("accent.primary"), OpalineColor::WHITE);
```

Prefer the default methods. They let a theme author who knows about your app set `sidebar.bg` in TOML and have it stick. Palette names count as defined too, so give your tokens a dotted prefix like `sidebar.` that a palette color won't collide with.

## Loading Functions

| Function                                           | Looks in                                             | Features                                      |
| -------------------------------------------------- | ---------------------------------------------------- | --------------------------------------------- |
| `load_theme_by_name_with(id, derive)`              | Shared theme directory (with `discovery`), builtins  | `global-state`, `builtin-themes`              |
| `load_theme_by_name_for_app_with(id, app, derive)` | Your app's directory, the shared directory, builtins | `global-state`, `builtin-themes`, `discovery` |

Both return `OpalineError::ThemeNotFound` when no theme has that id. [Theme Discovery](./custom-themes#theme-discovery) lists the directories.

Without global state, call your function on a `Theme` you own:

```rust
use opaline::{Theme, load_by_name};

fn derive_tokens(theme: &mut Theme) {
    let bg = theme.color("bg.base");
    theme.register_default_token("status.bg", bg.lerp(theme.color("text.primary"), 0.05));
}

let mut theme = load_by_name("nord").expect("builtin theme");
derive_tokens(&mut theme);
assert!(theme.has_token("status.bg"));
```

## With the ThemeSelector Widget

The [ThemeSelector widget](./theme-selector.md) takes the same function, so live previews include your tokens:

```rust
use opaline::{Theme, ThemeSelectorState};

fn derive_tokens(theme: &mut Theme) {
    let bg = theme.color("bg.base");
    theme.register_default_token("status.bg", bg.lerp(theme.color("text.primary"), 0.05));
}

let state = ThemeSelectorState::with_current_selected().with_derive(derive_tokens);
```
