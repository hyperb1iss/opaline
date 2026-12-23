# Tokens

Tokens are the **semantic layer** between raw palette colors and composed styles. They give meaning to colors: `accent.primary` means "the main accent color" regardless of whether it's purple, blue, or green.

## Token Namespaces

Opaline's core token contract defines 28 tokens in 6 groups:

### Text

| Token            | Purpose             |
| ---------------- | ------------------- |
| `text.primary`   | Main body text      |
| `text.secondary` | Less prominent text |
| `text.muted`     | De-emphasized text  |
| `text.dim`       | Very subtle text    |

### Background

| Token          | Purpose                                                    |
| -------------- | ---------------------------------------------------------- |
| `bg.base`      | Main canvas: the color an app paints the whole screen with |
| `bg.highlight` | The row under the cursor, or a hovered row                 |
| `bg.panel`     | Sidebars, secondary panes, status areas                    |
| `bg.code`      | Code block background                                      |
| `bg.elevated`  | Raised surfaces: popups, modals, dropdowns                 |
| `bg.active`    | Active or pressed element background                       |
| `bg.selection` | Selection background                                       |

`bg.base` always equals the source theme's editor background, so an app that paints with it sits flush in a terminal running the same theme.

The other surfaces are relative to it. `bg.panel` is one step away in whichever direction the source prefers: Rose Pine and Gruvbox raise panels toward the text, while Catppuccin, Tokyo Night, and SilkCircuit recess them. `bg.highlight` is the row under the cursor, and it stays distinct from the canvas, a panel, and a popup, so one color works in all three. The two Solarized themes are the exception, because Solarized only defines two background tones.

### Accent

| Token              | Purpose                                |
| ------------------ | -------------------------------------- |
| `accent.primary`   | Main accent (keywords, active states)  |
| `accent.secondary` | Secondary accent (functions, links)    |
| `accent.tertiary`  | Third accent (types, special elements) |
| `accent.deep`      | Deep/saturated accent for emphasis     |

### Status

| Token     | Purpose              |
| --------- | -------------------- |
| `success` | Success states       |
| `error`   | Error states         |
| `warning` | Warning states       |
| `info`    | Informational states |

### Border

| Token              | Purpose                |
| ------------------ | ---------------------- |
| `border.focused`   | Focused panel border   |
| `border.unfocused` | Unfocused panel border |

Keep `border.unfocused` for lines. Many themes make it barely lighter than the background so that inactive panels recede, which leaves text in that color close to invisible. Use `text.muted` or `text.dim` for quiet text.

### Code

| Token              | Purpose           |
| ------------------ | ----------------- |
| `code.keyword`     | Language keywords |
| `code.function`    | Function names    |
| `code.string`      | String literals   |
| `code.number`      | Numeric literals  |
| `code.comment`     | Comments          |
| `code.type`        | Type names        |
| `code.line_number` | Line numbers      |

## Accessing Tokens

```rust
let theme = opaline::Theme::default();

// Get a resolved color (falls back to neutral gray if missing)
let color = theme.color("accent.primary");

// Strict lookup: None if missing
let color = theme.try_color("accent.primary");

// Check existence
assert!(theme.has_token("accent.primary"));

// List all token names
let names = theme.token_names();
```

### Name Constants

Use the `names` module for autocomplete-friendly constants instead of raw strings:

```rust
use opaline::Theme;
use opaline::names::{gradients, styles, tokens};

let theme = Theme::default();
let accent = theme.color(tokens::ACCENT_PRIMARY);
let bg = theme.color(tokens::BG_BASE);
let kw = theme.style(styles::KEYWORD);
let has_aurora = theme.has_gradient(gradients::AURORA);
```

All 28 required tokens, 14 required styles, and 5 required gradients have corresponding constants.

## App-Specific Tokens

Git status colors, diff colors, mode indicators, file path/hash colors, and similar domain-specific semantics are intentionally **not** part of Opaline's core contract. Consumer apps should derive those from the generic token set with `register_default_token()` / `register_default_style()`. [App-Level Derivation](./derivation) shows how.

## Token Resolution

A token's value is usually a palette name:

```toml
[palette]
electric_purple = "#e135ff"

[tokens]
"accent.primary" = "electric_purple"  # → OpalineColor(225, 53, 255)
```

It can also be a hex value, or another token:

```toml
[tokens]
"accent.primary" = "electric_purple"
"code.keyword" = "accent.primary"     # → also resolves to #e135ff
```

The resolver detects circular references and reports them as errors.
