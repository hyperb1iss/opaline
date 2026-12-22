# egui Adapter

The `egui` feature maps Opaline themes onto [egui](https://www.egui.rs/)'s `Visuals` system, bringing token-based theming to immediate-mode GUI applications.

```toml
[dependencies]
opaline = { version = "0.4", features = ["egui"] }
```

## Color Conversion

`OpalineColor` converts to `egui::Color32`:

```rust
use opaline::OpalineColor;
use egui::Color32;

let color = OpalineColor::new(225, 53, 255);
let egui_color: Color32 = color.into();
// → Color32::from_rgb(225, 53, 255)
```

## Visuals Generation

Convert a full Opaline theme to egui `Visuals`:

```rust
use opaline::Theme;
use opaline::adapters::egui::to_egui_visuals;

fn apply_theme(ctx: &egui::Context, theme: &Theme) {
    ctx.set_theme(egui::Theme::from_dark_mode(theme.is_dark()));
    ctx.set_visuals(to_egui_visuals(theme));
}

apply_theme(&egui::Context::default(), &Theme::default());
```

In an eframe app, call it with `&cc.egui_ctx` when you create the app, and again whenever the user picks another theme.

egui keeps separate visuals for dark and light mode, and `set_visuals()` only replaces the set in use. The `set_theme()` call pins the mode, so your theme stays put when the desktop switches between dark and light.

`to_egui_visuals()` starts from `Visuals::dark()` or `Visuals::light()` based on the theme variant, then overrides the main color properties. Text cursor, shadow, and text-edit colors keep egui's defaults, as do non-color properties (corner radii, shadows, spacing).

### Token → Visuals Mapping

| Opaline Token      | Visuals Field                                                               |
| ------------------ | --------------------------------------------------------------------------- |
| `bg.base`          | `panel_fill`, `widgets.noninteractive.bg_fill`                              |
| `bg.panel`         | `window_fill`, `widgets.inactive.bg_fill`                                   |
| `bg.highlight`     | `faint_bg_color`, `widgets.hovered.bg_fill`                                 |
| `bg.code`          | `code.bg_color`                                                             |
| `bg.selection`     | `selection.bg_fill`, `widgets.active.bg_fill`                               |
| `text.primary`     | `widgets.noninteractive.fg_stroke` (plain labels), `widgets.open.fg_stroke` |
| `bg.base` ±0.5     | `extreme_bg_color` (darkened for dark themes, lightened for light)          |
| `text.secondary`   | `widgets.inactive.fg_stroke`                                                |
| `text.muted`       | `weak_text_color`                                                           |
| `accent.primary`   | `hyperlink_color`, `selection.stroke`, `widgets.hovered.fg_stroke`          |
| `accent.secondary` | `widgets.open.bg_stroke`                                                    |
| `border.focused`   | `widgets.hovered.bg_stroke`                                                 |
| `border.unfocused` | `window_stroke`, `widgets.noninteractive.bg_stroke`                         |
| `warning`          | `warn_fg_color`                                                             |
| `error`            | `error_fg_color`                                                            |

### Widget States

Each widget state uses a different layer of the theme:

| Widget State   | Background     | Foreground       | Border             |
| -------------- | -------------- | ---------------- | ------------------ |
| Noninteractive | `bg.base`      | `text.primary`   | `border.unfocused` |
| Inactive       | `bg.panel`     | `text.secondary` | `border.unfocused` |
| Hovered        | `bg.highlight` | `accent.primary` | `border.focused`   |
| Active         | `bg.selection` | `accent.primary` | `accent.primary`   |
| Open           | `bg.highlight` | `text.primary`   | `accent.secondary` |

All 39 builtin themes work with egui.
