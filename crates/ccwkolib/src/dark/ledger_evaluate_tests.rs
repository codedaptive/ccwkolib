use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_evaluate, Answer, EvaluationRequest, Ledger};
use crate::lifecycle::{PromotionResult, Refusal, ResultOutcome, State};
use crate::promotion::{AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict, Revisions};

#[test]
fn evaluate_disabled_touches_no_store() {
    let mut closed = order("wo-1", State::Closed);
    closed.results.push(PromotionResult {
        id: "z1".into(), name: "zone-test".into(), outcome: ResultOutcome::Pass,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T10:00:00Z".into(),
        actor: "dan".into(), evidence: vec![], supersedes: None,
    });
    let found = Ledger::Enabled(store_of(&[closed]));
    let eligible = Evaluation {
        eligible: true, missing: vec![], failed: vec![], held: vec![], stale: vec![],
        requirements: vec![ItemVerdict {
            requirement: "zone-test".into(), status: ItemStatus::Satisfied,
            alternatives: vec![AlternativeVerdict {
                name: "zone-test".into(), revision: "r1".into(), status: AlternativeStatus::Pass,
                result: Some("z1".into()),
            }],
        }],
    };
    let policy = r#"{"transitions":{"zone":{"default":["zone-test"]}}}"#;
    let refused = |rule: &str| Answer::Refused(Refusal { rule: rule.into(), reason: String::new() });
    for (label, ledger, id, policy, expected) in [
        ("off", &Ledger::Disabled, "a/b", "{}", Answer::Disabled),
        ("bad id", &found, "a/b", "{}", refused("bad-id")),
        ("absent", &found, "wo-2", "{}", Answer::NotFound),
        ("unreadable", &Ledger::Enabled(unreadable("wo-1")), "wo-1", "{}", Answer::StoreFailed(fault())),
        ("found", &found, "wo-1", policy, Answer::Done((State::Closed, eligible))),
        ("bad policy", &found, "wo-1", "{}", refused("bad-policy")),
    ] {
        let request = EvaluationRequest {
            transition: "zone".into(), parent: "develop-1.0".into(), scope: "lib".into(),
            revisions: Revisions { default: "r1".into(), by_name: Default::default() },
            policy: policy.into(), results: None,
        };
        let writes = || match ledger {
            Ledger::Enabled(store) => Some(store.writes),
            Ledger::Disabled => None,
        };
        let before = writes();
        let answer = match ledger_evaluate(ledger, id, &request) {
            Answer::Refused(refusal) => Answer::Refused(Refusal { reason: String::new(), ..refusal }),
            other => other,
        };
        assert_eq!(answer, expected, "{label}");
        assert_eq!(writes(), before, "{label}: write count");
    }
}
