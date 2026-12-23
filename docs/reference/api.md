# API Reference

A tour of the public API by example. Every snippet here compiles in CI. For full signatures and trait impls, see [docs.rs/opaline](https://docs.rs/opaline).

## Core Types

### `OpalineColor`

An RGB color with public `r`, `g`, and `b` fields.

```rust
use opaline::{ColorParseError, OpalineColor};

fn main() -> Result<(), ColorParseError> {
    // Construction
    let purple = OpalineColor::new(225, 53, 255);
    assert_eq!(purple, OpalineColor::from_hex("#e135ff")?);
    assert_eq!(purple, "#e135ff".parse()?);
    assert_eq!(purple, OpalineColor::from((225, 53, 255)));
    assert_eq!(purple, OpalineColor::from([225, 53, 255]));
    assert_eq!(purple, OpalineColor::from(0xe1_35ff));

    // Output
    assert_eq!(purple.to_hex(), "#e135ff");
    assert_eq!(purple.to_string(), "#e135ff");
    assert_eq!(purple.to_rgb_tuple(), (225, 53, 255));

    // Mixing: amounts run from 0.0 (unchanged) to 1.0
    let shadow = purple.darken(0.3);
    let glow = purple.lighten(0.2);
    let faded = purple.desaturate(0.5);
    let blend = purple.lerp(OpalineColor::BLACK, 0.5);

    // What missing tokens resolve to
    assert_eq!(OpalineColor::FALLBACK, OpalineColor::new(128, 128, 128));

    // Contrast: WCAG 2 ratios, 1.0 to 21.0
    let label = purple.ensure_contrast(OpalineColor::WHITE, 4.5);
    assert!(label.contrast_ratio(OpalineColor::WHITE) >= 4.5);

    // The terminal's own color, with a fallback for everything else
    let clear = OpalineColor::terminal_default(OpalineColor::BLACK);
    assert!(clear.is_terminal_default());
    assert_eq!(clear.to_rgb(), OpalineColor::BLACK);
    Ok(())
}
```

### `ColorDepth`

What the ratatui, crossterm, `colored`, and owo-colors adapters convert colors to. See [Terminal Colors](../guide/terminal-colors.md).

```rust
use opaline::{ColorDepth, OpalineColor, TerminalColor, color_depth, set_color_depth};

set_color_depth(ColorDepth::detect()); // whole process; TrueColor until you call it
let depth: ColorDepth = color_depth();

// Detection with your own variables
let depth = ColorDepth::from_env(|name| (name == "TERM").then(|| "xterm-256color".into()));
assert_eq!(depth, ColorDepth::Ansi256);

// One color, without touching the setting
let red = OpalineColor::new(255, 99, 99).at_depth(ColorDepth::Ansi16);
assert_eq!(red, TerminalColor::Ansi(9));
```

### `OpalineStyle`

Optional `fg` and `bg` colors plus nine boolean modifiers. The struct is `#[non_exhaustive]`, so build it with methods.

```rust
use opaline::{OpalineColor, OpalineStyle};

let style = OpalineStyle::fg(OpalineColor::new(225, 53, 255)) // or ::bg(), ::new()
    .with_bg(OpalineColor::BLACK)
    .bold()
    .dim()
    .italic()
    .underline()
    .slow_blink()
    .rapid_blink()
    .reversed()
    .hidden()
    .crossed_out();
assert!(style.bold);

// Overlay colors win where set; modifiers from both sides apply
let merged = style.merge(&OpalineStyle::fg(OpalineColor::WHITE));
assert_eq!(merged.fg, Some(OpalineColor::WHITE));
```

### `Theme`

Loading:

```rust no_run
use opaline::{OpalineError, Theme, load_by_name, load_from_file, load_from_str};

fn main() -> Result<(), OpalineError> {
    let theme: Theme = Theme::default();
    let theme: Option<Theme> = load_by_name("dracula"); // builtins only
    let theme: Theme = load_from_file("theme.toml")?;
    let theme: Theme = load_from_str("[meta]\nname = \"Tiny\"", None)?;
    Ok(())
}
```

Reading:

```rust
use opaline::{Gradient, OpalineColor, OpalineStyle, Theme, ThemeVariant};

let theme = Theme::default();

// Colors: token names first, then palette names
let color: OpalineColor = theme.color("accent.primary"); // neutral gray if missing
let color: Option<OpalineColor> = theme.try_color("accent.primary");
let found: bool = theme.has_token("accent.primary");
let names: Vec<&str> = theme.token_names();
let names: Vec<&str> = theme.palette_names();

// Styles
let style: OpalineStyle = theme.style("keyword"); // empty if missing
let style: Option<&OpalineStyle> = theme.try_style("keyword");
let found: bool = theme.has_style("keyword");
let names: Vec<&str> = theme.style_names();

// Gradients (`gradients` feature)
let color: OpalineColor = theme.gradient("primary", 0.5); // neutral gray if missing
let color: Option<OpalineColor> = theme.try_gradient("primary", 0.5);
let gradient: Option<&Gradient> = theme.get_gradient("primary");
let found: bool = theme.has_gradient("primary");
let names: Vec<&str> = theme.gradient_names();

// Metadata
let id: Option<&str> = theme.id(); // "silkcircuit-neon"; save this one
let name: &str = &theme.meta.name;
let author: Option<&str> = theme.meta.author.as_deref(); // also version, description
let variant: ThemeVariant = theme.meta.variant;
let dark: bool = theme.is_dark(); // and is_light()
```

Adding your own tokens and styles:

```rust
use opaline::{OpalineColor, OpalineStyle, Theme};

let mut theme = Theme::default();
let color = OpalineColor::new(225, 53, 255);

// Kept only if the theme doesn't define the name already
theme.register_default_token("nav.active", color);
theme.register_default_style("nav_item", OpalineStyle::fg(color));

// Always overwrites
theme.register_token("nav.active", color);
theme.register_style("nav_item", OpalineStyle::fg(color));
```

### `ThemeBuilder`

```rust
use opaline::{Gradient, OpalineColor, OpalineStyle, Theme, ThemeVariant};

let accent = OpalineColor::new(225, 53, 255);

let theme: Theme = Theme::builder("name")
    .author("author")
    .variant(ThemeVariant::Dark)
    .version("1.0")
    .description("desc")
    .palette("purple", accent)
    .token("accent.primary", accent)
    .style("keyword", OpalineStyle::fg(accent).bold())
    .gradient("primary", Gradient::new(vec![accent, OpalineColor::WHITE]))
    .build();
```

### `Gradient`

```rust
use opaline::{Gradient, OpalineColor, OpalineError};

fn main() -> Result<(), OpalineError> {
    let stops = vec![OpalineColor::BLACK, OpalineColor::WHITE];
    let gradient = Gradient::try_new(stops)?; // new() panics on an empty list

    let middle: OpalineColor = gradient.at(0.5);
    let steps: Vec<OpalineColor> = gradient.generate(10); // evenly spaced
    let stops: &[OpalineColor] = gradient.stops();
    assert_eq!(gradient.len(), 2);
    Ok(())
}
```

## Names Module

Constants for the 28 tokens, 14 styles, and 5 gradients in the [token contract](./tokens). A typo becomes a compile error instead of a gray color.

```rust
use opaline::Theme;
use opaline::names::{gradients, styles, tokens};

let theme = Theme::default();
let accent = theme.color(tokens::ACCENT_PRIMARY);
let keyword = theme.style(styles::KEYWORD);
assert!(theme.has_gradient(gradients::AURORA));
```

## Builtins

Requires `builtin-themes` (default).

```rust
use opaline::{Theme, ThemeInfo, list_available_themes, load_by_name};

let nord: Option<Theme> = load_by_name("nord");
let themes: Vec<ThemeInfo> = list_available_themes();

for info in &themes {
    println!("{}: {} ({})", info.name, info.display_name, info.variant);
}

// Works for builtins and for themes found on disk
let first: Option<Theme> = themes[0].load();
```

`ThemeInfo` has `name` (the id), `display_name`, `variant`, `author`, `description`, `builtin`, and `path` (set for themes found on disk). `"default"` is an alias for `"silkcircuit-neon"`.

## Global State

Requires `global-state`. The `load_theme_by_name*` functions also need `builtin-themes`, and the ones that take an app name or directories need `discovery`.

```rust no_run
use std::path::Path;
use std::sync::Arc;

use opaline::{
    OpalineError, Theme, current, load_theme, load_theme_by_name, load_theme_by_name_for_app,
    load_theme_by_name_for_app_with, load_theme_by_name_in_dirs, load_theme_by_name_with, set_theme,
};

fn derive(theme: &mut Theme) {
    theme.register_default_token("nav.bg", theme.color("bg.panel"));
}

fn main() -> Result<(), OpalineError> {
    let theme: Arc<Theme> = current();
    set_theme(Theme::default());

    // Each of these loads a theme and makes it the active one
    load_theme(Path::new("theme.toml"))?;
    load_theme_by_name("dracula")?;
    load_theme_by_name_with("dracula", derive)?;
    load_theme_by_name_for_app("my-theme", "myapp")?;
    load_theme_by_name_for_app_with("my-theme", "myapp", derive)?;
    load_theme_by_name_in_dirs("my-theme", ["themes"])?;
    Ok(())
}
```

## Discovery

Requires `discovery`. [Theme Discovery](../guide/custom-themes#theme-discovery) covers the directories and which theme wins when ids collide.

```rust
use std::path::PathBuf;

use opaline::{
    ThemeInfo, app_theme_dirs, list_available_themes_for_app, list_available_themes_in_dirs,
    theme_dirs,
};

let shared: Vec<PathBuf> = theme_dirs();
let shared_and_app: Vec<PathBuf> = app_theme_dirs("myapp");

let themes: Vec<ThemeInfo> = list_available_themes_for_app("myapp");
let themes: Vec<ThemeInfo> = list_available_themes_in_dirs(["themes"]);
```

## Ratatui

Requires `ratatui` (default). The gradient functions also need `gradients` (default).

```rust
use opaline::{Theme, gradient_bar, gradient_line, gradient_spans, gradient_text_line};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};

let theme = Theme::default();

// Conversions
let color: Color = theme.color("accent.primary").into();
let style: Style = theme.style("keyword").into();

// Styled text from a style name
let span: Span = theme.span("keyword", "text");
let line: Line = theme.line("keyword", "text");
let text: Text = theme.text("keyword", "text");
let line: Line = theme.gradient_text("aurora", "text");

// The same from any gradient
let gradient = theme.get_gradient("primary").expect("in every builtin");
let spans: Vec<Span> = gradient_spans("text", gradient);
let line: Line = gradient_text_line("text", gradient);
let bar: Line = gradient_bar(40, '█', gradient);
let rule: Vec<Span> = gradient_line(40, '─', gradient);
```

## ThemeSelector

Requires `widgets`. The [ThemeSelector guide](../guide/theme-selector) has a complete app.

```rust
use opaline::{ThemeInfo, ThemeSelector, ThemeSelectorAction, ThemeSelectorState};
use ratatui::Frame;
use ratatui::crossterm::event::KeyEvent;

fn on_key(state: &mut ThemeSelectorState, key: KeyEvent) {
    match state.handle_key(key) {
        ThemeSelectorAction::Select(id) => println!("picked {id}"),
        ThemeSelectorAction::Cancel => println!("previous theme restored"),
        ThemeSelectorAction::Navigate
        | ThemeSelectorAction::FilterChanged
        | ThemeSelectorAction::Noop => {}
    }
}

fn draw(frame: &mut Frame, state: &mut ThemeSelectorState) {
    let picker = ThemeSelector::new().title("Pick a theme");
    frame.render_stateful_widget(picker, frame.area(), state);
}

let state = ThemeSelectorState::with_current_selected();
let highlighted: Option<&ThemeInfo> = state.selected_theme();
let filter: &str = state.filter();
```

## colored

Requires `cli`.

```rust
use opaline::{ColoredExt, Theme, ThemeCliExt, gradient_string};

let theme = Theme::default();

// ThemeCliExt, on Theme
let rgb: (u8, u8, u8) = theme.cli_rgb("accent.primary");
println!("{}", theme.cli_colored("accent.primary", "text"));
println!("{}", theme.cli_gradient("aurora", "text"));

// ColoredExt, on strings
println!("{}", "text".theme_fg(theme.color("success")));
println!("{}", "text".theme_bg(theme.color("bg.panel")));
println!("{}", "text".theme_style(&theme.style("keyword")));

// Any gradient
let gradient = theme.get_gradient("warm").expect("in every builtin");
println!("{}", gradient_string("text", gradient));
```

## Other Adapters

| Feature      | Entry points                                                             | Guide                             |
| ------------ | ------------------------------------------------------------------------ | --------------------------------- |
| `crossterm`  | `theme.crossterm_styled()`, `adapters::crossterm::gradient_styled()`     | [Crossterm](../guide/crossterm)   |
| `owo-colors` | `OwoThemeExt`, `adapters::owo_colors::gradient_string()`                 | [owo-colors](../guide/owo-colors) |
| `css`        | `generate_stylesheet()`, `generate_css_vars()`, `generate_css_classes()` | [CSS](../guide/css)               |
| `syntect`    | `adapters::syntect::to_syntect_theme()`                                  | [syntect](../guide/syntect)       |
| `egui`       | `adapters::egui::to_egui_visuals()`                                      | [egui](../guide/egui)             |
| `iced`       | `adapters::iced::to_iced_custom()`, `to_iced_palette()`                  | [iced](../guide/iced)             |
