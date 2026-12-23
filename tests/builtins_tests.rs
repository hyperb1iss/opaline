#![cfg(feature = "builtin-themes")]

use opaline::OpalineColor;
use opaline::builtins;
use opaline::names::{gradients, styles, tokens};
use opaline::schema::ThemeVariant;
use pretty_assertions::assert_eq;
use std::fs;

#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
use std::sync::{Mutex, MutexGuard, OnceLock};

#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
fn global_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().expect("lock")
}

// ── SilkCircuit Neon (default) ───────────────────────────────────────────

#[test]
fn silkcircuit_neon_loads() {
    let theme = builtins::silkcircuit_neon();
    assert_eq!(theme.meta.name, "SilkCircuit Neon");
    assert_eq!(theme.meta.variant, ThemeVariant::Dark);
    assert_eq!(theme.meta.author.as_deref(), Some("hyperb1iss"));
}

#[test]
fn silkcircuit_neon_accent_colors() {
    let theme = builtins::silkcircuit_neon();
    assert_eq!(
        theme.color("accent.primary"),
        OpalineColor::new(225, 53, 255)
    );
    assert_eq!(
        theme.color("accent.secondary"),
        OpalineColor::new(128, 255, 234)
    );
}

#[test]
fn silkcircuit_neon_keyword_style_is_bold_purple() {
    let theme = builtins::silkcircuit_neon();
    let kw = theme.style("keyword");
    assert_eq!(kw.fg, Some(OpalineColor::new(225, 53, 255)));
    assert!(kw.bold);
}

#[cfg(feature = "gradients")]
#[test]
fn silkcircuit_neon_has_gradients() {
    let theme = builtins::silkcircuit_neon();
    assert!(theme.has_gradient("primary"));
    assert!(theme.has_gradient("warm"));
    assert!(theme.has_gradient("aurora"));
}

#[cfg(feature = "gradients")]
#[test]
fn silkcircuit_neon_primary_gradient_endpoints() {
    let theme = builtins::silkcircuit_neon();
    assert_eq!(
        theme.gradient("primary", 0.0),
        OpalineColor::new(225, 53, 255)
    );
    assert_eq!(
        theme.gradient("primary", 1.0),
        OpalineColor::new(128, 255, 234)
    );
}

// ── Every builtin loads without panic ────────────────────────────────────

#[test]
fn all_builtins_load() {
    for &(id, display) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id)
            .unwrap_or_else(|| panic!("builtin '{id}' ({display}) failed to load"));
        assert_eq!(theme.meta.name, display, "display name mismatch for {id}");
    }
}

#[test]
fn builtin_count_is_39() {
    assert_eq!(builtins::builtin_names().len(), builtins::BUILTIN_COUNT);
    assert_eq!(builtins::BUILTIN_COUNT, 39);
}

// ── Token contract: every builtin has the required semantic tokens ────────

#[test]
fn contract_sizes_match_documentation() {
    assert_eq!(tokens::ALL.len(), 28);
    assert_eq!(styles::ALL.len(), 14);
    assert_eq!(gradients::ALL.len(), 5);
}

#[test]
fn all_builtins_have_required_tokens() {
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        for &token in tokens::ALL {
            assert!(
                theme.has_token(token),
                "theme '{id}' missing required token: {token}"
            );
        }
    }
}

const FORBIDDEN_LEGACY_TOKENS: &[&str] = &[
    "git.staged",
    "git.modified",
    "git.untracked",
    "git.deleted",
    "diff.added",
    "diff.removed",
    "diff.hunk",
    "diff.context",
    "code.hash",
    "code.path",
    "mode.active",
    "mode.inactive",
    "mode.hover",
];

const FORBIDDEN_LEGACY_STYLES: &[&str] = &[
    "file_path",
    "file_path_bold",
    "commit_hash",
    "mode_active",
    "mode_inactive",
    "mode_hover",
    "git_staged",
    "git_modified",
    "git_untracked",
    "git_deleted",
    "diff_added",
    "diff_removed",
    "diff_hunk",
    "diff_context",
    "author",
    "timestamp",
];

#[test]
fn all_builtins_have_required_styles() {
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        for &style in styles::ALL {
            assert!(
                theme.has_style(style),
                "theme '{id}' missing required style: {style}"
            );
        }
    }
}

#[test]
fn builtins_do_not_embed_legacy_app_tokens_or_styles() {
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");

        for &token in FORBIDDEN_LEGACY_TOKENS {
            assert!(
                !theme.has_token(token),
                "theme '{id}' should not embed legacy app token: {token}"
            );
        }

        for &style in FORBIDDEN_LEGACY_STYLES {
            assert!(
                !theme.has_style(style),
                "theme '{id}' should not embed legacy app style: {style}"
            );
        }
    }
}

#[cfg(feature = "gradients")]
#[test]
fn all_builtins_have_required_gradients() {
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        for &gradient in gradients::ALL {
            assert!(
                theme.has_gradient(gradient),
                "theme '{id}' missing required gradient: {gradient}"
            );
        }
    }
}

// ── Upstream fidelity ────────────────────────────────────────────────────

/// Catppuccin defines `base` as the main background and `mantle` as the
/// secondary-pane color. Every flavor must map the contract the same way
/// so an app painted with `bg.base` matches a Catppuccin terminal.
#[test]
fn catppuccin_flavors_map_base_to_main_background() {
    let expected = [
        ("catppuccin-mocha", "#1e1e2e", "#181825", "#11111b"),
        ("catppuccin-macchiato", "#24273a", "#1e2030", "#181926"),
        ("catppuccin-frappe", "#303446", "#292c3c", "#232634"),
        ("catppuccin-latte", "#eff1f5", "#e6e9ef", "#dce0e8"),
    ];
    for (id, base, mantle, crust) in expected {
        let theme = builtins::load_by_name(id).expect("loads");
        assert_eq!(theme.color("bg.base").to_hex(), base, "{id} bg.base");
        assert_eq!(theme.color("bg.panel").to_hex(), mantle, "{id} bg.panel");
        assert_eq!(theme.color("bg.code").to_hex(), crust, "{id} bg.code");
    }
}

// ── Variant correctness ──────────────────────────────────────────────────

/// Upstream's editor background for every builtin. An app paints `bg.base`
/// first, so a wrong value here is the difference between sitting flush in the
/// user's terminal and floating on a slightly different rectangle.
const CANVASES: &[(&str, &str)] = &[
    ("ayu-dark", "#10141c"),
    ("ayu-light", "#fcfcfc"),
    ("ayu-mirage", "#242936"),
    ("catppuccin-frappe", "#303446"),
    ("catppuccin-latte", "#eff1f5"),
    ("catppuccin-macchiato", "#24273a"),
    ("catppuccin-mocha", "#1e1e2e"),
    ("dracula", "#282a36"),
    ("everforest-dark", "#2d353b"),
    ("everforest-light", "#fdf6e3"),
    ("flexoki-dark", "#100f0f"),
    ("flexoki-light", "#fffcf0"),
    ("github-dark-dimmed", "#212830"),
    ("github-light", "#ffffff"),
    ("gruvbox-dark", "#282828"),
    ("gruvbox-light", "#fbf1c7"),
    ("kanagawa-dragon", "#181616"),
    ("kanagawa-lotus", "#f2ecbc"),
    ("kanagawa-wave", "#1f1f28"),
    ("light-owl", "#fbfbfb"),
    ("monokai-pro", "#2d2a2e"),
    ("night-owl", "#011627"),
    ("nord", "#2e3440"),
    ("one-dark", "#282c34"),
    ("one-light", "#fafafa"),
    ("palenight", "#292d3e"),
    ("rose-pine", "#191724"),
    ("rose-pine-dawn", "#faf4ed"),
    ("rose-pine-moon", "#232136"),
    ("silkcircuit-dawn", "#faf8ff"),
    ("silkcircuit-glow", "#0a0816"),
    ("silkcircuit-neon", "#12101a"),
    ("silkcircuit-soft", "#1a1626"),
    ("silkcircuit-vibrant", "#0f0c1a"),
    ("solarized-dark", "#002b36"),
    ("solarized-light", "#fdf6e3"),
    ("tokyo-night", "#1a1b26"),
    ("tokyo-night-moon", "#222436"),
    ("tokyo-night-storm", "#24283b"),
];

#[test]
fn every_canvas_matches_upstream() {
    assert_eq!(CANVASES.len(), builtins::BUILTIN_COUNT);
    for &(id, canvas) in CANVASES {
        let theme = builtins::load_by_name(id).expect("loads");
        assert_eq!(theme.color("bg.base").to_hex(), canvas, "{id} bg.base");
    }
}

/// How different two colors look: distance in `OKLab`, times 100. Contrast
/// ratios only measure lightness, and a dark theme can mark a row with
/// saturation instead. Around 2 is the smallest step most people notice.
fn visible_difference(first: OpalineColor, second: OpalineColor) -> f32 {
    const LINEAR_TO_CONES: [[f32; 3]; 3] = [
        [0.412_22, 0.536_33, 0.051_45],
        [0.211_90, 0.680_70, 0.107_40],
        [0.088_30, 0.281_72, 0.629_98],
    ];
    const CONES_TO_LAB: [[f32; 3]; 3] = [
        [0.210_45, 0.793_62, -0.004_07],
        [1.978_00, -2.428_59, 0.450_59],
        [0.025_90, 0.782_77, -0.808_68],
    ];
    fn dot(row: [f32; 3], column: [f32; 3]) -> f32 {
        row.iter().zip(column).map(|(x, y)| x * y).sum()
    }
    fn oklab(color: OpalineColor) -> [f32; 3] {
        let linear = [color.r, color.g, color.b].map(|channel| {
            let encoded = f32::from(channel) / 255.0;
            if encoded <= 0.040_45 {
                encoded / 12.92
            } else {
                ((encoded + 0.055) / 1.055).powf(2.4)
            }
        });
        let cones = LINEAR_TO_CONES.map(|row| dot(row, linear).cbrt());
        CONES_TO_LAB.map(|row| dot(row, cones))
    }
    let steps = oklab(first).into_iter().zip(oklab(second));
    steps.map(|(x, y)| (x - y).powi(2)).sum::<f32>().sqrt() * 100.0
}

#[test]
fn highlighted_rows_stand_out_on_every_surface() {
    // Solarized defines two background tones in total, so one of them has to
    // serve every surface above the canvas.
    let two_tone = ["solarized-dark", "solarized-light"];
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        let highlight = theme.color("bg.highlight");
        for (surface, floor) in [("bg.base", 3.5), ("bg.panel", 1.5), ("bg.elevated", 1.5)] {
            if surface != "bg.base" && two_tone.contains(&id) {
                continue;
            }
            let difference = visible_difference(highlight, theme.color(surface));
            assert!(
                difference >= floor,
                "{id}: a highlighted row is {difference:.1} from {surface}, under {floor}"
            );
        }
    }
}

#[test]
fn silkcircuit_text_stays_readable_on_marked_rows() {
    let family = builtins::builtin_names()
        .iter()
        .filter(|(id, _)| id.starts_with("silkcircuit"));
    for &(id, _) in family {
        let theme = builtins::load_by_name(id).expect("loads");
        for surface in ["bg.highlight", "bg.selection"] {
            for &token in tokens::ALL {
                if token.starts_with("text.") || token.starts_with("code.") {
                    let ratio = theme.color(token).contrast_ratio(theme.color(surface));
                    assert!(ratio >= 4.5, "{id} {token} on {surface}: {ratio:.2}");
                }
            }
        }
    }
}

#[test]
fn text_steps_never_gain_contrast_as_they_recede() {
    let ladder = ["text.primary", "text.secondary", "text.muted", "text.dim"];
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        let canvas = theme.color("bg.base");
        for pair in ladder.windows(2) {
            let [stronger, weaker] =
                [pair[0], pair[1]].map(|token| (token, theme.color(token).contrast_ratio(canvas)));
            assert!(
                stronger.1 >= weaker.1,
                "{id}: {} ({:.2}) reads weaker than {} ({:.2})",
                stronger.0,
                stronger.1,
                weaker.0,
                weaker.1
            );
        }
    }
}

#[test]
fn keyword_style_uses_the_keyword_color() {
    for &(id, _) in builtins::builtin_names() {
        let theme = builtins::load_by_name(id).expect("loads");
        assert_eq!(
            theme.style("keyword").fg,
            Some(theme.color("code.keyword")),
            "{id}"
        );
    }
}

/// Roles that were swapped or borrowed from a neighbor before 0.5.
#[test]
fn syntax_roles_match_upstream() {
    for (id, token, hex) in [
        ("one-light", "code.number", "#986801"),
        ("one-light", "code.type", "#c18401"),
        ("rose-pine", "code.keyword", "#31748f"),
        ("kanagawa-wave", "code.type", "#7aa89f"),
    ] {
        let theme = builtins::load_by_name(id).expect("loads");
        assert_eq!(theme.color(token).to_string(), hex, "{id} {token}");
    }
}

#[test]
fn silkcircuit_text_and_code_clear_five_to_one() {
    let family = builtins::builtin_names()
        .iter()
        .filter(|(id, _)| id.starts_with("silkcircuit"));
    for &(id, _) in family {
        let theme = builtins::load_by_name(id).expect("loads");
        let base = theme.color("bg.base");
        for &token in tokens::ALL {
            if token.starts_with("text.") || token.starts_with("code.") {
                let ratio = theme.color(token).contrast_ratio(base);
                assert!(ratio >= 5.0, "{id} {token}: {ratio:.2}");
            }
        }
    }
}

#[test]
fn light_themes_marked_correctly() {
    let light_ids = [
        "catppuccin-latte",
        "solarized-light",
        "silkcircuit-dawn",
        "github-light",
        "ayu-light",
        "light-owl",
        "flexoki-light",
    ];
    for id in &light_ids {
        let theme = builtins::load_by_name(id).expect("loads");
        assert!(
            theme.is_light(),
            "theme '{id}' should be ThemeVariant::Light"
        );
    }
}

#[test]
fn dark_themes_marked_correctly() {
    let dark_ids = [
        "silkcircuit-neon",
        "silkcircuit-soft",
        "silkcircuit-glow",
        "silkcircuit-vibrant",
        "catppuccin-mocha",
        "dracula",
        "nord",
        "tokyo-night",
        "gruvbox-dark",
        "one-dark",
        "github-dark-dimmed",
        "monokai-pro",
        "ayu-dark",
        "ayu-mirage",
        "night-owl",
        "palenight",
        "flexoki-dark",
    ];
    for id in &dark_ids {
        let theme = builtins::load_by_name(id).expect("loads");
        assert!(theme.is_dark(), "theme '{id}' should be ThemeVariant::Dark");
    }
}

// ── Registry ─────────────────────────────────────────────────────────────

#[test]
fn load_by_name_default_alias() {
    let default = builtins::load_by_name("default").expect("default loads");
    let neon = builtins::load_by_name("silkcircuit-neon").expect("neon loads");
    assert_eq!(default.meta.name, neon.meta.name);
    assert_eq!(default.id(), Some("silkcircuit-neon"));
}

#[test]
fn load_by_name_accepts_the_filename_spelling() {
    for &(id, display) in builtins::builtin_names() {
        let theme = builtins::load_by_name(&id.replace('-', "_")).expect("loads");
        assert_eq!(theme.meta.name, display);
        assert_eq!(theme.id(), Some(id));
    }
}

#[test]
fn load_by_name_unknown() {
    assert!(builtins::load_by_name("nonexistent-theme").is_none());
}

#[test]
fn list_available_themes_keeps_builtin_ids_unique() {
    let themes = builtins::list_available_themes();

    for &(id, _) in builtins::builtin_names() {
        let visible_count = themes.iter().filter(|theme| theme.name == id).count();
        assert_eq!(
            visible_count, 1,
            "expected exactly one visible theme entry for builtin id {id}"
        );
    }
}

#[test]
fn default_theme_is_silkcircuit_neon() {
    let theme = opaline::Theme::default();
    assert_eq!(theme.meta.name, "SilkCircuit Neon");
}

#[test]
fn theme_info_load_prefers_path_over_builtin_id() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    let temp_dir = std::env::temp_dir().join(format!("opaline-theme-info-{unique}"));
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let path = temp_dir.join("dracula.toml");
    fs::write(
        &path,
        r##"
[meta]
name = "Shadow Dracula"
variant = "dark"
author = "local"

[palette]
shadow = "#010203"
"##,
    )
    .expect("write theme file");

    let info = builtins::ThemeInfo {
        name: "dracula".to_string(),
        display_name: "Shadow Dracula".to_string(),
        variant: ThemeVariant::Dark,
        author: "local".to_string(),
        description: String::new(),
        builtin: false,
        path: Some(path),
    };

    let theme = info.load().expect("theme loads");
    assert_eq!(theme.meta.name, "Shadow Dracula");
}

#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
#[test]
fn discovered_theme_shadowing_builtin_wins_in_loader_and_listing() {
    let _guard = global_lock();
    let previous = opaline::current();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    let temp_root = std::env::temp_dir().join(format!("opaline-config-{unique}"));
    fs::create_dir_all(&temp_root).expect("create temp config root");
    let base_dir = temp_root.join("opaline").join("themes");
    let app_dir = temp_root.join("opaline-local").join("themes");

    fs::create_dir_all(&base_dir).expect("create base theme dir");
    fs::create_dir_all(&app_dir).expect("create app theme dir");

    let builtin = builtins::load_by_name("dracula").expect("builtin loads");
    assert_eq!(builtin.meta.name, "Dracula");

    fs::write(
        base_dir.join("dracula.toml"),
        r##"
[meta]
name = "Shadow Dracula"
variant = "dark"
author = "local"

[palette]
shadow = "#010203"
"##,
    )
    .expect("write shadowing theme");

    fs::write(
        app_dir.join("opaline-local.toml"),
        r##"
[meta]
name = "Opaline Local"
variant = "light"
author = "local"

[palette]
accent = "#abcdef"
"##,
    )
    .expect("write app theme");

    opaline::load_theme_by_name_in_dirs("dracula", [base_dir.clone()]).expect("custom theme loads");
    assert_eq!(opaline::current().meta.name, "Shadow Dracula");

    let all = builtins::list_available_themes_in_dirs([base_dir.clone(), app_dir.clone()]);
    let dracula = all
        .iter()
        .find(|theme| theme.name == "dracula")
        .expect("dracula theme present");
    assert!(!dracula.builtin);
    assert_eq!(dracula.display_name, "Shadow Dracula");
    assert!(dracula.path.is_some());

    let app_themes = builtins::list_available_themes_in_dirs([app_dir.clone()]);
    assert!(
        app_themes
            .iter()
            .any(|theme| theme.name == "opaline-local" && theme.display_name == "Opaline Local")
    );

    let _ = fs::remove_file(base_dir.join("dracula.toml"));
    let _ = fs::remove_file(app_dir.join("opaline-local.toml"));

    opaline::set_theme((*previous).clone());
}

#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
#[test]
fn later_discovery_dirs_override_earlier_ones() {
    let _guard = global_lock();
    let previous = opaline::current();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    let temp_root = std::env::temp_dir().join(format!("opaline-precedence-{unique}"));
    let base_dir = temp_root.join("opaline").join("themes");
    let app_dir = temp_root.join("opaline-local").join("themes");

    fs::create_dir_all(&base_dir).expect("create base theme dir");
    fs::create_dir_all(&app_dir).expect("create app theme dir");

    fs::write(
        base_dir.join("shared.toml"),
        r##"
[meta]
name = "Base Shared"
variant = "dark"

[palette]
accent = "#010203"
"##,
    )
    .expect("write base theme");

    fs::write(
        app_dir.join("shared.toml"),
        r##"
[meta]
name = "App Shared"
variant = "light"

[palette]
accent = "#abcdef"
"##,
    )
    .expect("write app theme");

    opaline::load_theme_by_name_in_dirs("shared", [base_dir.clone(), app_dir.clone()])
        .expect("later theme loads");
    assert_eq!(opaline::current().meta.name, "App Shared");

    let listed = builtins::list_available_themes_in_dirs([base_dir.clone(), app_dir.clone()]);
    let shared = listed
        .iter()
        .find(|theme| theme.name == "shared")
        .expect("shared theme present");
    assert_eq!(shared.display_name, "App Shared");

    let _ = fs::remove_file(base_dir.join("shared.toml"));
    let _ = fs::remove_file(app_dir.join("shared.toml"));

    opaline::set_theme((*previous).clone());
}

#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
#[test]
fn discovered_ids_follow_the_builtin_naming_rule() {
    let _guard = global_lock();
    let previous = opaline::current();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("opaline-ids-{unique}"));
    fs::create_dir_all(&dir).expect("create theme dir");
    fs::write(
        dir.join("rose_pine.toml"),
        "[meta]\nname = \"My Rose Pine\"\n\n[palette]\nrose = \"#ebbcba\"\n",
    )
    .expect("write theme");

    let listed = builtins::list_available_themes_in_dirs([dir.clone()]);
    let matches: Vec<_> = listed.iter().filter(|t| t.name == "rose-pine").collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].display_name, "My Rose Pine");
    let loaded = matches[0].load().expect("loads");
    assert_eq!(loaded.id(), Some("rose-pine"));
    assert_eq!(listed.len(), builtins::BUILTIN_COUNT, "shadows, not adds");

    // Ids saved by earlier releases used the raw file stem.
    for id in ["rose-pine", "rose_pine"] {
        opaline::load_theme_by_name_in_dirs(id, [dir.clone()]).expect("custom theme loads");
        assert_eq!(
            opaline::current().meta.name,
            "My Rose Pine",
            "loaded as {id}"
        );
        assert_eq!(opaline::current().id(), Some("rose-pine"));
    }

    let _ = fs::remove_file(dir.join("rose_pine.toml"));
    let _ = fs::remove_dir(&dir);
    opaline::set_theme((*previous).clone());
}

/// Directory order is up to the filesystem: some list oldest first, some
/// newest first. Alternate which spelling is written first so neither passes
/// by luck.
#[cfg(all(
    feature = "builtin-themes",
    feature = "discovery",
    feature = "global-state"
))]
#[test]
fn both_spellings_in_one_dir_resolve_the_same_way_every_time() {
    let _guard = global_lock();
    let previous = opaline::current();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("opaline-spellings-{unique}"));
    fs::create_dir_all(&dir).expect("create theme dir");
    for i in 0..12 {
        let mut stems = [format!("my_{i}"), format!("my-{i}")];
        stems.rotate_left(i % 2);
        for stem in stems {
            fs::write(
                dir.join(format!("{stem}.toml")),
                format!("[meta]\nname = \"{stem}\"\n"),
            )
            .expect("write theme");
        }
    }

    let listed = builtins::list_available_themes_in_dirs([dir.clone()]);
    for i in 0..12 {
        let id = format!("my-{i}");
        let winner = format!("my_{i}");
        let info = listed.iter().find(|t| t.name == id).expect("listed");
        assert_eq!(info.display_name, winner);
        opaline::load_theme_by_name_in_dirs(&id, [dir.clone()]).expect("loads");
        assert_eq!(opaline::current().meta.name, winner);
    }

    let _ = fs::remove_dir_all(&dir);
    opaline::set_theme((*previous).clone());
}
