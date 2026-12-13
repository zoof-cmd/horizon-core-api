use horizon_core_api_pure::config::*;

#[test]
fn server_overlay_is_volatile_and_reloads_without_losing_local_values() {
    let mut builder = Builder::new();
    let count = builder.define_in_range("count", 5, 1, 10);
    let spec = builder.build();
    count.set(2);
    let local = spec.to_toml();
    spec.apply_remote("count=7").unwrap();
    assert!(spec.is_remote());
    assert!(!count.set(3));
    assert_eq!(count.get(), 7);
    assert!(spec.apply_remote("count=[").is_err());
    assert_eq!(count.get(), 7);
    spec.apply_remote("count=9").unwrap();
    assert_eq!(count.get(), 9);
    assert_eq!(spec.to_toml(), local);
    assert!(spec.disconnect());
    assert_eq!(count.get(), 2);
    assert!(!spec.disconnect());
    assert_eq!(spec.apply_remote("count=20").unwrap(), [["count"]]);
    assert_eq!(count.get(), 5);
    spec.disconnect();
    assert_eq!(count.get(), 2);
}

#[test]
fn corrections_and_edits_use_inclusive_ranges() {
    let mut b = ModConfigSpec::builder();
    let limit = b.define_in_range("limit", 5, 1, 10);
    let scale = b.define_in_range("scale", 0.5, 0.0, 1.0);
    let s = b.build();
    assert!(limit.set(1));
    assert!(!limit.set(0));
    assert_eq!(limit.get(), 1);
    assert!(s.correct("limit=10\nscale=1").unwrap().is_empty());
    assert_eq!((limit.get(), scale.get()), (10, 1.0));
    assert!(s.correct("limit=3\nscale=[").is_err());
    assert_eq!(limit.get(), 10);
    assert_eq!(s.correct("limit=11\nscale=nan").unwrap().len(), 2);
    assert_eq!((limit.get(), scale.get()), (5, 0.5));
    assert_eq!(s.correct("limit='1'").unwrap(), [["limit"], ["scale"]]);
}

#[test]
fn nested_comments_and_quoted_keys_roundtrip() {
    let mut b = Builder::new();
    b.comment("Display").push("ui").push("panel");
    let label = b.translation("demo.label").comment("Line one\nLine two").define("a.b", String::new());
    let enabled = b.pop().pop().define("enabled", false);
    let s = b.build();
    assert_eq!(s.metadata(&["ui","panel","a.b"]).unwrap().translation.as_deref(), Some("demo.label"));
    enabled.set(true);
    label.set("Hello \"世界\" #\n".into());
    let text = s.to_toml();
    assert!(text.contains("# Display\n[ui]"));
    assert!(text.contains("[ui.panel]\n# Line one\n# Line two"));
    s.reset();
    assert!(!enabled.get());
    assert!(s.correct(&text).unwrap().is_empty());
    assert!(enabled.get());
    assert_eq!(label.get(), "Hello \"世界\" #\n");
    assert_eq!(text, s.to_toml());
}

#[test]
fn enum_and_list_reject_unknown_or_invalid_values() {
    let mut b = ForgeConfigSpec::builder();
    let mode = b.define_enum("mode", "off", &["on","off"]);
    let ids = b.define_list("ids", vec![1], |n| *n > 0);
    let s = b.build();
    s.correct("mode='on'\nids=[2,3]").unwrap();
    assert_eq!(mode.get(), "on");
    assert_eq!(ids.get(), [2,3]);
    assert_eq!(s.correct("mode='bad'\nids=[1,-1]\nextra=true").unwrap().len(), 2);
    assert_eq!(s.to_toml(), s.defaults_toml());
    assert!(!s.to_toml().contains("extra"));
    assert_eq!(s.correct("mode='off'\nids=[1,'2']").unwrap(), [["ids"]]);
}

#[test]
#[should_panic(expected="invalid config default")]
fn invalid_schema() {
    Builder::new().define_in_range("limit", 0, 1, 10);
}
