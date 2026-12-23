# Changelog

Notable changes, newest first. Releases before 0.5.0 are described in the
[GitHub releases](https://github.com/hyperb1iss/opaline/releases).

## 0.5.1

### Fixed

- **Selected rows are easy to see again.** 0.5.0 took `bg.highlight` from each
  editor's cursor line, which is faint because the text cursor sits in it. A
  list has only the row, and in most SilkCircuit variants it nearly vanished.
  `bg.highlight` now uses a stronger color from the same theme in all five
  SilkCircuits, Ayu Dark and Light, both Everforests, GitHub Dark Dimmed, both
  One themes, all three Rose Pines, and Tokyo Night Storm.
- **SilkCircuit selections match SilkCircuit 2.3**: indigo in the dark variants
  and aqua in Dawn, instead of gray. Every text and code color clears 4.5:1 on
  a selection, where muted text sat at 3:1 in Neon.

## 0.5.0

Colors change in most builtin themes, so an app that upgrades will look
different. Nothing in the token contract was added, renamed, or removed.

### Changed

- **`bg.base` is the source theme's editor background in all 39 builtins.** It
  was a neighboring shade in 17 of them: Ayu (all three), Dracula, Everforest
  Dark, GitHub Dark Dimmed, Gruvbox (both), Monokai Pro, Night Owl, Nord, One
  Dark, Palenight, SilkCircuit Neon, and Tokyo Night (all three). `bg.panel`
  moved with it. If your app paints its main area with `bg.panel`, switch to
  `bg.base`.
- **SilkCircuit uses its v2 palette**, matching the current editor and terminal
  themes. Every text and code color clears 5:1 in all five variants.
- **Inactive borders are much fainter in SilkCircuit.** `border.unfocused` drops
  from 5.3:1 against the background to 1.6:1 in Neon, and from 7.7:1 to 1.6:1 in
  Glow. Text drawn in that color nearly disappears, and nothing fails to
  compile. Use `text.muted` for text, and give a ratatui `Block` a
  `title_style()`, because a plain title takes the border's color.
- **`bg.panel` is darker than `bg.base` in 32 of the 39 themes.** It was in 13.
- **Syntax roles match upstream** in Rose Pine, Kanagawa, Everforest, GitHub,
  One Light, Ayu, and others. One Light had number and type swapped.
- The `keyword` style uses `code.keyword`. It used `accent.primary`, a different
  color in about half the themes.
- Highlighted rows differ from the panel and popup behind them in every theme
  except Solarized, which only defines two background tones.
- **egui:** plain labels use `text.primary` and weak text uses `text.muted`.
- **Palette names changed with the colors.** `Theme::color()` resolves these too,
  so `theme.color("purple_500")` finds nothing in SilkCircuit now and paints
  gray. Ask for the token instead (`accent.primary`). SilkCircuit also gained
  plain names such as `selection`, `divider`, and `comment`, and
  `register_default_token()` leaves an existing name alone, so namespace your
  own tokens (`myapp.selection`).
- **Theme ids always use `-`.** `rose_pine.toml` replaces the builtin
  `rose-pine`, and `my_theme.toml` is listed as `my-theme`, where it used to be
  `my_theme`. Loading by name accepts both spellings. If your app builds a file
  path from `ThemeInfo::name`, use `ThemeInfo::path` or `load()` instead.
- **`cli_colored()` and `cli_gradient()` take the name first**, like every other
  method on `Theme`: `theme.cli_colored("accent.primary", "text")`. Both
  arguments are strings, so the compiler won't flag a call in the old order.
- `OpalineColor` has a private field, so build one with `OpalineColor::new()`
  instead of a struct literal, and add `..` when you destructure it.
  Serialized colors carry the field too: JSON from 0.4 still loads, bincode and
  other formats without field names don't.
- `ThemeSelector` moves with `Ctrl+P` and `Ctrl+N` as well as the arrows.
- `OpalineError` is `#[non_exhaustive]`, and parse errors no longer repeat
  "TOML parse error".
- Minimum Rust is 1.88, which the default features already needed. The `egui`
  feature needs 1.95.
- Dependencies: egui 0.38, toml 1, dirs 7, colored 3.1.

### Added

- `OpalineColor::contrast_ratio()`, `ensure_contrast()`, and `luminance()`.
- `Theme::missing_tokens()` and `missing_styles()`, plus an `ALL` list in each
  `opaline::names` module, for catching names a theme can't resolve.
- **Color depth.** Call `opaline::set_color_depth(ColorDepth::detect())` at
  startup and the four terminal adapters fit 256-color, 16-color, and
  `NO_COLOR` terminals, gradients included. Without it they emit 24-bit color,
  as before, except that `colored` output gets 256 colors where it used to drop
  to 16 for lack of `COLORTERM`.
- **`terminal(...)` colors.** `"bg.base" = "terminal(bg0)"` leaves the
  background to the terminal, so a transparent window stays transparent, and
  uses `bg0` where a real color is needed. In code it is
  `OpalineColor::terminal_default(fallback)`. See
  [Terminal Colors](https://hyperb1iss.github.io/opaline/guide/terminal-colors).
- **`Theme::id()`**: the id a theme was loaded under, so an app can save the
  user's choice without tracking it separately. `with_id()` sets it for a theme
  you build yourself.
- `ThemeSelectorState::from_themes()` for apps that bundle their own themes,
  with `select_current()` and `restore_original()`.

### Removed

- `OpalineError::MissingSection`, which nothing returned.
