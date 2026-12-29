use super::{ledger_read, Answer, Ledger, MemoryRecord, MemoryStore, Store, StoreError, StoreErrorKind};
use crate::lifecycle::{Refusal, State, WorkOrder};

pub(super) fn order(id: &str, state: State) -> WorkOrder {
    WorkOrder { id: id.into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![], needs: vec![],
        partners: vec![], folder: None, state, history: vec![], evidence: vec![], results: vec![] }
}

pub(super) fn fault() -> StoreError {
    StoreError { kind: StoreErrorKind::Access, reason: "locked".into() }
}

pub(super) fn store_of(orders: &[WorkOrder]) -> MemoryStore {
    let mut store = MemoryStore::default();
    for order in orders {
        store.write(order).unwrap();
    }
    store
}

pub(super) fn unreadable(id: &str) -> MemoryStore {
    let mut store = MemoryStore::default();
    store.records.insert(id.into(), MemoryRecord::Unreadable(fault()));
    store
}

#[test]
fn ledger_read_answers_one_record() {
    let stored = order("wo-1", State::Closed);
    let bad_id = Refusal { rule: "bad-id".into(), reason: String::new() };
    for (label, ledger, id, expected) in [
        ("off", Ledger::Disabled, "wo-1", Answer::Disabled),
        ("held", Ledger::Enabled(store_of(&[stored.clone(), order("wo-2", State::Cut)])), "wo-1", Answer::Done(stored)),
        ("absent", Ledger::Enabled(store_of(&[order("wo-2", State::Cut)])), "wo-1", Answer::NotFound),
        ("unreadable", Ledger::Enabled(unreadable("wo-1")), "wo-1", Answer::StoreFailed(fault())),
        ("bad id", Ledger::Enabled(unreadable("a/b")), "a/b", Answer::Refused(bad_id)),
    ] {
        let answer = match ledger_read(&ledger, id) {
            Answer::Refused(refusal) => Answer::Refused(Refusal { reason: String::new(), ..refusal }),
            other => other,
        };
        assert_eq!(answer, expected, "{label}");
    }
}
