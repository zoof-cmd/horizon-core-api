use horizon_core_api_pure::bedrock::json::{parse, Value};

#[test]
fn escapes_and_surrogates() {
    assert_eq!(parse(r#""a\n\u0041\uD83D\uDE80\/\"\\\b\f\r\t""#).unwrap(),
        Value::String("a\nA🚀/\"\\\u{8}\u{c}\r\t".into()));
    assert!(parse(r#""\uD800""#).is_err());
    assert!(parse(r#""\uDC00""#).is_err());
}

#[test]
fn positions_and_strict_grammar() {
    let e = parse("{\n \"x\": [1,]\n}").unwrap_err();
    assert_eq!((e.line, e.column), (2, 10));
    for invalid in ["01", "1.", "+1", "[true,]", "{\"a\":1,}", "\"\n\"", "1e9999"] {
        assert!(parse(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn nesting_and_order() {
    assert!(parse(&format!("{}0{}", "[".repeat(64), "]".repeat(64))).is_ok());
    assert!(parse(&format!("{}0{}", "[".repeat(65), "]".repeat(65))).is_err());
    assert_eq!(parse(r#"{"b":1,"a":2}"#).unwrap(), Value::Object(vec![
        ("b".into(), Value::Number(1.0)), ("a".into(), Value::Number(2.0))
    ]));
}
