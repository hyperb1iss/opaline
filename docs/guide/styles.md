# Styles & Modifiers

Styles combine a foreground color, background color, and text modifiers into a single composable unit.

## OpalineStyle

The core style type:

```rust
use opaline::{OpalineColor, OpalineStyle};

// Foreground only
let style = OpalineStyle::fg(OpalineColor::new(225, 53, 255));

// With modifiers
let bold_keyword = OpalineStyle::fg(OpalineColor::new(225, 53, 255)).bold();

// Full builder
let fancy = OpalineStyle::new()
    .with_fg(OpalineColor::new(225, 53, 255))
    .with_bg(OpalineColor::new(18, 18, 24))
    .bold()
    .italic();
```

## Modifiers

Opaline supports all 9 terminal text modifiers:

| Modifier        | Method           | TOML Key             |
| --------------- | ---------------- | -------------------- |
| **Bold**        | `.bold()`        | `bold = true`        |
| **Italic**      | `.italic()`      | `italic = true`      |
| **Underline**   | `.underline()`   | `underline = true`   |
| **Dim**         | `.dim()`         | `dim = true`         |
| **Crossed Out** | `.crossed_out()` | `crossed_out = true` |
| **Reversed**    | `.reversed()`    | `reversed = true`    |
| **Hidden**      | `.hidden()`      | `hidden = true`      |
| **Rapid Blink** | `.rapid_blink()` | `rapid_blink = true` |
| **Slow Blink**  | `.slow_blink()`  | `slow_blink = true`  |

## Defining Styles in TOML

`fg` and `bg` take a token name, a palette name, or a hex value:

```toml
[styles]
keyword = { fg = "accent.primary", bold = true }
selected = { fg = "accent.secondary", bg = "bg.highlight" }
error_style = { fg = "error", bold = true, underline = true }
dimmed = { fg = "text.dim" }
inline_code = { fg = "success", bg = "bg.code" }
```

## Required Styles

Every builtin theme must define these 14 styles:

| Style              | Purpose                |
| ------------------ | ---------------------- |
| `keyword`          | Language keywords      |
| `line_number`      | Code line numbers      |
| `cursor_line`      | Line under the cursor  |
| `selected`         | Selected item          |
| `active_selected`  | Active + selected item |
| `focused_border`   | Focused panel border   |
| `unfocused_border` | Unfocused panel border |
| `success_style`    | Success state          |
| `error_style`      | Error state            |
| `warning_style`    | Warning state          |
| `info_style`       | Info state             |
| `dimmed`           | Dimmed/subtle text     |
| `muted`            | Muted text             |
| `inline_code`      | Inline code snippets   |

Domain-specific styles such as git status colors, diff styles, timestamps, authors, and mode indicators should be derived by consuming apps rather than required by Opaline core.

## Accessing Styles

```rust
let theme = opaline::Theme::default();

// Get a style (returns Default if missing)
let kw = theme.style("keyword");
assert!(kw.bold);

// Strict lookup
if let Some(style) = theme.try_style("keyword") {
    println!("{:?}", style.fg);
}

// Check existence
assert!(theme.has_style("keyword"));

// List all style names
let names = theme.style_names();
```

## Merging Styles

`merge()` lays one style over another. A color set on the overlay replaces the base color, and modifiers add up, so an overlay can turn bold on but never off:

```rust
use opaline::{OpalineColor, OpalineStyle};

let base = OpalineStyle::fg(OpalineColor::WHITE).bold();
let overlay = OpalineStyle::bg(OpalineColor::BLACK).italic();
let merged = base.merge(&overlay);

assert_eq!(merged.fg, Some(OpalineColor::WHITE)); // from base
assert_eq!(merged.bg, Some(OpalineColor::BLACK)); // from overlay
assert!(merged.bold && merged.italic);            // from both
```
