use std::collections::HashMap;

use crate::color::OpalineColor;
use crate::error::OpalineError;
#[cfg(feature = "gradients")]
use crate::gradient::Gradient;
use crate::schema::{StyleDef, ThemeFile};
use crate::style::OpalineStyle;

/// Resolved theme data produced by the resolution pipeline.
#[derive(Debug, Clone)]
pub struct ResolvedTheme {
    pub palette: HashMap<String, OpalineColor>,
    pub tokens: HashMap<String, OpalineColor>,
    pub styles: HashMap<String, OpalineStyle>,
    #[cfg(feature = "gradients")]
    pub gradients: HashMap<String, Gradient>,
}

/// Resolve a parsed `ThemeFile` into concrete colors, styles, and gradients.
///
/// The resolution pipeline:
/// 1. **Palette**: Each value must be a literal hex string
/// 2. **Tokens**: Recursive resolution — references palette names, other tokens, or hex.
///    `terminal(<any of those>)` leaves the color to the terminal
/// 3. **Styles**: `fg`/`bg` resolved via tokens → palette → hex
/// 4. **Gradients**: Each stop resolved via tokens → palette → hex
pub fn resolve(theme_file: &ThemeFile) -> Result<ResolvedTheme, OpalineError> {
    let palette = resolve_palette(&theme_file.palette)?;
    let tokens = resolve_tokens(&theme_file.tokens, &palette)?;
    let styles = resolve_styles(&theme_file.styles, &palette, &tokens)?;
    #[cfg(feature = "gradients")]
    let gradients = resolve_gradients(&theme_file.gradients, &palette, &tokens)?;

    Ok(ResolvedTheme {
        palette,
        tokens,
        styles,
        #[cfg(feature = "gradients")]
        gradients,
    })
}

/// Pass 1: Every palette value must be a literal `#rrggbb` hex string.
fn resolve_palette(
    raw: &HashMap<String, String>,
) -> Result<HashMap<String, OpalineColor>, OpalineError> {
    let mut palette = HashMap::with_capacity(raw.len());
    for (name, hex) in raw {
        let color = OpalineColor::from_hex(hex).map_err(|source| OpalineError::InvalidColor {
            token: name.clone(),
            source,
        })?;
        palette.insert(name.clone(), color);
    }
    Ok(palette)
}

/// Pass 2: Recursively resolve tokens. A token value can be:
/// - A `#rrggbb` hex literal
/// - A palette name
/// - Another token name (chains allowed, cycles detected)
fn resolve_tokens(
    raw: &HashMap<String, String>,
    palette: &HashMap<String, OpalineColor>,
) -> Result<HashMap<String, OpalineColor>, OpalineError> {
    let mut resolved: HashMap<String, OpalineColor> = HashMap::with_capacity(raw.len());

    for name in raw.keys() {
        if !resolved.contains_key(name) {
            let mut chain = Vec::new();
            resolve_token(name, raw, palette, &mut resolved, &mut chain)?;
        }
    }

    Ok(resolved)
}

fn resolve_token(
    name: &str,
    raw: &HashMap<String, String>,
    palette: &HashMap<String, OpalineColor>,
    resolved: &mut HashMap<String, OpalineColor>,
    chain: &mut Vec<String>,
) -> Result<OpalineColor, OpalineError> {
    // Already resolved in a previous pass
    if let Some(&color) = resolved.get(name) {
        return Ok(color);
    }

    // Cycle detection — Vec preserves traversal order for readable error messages
    if chain.iter().any(|entry| entry == name) {
        chain.push(name.to_string()); // close the cycle in the output
        return Err(OpalineError::CircularReference {
            token: name.to_string(),
            chain: chain.clone(),
        });
    }
    chain.push(name.to_string());

    let Some(value) = raw.get(name) else {
        // Token references a name not defined anywhere
        return Err(OpalineError::UnresolvedToken {
            token: name.to_string(),
            reference: name.to_string(),
        });
    };

    let color = resolve_token_value(name, value, raw, palette, resolved, chain)?;
    resolved.insert(name.to_string(), color);
    Ok(color)
}

fn resolve_token_value(
    name: &str,
    value: &str,
    raw: &HashMap<String, String>,
    palette: &HashMap<String, OpalineColor>,
    resolved: &mut HashMap<String, OpalineColor>,
    chain: &mut Vec<String>,
) -> Result<OpalineColor, OpalineError> {
    if let Some(fallback) = terminal_fallback(value) {
        resolve_token_value(name, fallback, raw, palette, resolved, chain)
            .map(OpalineColor::terminal_default)
    } else if value.starts_with('#') {
        // Direct hex literal
        OpalineColor::from_hex(value).map_err(|source| OpalineError::InvalidColor {
            token: name.to_string(),
            source,
        })
    } else if let Some(&palette_color) = palette.get(value) {
        // Palette reference
        Ok(palette_color)
    } else if raw.contains_key(value) {
        // Token-to-token reference — recurse
        resolve_token(value, raw, palette, resolved, chain)
    } else {
        // Unresolvable reference — report error so theme authors get feedback
        Err(unresolved(name, value))
    }
}

/// The color inside `terminal(...)`, or `None` for any other value.
fn terminal_fallback(value: &str) -> Option<&str> {
    let inner = value.trim().strip_prefix("terminal(")?.strip_suffix(')')?;
    Some(inner.trim()).filter(|color| !color.is_empty())
}

fn unresolved(site: &str, reference: &str) -> OpalineError {
    let token = site.to_string();
    if reference == "terminal" || reference.starts_with("terminal(") {
        OpalineError::MissingFallback { token }
    } else {
        OpalineError::UnresolvedToken {
            token,
            reference: reference.to_string(),
        }
    }
}

/// Resolve a style color or gradient stop. `site` names it in errors.
fn resolve_color(
    site: &str,
    value: &str,
    palette: &HashMap<String, OpalineColor>,
    tokens: &HashMap<String, OpalineColor>,
) -> Result<OpalineColor, OpalineError> {
    if let Some(fallback) = terminal_fallback(value) {
        resolve_color(site, fallback, palette, tokens).map(OpalineColor::terminal_default)
    } else if value.starts_with('#') {
        OpalineColor::from_hex(value).map_err(|source| OpalineError::InvalidColor {
            token: site.to_string(),
            source,
        })
    } else {
        resolve_named_color_ref(value, palette, tokens).ok_or_else(|| unresolved(site, value))
    }
}

/// Resolve a named color reference from the combined token + palette namespace.
/// Lookup order: tokens → palette → `None`.
fn resolve_named_color_ref(
    reference: &str,
    palette: &HashMap<String, OpalineColor>,
    tokens: &HashMap<String, OpalineColor>,
) -> Option<OpalineColor> {
    tokens
        .get(reference)
        .copied()
        .or_else(|| palette.get(reference).copied())
}

/// Pass 3: Resolve style definitions into concrete `OpalineStyle` values.
fn resolve_styles(
    raw: &HashMap<String, StyleDef>,
    palette: &HashMap<String, OpalineColor>,
    tokens: &HashMap<String, OpalineColor>,
) -> Result<HashMap<String, OpalineStyle>, OpalineError> {
    let mut styles = HashMap::with_capacity(raw.len());

    for (name, def) in raw {
        let color = |field: &str, value: &Option<String>| {
            value
                .as_deref()
                .map(|value| resolve_color(&format!("{name}.{field}"), value, palette, tokens))
                .transpose()
        };
        let fg = color("fg", &def.fg)?;
        let bg = color("bg", &def.bg)?;

        styles.insert(
            name.clone(),
            OpalineStyle {
                fg,
                bg,
                bold: def.bold,
                dim: def.dim,
                italic: def.italic,
                underline: def.underline,
                slow_blink: def.slow_blink,
                rapid_blink: def.rapid_blink,
                reversed: def.reversed,
                hidden: def.hidden,
                crossed_out: def.crossed_out,
            },
        );
    }

    Ok(styles)
}

/// Pass 4: Resolve gradient stop names into color vectors.
#[cfg(feature = "gradients")]
fn resolve_gradients(
    raw: &HashMap<String, Vec<String>>,
    palette: &HashMap<String, OpalineColor>,
    tokens: &HashMap<String, OpalineColor>,
) -> Result<HashMap<String, Gradient>, OpalineError> {
    let mut gradients = HashMap::with_capacity(raw.len());

    for (name, stops) in raw {
        if stops.is_empty() {
            return Err(OpalineError::EmptyGradient);
        }

        let mut colors = Vec::with_capacity(stops.len());
        for (i, stop) in stops.iter().enumerate() {
            let color = resolve_color(&format!("{name}[{i}]"), stop, palette, tokens)?;
            colors.push(color);
        }

        gradients.insert(name.clone(), Gradient::new(colors));
    }

    Ok(gradients)
}
