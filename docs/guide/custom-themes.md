# Custom Themes

A theme is one TOML file. Write it, point Opaline at it, and every token your app already uses picks up the new colors.

## Theme File Template

Start from this template:

```toml
[meta]
name = "My Custom Theme"
author = "your-name"
variant = "dark"        # or "light"
version = "1.0"         # everything in [meta] but name is optional
description = "A short description of your theme"

[palette]
# Define your raw colors here
bg = "#1a1a2e"
bg_code = "#212138"
bg_raised = "#2a2a48"
bg_active = "#3c3c64"
fg = "#e0e0e0"
fg_soft = "#b8b8c8"
muted = "#9494aa"
accent = "#e135ff"
secondary = "#80ffea"
red = "#ff6363"
green = "#50fa7b"
yellow = "#f1fa8c"
blue = "#80bfff"
orange = "#ffb86c"

[tokens]
# Map semantic names to palette colors
"text.primary" = "fg"
"text.secondary" = "fg_soft"
"text.muted" = "muted"
"text.dim" = "muted"          # two tokens can share a color

"bg.base" = "bg"
"bg.panel" = "bg_code"
"bg.code" = "bg_code"
"bg.highlight" = "bg_raised"
"bg.elevated" = "bg_raised"
"bg.active" = "bg_active"
"bg.selection" = "bg_active"

"accent.primary" = "accent"
"accent.secondary" = "secondary"
"accent.tertiary" = "blue"
"accent.deep" = "accent"

success = "green"
error = "red"
warning = "yellow"
info = "blue"

"border.focused" = "accent"
"border.unfocused" = "muted"

"code.keyword" = "accent"
"code.function" = "secondary"
"code.string" = "green"
"code.number" = "orange"
"code.comment" = "muted"
"code.type" = "yellow"
"code.line_number" = "muted"

[styles]
keyword = { fg = "accent.primary", bold = true }
line_number = { fg = "code.line_number" }
cursor_line = { bg = "bg.highlight" }
selected = { fg = "accent.secondary", bg = "bg.highlight" }
active_selected = { fg = "accent.primary", bg = "bg.active", bold = true }
focused_border = { fg = "border.focused" }
unfocused_border = { fg = "border.unfocused" }
success_style = { fg = "success" }
error_style = { fg = "error" }
warning_style = { fg = "warning" }
info_style = { fg = "info" }
dimmed = { fg = "text.dim" }
muted = { fg = "text.muted" }
inline_code = { fg = "success", bg = "bg.code" }

[gradients]
primary = ["accent", "secondary"]
warm = ["orange", "yellow"]
success_gradient = ["green", "secondary"]
error_gradient = ["red", "orange"]
aurora = ["accent", "secondary", "green", "blue", "accent"]
```

Keep the quotes around dotted names. Without them, TOML reads `accent.primary` as a nested table and the file won't load. Colors are always six-digit hex, `#rrggbb`.

To keep a transparent terminal transparent, write `"bg.base" = "terminal(bg)"`. See [Terminal Colors](./terminal-colors.md).

## Loading Custom Themes

```rust no_run
use opaline::{OpalineError, load_from_file, load_from_str};

fn main() -> Result<(), OpalineError> {
    // From a file (paths are used as given; expand `~` yourself first)
    let theme = load_from_file("themes/custom.toml")?;

    // From a string: embedded, fetched, or typed into an editor
    let theme = load_from_str("[meta]\nname = \"Tiny\"", None)?;

    Ok(())
}
```

## Theme Discovery

With the `discovery` feature, users drop theme files into a config directory and your app finds them. Opaline looks in two places, one shared by every Opaline app and one that belongs to yours:

| Platform | Shared                                          | App-specific, for `"myapp"`                   |
| -------- | ----------------------------------------------- | --------------------------------------------- |
| Linux    | `~/.config/opaline/themes/`                     | `~/.config/myapp/themes/`                     |
| macOS    | `~/Library/Application Support/opaline/themes/` | `~/Library/Application Support/myapp/themes/` |
| Windows  | `%APPDATA%\opaline\themes\`                     | `%APPDATA%\myapp\themes\`                     |

Linux honors `$XDG_CONFIG_HOME`. Opaline never creates these directories, and it doesn't look in subdirectories.

```rust
use opaline::{app_theme_dirs, list_available_themes_for_app};

// Both directories, for showing users where themes go
for dir in app_theme_dirs("myapp") {
    println!("looking in {}", dir.display());
}

// Builtins plus everything found on disk
for info in list_available_themes_for_app("myapp") {
    println!("{}: {info}", info.name);
}
```

`info.load()` turns an entry into a `Theme`. With `global-state` as well, `load_theme_by_name_for_app("my-theme", "myapp")` finds a theme by id and makes it the active one. Plain `load_by_name()` only knows the builtins.

A file's id is its name without `.toml`, with underscores turned into hyphens: `my_theme.toml` is `my-theme`. Builtin ids work the same way, so a user's `rose_pine.toml` or `rose-pine.toml` replaces Rose Pine. When ids collide, your app's directory beats the shared one, and both beat the builtins. A file with errors is left out of the list; loading it by id returns the error.

Colors for git status, diffs, or view modes belong in the app, not the theme file. [Derive them](./derivation) from the core tokens so they work with every theme.

## Validation

Loading a theme checks everything the file says:

- **Unknown name**: a token, style, or gradient stop refers to something the file doesn't define
- **Circular reference**: tokens form a cycle (`a → b → a`)
- **Invalid hex**: a color isn't `#rrggbb`
- **Unknown key**: a typo such as `colour = "dark"` in `[meta]`, or an unsupported style modifier

It can't tell you what the file leaves out. A missing token loads without complaint and shows up as neutral gray, so check against the contract before you ship a theme:

```rust no_run
use opaline::names::{styles, tokens};
use opaline::{OpalineError, load_from_file};

fn main() -> Result<(), OpalineError> {
    let theme = load_from_file("themes/custom.toml")?;

    println!("missing tokens: {:?}", theme.missing_tokens(tokens::ALL));
    println!("missing styles: {:?}", theme.missing_styles(styles::ALL));
    Ok(())
}
```

The same check catches typos in your app. Put the names you use in a list and assert in a test that `missing_tokens()` comes back empty.

`gradient_names()` and `has_gradient()` cover the gradients the same way. The full list is in the [Token Contract](../reference/tokens).

## Tips

- **Start from an existing theme.** Copy a [builtin TOML](https://github.com/hyperb1iss/opaline/tree/main/src/builtins) and modify colors.
- **Use descriptive palette names.** `sumi_ink3` is better than `bg3` for readability.
- **Set `variant`.** It defaults to `"dark"`, and apps and the egui adapter read it to choose light or dark chrome.
- **Keep gradients harmonious.** Adjacent stops should blend smoothly.
