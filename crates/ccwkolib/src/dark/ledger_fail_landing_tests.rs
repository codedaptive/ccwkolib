use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_fail_landing, Answer, Ledger, MemoryStore};
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority, Refusal, Report, State};

#[test]
fn ledger_fail_landing_records_the_failure() {
    let stored = order("wo-1", State::Pushed);
    let mut failed = stored.clone();
    failed.history = vec![HistoryEntry {
        at: "2026-12-25T00:00:00Z".into(),
        actor: "coord".into(),
        event: HistoryEvent::FailedLanding { detail: "conflict".into() },
        priority: Priority::One,
        evidence: vec!["log".into()],
    }];
    failed.evidence = vec!["log".into()];
    let held = || store_of(std::slice::from_ref(&stored));
    let refused = |rule: &str| Answer::Refused(Refusal { rule: rule.into(), reason: String::new() });

    for (label, ledger, id, actor, expected, saved) in [
        ("off", Ledger::Disabled, "wo-1", "coord", Answer::Disabled, None),
        ("recorded", Ledger::Enabled(held()), "wo-1", "coord", Answer::Done(failed.clone()), Some(store_of(&[failed]))),
        ("absent", Ledger::Enabled(store_of(&[])), "wo-1", "coord", Answer::NotFound, Some(store_of(&[]))),
        ("no actor", Ledger::Enabled(held()), "wo-1", " ", refused("evidence-missing"), Some(held())),
        ("unreadable", Ledger::Enabled(unreadable("wo-1")), "wo-1", "coord", Answer::StoreFailed(fault()), Some(unreadable("wo-1"))),
        ("write fault", Ledger::Enabled(MemoryStore { write_fault: Some(fault()), ..held() }), "wo-1", "coord",
            Answer::StoreFailed(fault()), Some(held())),
        ("bad id", Ledger::Enabled(unreadable("a/b")), "a/b", "coord", refused("bad-id"), Some(unreadable("a/b"))),
    ] {
        let mut ledger = ledger;
        let report = Report { at: "2026-12-25T00:00:00Z".into(), actor: actor.into(), evidence: vec!["log".into()] };
        let answer = match ledger_fail_landing(&mut ledger, id, "conflict".into(), report) {
            Answer::Refused(refusal) => Answer::Refused(Refusal { reason: String::new(), ..refusal }),
            other => other,
        };
        assert_eq!(answer, expected, "{label}");
        let records = match ledger {
            Ledger::Enabled(store) => Some(store.records),
            Ledger::Disabled => None,
        };
        assert_eq!(records, saved.map(|store| store.records), "{label}: saved records");
    }
}
