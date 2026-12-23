# CLI Adapter

The `cli` feature enables integration with the [`colored`](https://crates.io/crates/colored) crate for non-TUI terminal output: scripts, formatters, log output, and CLI tools.

```toml
[dependencies]
opaline = { version = "0.5", features = ["cli"] }
```

## ThemeCliExt

```rust
use opaline::{Theme, ThemeCliExt};

let theme = Theme::default();

// Get an RGB tuple for manual coloring
let rgb = theme.cli_rgb("accent.primary");
println!("{rgb:?}");

// Apply a token color to a string
let colored_text = theme.cli_colored("accent.primary", "important text");
println!("{colored_text}");
```

## ColoredExt

Apply Opaline colors and styles to any string:

```rust
use opaline::{ColoredExt, Theme};

let theme = Theme::default();
let accent = theme.color("accent.primary");

println!("{}", "foreground".theme_fg(accent));
println!("{}", "background".theme_bg(accent));
println!("{}", "colors and modifiers".theme_style(&theme.style("keyword")));
```

## Gradient Strings

With `cli` + `gradients`:

```rust
use opaline::{Theme, ThemeCliExt};

let theme = Theme::default();
let rainbow = theme.cli_gradient("aurora", "Gradient text in the terminal!");
println!("{rainbow}");
```

## When to Use CLI vs Ratatui

| Use Case                        | Adapter   |
| ------------------------------- | --------- |
| Full TUI app (alternate screen) | `ratatui` |
| CLI tool output                 | `cli`     |
| Log formatting                  | `cli`     |
| Simple scripts                  | `cli`     |
| Interactive terminal UI         | `ratatui` |
