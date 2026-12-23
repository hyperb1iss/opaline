# Color Manipulation

`OpalineColor` provides methods for deriving new colors from existing ones: darkening, lightening, desaturating, and fixing contrast. These are especially useful for [app-level token derivation](./derivation.md), where you compute UI-specific colors from a theme's palette.

## Methods

The mixing methods take an `amount` clamped to `[0.0, 1.0]` and return a new `OpalineColor`. A color left [to the terminal](./terminal-colors.md) is mixed from its fallback.

### `darken(amount)`

Mix toward black. `0.0` = unchanged, `1.0` = pure black.

```rust
use opaline::Theme;

let primary = Theme::default().color("accent.primary");
let muted = primary.darken(0.3);  // 30% toward black
let shadow = primary.darken(0.7); // deep shadow
```

### `lighten(amount)`

Mix toward white. `0.0` = unchanged, `1.0` = pure white.

```rust
use opaline::Theme;

let primary = Theme::default().color("accent.primary");
let highlight = primary.lighten(0.2); // subtle highlight
let washed = primary.lighten(0.8);    // nearly white
```

### `desaturate(amount)`

Mix toward the luminance-equivalent gray (BT.601 weights: R×0.299 + G×0.587 + B×0.114). `0.0` = unchanged, `1.0` = fully gray.

```rust
use opaline::Theme;

let primary = Theme::default().color("accent.primary");
let muted = primary.desaturate(0.5); // half-saturation
let gray = primary.desaturate(1.0);  // luminance gray
assert_eq!((gray.r, gray.g), (gray.g, gray.b));
```

### `lerp(other, t)`

Mix toward any other color. The three methods above are `lerp()` with a fixed target: black, white, or gray.

```rust
use opaline::{OpalineColor, Theme};

let theme = Theme::default();

// A faint accent tint over the background, right for dark and light themes alike
let tint = theme.color("bg.base").lerp(theme.color("accent.primary"), 0.1);

assert_eq!(
    OpalineColor::BLACK.lerp(OpalineColor::WHITE, 0.5),
    OpalineColor::new(128, 128, 128),
);
```

`OpalineColor::BLACK` and `OpalineColor::WHITE` are constants, along with `OpalineColor::FALLBACK`, the neutral gray that missing tokens resolve to.

## Contrast

Themes choose their own contrast, and some choose very little: Tokyo Night's `text.dim` is 1.7:1 against its canvas. That suits line numbers and not a help line someone has to read.

### `contrast_ratio(other)`

The WCAG 2 contrast ratio, from `1.0` (identical) to `21.0` (black on white). Aim for `4.5` for body text and `3.0` for large text and icons.

### `ensure_contrast(background, min_ratio)`

Shift a color toward white or black just far enough to pass, or return it unchanged if it already does. The hue survives as far as the ratio allows.

```rust
let theme = opaline::load_by_name("tokyo-night").expect("builtin theme");
let bg = theme.color("bg.base");
let dim = theme.color("text.dim");
assert!(dim.contrast_ratio(bg) < 2.0);

let help = dim.ensure_contrast(bg, 4.5);
assert!(help.contrast_ratio(bg) >= 4.5);
```

It also answers "what goes on top of this accent?" for badges and buttons:

```rust
let theme = opaline::Theme::default();
let fill = theme.color("accent.secondary");
let label = theme.color("text.primary").ensure_contrast(fill, 4.5);
assert!(label.contrast_ratio(fill) >= 4.5);
```

## Chaining

Every method returns a new color, so they chain:

```rust
use opaline::Theme;

let subtle = Theme::default()
    .color("accent.primary")
    .desaturate(0.3)
    .darken(0.1);
```

## Use with Token Derivation

Color math is how an app computes its own tokens from whatever theme is loaded:

```rust
use opaline::Theme;

let mut theme = Theme::default();
let bg = theme.color("bg.base");
let accent = theme.color("accent.primary");

theme.register_default_token("row.hover", bg.lerp(accent, 0.08));
theme.register_default_token("row.selected", bg.lerp(accent, 0.16));
theme.register_default_token("badge.idle", accent.desaturate(0.6));
```

See [App-Level Derivation](./derivation.md) for the full pattern.
