use opaline::{ColorParseError, OpalineColor};
use pretty_assertions::assert_eq;

#[test]
fn new_creates_color() {
    let c = OpalineColor::new(255, 128, 0);
    assert_eq!(c.r, 255);
    assert_eq!(c.g, 128);
    assert_eq!(c.b, 0);
}

#[test]
fn from_hex_valid() {
    let c = OpalineColor::from_hex("#e135ff").expect("valid hex");
    assert_eq!(c, OpalineColor::new(225, 53, 255));
}

#[test]
fn from_hex_lowercase() {
    let c = OpalineColor::from_hex("#80ffea").expect("valid hex");
    assert_eq!(c, OpalineColor::new(128, 255, 234));
}

#[test]
fn from_hex_black() {
    let c = OpalineColor::from_hex("#000000").expect("valid hex");
    assert_eq!(c, OpalineColor::new(0, 0, 0));
}

#[test]
fn from_hex_white() {
    let c = OpalineColor::from_hex("#ffffff").expect("valid hex");
    assert_eq!(c, OpalineColor::new(255, 255, 255));
}

#[test]
fn from_hex_non_ascii_returns_error_instead_of_panicking() {
    // 7 bytes but only 6 chars: byte-index slicing would land mid-char.
    let err = OpalineColor::from_hex("#a\u{e9}000").expect_err("non-ascii is rejected");
    assert!(matches!(err, ColorParseError::InvalidHex(_)));

    // Non-ASCII at every position, including ones that keep the byte length at 7.
    for input in [
        "#\u{e9}\u{e9}000",
        "#00\u{e9}00",
        "#0000\u{e9}",
        "\u{ff03}ff0000",
    ] {
        assert!(
            OpalineColor::from_hex(input).is_err(),
            "{input:?} should not parse"
        );
    }
}

#[test]
fn from_hex_trims_whitespace() {
    let c = OpalineColor::from_hex("  #ff0000  ").expect("valid hex with whitespace");
    assert_eq!(c, OpalineColor::new(255, 0, 0));
}

#[test]
fn from_hex_rejects_short() {
    let err = OpalineColor::from_hex("#fff").expect_err("should fail");
    assert!(matches!(err, ColorParseError::InvalidLength(4)));
}

#[test]
fn from_hex_rejects_no_hash() {
    let err = OpalineColor::from_hex("ff0000").expect_err("should fail");
    assert!(matches!(err, ColorParseError::InvalidLength(_)));
}

#[test]
fn from_hex_rejects_invalid_chars() {
    let err = OpalineColor::from_hex("#gggggg").expect_err("should fail");
    assert!(matches!(err, ColorParseError::InvalidHex(_)));
}

#[test]
fn to_hex_roundtrip() {
    let c = OpalineColor::new(225, 53, 255);
    assert_eq!(c.to_hex(), "#e135ff");
    assert_eq!(OpalineColor::from_hex(&c.to_hex()).expect("roundtrip"), c);
}

#[test]
fn to_rgb_tuple() {
    let c = OpalineColor::new(10, 20, 30);
    assert_eq!(c.to_rgb_tuple(), (10, 20, 30));
}

#[test]
fn display_format() {
    let c = OpalineColor::new(128, 255, 234);
    assert_eq!(format!("{c}"), "#80ffea");
}

#[test]
fn from_str_parses() {
    let c: OpalineColor = "#50fa7b".parse().expect("valid hex via FromStr");
    assert_eq!(c, OpalineColor::new(80, 250, 123));
}

#[test]
fn default_is_fallback() {
    assert_eq!(OpalineColor::default(), OpalineColor::FALLBACK);
    assert_eq!(OpalineColor::default(), OpalineColor::new(128, 128, 128));
}

#[test]
fn lerp_at_zero() {
    let a = OpalineColor::new(0, 0, 0);
    let b = OpalineColor::new(255, 255, 255);
    assert_eq!(a.lerp(b, 0.0), a);
}

#[test]
fn lerp_at_one() {
    let a = OpalineColor::new(0, 0, 0);
    let b = OpalineColor::new(255, 255, 255);
    assert_eq!(a.lerp(b, 1.0), b);
}

#[test]
fn lerp_midpoint() {
    let a = OpalineColor::new(0, 0, 0);
    let b = OpalineColor::new(254, 254, 254);
    let mid = a.lerp(b, 0.5);
    assert_eq!(mid, OpalineColor::new(127, 127, 127));
}

#[test]
fn lerp_clamps_below_zero() {
    let a = OpalineColor::new(100, 100, 100);
    let b = OpalineColor::new(200, 200, 200);
    assert_eq!(a.lerp(b, -1.0), a);
}

#[test]
fn lerp_clamps_above_one() {
    let a = OpalineColor::new(100, 100, 100);
    let b = OpalineColor::new(200, 200, 200);
    assert_eq!(a.lerp(b, 2.0), b);
}

// ── Contrast ─────────────────────────────────────────────────────────────

#[test]
fn contrast_ratio_matches_wcag_reference_values() {
    let (black, white) = (OpalineColor::BLACK, OpalineColor::WHITE);
    assert!((black.contrast_ratio(white) - 21.0).abs() < 0.01);
    assert!((white.contrast_ratio(white) - 1.0).abs() < f32::EPSILON);

    // #767676 is the lightest gray that passes AA on white; #777777 just misses.
    let passes = OpalineColor::new(0x76, 0x76, 0x76);
    let misses = OpalineColor::new(0x77, 0x77, 0x77);
    assert!(passes.contrast_ratio(white) >= 4.5);
    assert!(misses.contrast_ratio(white) < 4.5);
    assert!((passes.contrast_ratio(white) - white.contrast_ratio(passes)).abs() < f32::EPSILON);
}

#[test]
fn ensure_contrast_leaves_a_passing_color_alone() {
    let text = OpalineColor::new(0xf8, 0xf8, 0xf2);
    assert_eq!(text.ensure_contrast(OpalineColor::BLACK, 4.5), text);
}

#[test]
fn ensure_contrast_moves_no_further_than_it_must() {
    let dark_bg = OpalineColor::new(0x1a, 0x1b, 0x26);
    let light_bg = OpalineColor::new(0xfd, 0xf6, 0xe3);
    let dim = OpalineColor::new(0x56, 0x5f, 0x89);

    let on_dark = dim.ensure_contrast(dark_bg, 4.5);
    assert!(on_dark.luminance() > dim.luminance());
    assert!((4.5..4.7).contains(&on_dark.contrast_ratio(dark_bg)));

    let pale = OpalineColor::new(0x93, 0xa1, 0xa1);
    let on_light = pale.ensure_contrast(light_bg, 4.5);
    assert!(on_light.luminance() < pale.luminance());
    assert!((4.5..4.7).contains(&on_light.contrast_ratio(light_bg)));
}

#[test]
fn ensure_contrast_returns_the_best_extreme_when_the_target_is_impossible() {
    let mid = OpalineColor::new(0x77, 0x77, 0x77);
    let result = OpalineColor::new(0x80, 0x80, 0x80).ensure_contrast(mid, 7.0);
    assert_eq!(result, OpalineColor::BLACK);
}

// ── Terminal default ────────────────────────────────────────────────────

const CLEAR: OpalineColor = OpalineColor::terminal_default(OpalineColor::new(18, 18, 24));

#[test]
fn terminal_default_is_not_its_fallback() {
    let night = OpalineColor::new(18, 18, 24);
    assert!(CLEAR.is_terminal_default());
    assert!(!night.is_terminal_default());
    assert_ne!(CLEAR, night);
    assert_eq!(CLEAR.to_rgb(), night);
    assert_eq!(CLEAR.to_hex(), "#121218");
}

#[test]
fn color_math_on_a_terminal_default_uses_the_fallback() {
    let night = CLEAR.to_rgb();
    let white = OpalineColor::WHITE;
    // Even a mix that changes nothing is a real color.
    assert_eq!(CLEAR.lerp(white, 0.0), night);
    assert_eq!(white.lerp(CLEAR, 1.0), night);
    assert_eq!(CLEAR.lighten(0.4), night.lighten(0.4));
    assert_eq!(CLEAR.desaturate(0.4), night.desaturate(0.4));
    // Already passes, but only the fallback is known to.
    assert_eq!(CLEAR.ensure_contrast(white, 4.5), night);
    assert!((white.contrast_ratio(CLEAR) - white.contrast_ratio(night)).abs() < f32::EPSILON);
}

#[test]
fn colors_survive_serialization() {
    let json = |c: OpalineColor| serde_json::to_string(&c).expect("serializes");
    // Every field, every time: bincode and postcard read them by position.
    assert_eq!(
        json(CLEAR.to_rgb()),
        r#"{"r":18,"g":18,"b":24,"terminal_default":false}"#
    );
    // Saved before the field existed.
    let old: OpalineColor = serde_json::from_str(r#"{"r":18,"g":18,"b":24}"#).expect("parses");
    assert_eq!(old, CLEAR.to_rgb());

    for color in [CLEAR, CLEAR.to_rgb()] {
        let back: OpalineColor = serde_json::from_str(&json(color)).expect("parses");
        assert_eq!(back, color);
    }
}
