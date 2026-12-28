use serde_json::json;

use super::strict_json;

#[test]
fn strict_json_reads_every_kind_of_value() {
    let text = r#"{"a": [null, true, -3, 7, 1.5, "x\n"], "b": {"a": {"a": []}}, "c": {}}"#;
    let expected = json!({
        "a": [null, true, -3, 7, 1.5, "x\n"], "b": {"a": {"a": []}}, "c": {}
    });
    assert_eq!(strict_json(text), Ok(expected));
}

#[test]
fn strict_json_refuses_repeated_keys_and_trailing_text() {
    for (label, text, named) in [
        ("repeated at the top", r#"{"zone": 1, "zone": 1}"#, "\"zone\""),
        ("repeated in a nested object", r#"{"a": {"b": 1, "b": 2}}"#, "\"b\""),
        ("repeated in an object in an array", r#"[{"c": 1, "c": 2}]"#, "\"c\""),
        ("repeated through an escape", r#"{"d": 1, "d": 2}"#, "\"d\""),
        ("trailing text", "{} x", "column 4"),
        ("cut short", r#"{"a": "#, "line 1"),
    ] {
        let reason = strict_json(text).expect_err(label);
        assert!(reason.contains(named), "{label}: {reason}");
    }
}
