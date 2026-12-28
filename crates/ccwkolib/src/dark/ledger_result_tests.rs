use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_result, Answer, Ledger, MemoryStore};
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority, PromotionResult, Refusal, ResultOutcome, State};

#[test]
fn ledger_result_appends_only_on_success() {
    let mut stored = order("wo-1", State::Cut);
    stored.history.push(HistoryEntry {
        at: "2026-12-25T09:00:00Z".into(), actor: "coord".into(), event: HistoryEvent::Cut,
        priority: Priority::Routine, evidence: vec!["cut-log".into()],
    });
    stored.evidence = vec!["cut-log".into()];
    let result = PromotionResult {
        id: "z1".into(), name: "zone-test".into(), outcome: ResultOutcome::Pass,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T10:00:00Z".into(),
        actor: "dan".into(), evidence: vec!["test-log".into()], supersedes: None,
    };
    let mut updated = stored.clone();
    updated.results.push(result.clone());
    let before = store_of(&[stored]);
    let after = store_of(std::slice::from_ref(&updated));
    let refused = |rule: &str| Answer::Refused(Refusal { rule: rule.into(), reason: String::new() });
    let broken = MemoryStore { write_fault: Some(fault()), ..before.clone() };
    for (label, mut ledger, id, actor, expected) in [
        ("off", Ledger::Disabled, "wo-1", "dan", Answer::Disabled),
        ("recorded", Ledger::Enabled(before.clone()), "wo-1", "dan", Answer::Done(updated)),
        ("absent", Ledger::Enabled(store_of(&[])), "wo-1", "dan", Answer::NotFound),
        ("no actor", Ledger::Enabled(before), "wo-1", " ", refused("evidence-missing")),
        ("duplicate", Ledger::Enabled(after.clone()), "wo-1", "dan", refused("result-exists")),
        ("unreadable", Ledger::Enabled(unreadable("wo-1")), "wo-1", "dan", Answer::StoreFailed(fault())),
        ("write fault", Ledger::Enabled(broken), "wo-1", "dan", Answer::StoreFailed(fault())),
        ("bad id", Ledger::Enabled(unreadable("a/b")), "a/b", "dan", refused("bad-id")),
    ] {
        let saved = match &ledger {
            Ledger::Enabled(store) if matches!(expected, Answer::Done(_)) => {
                Some((after.records.clone(), store.writes + 1))
            }
            Ledger::Enabled(store) => Some((store.records.clone(), store.writes)),
            Ledger::Disabled => None,
        };
        let input = PromotionResult { actor: actor.into(), ..result.clone() };
        let answer = match ledger_result(&mut ledger, id, input) {
            Answer::Refused(refusal) => Answer::Refused(Refusal { reason: String::new(), ..refusal }),
            other => other,
        };
        assert_eq!(answer, expected, "{label}");
        let actual = match ledger {
            Ledger::Enabled(store) => Some((store.records, store.writes)),
            Ledger::Disabled => None,
        };
        assert_eq!(actual, saved, "{label}: records and write count");
    }
}
