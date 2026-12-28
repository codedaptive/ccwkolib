use super::decode_results;
use crate::lifecycle::{PromotionResult, ResultOutcome};

#[test]
fn decode_results_reads_an_ordered_array() {
    let first = PromotionResult {
        id: "a1".into(), name: "review".into(), outcome: ResultOutcome::Held,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T00:00:00Z".into(),
        actor: "adams".into(), evidence: vec!["report".into()], supersedes: None,
    };
    let second = PromotionResult {
        id: "a2".into(), outcome: ResultOutcome::Pass, supersedes: Some("a1".into()),
        ..first.clone()
    };
    let pair = r#"[
        {"id":"a1","name":"review","outcome":"held","revision":"r1","scope":"lib",
         "at":"2026-12-25T00:00:00Z","actor":"adams","evidence":["report"]},
        {"id":"a2","name":"review","outcome":"pass","revision":"r1","scope":"lib",
         "at":"2026-12-25T00:00:00Z","actor":"adams","evidence":["report"],"supersedes":"a1"}
    ]"#;
    for (label, text, expected) in [
        ("empty", "[]", Ok(vec![])),
        ("ordered", pair, Ok(vec![first, second])),
        ("not JSON", "[", Err("bad-results")),
        ("not an array", "{}", Err("bad-results")),
        ("repeated key", r#"[{"outcome":"pass","outcome":"held"}]"#, Err("bad-results")),
        ("not an object", "[1]", Err("bad-results")),
        ("lifecycle outcome", r#"[{"outcome":"passed"}]"#, Err("bad-outcome")),
    ] {
        assert_eq!(decode_results(text).map_err(|r| r.rule), expected.map_err(String::from), "{label}");
    }
}
