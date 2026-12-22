# Syntect Adapter

The `syntect` feature bridges Opaline themes into the [syntect](https://crates.io/crates/syntect) syntax highlighting ecosystem, used by bat, delta, and many other tools.

```toml
[dependencies]
opaline = { version = "0.4", features = ["syntect"] }
syntect = "5"
```

Opaline only needs syntect's highlighting types. Depend on `syntect` yourself, as above, to get the parser and its default syntaxes.

## Color Conversion

`OpalineColor` converts to `syntect::highlighting::Color`:

```rust
use opaline::OpalineColor;
use syntect::highlighting::Color;

let color = OpalineColor::new(225, 53, 255);
let st_color: Color = color.into();
// → Color { r: 225, g: 53, b: 255, a: 255 }
```

## Style Conversion

`OpalineStyle` converts to `syntect::highlighting::StyleModifier`:

```rust
use opaline::{OpalineColor, OpalineStyle};
use syntect::highlighting::StyleModifier;

let style = OpalineStyle::fg(OpalineColor::new(203, 166, 247)).bold().italic();
let modifier: StyleModifier = style.into();
// foreground set, BOLD | ITALIC font_style
```

Modifier mapping:

| OpalineStyle | FontStyle   |
| ------------ | ----------- |
| `bold`       | `BOLD`      |
| `italic`     | `ITALIC`    |
| `underline`  | `UNDERLINE` |

syntect has no equivalent for the other six modifiers, so they are dropped.

## Theme Generation

Convert a full Opaline theme to a syntect `Theme`:

```rust
use opaline::adapters::syntect::to_syntect_theme;

let theme = opaline::Theme::default();
let syntect_theme = to_syntect_theme(&theme);
assert_eq!(syntect_theme.name.as_deref(), Some("SilkCircuit Neon"));
```

Then highlight with it as you would with any syntect theme:

```rust ignore
use opaline::adapters::syntect::to_syntect_theme;
use syntect::easy::HighlightLines;
use syntect::parsing::SyntaxSet;
use syntect::util::as_24_bit_terminal_escaped;

fn main() -> Result<(), syntect::Error> {
    let theme = to_syntect_theme(&opaline::Theme::default());
    let syntaxes = SyntaxSet::load_defaults_newlines();
    let rust = syntaxes.find_syntax_by_extension("rs").expect("bundled syntax");

    let mut highlighter = HighlightLines::new(rust, &theme);
    let ranges = highlighter.highlight_line("fn main() {}\n", &syntaxes)?;
    print!("{}\x1b[0m", as_24_bit_terminal_escaped(&ranges, false));
    Ok(())
}
```

### Token → Scope Mapping

The adapter maps Opaline's generic core tokens to standard TextMate scopes:

| Opaline Token      | TextMate Scope                            |
| ------------------ | ----------------------------------------- |
| `code.keyword`     | `keyword`                                 |
| `code.string`      | `string`                                  |
| `code.comment`     | `comment`                                 |
| `code.function`    | `entity.name.function, support.function`  |
| `code.number`      | `constant.numeric`                        |
| `code.type`        | `entity.name.type, support.type`          |
| `code.line_number` | `constant.numeric.line-number`            |
| `accent.primary`   | `variable`                                |
| `accent.secondary` | `storage.type, storage.modifier`          |
| `accent.tertiary`  | `constant.other, variable.other.constant` |
| `success`          | `markup.inserted`                         |
| `warning`          | `markup.changed`                          |
| `error`            | `invalid, message.error`                  |
| `info`             | `string.other.link, support.constant`     |

### ThemeSettings Mapping

Editor-level settings are derived from semantic tokens:

| Opaline Token      | ThemeSettings Field                  |
| ------------------ | ------------------------------------ |
| `text.primary`     | `foreground`, `selection_foreground` |
| `bg.base`          | `background`                         |
| `accent.primary`   | `caret`, `accent`                    |
| `accent.secondary` | `brackets_foreground`                |
| `bg.highlight`     | `line_highlight`                     |
| `bg.selection`     | `selection`                          |
| `bg.panel`         | `gutter`                             |
| `text.dim`         | `gutter_foreground`                  |
| `warning`          | `find_highlight`                     |
| `border.focused`   | `active_guide`                       |
| `border.unfocused` | `guide`                              |

### Style Modifiers

If a named style exists that matches a `code.*` token (for example, `keyword` for `code.keyword`), its background and modifiers are included in the generated scope.
