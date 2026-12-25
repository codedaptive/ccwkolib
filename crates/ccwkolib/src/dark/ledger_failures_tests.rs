use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_failures, Answer, Ledger};
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority, State};

#[test]
fn ledger_failures_answers_every_open_failure() {
    let mut failed = order("wo-2", State::Pushed);
    failed.history = vec![HistoryEntry {
        at: "2026-12-25T00:00:00Z".into(),
        actor: "actor".into(),
        event: HistoryEvent::FailedLanding { detail: "conflict".into() },
        priority: Priority::One,
        evidence: vec![],
    }];
    for (label, ledger, expected) in [
        ("off", Ledger::Disabled, Answer::Disabled),
        ("clean order left out", Ledger::Enabled(store_of(&[order("wo-1", State::Pushed), failed.clone()])), Answer::Done(vec![failed])),
        ("unreadable", Ledger::Enabled(unreadable("wo-1")), Answer::StoreFailed(fault())),
    ] {
        assert_eq!(ledger_failures(&ledger), expected, "{label}");
    }
}
