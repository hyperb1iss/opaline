# Terminal Colors

Two things a terminal app can't assume: that covering the user's background is welcome, and that the terminal can show 16 million colors. Opaline handles both without a change to the code that draws.

## Leave a Color to the Terminal

A color can stand for the terminal's own default, so a transparent or blurred window keeps showing through. In a theme file, wrap any color in `terminal(...)`:

```toml
[tokens]
"bg.base" = "terminal(bg)"      # a palette name, a token, or a hex color
"text.primary" = "terminal(#e0e0e0)"
```

The color inside is the fallback, for everything that needs a real one. Pick something close to what a terminal with your theme's colors would show.

| Used by                            | Result                                                |
| ---------------------------------- | ----------------------------------------------------- |
| ratatui, crossterm                 | `Color::Reset`                                        |
| `colored`, owo-colors              | No color code                                         |
| CSS, syntect, egui, iced           | The fallback                                          |
| Gradients, `lerp()`, contrast, hex | The fallback, and the result is an ordinary RGB color |

It works in styles too, and a token that points at another one gets the terminal default along with it. Palette entries have to be hex.

The terminal decides by where the color is used, not by the token's name. An app that writes `bg.base` text on an accent badge gets the terminal's *foreground* there, so use `theme.color("bg.base").to_rgb()` for that.

To offer transparency as a setting for every theme, replace the token after loading:

```rust
use opaline::{OpalineColor, Theme};

let mut theme = Theme::default();
let base = OpalineColor::terminal_default(theme.color("bg.base"));
theme.register_token("bg.base", base);

assert!(theme.color("bg.base").is_terminal_default());
```

Styles copy their colors when the theme loads, so changing a token leaves them as they were. No builtin style uses `bg.base` or `bg.panel`. If one of yours does, register the style again as well. With `global-state`, do this in a [derivation callback](./derivation.md) and it applies to every theme the user picks.
