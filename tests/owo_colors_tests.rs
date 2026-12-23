#![cfg(feature = "owo-colors")]

use owo_colors::OwoColorize as _;

use opaline::{OpalineColor, OpalineStyle, OwoThemeExt as _, Theme};

#[test]
fn style_to_owo() {
    let s = OpalineStyle::fg(OpalineColor::new(225, 53, 255)).bold();
    let owo: owo_colors::Style = s.into();
    let output = format!("{}", "test".style(owo));
    // Should contain ANSI escape codes
    assert!(output.contains("test"));
    assert!(output.len() > 4);
}

#[test]
fn style_ref_to_owo() {
    let s = OpalineStyle::fg(OpalineColor::new(128, 255, 234)).italic();
    let owo: owo_colors::Style = (&s).into();
    let output = format!("{}", "hello".style(owo));
    assert!(output.contains("hello"));
}

#[test]
fn empty_style_produces_unstyled() {
    let s = OpalineStyle::new();
    let owo: owo_colors::Style = s.into();
    let output = format!("{}", "plain".style(owo));
    assert_eq!(output, "plain");
}

#[test]
fn all_modifiers_applied() {
    let s = OpalineStyle::new()
        .bold()
        .dim()
        .italic()
        .underline()
        .slow_blink()
        .reversed()
        .hidden()
        .crossed_out();
    let owo: owo_colors::Style = s.into();
    let output = format!("{}", "x".style(owo));
    // At minimum should contain escape sequences
    assert!(output.len() > 1);
}

#[test]
fn slow_and_rapid_blink_map_to_distinct_sgr_codes() {
    let slow: owo_colors::Style = OpalineStyle::new().slow_blink().into();
    let rapid: owo_colors::Style = OpalineStyle::new().rapid_blink().into();
    let slow_out = format!("{}", "x".style(slow));
    let rapid_out = format!("{}", "x".style(rapid));

    assert!(
        slow_out.contains("\x1b[5m"),
        "slow blink is SGR 5: {slow_out:?}"
    );
    assert!(
        rapid_out.contains("\x1b[6m"),
        "rapid blink is SGR 6: {rapid_out:?}"
    );
}

#[test]
fn theme_owo_style() {
    let theme = Theme::builder("Test")
        .style(
            "keyword",
            OpalineStyle::fg(OpalineColor::new(225, 53, 255)).bold(),
        )
        .build();

    let style = theme.owo_style("keyword");
    let output = format!("{}", "fn".style(style));
    assert!(output.contains("fn"));
    assert!(output.len() > 2);
}

#[test]
fn theme_owo_fg() {
    let theme = Theme::builder("Test")
        .token("accent.primary", OpalineColor::new(225, 53, 255))
        .build();

    let style = theme.owo_fg("accent.primary");
    let output = format!("{}", "accent".style(style));
    assert!(output.contains("accent"));
}

#[test]
fn theme_owo_bg() {
    let theme = Theme::builder("Test")
        .token("bg.base", OpalineColor::new(18, 18, 24))
        .build();

    let style = theme.owo_bg("bg.base");
    let output = format!("{}", "bg".style(style));
    assert!(output.contains("bg"));
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_string_basic() {
    use opaline::Gradient;

    let gradient = Gradient::new(vec![
        OpalineColor::new(255, 0, 0),
        OpalineColor::new(0, 0, 255),
    ]);

    let output = opaline::adapters::owo_colors::gradient_string("hello", &gradient);
    assert!(output.contains('h'));
    assert!(output.contains('o'));
    // Should have ANSI codes
    assert!(output.len() > 5);
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_string_empty() {
    use opaline::Gradient;

    let gradient = Gradient::new(vec![OpalineColor::new(255, 0, 0)]);
    let output = opaline::adapters::owo_colors::gradient_string("", &gradient);
    assert_eq!(output.len(), 0);
}

#[cfg(feature = "gradients")]
#[test]
fn gradient_string_unicode_grapheme_clusters() {
    use opaline::Gradient;

    let gradient = Gradient::new(vec![
        OpalineColor::new(255, 0, 0),
        OpalineColor::new(0, 0, 255),
    ]);

    let output = opaline::adapters::owo_colors::gradient_string("e\u{301}🙂", &gradient);
    assert!(output.contains("e\u{301}"));
    assert!(output.contains("🙂"));
}

#[test]
fn a_terminal_default_adds_no_color() {
    let default = OpalineColor::terminal_default(OpalineColor::BLACK);
    let theme = Theme::builder("Clear").token("bg.base", default).build();
    assert_eq!("hi".style(theme.owo_fg("bg.base")).to_string(), "hi");
    assert_eq!("hi".style(theme.owo_bg("bg.base")).to_string(), "hi");

    let style = OpalineStyle::fg(default).with_bg(default);
    let output = "hi".style(owo_colors::Style::from(style)).to_string();
    assert_eq!(output, "hi");
}
