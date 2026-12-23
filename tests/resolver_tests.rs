use std::collections::HashMap;

use opaline::error::OpalineError;
use opaline::schema::{StyleDef, ThemeFile, ThemeMeta, ThemeVariant};
use opaline::{OpalineColor, OpalineStyle};

fn minimal_theme_file() -> ThemeFile {
    ThemeFile {
        meta: ThemeMeta {
            name: "Test".to_string(),
            author: None,
            variant: ThemeVariant::Dark,
            version: None,
            description: None,
        },
        palette: HashMap::new(),
        tokens: HashMap::new(),
        styles: HashMap::new(),
        gradients: HashMap::new(),
    }
}

#[test]
fn empty_theme_resolves() {
    let result = opaline::resolver::resolve(&minimal_theme_file());
    assert!(result.is_ok());
}

#[test]
fn palette_resolves_hex() {
    let mut tf = minimal_theme_file();
    tf.palette.insert("red".to_string(), "#ff0000".to_string());

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    assert_eq!(
        resolved.palette.get("red"),
        Some(&OpalineColor::new(255, 0, 0))
    );
}

#[test]
fn palette_rejects_invalid_hex() {
    let mut tf = minimal_theme_file();
    tf.palette
        .insert("bad".to_string(), "not-a-color".to_string());

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::InvalidColor { .. }));
}

#[test]
fn token_references_palette() {
    let mut tf = minimal_theme_file();
    tf.palette
        .insert("purple_500".to_string(), "#e135ff".to_string());
    tf.tokens
        .insert("accent.primary".to_string(), "purple_500".to_string());

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    assert_eq!(
        resolved.tokens.get("accent.primary"),
        Some(&OpalineColor::new(225, 53, 255))
    );
}

#[test]
fn token_references_hex_directly() {
    let mut tf = minimal_theme_file();
    tf.tokens
        .insert("direct".to_string(), "#ff6363".to_string());

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    assert_eq!(
        resolved.tokens.get("direct"),
        Some(&OpalineColor::new(255, 99, 99))
    );
}

#[test]
fn token_chains_to_another_token() {
    let mut tf = minimal_theme_file();
    tf.palette
        .insert("green_400".to_string(), "#50fa7b".to_string());
    tf.tokens
        .insert("success".to_string(), "green_400".to_string());
    tf.tokens
        .insert("accent.success".to_string(), "success".to_string());

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    let expected = OpalineColor::new(80, 250, 123);
    assert_eq!(resolved.tokens.get("success"), Some(&expected));
    assert_eq!(resolved.tokens.get("accent.success"), Some(&expected));
}

#[test]
fn circular_reference_detected() {
    let mut tf = minimal_theme_file();
    tf.tokens.insert("a".to_string(), "b".to_string());
    tf.tokens.insert("b".to_string(), "a".to_string());

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::CircularReference { .. }));
}

#[test]
fn unresolvable_token_returns_error() {
    let mut tf = minimal_theme_file();
    tf.tokens
        .insert("missing".to_string(), "nonexistent".to_string());

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::UnresolvedToken { .. }));
}

#[test]
fn style_resolves_fg_bg() {
    let mut tf = minimal_theme_file();
    tf.palette
        .insert("cyan_400".to_string(), "#80ffea".to_string());
    tf.tokens
        .insert("accent".to_string(), "cyan_400".to_string());
    tf.styles.insert(
        "highlight".to_string(),
        StyleDef {
            fg: Some("accent".to_string()),
            bg: Some("#1e1e28".to_string()),
            bold: true,
            ..StyleDef::default()
        },
    );

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    let style = resolved.styles.get("highlight").expect("style exists");

    assert_eq!(
        *style,
        OpalineStyle::new()
            .with_fg(OpalineColor::new(128, 255, 234))
            .with_bg(OpalineColor::new(30, 30, 40))
            .bold()
    );
}

#[test]
fn style_invalid_hex_returns_invalid_color() {
    let mut tf = minimal_theme_file();
    tf.styles.insert(
        "highlight".to_string(),
        StyleDef {
            fg: Some("#zzzzzz".to_string()),
            ..StyleDef::default()
        },
    );

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::InvalidColor { .. }));
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_resolves_stops() {
    let mut tf = minimal_theme_file();
    tf.palette.insert("red".to_string(), "#ff0000".to_string());
    tf.palette.insert("blue".to_string(), "#0000ff".to_string());
    tf.gradients.insert(
        "test".to_string(),
        vec!["red".to_string(), "blue".to_string()],
    );

    let resolved = opaline::resolver::resolve(&tf).expect("resolves");
    let grad = resolved.gradients.get("test").expect("gradient exists");
    assert_eq!(grad.len(), 2);
    assert_eq!(grad.at(0.0), OpalineColor::new(255, 0, 0));
    assert_eq!(grad.at(1.0), OpalineColor::new(0, 0, 255));
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_invalid_hex_returns_invalid_color() {
    let mut tf = minimal_theme_file();
    tf.gradients.insert(
        "broken".to_string(),
        vec!["#zzzzzz".to_string(), "#0000ff".to_string()],
    );

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::InvalidColor { .. }));
}

#[cfg(feature = "gradients")]
#[test]
fn empty_gradient_returns_error() {
    let mut tf = minimal_theme_file();
    tf.gradients.insert("empty".to_string(), vec![]);

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::EmptyGradient));
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_with_unresolvable_stops_returns_error() {
    let mut tf = minimal_theme_file();
    tf.gradients.insert(
        "broken".to_string(),
        vec!["nonexistent1".to_string(), "nonexistent2".to_string()],
    );

    let err = opaline::resolver::resolve(&tf).expect_err("should fail");
    assert!(matches!(err, OpalineError::UnresolvedToken { .. }));
}

// ── terminal(...) ───────────────────────────────────────────────────────

fn terminal_theme(token: &str) -> Result<opaline::Theme, OpalineError> {
    let toml = format!(
        r##"
[meta]
name = "Clear"

[palette]
night = "#121218"

[tokens]
"bg.base" = "{token}"
"bg.panel" = "bg.base"

[styles]
panel = {{ fg = "terminal(#f8f8f2)", bg = "bg.panel" }}
"##
    );
    opaline::load_from_str(&toml, None)
}

#[test]
fn terminal_takes_a_hex_a_palette_name_or_a_token() {
    let night = OpalineColor::terminal_default(OpalineColor::new(18, 18, 24));
    for value in [
        "terminal(#121218)",
        "terminal(night)",
        " terminal( night ) ",
    ] {
        let theme = terminal_theme(value).expect(value);
        assert_eq!(theme.color("bg.base"), night, "{value}");
        // A token that points at it is the terminal's too.
        assert_eq!(theme.color("bg.panel"), night, "{value}");
        assert_eq!(theme.style("panel").bg, Some(night), "{value}");
        assert_eq!(
            theme.style("panel").fg,
            Some(OpalineColor::terminal_default(OpalineColor::new(
                248, 248, 242
            )))
        );
    }

    let theme = opaline::load_from_str(
        "[meta]\nname = \"T\"\n[tokens]\nsolid = \"#121218\"\nclear = \"terminal(solid)\"\n",
        None,
    )
    .expect("token inside terminal()");
    assert_eq!(theme.color("clear"), night);
    assert_eq!(theme.color("solid"), night.to_rgb());
}

#[test]
fn terminal_mistakes_are_errors() {
    for value in ["terminal", "terminal()", "terminal(night"] {
        let err = terminal_theme(value).expect_err(value);
        assert_eq!(
            err.to_string(),
            "'bg.base' needs a fallback color: terminal(#rrggbb) or terminal(name)",
            "{value}"
        );
    }
    let err = terminal_theme("terminal(nope)").expect_err("unknown name");
    assert!(
        matches!(&err, OpalineError::UnresolvedToken { reference, .. } if reference == "nope"),
        "{err}"
    );
    let err = terminal_theme("terminal(#12)").expect_err("short hex");
    assert!(matches!(err, OpalineError::InvalidColor { .. }), "{err}");
    let err = terminal_theme("terminal(bg.panel)").expect_err("cycle");
    assert!(
        matches!(err, OpalineError::CircularReference { .. }),
        "{err}"
    );
}
