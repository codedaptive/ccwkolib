use super::{evaluation_value, EvaluationRequest};
use crate::lifecycle::State;
use crate::promotion::{AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict, Revisions};
use serde_json::json;

#[test]
fn evaluation_value_includes_state_only_for_an_order() {
    let request = EvaluationRequest {
        transition: "integration".into(), parent: "develop-1.0".into(), scope: "lib".into(),
        revisions: Revisions { default: "r2".into(), by_name: Default::default() },
        policy: String::new(), results: None,
    };
    let alternative = |name: &str, status, result| AlternativeVerdict {
        name: name.into(), revision: "r2".into(), status, result,
    };
    let evaluation = Evaluation {
        eligible: false, missing: vec![], failed: vec![], held: vec![],
        stale: vec!["combined-test|ccjin-proven".into()],
        requirements: vec![
            ItemVerdict {
                requirement: "zone-test".into(), status: ItemStatus::Satisfied,
                alternatives: vec![alternative("zone-test", AlternativeStatus::Pass, Some("zt-2".into()))],
            },
            ItemVerdict {
                requirement: "combined-test|ccjin-proven".into(), status: ItemStatus::Stale,
                alternatives: vec![
                    alternative("combined-test", AlternativeStatus::Stale, None),
                    alternative("ccjin-proven", AlternativeStatus::Missing, None),
                ],
            },
        ],
    };
    let plain = json!({
        "eligible": false, "transition": "integration", "parent": "develop-1.0", "scope": "lib",
        "requirements": [
            {"requirement": "zone-test", "status": "satisfied", "alternatives": [
                {"name": "zone-test", "revision": "r2", "status": "pass", "result": "zt-2"}]},
            {"requirement": "combined-test|ccjin-proven", "status": "stale", "alternatives": [
                {"name": "combined-test", "revision": "r2", "status": "stale", "result": null},
                {"name": "ccjin-proven", "revision": "r2", "status": "missing", "result": null}]}
        ],
        "missing": [], "failed": [], "held": [], "stale": ["combined-test|ccjin-proven"]
    });
    let mut closed = plain.clone();
    closed["state"] = json!("closed");
    for (label, state, expected) in [("order", Some(State::Closed), closed), ("no order", None, plain)] {
        assert_eq!(evaluation_value(&request, state, &evaluation), expected, "{label}");
    }
}
