use super::ledger_read_tests::{fault, order, store_of};
use super::{ledger_cleanup_resolved, Answer, Ledger, Store};
use crate::lifecycle::cut_tests::report;
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority, Removal, State, Step};

#[test]
fn ledger_cleanup_resolved_writes_once_and_retries_without_writing() {
    let mut closed = order("A", State::Closed);
    closed.history.push(HistoryEntry {
        at: "2026-12-24T00:00:00Z".into(),
        actor: "owner".into(),
        event: HistoryEvent::Step(Step::Close {
            removal: Removal::Failed { error: "busy".into() },
        }),
        priority: Priority::Routine,
        evidence: vec![],
    });
    let mut ledger = Ledger::Enabled(store_of(&[closed]));
    let Answer::Done(updated) = ledger_cleanup_resolved(&mut ledger, "A", report()) else {
        panic!("expected cleanup resolution");
    };
    let Ledger::Enabled(store) = &mut ledger else { panic!("disabled") };
    assert_eq!(store.writes, 2);
    assert_eq!(store.read("A").unwrap(), Some(updated.clone()));
    assert_eq!(updated.history.len(), 2);
    assert_eq!(updated.history[1].event, HistoryEvent::CleanupResolved);
    store.write_fault = Some(fault());
    assert_eq!(ledger_cleanup_resolved(&mut ledger, "A", report()), Answer::Done(updated));
}
