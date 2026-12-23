# Quick Start

From an empty directory to a Ratatui app that switches themes on a keypress. The [complete program](#the-complete-app) is at the end if you would rather start there.

```bash
cargo new themed-app && cd themed-app
cargo add opaline ratatui
```

## Load a Theme

Everything starts with a `Theme`:

```rust
use opaline::{Theme, load_by_name};

// The default theme, SilkCircuit Neon
let theme = Theme::default();

// Any other builtin, by id
let theme = load_by_name("catppuccin-mocha").expect("builtin theme");
```

Your own TOML files load with `load_from_file()`. See [Custom Themes](../guide/custom-themes).

## Access Colors and Styles

Ask for what a color means, not what it is:

```rust
use opaline::Theme;

let theme = Theme::default();

// A single color, by token name
let accent = theme.color("accent.primary");
let bg = theme.color("bg.base");

// A composed style: colors plus modifiers
let keyword = theme.style("keyword");
assert!(keyword.bold);
```

A name the theme doesn't define gives you neutral gray from `color()` and an empty style from `style()`. The [token](../reference/tokens) and style names above exist in every builtin.

## Render with Ratatui

Styles go straight into widgets, and `Theme` builds spans and lines for you:

```rust
use opaline::Theme;
use ratatui::style::{Color, Style};
use ratatui::widgets::Block;

let theme = Theme::default();

// Widget methods take a theme style as it is
let block = Block::bordered().border_style(theme.style("focused_border"));

// Styled text without building a Style first
let span = theme.span("keyword", "fn");
let line = theme.line("muted", "src/main.rs");

// Style::fg() and Style::bg() want a ratatui Color, so convert
let canvas = Style::default().bg(theme.color("bg.base").into());
let accent: Color = theme.color("accent.primary").into();
```

## Use Gradients

```rust
use opaline::{Theme, gradient_bar};

let theme = Theme::default();

// Text colored along a gradient
let title = theme.gradient_text("aurora", "Hello, Opaline!");

// A 40-column progress bar
if let Some(gradient) = theme.get_gradient("primary") {
    let bar = gradient_bar(40, '█', gradient);
}
```

## The Complete App

Paste this into `src/main.rs` and `cargo run`. Press `t` for the next theme and `q` to quit.

```rust no_run
use opaline::{ColorDepth, Theme, list_available_themes};
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::style::Style;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Paragraph};

fn main() -> std::io::Result<()> {
    // Fit terminals without 24-bit color
    opaline::set_color_depth(ColorDepth::detect());

    let themes = list_available_themes();
    let mut index = 0;
    let mut theme = themes[index].load().unwrap_or_default();

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, &theme))?;

            if let Event::Key(key) = event::read()?
                && key.is_press()
            {
                match key.code {
                    KeyCode::Char('t') => {
                        index = (index + 1) % themes.len();
                        theme = themes[index].load().unwrap_or_default();
                    }
                    KeyCode::Char('q') => return Ok(()),
                    _ => {}
                }
            }
        }
    })
}

fn render(frame: &mut Frame, theme: &Theme) {
    let block = Block::bordered()
        .title(theme.span("keyword", " themed-app "))
        .border_style(theme.style("focused_border"))
        .style(Style::default().bg(theme.color("bg.base").into()));

    let body = Text::from(vec![
        theme.gradient_text("primary", &theme.meta.name),
        Line::default(),
        theme.line("success_style", "Build finished"),
        theme.line("error_style", "2 tests failed"),
        theme.line("muted", "t: next theme   q: quit"),
    ]);

    frame.render_widget(Paragraph::new(body).block(block), frame.area());
}
```

## Next Steps

- [ThemeSelector Widget](../guide/theme-selector): Replace the `t` key with a searchable picker
- [Theme System](../guide/themes): Understand the resolution pipeline
- [ThemeBuilder](../guide/builder): Build a theme in Rust instead of TOML
- [Theme Gallery](../themes/): Browse all 39 builtin themes
