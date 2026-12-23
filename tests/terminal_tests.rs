use opaline::{ColorDepth, OpalineColor, TerminalColor};

fn hex(s: &str) -> OpalineColor {
    s.parse().expect("hex")
}

// ── Detection ───────────────────────────────────────────────────────────

fn detect(vars: &[(&str, &str)]) -> ColorDepth {
    ColorDepth::from_env(|name| {
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_string())
    })
}

#[test]
fn colorterm_beats_term() {
    for value in ["truecolor", "24bit"] {
        assert_eq!(
            detect(&[("COLORTERM", value), ("TERM", "xterm-256color")]),
            ColorDepth::TrueColor
        );
    }
    assert_eq!(
        detect(&[("COLORTERM", "yes"), ("TERM", "xterm-256color")]),
        ColorDepth::Ansi256
    );
}

#[test]
fn term_decides_when_colorterm_is_missing() {
    for (term, depth) in [
        ("xterm-256color", ColorDepth::Ansi256),
        ("tmux-256color", ColorDepth::Ansi256),
        ("xterm", ColorDepth::Ansi16),
        ("linux", ColorDepth::Ansi16),
        ("dumb", ColorDepth::NoColor),
        // What these terminals send over SSH.
        ("xterm-ghostty", ColorDepth::TrueColor),
        ("xterm-kitty", ColorDepth::TrueColor),
        ("alacritty", ColorDepth::TrueColor),
        ("xterm-direct", ColorDepth::TrueColor),
        ("wezterm", ColorDepth::TrueColor),
        ("foot", ColorDepth::TrueColor),
    ] {
        assert_eq!(detect(&[("TERM", term)]), depth, "{term}");
    }
}

#[test]
fn a_dumb_terminal_is_dumb_whatever_it_inherits() {
    for inherited in [("COLORTERM", "truecolor"), ("WT_SESSION", "1b2c")] {
        assert_eq!(detect(&[inherited, ("TERM", "dumb")]), ColorDepth::NoColor);
    }
}

#[test]
fn gnu_screen_does_not_get_the_outer_terminals_truecolor() {
    let outer = ("COLORTERM", "truecolor");
    for (term, depth) in [
        ("screen", ColorDepth::Ansi16),
        ("screen-256color", ColorDepth::Ansi256),
        ("screen.xterm-ghostty", ColorDepth::Ansi16),
    ] {
        assert_eq!(detect(&[outer, ("TERM", term)]), depth, "{term}");
        assert_eq!(
            detect(&[outer, ("TERM", term), ("TERM_PROGRAM", "tmux")]),
            ColorDepth::TrueColor,
            "tmux as {term}"
        );
    }
}

#[test]
fn no_color_wins_unless_it_is_empty() {
    let truecolor = ("COLORTERM", "truecolor");
    assert_eq!(detect(&[("NO_COLOR", "1"), truecolor]), ColorDepth::NoColor);
    assert_eq!(
        detect(&[("NO_COLOR", ""), truecolor]),
        ColorDepth::TrueColor
    );
}

#[test]
fn windows_is_truecolor_without_saying_so() {
    let wsl = [("WT_SESSION", "1b2c"), ("TERM", "xterm-256color")];
    assert_eq!(detect(&wsl), ColorDepth::TrueColor);

    let silent = if cfg!(windows) {
        ColorDepth::TrueColor
    } else {
        ColorDepth::Ansi16
    };
    assert_eq!(detect(&[]), silent);
}

// ── Mapping ─────────────────────────────────────────────────────────────

/// The RGB value xterm gives palette entries 16 to 255.
fn xterm(n: u8) -> OpalineColor {
    if n >= 232 {
        let v = 8 + 10 * (n - 232);
        return OpalineColor::new(v, v, v);
    }
    let level = |i: u8| if i == 0 { 0 } else { 55 + 40 * i };
    let n = n - 16;
    OpalineColor::new(level(n / 36), level(n / 6 % 6), level(n % 6))
}

fn distance(a: OpalineColor, b: OpalineColor) -> u32 {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b)]
        .iter()
        .map(|&(x, y)| u32::from(x.abs_diff(y)).pow(2))
        .sum()
}

#[test]
fn the_256_color_match_is_the_nearest_there_is() {
    // Both sides of every rounding boundary, against a search of every entry.
    let steps = || {
        [
            0, 12, 13, 47, 48, 95, 114, 115, 128, 154, 155, 194, 195, 234, 235, 246, 247, 255,
        ]
        .into_iter()
    };
    for r in steps() {
        for g in steps() {
            for b in steps() {
                let color = OpalineColor::new(r, g, b);
                let TerminalColor::Indexed(n) = color.at_depth(ColorDepth::Ansi256) else {
                    panic!("{color} is not indexed");
                };
                let best = (16..=255u8)
                    .map(|n| distance(color, xterm(n)))
                    .min()
                    .expect("entries");
                assert_eq!(distance(color, xterm(n)), best, "{color} as {n}");
            }
        }
    }
}

#[test]
fn sixteen_colors_keep_the_hue() {
    for (color, ansi) in [
        // Pastels whose nearest RGB match would be white.
        ("#f38ba8", 9),
        ("#a6e3a1", 10),
        ("#f9e2af", 11),
        ("#cba6f7", 13),
        // An orange warning reads as yellow, not red.
        ("#ffb86c", 11),
        ("#cb4b16", 1),
        ("#7aa2f7", 12),
        ("#4385be", 12),
        ("#80ffea", 14),
        // Pinks just short of red wrap around to magenta.
        ("#ff79c6", 13),
        // The darkest orange warning, next to a red.
        ("#fc9867", 11),
        ("#fc6067", 9),
        // Dark tinted backgrounds are black, not blue or cyan.
        ("#1a1b26", 0),
        ("#002b36", 0),
        ("#44475a", 8),
        ("#808080", 8),
        ("#c0c0c0", 7),
        ("#ffffff", 15),
    ] {
        assert_eq!(
            hex(color).at_depth(ColorDepth::Ansi16),
            TerminalColor::Ansi(ansi),
            "{color}"
        );
    }
}

#[test]
fn sixteen_color_boundaries() {
    let ansi = |r, g, b| match OpalineColor::new(r, g, b).at_depth(ColorDepth::Ansi16) {
        TerminalColor::Ansi(n) => n,
        other => panic!("{other:?}"),
    };
    for (gray, n) in [(83, 0), (84, 8), (159, 8), (160, 7), (231, 7), (232, 15)] {
        assert_eq!(ansi(gray, gray, gray), n, "gray {gray}");
    }
    // Too dark, then too washed out, to have a hue.
    assert_eq!((ansi(103, 0, 0), ansi(104, 0, 0)), (8, 1));
    assert_eq!((ansi(200, 151, 151), ansi(200, 150, 150)), (7, 1));
    // Normal, then bright. Blue brightens early.
    assert_eq!((ansi(215, 0, 0), ansi(216, 0, 0)), (1, 9));
    assert_eq!((ansi(0, 0, 159), ansi(0, 0, 160)), (4, 12));
    // Either side of each hue boundary, in degrees.
    assert_eq!((ansi(240, 72, 0), ansi(240, 76, 0)), (9, 11)); // 18, 19
    assert_eq!((ansi(220, 240, 0), ansi(216, 240, 0)), (11, 10)); // 65, 66
    assert_eq!((ansi(0, 240, 180), ansi(0, 240, 184)), (10, 14)); // 165, 166
    assert_eq!((ansi(0, 164, 240), ansi(0, 160, 240)), (14, 12)); // 199, 200
    assert_eq!((ansi(56, 0, 240), ansi(60, 0, 240)), (12, 13)); // 254, 255
    assert_eq!((ansi(240, 0, 104), ansi(240, 0, 100)), (13, 9)); // 334, 335
}

#[test]
fn a_terminal_default_stays_one_at_every_depth() {
    let clear = OpalineColor::terminal_default(OpalineColor::BLACK);
    for depth in [
        ColorDepth::TrueColor,
        ColorDepth::Ansi256,
        ColorDepth::Ansi16,
        ColorDepth::NoColor,
    ] {
        assert_eq!(clear.at_depth(depth), TerminalColor::Default);
    }
}

#[cfg(feature = "builtin-themes")]
#[test]
fn builtin_themes_stay_readable_with_fewer_colors() {
    let surfaces = [
        "bg.base",
        "bg.panel",
        "bg.code",
        "bg.highlight",
        "bg.elevated",
        "bg.active",
        "bg.selection",
    ];
    for &(id, _) in opaline::builtins::builtin_names() {
        let theme = opaline::load_by_name(id).expect("builtin");
        for depth in [ColorDepth::Ansi256, ColorDepth::Ansi16] {
            let at = |token: &str| theme.color(token).at_depth(depth);
            for surface in surfaces {
                assert_ne!(
                    at("text.primary"),
                    at(surface),
                    "{id}: text on {surface} at {depth:?}"
                );
            }
            for token in ["text.muted", "text.dim", "code.comment", "code.line_number"] {
                assert_ne!(
                    at(token),
                    at("bg.base"),
                    "{id}: {token} on bg.base at {depth:?}"
                );
            }
        }
        let error = theme.color("error").at_depth(ColorDepth::Ansi16);
        assert!(
            matches!(error, TerminalColor::Ansi(1 | 9)),
            "{id}: error is {error:?}"
        );
    }
}
