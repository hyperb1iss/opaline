# Community Themes

34 of the builtins are ports. The people below designed them; Opaline maps their colors onto its token contract. Preview any of them in the [gallery](./).

| Theme       | Ids                                                                                 | Source                                                                          |
| ----------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| Ayu         | `ayu-dark`, `ayu-mirage`, `ayu-light`                                               | [ayu-theme/ayu-colors](https://github.com/ayu-theme/ayu-colors)                 |
| Catppuccin  | `catppuccin-mocha`, `catppuccin-macchiato`, `catppuccin-frappe`, `catppuccin-latte` | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin)               |
| Dracula     | `dracula`                                                                           | [draculatheme.com](https://draculatheme.com/spec)                               |
| Everforest  | `everforest-dark`, `everforest-light`                                               | [sainnhe/everforest](https://github.com/sainnhe/everforest)                     |
| Flexoki     | `flexoki-dark`, `flexoki-light`                                                     | [kepano/flexoki](https://github.com/kepano/flexoki)                             |
| GitHub      | `github-dark-dimmed`, `github-light`                                                | [primer/github-vscode-theme](https://github.com/primer/github-vscode-theme)     |
| Gruvbox     | `gruvbox-dark`, `gruvbox-light`                                                     | [morhetz/gruvbox](https://github.com/morhetz/gruvbox)                           |
| Kanagawa    | `kanagawa-wave`, `kanagawa-dragon`, `kanagawa-lotus`                                | [rebelot/kanagawa.nvim](https://github.com/rebelot/kanagawa.nvim)               |
| Monokai Pro | `monokai-pro`                                                                       | [monokai.pro](https://monokai.pro/)                                             |
| Night Owl   | `night-owl`, `light-owl`                                                            | [sdras/night-owl-vscode-theme](https://github.com/sdras/night-owl-vscode-theme) |
| Nord        | `nord`                                                                              | [nordtheme.com](https://www.nordtheme.com/docs/colors-and-palettes)             |
| One         | `one-dark`, `one-light`                                                             | [atom/one-dark-syntax](https://github.com/atom/one-dark-syntax)                 |
| Palenight   | `palenight`                                                                         | [marko-cerovac/material.nvim](https://github.com/marko-cerovac/material.nvim)   |
| Rose Pine   | `rose-pine`, `rose-pine-moon`, `rose-pine-dawn`                                     | [rosepinetheme.com](https://rosepinetheme.com/palette)                          |
| Solarized   | `solarized-dark`, `solarized-light`                                                 | [altercation/solarized](https://github.com/altercation/solarized)               |
| Tokyo Night | `tokyo-night`, `tokyo-night-storm`, `tokyo-night-moon`                              | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim)               |

```rust
let theme = opaline::load_by_name("tokyo-night").expect("builtin theme");
```

## How the colors map

`bg.base` is always the theme's editor background, so an app that paints with it sits flush in a terminal running the same theme. Syntax tokens follow the source's own roles: a string is the color its author made strings.

Interface tokens need more judgment, because an editor theme doesn't have a word for everything an app draws. A few choices worth knowing about:

- **Popups** use a lighter surface than the canvas in dark themes, even where the source floats them darker. Highlighted rows differ from the popup and sidebar they sit on everywhere but Solarized. That is why **Dracula** highlights with its Current Line color, `#44475a`; the darker value its spec gives for opaque editors is the same shade as its popups.
- **The row under the cursor** has to be findable on its own, because a list has no text cursor in it. An editor's cursor line can be fainter than that. Where it is, in both Ayu Dark and Light, both Everforests, GitHub Dark Dimmed, both One themes, all three Rose Pines, and Tokyo Night Storm, `bg.highlight` takes the source's next surface up or its selection color.
- **Nord** uses `nord1` for panels and popups and `nord2` for the current row, as its documentation describes.
- **Solarized** has two background tones in total, so every surface above the canvas shares one. Its emphasized tone is `text.primary` and its body tone is `text.secondary`, which keeps the four text steps in order.
- **Everforest Light** darkens the upstream accents and grays to be readable on its cream background. Accents land between 3.3:1 and 4.3:1, where the originals sit between 2.1:1 and 3.1:1.
- **Dracula** and **Light Owl** have no secondary text color upstream. Opaline adds one in between.
- **Flexoki** uses the tone between its muted and faint text for `text.dim`. The faint one is 2:1 on the light canvas.
- **Monokai Pro** focuses a border in a lighter gray than its source, so the focused pane is easy to find.
- **Catppuccin** paints code blocks in `crust`, one step darker than its editor ports.
- **Palenight** keeps the yellow type names of the original Material Theme; Material.nvim uses purple.

Some of these themes are low contrast by design, and the ports keep that. When a hint has to be readable everywhere, use [`ensure_contrast()`](../guide/color-manipulation#ensure-contrast-background-min-ratio).

Spotted a color that doesn't match its source? [Open an issue](https://github.com/hyperb1iss/opaline/issues) with the token and a link to the upstream value.
