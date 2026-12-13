use horizon_core_api_pure::server_commands::*;

#[test]
fn rejects_selectors_whitespace_and_command_injection() {
    for bad in ["", "@a", "*", "x y", "x\nkill @a", "x;kill", "\"x\""] {
        assert!(score_set(bad, "points", 1).is_none(), "{bad:?}");
        assert!(objective_remove(bad).is_none(), "{bad:?}");
    }
    assert_eq!(score_set("Alex", "points", -42).as_deref(), Some("scoreboard players set Alex points -42"));
}

#[test]
fn json_escape_cannot_break_out_of_text() {
    assert_eq!(json_literal("a\"\\\n\u{0001}"), r#"{"text":"a\"\\\n\u0001"}"#);
}

#[test]
fn command_builders_validate_every_argument() {
    assert!(objective_add("score", "dummy", "Hi").is_some());
    assert!(objective_add("score", "dummy\nkill", "Hi").is_none());
    assert!(display_objective("sidebar", Some("score")).is_some());
    assert!(display_objective("sidebar\nkill", None).is_none());
    assert!(team_option("red", "friendlyFire", "true").is_some());
    assert!(team_option("red", "prefix", "true").is_none());
}

#[test]
fn titles_escape_text_and_refuse_selectors() {
    let lines = title_commands("Alex", "\"Hello\"\n", "a\\b", 10, 70, 20).unwrap();
    assert_eq!(lines[0], "title Alex times 10 70 20");
    assert_eq!(lines[1], r#"title Alex subtitle {"text":"a\\b"}"#);
    assert_eq!(lines[2], r#"title Alex title {"text":"\"Hello\"\n"}"#);
    assert!(title_commands("@a", "a", "b", 0, 0, 0).is_none());
}

#[test]
fn styled_translations_escape_unicode_and_children() {
    use horizon_core_api_pure::server_commands::{Component, Content, Style};
    let child = Component { content: Content::Literal("Привет \"🌍\"".into()), ..Default::default() };
    let text = Component {
        content: Content::Translate { key: "example.key".into(), fallback: None, arguments: vec![child] },
        style: Style { color: Some("gold".into()), bold: Some(true), italic: Some(false), ..Default::default() },
        children: vec![Component { content: Content::Literal("!".into()), ..Default::default() }],
    };
    assert_eq!(text.json(), r#"{"translate":"example.key","with":[{"text":"Привет \"🌍\""}],"color":"gold","bold":true,"italic":false,"extra":[{"text":"!"}]}"#);
}
