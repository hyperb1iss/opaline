use opaline::{OpalineColor, OpalineStyle, Theme};

#[test]
fn register_default_token_does_not_shadow_palette_name() {
    let original = OpalineColor::new(1, 2, 3);
    let mut theme = Theme::builder("Test")
        .palette("accent.primary", original)
        .build();

    theme.register_default_token("accent.primary", OpalineColor::new(9, 9, 9));

    assert_eq!(theme.color("accent.primary"), original);
    assert!(!theme.token_names().contains(&"accent.primary"));
}

#[test]
fn register_default_token_inserts_when_missing() {
    let color = OpalineColor::new(1, 2, 3);
    let mut theme = Theme::builder("Test").build();

    theme.register_default_token("accent.primary", color);

    assert_eq!(theme.try_color("accent.primary"), Some(color));
}

#[test]
fn an_id_is_only_there_when_something_gave_it() {
    let theme = Theme::builder("House Style").build();
    assert_eq!(theme.id(), None);
    assert_eq!(theme.with_id("house_style").id(), Some("house_style"));

    let parsed = opaline::load_from_str("[meta]\nname = \"Parsed\"\n", None).expect("valid");
    assert_eq!(parsed.id(), None);
}

#[test]
fn missing_names_are_reported_in_the_order_asked() {
    let theme = Theme::builder("Sparse")
        .token("text.primary", OpalineColor::WHITE)
        .style("keyword", OpalineStyle::new())
        .build();
    assert_eq!(
        theme.missing_tokens(&["bg.base", "text.primary", "accent.deep"]),
        ["bg.base", "accent.deep"]
    );
    assert_eq!(theme.missing_styles(&["muted", "keyword"]), ["muted"]);
}
