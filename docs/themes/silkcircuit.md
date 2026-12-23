# SilkCircuit Themes

SilkCircuit is Opaline's house family: electric meets elegant. All five variants use the [SilkCircuit v2 palette](https://github.com/hyperb1iss/silkcircuit), the same colors as its Neovim, VS Code, Ghostty, and Helix themes, so an Opaline app sits flush against a SilkCircuit terminal.

## Neon (default)

The flagship, at full intensity. Electric purple for keywords, neon cyan for anything you can act on, coral for numbers, all on a violet-black canvas.

<ThemeSample id="silkcircuit-neon" />

```rust
let theme = opaline::Theme::default();
assert_eq!(theme.meta.name, "SilkCircuit Neon");
```

## Vibrant

Pure magenta and a greener cyan at 85% intensity. The one to pick when the terminal should pop.

<ThemeSample id="silkcircuit-vibrant" />

## Soft

The 70% variant for long sessions. The same hues, pulled toward pastel on a warmer violet base.

<ThemeSample id="silkcircuit-soft" />

## Glow

Fully saturated accents on black, for the highest contrast in the family.

<ThemeSample id="silkcircuit-glow" />

## Dawn (light)

Deep purple and teal on lavender white. Every text and code color clears 5:1 against the canvas, so it holds up in a bright room.

<ThemeSample id="silkcircuit-dawn" />

```rust
let dawn = opaline::load_by_name("silkcircuit-dawn").expect("builtin theme");
assert!(dawn.is_light());
```

## Surfaces

The family recesses its secondary panes and raises its popups:

| Token          | SilkCircuit color     | Reads as                 |
| -------------- | --------------------- | ------------------------ |
| `bg.code`      | `bg_darker`           | Deepest: code blocks     |
| `bg.panel`     | `bg_dark`             | Sidebars and status bars |
| `bg.base`      | `bg`                  | The canvas               |
| `bg.elevated`  | `bg_float`            | Popups                   |
| `bg.highlight` | `selection_highlight` | The row under the cursor |
| `bg.active`    | `divider`             | Pressed or active rows   |
| `bg.selection` | `selection`           | Selected text            |

Accents keep one job each across all five variants: purple is importance, cyan is interaction, coral is a value, green, yellow, and red are status.
