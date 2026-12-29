use super::ledger_read_tests::{fault, order, store_of};
use super::{ledger_add_dependency, Answer, Ledger, MemoryRecord, Store, StoreErrorKind};
use crate::lifecycle::cut_tests::report;
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority, State, WorkOrder};

fn child(id: &str) -> WorkOrder {
    WorkOrder { parent: Some("P".into()), ..order(id, State::Cut) }
}

#[test]
fn ledger_add_dependency_persists_one_report_and_skips_replay() {
    let mut expected = child("B");
    let mut ledger = Ledger::Enabled(store_of(&[order("P", State::Cut), child("A"), expected.clone()]));
    expected.dependencies.push("A".into());
    expected.history.push(HistoryEntry {
        at: "2026-12-25T00:00:00Z".into(),
        actor: "actor".into(),
        event: HistoryEvent::DependencyAdded("A".into()),
        priority: Priority::Routine,
        evidence: vec!["proof".into()],
    });
    assert_eq!(ledger_add_dependency(&mut ledger, "B", "A", report()), Answer::Done(expected.clone()));
    let Ledger::Enabled(store) = &mut ledger else { panic!("disabled") };
    assert_eq!(store.writes, 4);
    assert_eq!(store.read("B").unwrap(), Some(expected.clone()));
    store.write_fault = Some(fault());
    let mut retry = report();
    retry.actor = "another".into();
    assert_eq!(ledger_add_dependency(&mut ledger, "B", "A", retry), Answer::Done(expected));
}

#[test]
fn ledger_add_dependency_does_not_write_on_refusal_or_incomplete_graph() {
    let mut ledger = Ledger::Enabled(store_of(&[order("P", State::Cut), child("A"), child("B")]));
    assert_eq!(ledger_add_dependency(&mut ledger, "missing", "A", report()), Answer::NotFound);
    assert!(matches!(ledger_add_dependency(&mut ledger, "B", "B", report()),
        Answer::Refused(refusal) if refusal.rule == "bad-dependency"));
    let Ledger::Enabled(store) = &mut ledger else { panic!("disabled") };
    store.records.insert("C".into(), MemoryRecord::Bytes(vec![b'{']));
    assert!(matches!(ledger_add_dependency(&mut ledger, "B", "A", report()),
        Answer::StoreFailed(error) if error.kind == StoreErrorKind::Torn));
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.writes, 3);
    assert_eq!(store.read("B").unwrap(), Some(child("B")));
}
