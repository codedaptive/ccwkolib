use super::{evaluate_policy, EvaluationRequest};
use crate::lifecycle::{PromotionResult, ResultOutcome};
use crate::promotion::{AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict, Revisions};

#[test]
fn full_tie_first_in_store_order_decides() {
    let stored = [PromotionResult {
        id: "s1".into(), name: "review".into(), outcome: ResultOutcome::Pass,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T10:00:00Z".into(),
        actor: "adams".into(), evidence: vec![], supersedes: None,
    }];
    let request = EvaluationRequest {
        transition: "zone".into(), parent: "develop-1.0".into(), scope: "lib".into(),
        revisions: Revisions { default: "r1".into(), by_name: Default::default() },
        policy: r#"{"transitions":{"zone":{"default":["review"]}}}"#.into(),
        results: Some(r#"[{"id":"g1","name":"review","outcome":"pass","revision":"r1",
            "scope":"lib","at":"2026-12-25T10:00:00Z","actor":"adams"}]"#.into()),
    };
    let answer = evaluate_policy(&request, &stored).unwrap();
    assert_eq!(answer.requirements[0].alternatives[0].result.as_deref(), Some("s1"));
}

#[test]
fn evaluate_policy_orders_refusals_and_combines_results() {
    let stored = [PromotionResult {
        id: "a1".into(), name: "review".into(), outcome: ResultOutcome::Held,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T10:00:00Z".into(),
        actor: "adams".into(), evidence: vec![], supersedes: None,
    }];
    let policy = r#"{"transitions":{"zone":{"default":["review"]}}}"#;
    let clash = r#"[{"id":"a1","name":"review","outcome":"pass","revision":"r1",
        "scope":"lib","at":"2026-12-25T09:00:00Z","actor":"adams"}]"#;
    let release = r#"[{"id":"a2","name":"review","outcome":"pass","revision":"r1",
        "scope":"lib","at":"2026-12-25T09:00:00Z","actor":"adams","supersedes":"a1"}]"#;
    let eligible = Evaluation {
        eligible: true, missing: vec![], failed: vec![], held: vec![], stale: vec![],
        requirements: vec![ItemVerdict {
            requirement: "review".into(), status: ItemStatus::Satisfied,
            alternatives: vec![AlternativeVerdict {
                name: "review".into(), revision: "r1".into(), status: AlternativeStatus::Pass,
                result: Some("a2".into()),
            }],
        }],
    };
    for (label, policy, transition, results, expected) in [
        ("policy first", "{}", "unknown", "[", Err("bad-policy")),
        ("transition before results", policy, "unknown", "[", Err("transition-unknown")),
        ("malformed results", policy, "zone", "[", Err("bad-results")),
        ("stored id", policy, "zone", clash, Err("result-exists")),
        ("supersedes stored", policy, "zone", release, Ok(eligible)),
    ] {
        let request = EvaluationRequest {
            transition: transition.into(), parent: "develop-1.0".into(), scope: "lib".into(),
            revisions: Revisions { default: "r1".into(), by_name: Default::default() },
            policy: policy.into(), results: Some(results.into()),
        };
        assert_eq!(evaluate_policy(&request, &stored).map_err(|r| r.rule), expected.map_err(String::from), "{label}");
    }
}
