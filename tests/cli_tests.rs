#![cfg(feature = "cli")]

use colored::Color;
use opaline::{ColoredExt, OpalineColor, OpalineStyle, Theme, ThemeCliExt};

const PURPLE: OpalineColor = OpalineColor::new(225, 53, 255);
const NIGHT: OpalineColor = OpalineColor::new(18, 18, 24);

fn theme() -> Theme {
    Theme::builder("CLI")
        .token("accent.primary", PURPLE)
        .token("bg.base", NIGHT)
        .build()
}

fn truecolor(c: OpalineColor) -> Option<Color> {
    Some(Color::TrueColor {
        r: c.r,
        g: c.g,
        b: c.b,
    })
}

#[test]
fn colors_apply_to_the_foreground_or_background() {
    let fg = "hi".theme_fg(PURPLE);
    assert_eq!((fg.fgcolor, fg.bgcolor), (truecolor(PURPLE), None));

    let bg = "hi".theme_bg(NIGHT);
    assert_eq!((bg.fgcolor, bg.bgcolor), (None, truecolor(NIGHT)));
}

#[test]
fn styles_apply_colors_and_modifiers() {
    let styled = "hi".theme_style(&OpalineStyle::fg(PURPLE).with_bg(NIGHT).bold());
    assert_eq!(styled.fgcolor, truecolor(PURPLE));
    assert_eq!(styled.bgcolor, truecolor(NIGHT));
    assert!(styled.style.contains(colored::Styles::Bold));
}

#[test]
fn theme_helpers_take_the_name_first() {
    let colored = theme().cli_colored("accent.primary", "important");
    assert_eq!(colored.input, "important");
    assert_eq!(colored.fgcolor, truecolor(PURPLE));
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
