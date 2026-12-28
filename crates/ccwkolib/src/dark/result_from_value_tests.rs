use super::result_from_value::result_from_value;
use crate::lifecycle::{PromotionResult, ResultOutcome};
use serde_json::{json, Value};

fn full_value() -> Value {
    json!({"id": "zt-2", "name": "zone-test", "outcome": "held", "revision": "r2", "scope": "lib",
        "at": "2026-12-25T00:00:00Z", "actor": "coord", "evidence": ["log", "receipt"], "supersedes": "zt-1"})
}

fn full_result() -> PromotionResult {
    PromotionResult { id: "zt-2".into(), name: "zone-test".into(), outcome: ResultOutcome::Held,
        revision: "r2".into(), scope: "lib".into(), at: "2026-12-25T00:00:00Z".into(), actor: "coord".into(),
        evidence: vec!["log".into(), "receipt".into()], supersedes: Some("zt-1".into()) }
}

fn without(key: &str) -> Value {
    let mut value = full_value();
    value.as_object_mut().unwrap().remove(key);
    value
}

fn with(key: &str, field: Value) -> Value {
    let mut value = full_value();
    value[key] = field;
    value
}

#[test]
fn result_from_value_reads_absent_fields_as_blank() {
    for (label, value, expected) in [
        ("full", full_value(), full_result()),
        ("no supersedes", without("supersedes"), PromotionResult { supersedes: None, ..full_result() }),
        ("no id", without("id"), PromotionResult { id: "".into(), ..full_result() }),
        ("no name", without("name"), PromotionResult { name: "".into(), ..full_result() }),
        ("no revision", without("revision"), PromotionResult { revision: "".into(), ..full_result() }),
        ("no scope", without("scope"), PromotionResult { scope: "".into(), ..full_result() }),
        ("no at", without("at"), PromotionResult { at: "".into(), ..full_result() }),
        ("no actor", without("actor"), PromotionResult { actor: "".into(), ..full_result() }),
        ("no evidence", without("evidence"), PromotionResult { evidence: vec![], ..full_result() }),
    ] {
        assert_eq!(result_from_value(&value), Ok(expected), "{label}");
    }
}

#[test]
fn malformed_result_refused() {
    for (label, value, rule, named) in [
        ("not an object", json!(["zt-2"]), "bad-results", "object"),
        ("unknown key", with("extra", json!("x")), "bad-results", "extra"),
        ("number id", with("id", json!(2)), "bad-results", "id"),
        ("null supersedes", with("supersedes", json!(null)), "bad-results", "supersedes"),
        ("boolean outcome", with("outcome", json!(true)), "bad-results", "outcome"),
        ("evidence is text", with("evidence", json!("log")), "bad-results", "evidence"),
        ("evidence holds a number", with("evidence", json!(["log", 1])), "bad-results", "evidence"),
        ("unknown outcome", with("outcome", json!("maybe")), "bad-outcome", "maybe"),
        ("no outcome", without("outcome"), "bad-outcome", "\"\""),
    ] {
        let refusal = result_from_value(&value).expect_err(label);
        assert_eq!(refusal.rule, rule, "{label}");
        assert!(refusal.reason.contains(named), "{label}: {}", refusal.reason);
    }
}
