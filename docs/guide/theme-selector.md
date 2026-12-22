# ThemeSelector Widget

Opaline ships a ready-to-use theme picker widget for Ratatui apps. It provides a searchable, scrollable theme list with a live color preview pane so users see exactly how each theme looks before committing.

## Feature Flag

The widget requires the `widgets` feature:

```toml
[dependencies]
opaline = { version = "0.4", features = ["widgets"] }
```

This enables `global-state`, `builtin-themes`, and the `ratatui` adapter automatically, and pulls in full `ratatui` (with crossterm) rather than just `ratatui-core`.

Add the `discovery` feature and the picker also lists themes from the [shared theme directory](./custom-themes#theme-discovery), where a user's `dracula.toml` replaces the builtin `dracula`. For themes your app ships or keeps in its own directory, see [Choosing the themes](#choosing-the-themes).

## Quick Start

A complete app: `t` opens the picker, `q` quits.

```rust no_run
use std::io;

use opaline::{ThemeSelector, ThemeSelectorAction, ThemeSelectorState, current};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::{Block, Clear, Paragraph};

fn main() -> io::Result<()> {
    if let Some(id) = ratatui::run(run)? {
        println!("save this in your config: {id}");
    }
    Ok(())
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<Option<String>> {
    let mut picker: Option<ThemeSelectorState> = None;
    let mut chosen = None;

    loop {
        terminal.draw(|frame| {
            let theme = current(); // the active global theme
            let block = Block::bordered().border_style(theme.style("focused_border"));
            let text = theme.text("keyword", "t: pick a theme   q: quit");
            frame.render_widget(Paragraph::new(text).block(block), frame.area());

            if let Some(state) = &mut picker {
                frame.render_widget(Clear, frame.area());
                frame.render_stateful_widget(ThemeSelector::new(), frame.area(), state);
            }
        })?;

        let Event::Key(key) = event::read()? else {
            continue;
        };

        if let Some(state) = &mut picker {
            match state.handle_key(key) {
                ThemeSelectorAction::Select(id) => {
                    chosen = Some(id); // the theme is already applied
                    picker = None;
                }
                ThemeSelectorAction::Cancel => picker = None, // original theme restored
                _ => {}
            }
        } else if key.is_press() {
            match key.code {
                KeyCode::Char('t') => picker = Some(ThemeSelectorState::with_current_selected()),
                KeyCode::Char('q') => return Ok(chosen),
                _ => {}
            }
        }
    }
}
```

The widget doesn't erase what is underneath it, so render `Clear` first when it opens over other content. To restore a saved choice, call `load_theme_by_name(&id)` at startup.

## Types

### `ThemeSelectorAction`

Returned by `handle_key()`:

| Variant          | Meaning                                |
| ---------------- | -------------------------------------- |
| `Navigate`       | Cursor moved, live preview applied     |
| `Select(String)` | Enter pressed; contains the theme's id |
| `Cancel`         | Esc pressed; original theme restored   |
| `FilterChanged`  | Filter text changed, list recomputed   |
| `Noop`           | Key not handled by the selector        |

### `ThemeSelectorState`

Owns all widget state. Creating one loads every theme so previews are instant, so do it when the picker opens and drop it on close.

```rust
use opaline::{Theme, ThemeSelectorState};

fn derive_tokens(theme: &mut Theme) {
    let bg = theme.color("bg.base");
    theme.register_default_token("sidebar.bg", bg.lerp(theme.color("accent.primary"), 0.05));
}

// Starts at the top of the list
let state = ThemeSelectorState::new();

// Starts on the active global theme
let state = ThemeSelectorState::with_current_selected();

// Adds your app's tokens to every preview
let state = ThemeSelectorState::with_current_selected().with_derive(derive_tokens);
```

Pass the same function you use for [app-level derivation](./derivation.md). Without it, previews show your own tokens as neutral gray.

**Methods:**

- `handle_key(KeyEvent) -> ThemeSelectorAction`: process keyboard input
- `select_current() -> Self`: start on the active global theme
- `restore_original()`: put back the theme that was active on open, for apps that close the picker without Esc
- `selected_theme() -> Option<&ThemeInfo>`: currently highlighted theme's metadata
- `filter() -> &str`: current filter text

#### Choosing the themes

`from_themes()` takes `(id, theme)` pairs and lists exactly those. Use it to offer themes your app bundles, with or without the builtins:

```rust
use opaline::{OpalineError, ThemeSelectorState, list_available_themes, load_from_str};

fn picker() -> Result<ThemeSelectorState, OpalineError> {
    // In an app this would be include_str!("../themes/house.toml")
    let house = load_from_str("[meta]\nname = \"House Style\"", None)?;

    let available = list_available_themes()
        .into_iter()
        .filter_map(|info| Some((info.name.clone(), info.load()?)));

    Ok(ThemeSelectorState::from_themes(
        available.chain([("house-style".to_string(), house)]),
    )
    .select_current())
}
```

With `discovery`, swap in `list_available_themes_for_app("myapp")` to include your app's own theme directory. The id you pass is the id `Select` returns.

### `ThemeSelector`

The stateful widget. Implements `StatefulWidget`.

```rust
use opaline::ThemeSelector;

let widget = ThemeSelector::new().title("Pick a Color Scheme");
```

## Layout

Two panes, here filtered to "cat":

```text
┌ Select Theme ────────────────────────────────────────────────┐
│ Filter: cat█                     │                           │
│                                  │ Catppuccin Frappé         │
│ Dark Themes                      │ by Catppuccin             │
│  > Catppuccin Frappé             │                           │
│    Catppuccin Macchiato          │ Soothing pastel theme for │
│    Catppuccin Mocha              │ the high-spirited         │
│ Light Themes                     │                           │
│    Catppuccin Latte ☀            │ Dark                      │
│                                  │                           │
│                                  │ ██ ██ ██ ██ ██ ██         │
│                                  │ ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀      │
│                                  │                           │
│ ↑↓ nav  Enter select  Esc cancel │                           │
└──────────────────────────────────────────────────────────────┘
```

- **Left pane (55%)**: filter input and a scrollable list, dark themes first
- **Right pane (45%)**: name, author, description, and variant, then swatches for the three accents, success, warning, and error, and the `primary` gradient

It needs at least 22 columns by 8 rows. Anything smaller draws only the border.

## Keyboard Controls

| Key           | Action                          |
| ------------- | ------------------------------- |
| `↑`, `Ctrl+P` | Move cursor up                  |
| `↓`, `Ctrl+N` | Move cursor down                |
| `Enter`       | Confirm selection               |
| `Esc`         | Cancel (restore original theme) |
| Any character | Append to filter                |
| `Backspace`   | Delete last filter character    |

The filter matches theme names and authors, ignoring case. Letters always go to the filter, so `j` and `k` type rather than move. Every other Ctrl, Alt, or Super chord returns `Noop` and stays available to your app.

## Live Preview

Moving the cursor or typing in the filter sets the highlighted theme as the global theme, so everything your app draws from `current()` changes with it. `Esc` puts back the theme that was active when the state was created.
