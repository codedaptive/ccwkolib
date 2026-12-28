use std::collections::BTreeMap;

use super::{judge_name, AlternativeStatus, AlternativeVerdict};
use crate::lifecycle::{PromotionResult, ResultOutcome};

pub(super) const T1: &str = "2026-12-26T10:00:00Z";
pub(super) const T2: &str = "2026-12-26T11:00:00Z";

pub(super) fn result(id: &str, name: &str, outcome: ResultOutcome, revision: &str, at: &str) -> PromotionResult {
    PromotionResult { id: id.into(), name: name.into(), outcome, revision: revision.into(),
        scope: "lib".into(), at: at.into(), actor: "kong".into(), evidence: vec![], supersedes: None }
}

pub(super) fn superseding(id: &str, result: PromotionResult) -> PromotionResult {
    PromotionResult { supersedes: Some(id.into()), ..result }
}

#[test]
fn full_tie_first_in_store_order_decides() {
    for (first, second) in [("s1", "s2"), ("s2", "s1")] {
        let results = [
            result(first, "review", ResultOutcome::Pass, "r1", T1),
            result(second, "review", ResultOutcome::Pass, "r1", T1),
        ];
        let verdict = judge_name("review", &BTreeMap::new(), "r1", "lib", &results);
        assert_eq!(verdict.result.as_deref(), Some(first), "{first} before {second}");
    }
}

#[test]
fn judge_name_applies_supersession_then_revision_then_time() {
    use ResultOutcome::{Fail, Held, Pass};
    let review = |id: &str, outcome, revision: &str, at: &str| result(id, "agent-review", outcome, revision, at);
    let reporters = BTreeMap::from([("agent-review".to_string(), vec!["adams".to_string(), "kong".to_string()])]);
    let by_bilby = |result| PromotionResult { actor: "bilby".into(), ..result };
    let in_docs = |result| PromotionResult { scope: "docs".into(), ..result };
    for (label, name, results, status, deciding) in [
        ("no results", "agent-review", vec![], AlternativeStatus::Missing, None),
        ("another name only", "agent-review", vec![result("z1", "zone-test", Pass, "r1", T1)], AlternativeStatus::Missing, None),
        ("another scope only", "agent-review", vec![in_docs(review("a1", Pass, "r1", T1))], AlternativeStatus::Missing, None),
        ("actor not listed", "agent-review", vec![by_bilby(review("a1", Pass, "r1", T1))], AlternativeStatus::Missing, None),
        ("any actor with no reporters entry", "zone-test", vec![by_bilby(result("z1", "zone-test", Pass, "r1", T1))], AlternativeStatus::Pass, Some("z1")),
        ("pass at the revision", "agent-review", vec![review("a1", Pass, "r1", T1)], AlternativeStatus::Pass, Some("a1")),
        ("held at the revision", "agent-review", vec![review("a1", Held, "r1", T1)], AlternativeStatus::Held, Some("a1")),
        ("another revision only", "agent-review", vec![review("a1", Pass, "r0", T1)], AlternativeStatus::Stale, None),
        ("fail here, later pass elsewhere", "agent-review", vec![review("a1", Fail, "r1", T1), review("a2", Pass, "r0", T2)], AlternativeStatus::Fail, Some("a1")),
        ("later pass after fail", "agent-review", vec![review("a1", Fail, "r1", T1), review("a2", Pass, "r1", T2)], AlternativeStatus::Pass, Some("a2")),
        ("later pass listed first", "agent-review", vec![review("a2", Pass, "r1", T2), review("a1", Fail, "r1", T1)], AlternativeStatus::Pass, Some("a2")),
        ("equal time, fail over pass", "agent-review", vec![review("a1", Fail, "r1", T1), review("a2", Pass, "r1", T1)], AlternativeStatus::Fail, Some("a1")),
        ("equal time, fail over held", "agent-review", vec![review("a1", Fail, "r1", T1), review("a2", Held, "r1", T1)], AlternativeStatus::Fail, Some("a1")),
        ("equal time, held over pass", "agent-review", vec![review("a1", Held, "r1", T1), review("a2", Pass, "r1", T1)], AlternativeStatus::Held, Some("a1")),
        ("superseded though newer", "agent-review", vec![review("a1", Fail, "r1", T2), superseding("a1", review("a2", Pass, "r1", T1))], AlternativeStatus::Pass, Some("a2")),
        ("superseded from another revision", "agent-review", vec![review("a1", Pass, "r1", T1), superseding("a1", review("a2", Pass, "r2", T2))], AlternativeStatus::Stale, None),
        ("superseded by one that does not count", "agent-review", vec![review("a1", Pass, "r1", T1), superseding("a1", by_bilby(review("a2", Fail, "r1", T2)))], AlternativeStatus::Pass, Some("a1")),
    ] {
        let expected = AlternativeVerdict { name: name.into(), revision: "r1".into(), status, result: deciding.map(String::from) };
        assert_eq!(judge_name(name, &reporters, "r1", "lib", &results), expected, "{label}");
    }
}
