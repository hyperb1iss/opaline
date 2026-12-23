#![cfg(feature = "cli")]

use colored::Color;
use opaline::{
    ColorDepth, ColoredExt, OpalineColor, OpalineStyle, TerminalColor, Theme, ThemeCliExt,
};

const PURPLE: OpalineColor = OpalineColor::new(225, 53, 255);
const NIGHT: OpalineColor = OpalineColor::new(18, 18, 24);

fn theme() -> Theme {
    Theme::builder("CLI")
        .token("accent.primary", PURPLE)
        .token("bg.base", NIGHT)
        .build()
}

/// What `colored` is given for a color when no depth is set. It would round
/// 24-bit color down to 16 unless COLORTERM allows it.
fn shown(c: OpalineColor) -> Color {
    let rgb = std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit");
    match c.at_depth(ColorDepth::Ansi256) {
        TerminalColor::Indexed(n) if !rgb => Color::AnsiColor(n),
        _ => Color::TrueColor {
            r: c.r,
            g: c.g,
            b: c.b,
        },
    }
}

/// Runs the rest of this file with and without COLORTERM.
#[test]
fn both_kinds_of_terminal_are_covered() {
    const CHILD: &str = "OPALINE_CLI_TESTS_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    let tests = std::env::current_exe().expect("test binary");
    for colorterm in ["truecolor", "24bit", ""] {
        let output = std::process::Command::new(&tests)
            .env(CHILD, "1")
            .env("COLORTERM", colorterm)
            .output()
            .expect("run tests");
        assert!(
            output.status.success(),
            "COLORTERM={colorterm:?}\n{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

#[test]
fn colors_apply_to_the_foreground_or_background() {
    let fg = "hi".theme_fg(PURPLE);
    assert_eq!((fg.fgcolor, fg.bgcolor), (Some(shown(PURPLE)), None));

    let bg = "hi".theme_bg(NIGHT);
    assert_eq!((bg.fgcolor, bg.bgcolor), (None, Some(shown(NIGHT))));
}

#[test]
fn styles_apply_colors_and_modifiers() {
    let styled = "hi".theme_style(&OpalineStyle::fg(PURPLE).with_bg(NIGHT).bold());
    assert_eq!(styled.fgcolor, Some(shown(PURPLE)));
    assert_eq!(styled.bgcolor, Some(shown(NIGHT)));
    assert!(styled.style.contains(colored::Styles::Bold));
}

#[test]
fn a_terminal_default_adds_no_color() {
    let default = OpalineColor::terminal_default(NIGHT);
    assert_eq!("hi".theme_fg(default).fgcolor, None);
    assert_eq!("hi".theme_bg(default).bgcolor, None);

    let styled = "hi".theme_style(&OpalineStyle::fg(PURPLE).with_bg(default));
    assert_eq!(styled.fgcolor, Some(shown(PURPLE)));
    assert_eq!(styled.bgcolor, None);
}

#[test]
fn theme_helpers_take_the_name_first() {
    let colored = theme().cli_colored("accent.primary", "important");
    assert_eq!(colored.input, "important");
    assert_eq!(colored.fgcolor, Some(shown(PURPLE)));
    assert_eq!(theme().cli_rgb("accent.primary"), (225, 53, 255));
}

#[cfg(feature = "gradients")]
mod gradients {
    use super::{NIGHT, PURPLE, Theme, ThemeCliExt};
    use opaline::Gradient;

    #[test]
    fn theme_gradient_takes_the_name_first() {
        let gradient = Gradient::new(vec![PURPLE, NIGHT]);
        let theme = Theme::builder("CLI")
            .gradient("fade", gradient.clone())
            .build();
        assert_eq!(
            theme.cli_gradient("fade", "hello"),
            opaline::gradient_string("hello", &gradient)
        );
        assert_eq!(theme.cli_gradient("missing", "hello"), "hello");
    }

    #[test]
    fn gradient_string_keeps_grapheme_clusters_whole() {
        let output = opaline::gradient_string("e\u{301}🙂", &Gradient::new(vec![PURPLE, NIGHT]));
        assert!(output.contains("e\u{301}"));
        assert!(output.contains("🙂"));
    }
}
