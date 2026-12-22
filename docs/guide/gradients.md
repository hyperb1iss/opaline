# Gradients

A gradient blends between any number of color stops. Use one for progress bars, headers, or anything that should shift color along its length.

::: tip
The `gradients` feature is on by default. Without it, a theme's `[gradients]` section is ignored.
:::

## Defining Gradients

In TOML, a gradient is a list of stops. Each stop is a palette name, a token name, or a hex value:

```toml
[palette]
purple = "#e135ff"
cyan = "#80ffea"
coral = "#ff6ac1"
green = "#50fa7b"

[gradients]
primary = ["purple", "cyan"]
warm = ["coral", "purple"]
aurora = ["purple", "cyan", "green", "coral", "#f1fa8c"]
```

## Sampling

`theme.gradient(name, t)` samples a color at position `t`, from 0.0 to 1.0:

```rust
let theme = opaline::Theme::default();

// Endpoints
let start = theme.gradient("primary", 0.0); // first stop color
let end = theme.gradient("primary", 1.0);   // last stop color

// Midpoint (interpolated)
let mid = theme.gradient("primary", 0.5);
```

Values outside that range are clamped, and an unknown gradient name returns neutral gray.

## Generating Color Sequences

Use `generate(n)` to produce evenly-spaced colors:

```rust
use opaline::{Gradient, OpalineColor};

let gradient = Gradient::new(vec![
    OpalineColor::new(225, 53, 255),
    OpalineColor::new(128, 255, 234),
]);

let colors = gradient.generate(10);
assert_eq!(colors.len(), 10);
assert_eq!(colors[0], OpalineColor::new(225, 53, 255));
```

## Required Gradients

Every builtin theme defines these 5 gradients:

| Gradient           | Purpose                                                                |
| ------------------ | ---------------------------------------------------------------------- |
| `primary`          | Main accent gradient, usually `accent.primary` into `accent.secondary` |
| `warm`             | Warm tones gradient                                                    |
| `success_gradient` | Success state gradient                                                 |
| `error_gradient`   | Error state gradient                                                   |
| `aurora`           | Decorative gradient with four or more stops                            |

## Ratatui Integration

### High-Level: Theme Methods

The simplest way to render gradient text, no extra imports needed:

```rust
let theme = opaline::Theme::default();

// Per-character gradient coloring → Line
let line = theme.gradient_text("aurora", "Hello, Opaline!");
```

### Low-Level: Free Functions

The free functions take a `&Gradient`, so they also work with gradients you build yourself:

```rust
use opaline::{Theme, gradient_spans, gradient_text_line, gradient_bar};

let theme = Theme::default();
let gradient = theme.get_gradient("primary").unwrap();

// Vec<Span>: each character colored along the gradient
let spans = gradient_spans("Status: Online", gradient);

// Line: gradient-colored text
let line = gradient_text_line("Loading...", gradient);

// Line: repeated block characters for progress bars
let bar = gradient_bar(40, '█', gradient);
```

## Building Gradients Programmatically

```rust
use opaline::{Gradient, OpalineColor};

// From a Vec of colors
let gradient = Gradient::new(vec![
    OpalineColor::new(225, 53, 255),
    OpalineColor::new(128, 255, 234),
    OpalineColor::new(80, 250, 123),
]);

// new() panics on an empty list; try_new() returns an error
assert!(Gradient::try_new(vec![]).is_err());
```

## Direct Gradient Access

```rust
let theme = opaline::Theme::default();

// Get the Gradient object for manual use
if let Some(grad) = theme.get_gradient("primary") {
    let colors = grad.generate(20);
    let stops = grad.stops();
    let len = grad.len();
}

// Check existence
assert!(theme.has_gradient("primary"));

// List all gradient names
let names = theme.gradient_names();
```
