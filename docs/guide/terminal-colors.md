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

The terminal decides by where the color is used, not by the token's name. An app that writes `bg.base` text on an accent badge gets the terminal's _foreground_ there, so use `theme.color("bg.base").to_rgb()` for that.

To offer transparency as a setting for every theme, replace the token after loading:

```rust
use opaline::{OpalineColor, Theme};

let mut theme = Theme::default();
let base = OpalineColor::terminal_default(theme.color("bg.base"));
theme.register_token("bg.base", base);

assert!(theme.color("bg.base").is_terminal_default());
```

Styles copy their colors when the theme loads, so changing a token leaves them as they were. No builtin style uses `bg.base` or `bg.panel`. If one of yours does, register the style again as well. With `global-state`, do this in a [derivation callback](./derivation.md) and it applies to every theme the user picks.

## Fit the Terminal's Color Depth

Themes are written in 24-bit color. Terminal.app before macOS 26, the Linux console, and many SSH sessions show less, and what they make of a 24-bit code ranges from close to garbage. Set the depth once at startup:

```rust
use opaline::ColorDepth;

opaline::set_color_depth(ColorDepth::detect());
```

Every color, style, and gradient that the ratatui, crossterm, `colored`, and owo-colors adapters convert from then on fits the terminal. Without the call, they emit 24-bit color.

| `ColorDepth` | What you get                                                      | Detected from                                                                                                                                           |
| ------------ | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `NoColor`    | The terminal's default color. Bold, reversed, and the rest remain | A non-empty `NO_COLOR`, or `TERM=dumb`                                                                                                                  |
| `TrueColor`  | The theme's exact colors                                          | `COLORTERM` of `truecolor` or `24bit`, Windows Terminal, Windows with no `TERM`, or a `TERM` from Ghostty, kitty, Alacritty, WezTerm, foot, or `direct` |
| `Ansi256`    | The nearest of 240 fixed colors                                   | `TERM` containing `256color`                                                                                                                            |
| `Ansi16`     | The user's own scheme color with the same hue                     | Anything else                                                                                                                                           |

Detection only reads the environment. It doesn't check whether output is going to a file, and SSH usually drops `COLORTERM`, so a capable terminal can be taken for a 256-color one. Inside GNU Screen, which passes `COLORTERM` along without supporting it before 5.0, only `TERM` counts. If you have a config file, let users override the result.

At 16 colors, matching goes by hue: an error stays red in every builtin theme, where the nearest RGB match turns a pastel one gray. Close shades still merge, so a highlighted row can look like the background and dim text can vanish on a selection. Give the selected row a marker or a bold modifier as well as a color, which `NO_COLOR` users need anyway.

Two crates have habits of their own. `colored` rounds 24-bit color to 16 unless `COLORTERM` is set, so Opaline hands it 256-color codes then, and under `NO_COLOR` it drops modifiers too. crossterm writes even the 16 colors as `38;5;n`, which the oldest terminals don't read.

For a backend without an adapter, `at_depth()` gives you the answer to translate yourself:

```rust
use opaline::{ColorDepth, TerminalColor, Theme};

let accent = Theme::default().color("accent.primary");

match accent.at_depth(ColorDepth::Ansi256) {
    TerminalColor::Indexed(n) => print!("\x1b[38;5;{n}m"),
    TerminalColor::Ansi(n) => { /* 0 to 15 */ }
    TerminalColor::Rgb(r, g, b) => { /* 24-bit */ }
    TerminalColor::Default => { /* leave it alone */ }
}
```
