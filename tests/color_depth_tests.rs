//! The depth is process-wide, so these live in their own binary and run as one
//! test. `cargo test` would otherwise change it under the other adapter tests.
#![cfg(any(
    feature = "ratatui",
    feature = "crossterm",
    feature = "cli",
    feature = "owo-colors",
))]

use opaline::{ColorDepth, OpalineColor, color_depth, set_color_depth};

const PURPLE: OpalineColor = OpalineColor::new(225, 53, 255);

/// One color for each of the 16, in order.
const SIXTEEN: [[u8; 3]; 16] = [
    [0, 0, 0],
    [200, 0, 0],
    [0, 200, 0],
    [200, 200, 0],
    [0, 0, 150],
    [200, 0, 200],
    [0, 200, 200],
    [200, 200, 200],
    [128, 128, 128],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];

#[test]
fn every_terminal_adapter_follows_the_color_depth() {
    assert_eq!(color_depth(), ColorDepth::TrueColor, "default");
    for depth in [
        ColorDepth::Ansi256,
        ColorDepth::Ansi16,
        ColorDepth::NoColor,
        ColorDepth::TrueColor,
    ] {
        set_color_depth(depth);
        assert_eq!(color_depth(), depth);
        #[cfg(feature = "ratatui")]
        ratatui(depth);
        #[cfg(feature = "crossterm")]
        crossterm(depth);
        #[cfg(feature = "cli")]
        cli(depth);
        #[cfg(feature = "owo-colors")]
        owo(depth);
    }

    set_color_depth(ColorDepth::Ansi16);
    for (n, color) in SIXTEEN.into_iter().enumerate() {
        ansi(n, color.into());
    }
}

/// Every adapter names the 16 colors differently, so check what comes out.
fn ansi(n: usize, color: OpalineColor) {
    #[cfg(feature = "ratatui")]
    {
        let names = "Black Red Green Yellow Blue Magenta Cyan Gray DarkGray LightRed LightGreen \
                     LightYellow LightBlue LightMagenta LightCyan White";
        let name = ratatui_core::style::Color::from(color).to_string();
        assert_eq!(Some(name.as_str()), names.split_whitespace().nth(n));
    }
    #[cfg(feature = "crossterm")]
    {
        crossterm::style::force_color_output(true);
        let code = crossterm::style::Colored::ForegroundColor(color.into()).to_string();
        assert_eq!(code, format!("38;5;{n}"));
    }
    #[cfg(any(feature = "cli", feature = "owo-colors"))]
    let sgr = format!("\x1b[{}ma\x1b[0m", if n < 8 { 30 + n } else { 82 + n });
    #[cfg(feature = "cli")]
    {
        use opaline::ColoredExt as _;
        colored::control::set_override(true);
        assert_eq!("a".theme_fg(color).to_string(), sgr);
    }
    #[cfg(feature = "owo-colors")]
    {
        use owo_colors::OwoColorize as _;
        let style = owo_colors::Style::from(opaline::OpalineStyle::fg(color));
        assert_eq!("a".style(style).to_string(), sgr);
    }
}

#[cfg(feature = "ratatui")]
fn ratatui(depth: ColorDepth) {
    use ratatui_core::style::{Color, Style};

    let expected = match depth {
        ColorDepth::TrueColor => Color::Rgb(225, 53, 255),
        ColorDepth::Ansi256 => Color::Indexed(171),
        ColorDepth::Ansi16 => Color::LightMagenta,
        _ => Color::Reset,
    };
    assert_eq!(Color::from(PURPLE), expected);
    let style = Style::from(opaline::OpalineStyle::fg(PURPLE).with_bg(PURPLE));
    assert_eq!((style.fg, style.bg), (Some(expected), Some(expected)));

    #[cfg(feature = "gradients")]
    {
        let solid = opaline::Gradient::new(vec![PURPLE]);
        assert_eq!(
            opaline::gradient_spans("a", &solid)[0].style.fg,
            Some(expected)
        );
    }
}

#[cfg(feature = "crossterm")]
fn crossterm(depth: ColorDepth) {
    use crossterm::style::Color;

    let expected = match depth {
        ColorDepth::TrueColor => Color::Rgb {
            r: 225,
            g: 53,
            b: 255,
        },
        ColorDepth::Ansi256 => Color::AnsiValue(171),
        ColorDepth::Ansi16 => Color::Magenta,
        _ => Color::Reset,
    };
    assert_eq!(Color::from(PURPLE), expected);
}

#[cfg(feature = "cli")]
fn cli(depth: ColorDepth) {
    use colored::Color;
    use opaline::ColoredExt as _;

    let rgb = std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit");
    let expected = match depth {
        ColorDepth::TrueColor if rgb => Some(Color::TrueColor {
            r: 225,
            g: 53,
            b: 255,
        }),
        ColorDepth::TrueColor | ColorDepth::Ansi256 => Some(Color::AnsiColor(171)),
        ColorDepth::Ansi16 => Some(Color::BrightMagenta),
        _ => None,
    };
    assert_eq!("a".theme_fg(PURPLE).fgcolor, expected);
    assert_eq!("a".theme_bg(PURPLE).bgcolor, expected);
}

#[cfg(feature = "owo-colors")]
fn owo(depth: ColorDepth) {
    use owo_colors::{OwoColorize as _, Style};

    let expected = match depth {
        ColorDepth::TrueColor => "\x1b[38;2;225;53;255ma\x1b[0m",
        ColorDepth::Ansi256 => "\x1b[38;5;171ma\x1b[0m",
        ColorDepth::Ansi16 => "\x1b[95ma\x1b[0m",
        _ => "a",
    };
    let style = Style::from(opaline::OpalineStyle::fg(PURPLE));
    assert_eq!("a".style(style).to_string(), expected);

    #[cfg(feature = "gradients")]
    {
        let solid = opaline::Gradient::new(vec![PURPLE]);
        assert_eq!(
            opaline::adapters::owo_colors::gradient_string("a", &solid),
            expected
        );
    }
}
