# Error Reference

Loading, resolving, and activating themes all fail with `opaline::OpalineError`. It implements `std::error::Error`, so `?` works in functions that return `Box<dyn Error>` or an `anyhow::Result`.

## `OpalineError`

### Variants

| Variant             | Fields               | When                                                                               |
| ------------------- | -------------------- | ---------------------------------------------------------------------------------- |
| `Io`                | `path`, `source`     | The file can't be read                                                             |
| `Parse`             | `path`, `source`     | Bad TOML, a missing `[meta]` or `name`, an unknown key, or an unquoted dotted name |
| `InvalidColor`      | `token`, `source`    | A color isn't `#rrggbb`                                                            |
| `UnresolvedToken`   | `token`, `reference` | A token, style, or gradient stop names something undefined                         |
| `MissingFallback`   | `token`              | `terminal` has no color in parentheses, as in `terminal(#121218)`                  |
| `CircularReference` | `token`, `chain`     | Tokens form a cycle, such as `a → b → a`                                           |
| `ThemeNotFound`     | `name`               | A `load_theme_by_name*` function finds no theme with that id                       |
| `EmptyGradient`     |                      | A gradient has no stops                                                            |

For a style or gradient, `token` says where the problem is: `keyword.fg` or `aurora[2]`.

### Handling

```rust no_run
use opaline::OpalineError;

match opaline::load_from_file("theme.toml") {
    Ok(theme) => println!("Loaded: {}", theme.meta.name),
    Err(OpalineError::Io { source, .. }) => eprintln!("File error: {source}"),
    Err(OpalineError::Parse { source, .. }) => eprintln!("TOML syntax: {source}"),
    Err(OpalineError::InvalidColor { token, .. }) => {
        eprintln!("Bad color in token '{token}'");
    }
    Err(OpalineError::UnresolvedToken { token, reference }) => {
        eprintln!("Token '{token}' references unknown '{reference}'");
    }
    Err(OpalineError::CircularReference { chain, .. }) => {
        eprintln!("Circular: {}", chain.join(" → "));
    }
    Err(e) => eprintln!("Other: {e}"),
}
```

Two lookups report failure differently. `load_by_name()` returns `None` for an unknown id, and `OpalineColor::from_hex()` returns a `ColorParseError`.

### Strict at Load, Forgiving at Runtime

Every reference is checked while loading, so a theme that loads has no dangling names. Looking up a name the theme never defined is not an error:

| Lookup                    | On a miss    | Returns `Option` instead      |
| ------------------------- | ------------ | ----------------------------- |
| `theme.color(name)`       | Neutral gray | `theme.try_color(name)`       |
| `theme.style(name)`       | Empty style  | `theme.try_style(name)`       |
| `theme.gradient(name, t)` | Neutral gray | `theme.try_gradient(name, t)` |
