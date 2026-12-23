# Ratatui Adapter

The `ratatui` feature (enabled by default) converts Opaline colors and styles into Ratatui's own types, and gives `Theme` methods that build spans and lines. It needs Ratatui 0.30.

## From Impls

Opaline types convert directly to Ratatui types:

```rust
use opaline::OpalineColor;
use ratatui::style::Color;

let opaline_color = OpalineColor::new(225, 53, 255);
let ratatui_color: Color = opaline_color.into();
// → Color::Rgb(225, 53, 255)
```

Works by value and by reference:

```rust
use opaline::OpalineColor;
use ratatui::style::Color;

let color = OpalineColor::new(128, 255, 234);
let from_reference = Color::from(&color);
let from_value: Color = color.into();
```

## Theme Methods

`Theme` has inherent methods for creating Ratatui text types, no trait import needed:

```rust
use opaline::Theme;

let theme = Theme::default();

// Create styled text elements directly
let span: ratatui::text::Span = theme.span("keyword", "fn");
let line: ratatui::text::Line = theme.line("keyword", "let x = 42;");
let text: ratatui::text::Text = theme.text("keyword", "multi\nline\ntext");

// Gradient-colored text (requires `gradients` feature)
let grad: ratatui::text::Line = theme.gradient_text("aurora", "✦ Opaline");
```

## Style Integration

`OpalineStyle` implements `Into<Style>`, so `theme.style()` works directly with any Ratatui widget method that accepts `impl Into<Style>`:

```rust
use opaline::Theme;
use ratatui::style::Style;
use ratatui::widgets::Block;

let theme = Theme::default();

// Works directly, no conversion needed
let block = Block::bordered()
    .style(theme.style("inline_code"))
    .border_style(theme.style("focused_border"));

// Style::fg() and Style::bg() take a ratatui Color, so convert with .into()
let canvas = Style::default().bg(theme.color("bg.base").into());
```

A block's title takes the border's color unless you style it. Inactive borders are faint in many themes, so give the title a text color of its own:

```rust
use ratatui::widgets::Block;

let theme = opaline::Theme::default();
let block = Block::bordered()
    .title(" History ")
    .title_style(theme.style("muted"))
    .border_style(theme.style("unfocused_border"));
```

## Styled Trait

`OpalineStyle` implements Ratatui's `Styled` trait, so the `Stylize` shorthands work on a theme style and give you a Ratatui `Style`:

```rust
use opaline::Theme;
use ratatui::style::{Style, Stylize};

let theme = Theme::default();
let style: Style = theme.style("keyword").on_black();
```

## Modifier Mapping

All 9 Opaline modifiers map to their Ratatui equivalents:

| Opaline       | Ratatui                 |
| ------------- | ----------------------- |
| `bold`        | `Modifier::BOLD`        |
| `italic`      | `Modifier::ITALIC`      |
| `underline`   | `Modifier::UNDERLINED`  |
| `dim`         | `Modifier::DIM`         |
| `crossed_out` | `Modifier::CROSSED_OUT` |
| `reversed`    | `Modifier::REVERSED`    |
| `hidden`      | `Modifier::HIDDEN`      |
| `rapid_blink` | `Modifier::RAPID_BLINK` |
| `slow_blink`  | `Modifier::SLOW_BLINK`  |

## Gradient Helpers

With the `gradients` feature on as well (it is by default), these free functions take any `&Gradient`:

```rust
use opaline::{Theme, gradient_bar, gradient_line, gradient_spans, gradient_text_line};

let theme = Theme::default();
let gradient = theme.get_gradient("primary").expect("in every builtin");

// Text, one color per character
let spans = gradient_spans("Hello!", gradient);            // Vec<Span>
let line = gradient_text_line("Status: Online", gradient); // Line

// One character repeated across a width
let bar = gradient_bar(40, '█', gradient);   // Line
let rule = gradient_line(40, '─', gradient); // Vec<Span>
```

## In Your Render Function

Pass the theme in and style from it. [Quick Start](../getting-started/quick-start#the-complete-app) has the event loop that goes around this:

```rust
use opaline::Theme;
use ratatui::widgets::{Block, Paragraph};

fn render(frame: &mut ratatui::Frame, theme: &Theme) {
    let area = frame.area();

    // Themed block: OpalineStyle works via Into<Style>
    let block = Block::bordered()
        .border_style(theme.style("focused_border"))
        .title_style(theme.style("keyword"));

    // Themed paragraph
    let text = theme.text("keyword", "Hello, Opaline!");
    let paragraph = Paragraph::new(text).block(block);

    frame.render_widget(paragraph, area);
}
```
