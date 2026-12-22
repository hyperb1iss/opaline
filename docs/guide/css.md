# CSS Adapter

The `css` feature generates CSS custom properties and classes from Opaline themes, bridging your themes into web frameworks like Leptos, Yew, Dioxus, and Tauri.

```toml
[dependencies]
opaline = { version = "0.4", features = ["css"] }
```

## CSS Custom Properties

Generate `:root` variables from all theme tokens:

```rust
use opaline::{Theme, generate_css_vars};

let theme = Theme::default();
let css = generate_css_vars(&theme);
```

Output:

```css
:root {
  --opaline-accent-primary: #e135ff;
  --opaline-bg-base: #12101a;
  --opaline-text-primary: #f8f8f2;
  /* ... 28 tokens in all, then the gradients */
  --opaline-gradient-primary: linear-gradient(to right, #e135ff, #80ffea);
}
```

Token names are prefixed with `--opaline-` and dots/underscores become dashes. Gradients get `--opaline-gradient-` when the `gradients` feature is on, which it is by default.

## CSS Classes

Generate classes from theme styles:

```rust
use opaline::{Theme, generate_css_classes};

let theme = Theme::default();
let css = generate_css_classes(&theme);
```

Output:

```css
.opaline-keyword {
  color: #e135ff;
  font-weight: bold;
}

.opaline-error-style {
  color: #ff6363;
}

.opaline-inline-code {
  color: #50fa7b;
  background-color: #07060d;
}
```

Style modifiers map to CSS properties:

| OpalineStyle  | CSS Property                    |
| ------------- | ------------------------------- |
| `fg`          | `color`                         |
| `bg`          | `background-color`              |
| `bold`        | `font-weight: bold`             |
| `dim`         | `opacity: 0.7`                  |
| `italic`      | `font-style: italic`            |
| `underline`   | `text-decoration: underline`    |
| `crossed_out` | `text-decoration: line-through` |
| `hidden`      | `visibility: hidden`            |

A style that is both underlined and crossed out gets `text-decoration: underline line-through`. `reversed`, `slow_blink`, and `rapid_blink` have no CSS equivalent and are skipped.

## Complete Stylesheet

Generate both variables and classes in one call:

```rust
use opaline::{Theme, generate_stylesheet};

let theme = Theme::default();
let css = generate_stylesheet(&theme);
// Includes :root { ... } + .opaline-* classes
```

## Usage with Web Frameworks

### Leptos / Yew / Dioxus

Generate the stylesheet at build time. Opaline goes under `[build-dependencies]` with the `css` feature, and `build.rs` writes the file:

```rust no_run
use opaline::{Theme, generate_stylesheet};

fn main() -> std::io::Result<()> {
    std::fs::write("style/theme.css", generate_stylesheet(&Theme::default()))
}
```

### Tauri

Build a script that fills a `<style>` element, then hand it to the webview's `eval()`. Running it again with another theme replaces the old rules:

```rust
use opaline::{Theme, generate_stylesheet};

fn theme_script(theme: &Theme) -> String {
    let css = generate_stylesheet(theme);
    format!(
        "{{
            let el = document.getElementById('opaline')
                ?? document.head.appendChild(document.createElement('style'));
            el.id = 'opaline';
            el.textContent = {css:?};
        }}"
    )
}

let script = theme_script(&Theme::default());
```

### Runtime Theme Switching

Regenerate the CSS when the theme changes:

```rust
use opaline::{generate_stylesheet, load_by_name};

fn stylesheet_for(id: &str) -> Option<String> {
    load_by_name(id).map(|theme| generate_stylesheet(&theme))
}

assert!(stylesheet_for("nord").is_some());
```
