use horizon_core_api_pure::codec::{Codec, RecordCodecBuilder};
use serde_json::json;

fn rewards() -> Codec<Vec<(String, i64)>> {
    RecordCodecBuilder::create(|r| {
        Ok((r.field("item", &Codec::string())?,
            r.optional("count", &Codec::int_range(1, 64), 1)?))
    }).list_of()
}

#[test]
fn missing_fields_default_but_null_does_not() {
    assert_eq!(rewards().decode(&json!([{"item":"apple"}])).unwrap(), [("apple".into(), 1)]);
    let err = rewards().decode(&json!([{"item":"apple","count":null}])).unwrap_err();
    assert_eq!(err, "$[0].count: expected integer");
}

#[test]
fn paths_identify_the_failing_element() {
    let err = rewards().decode(&json!([{"item":"egg"},{"item":"egg","count":65}])).unwrap_err();
    assert_eq!(err, "$[1].count: expected 1..=64, got 65");
    assert_eq!(rewards().decode(&json!([{}])).unwrap_err(), "$[0].item: missing field");
    assert_eq!(rewards().decode(&json!([42])).unwrap_err(), "$[0]: expected object");
}

#[test]
fn syntax_and_schema_errors_include_resource_id() {
    assert!(rewards().parse("demo:test", b"[bad").unwrap_err().contains("demo:test:"));
    assert!(rewards().parse("demo:test", br#"[{"item":1}]"#).unwrap_err()
        .contains("demo:test: $[0].item: expected string"));
}
